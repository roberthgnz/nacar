"""Build the local-only portable release. Run on a Windows x64 MSVC host."""
from __future__ import annotations

import hashlib
import json
import os
from pathlib import Path
import re
import subprocess
import tomllib
import zipfile

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "dist"
TARGET = "x86_64-pc-windows-msvc"


def run(*args, capture=False):
    result = subprocess.run(
        args, cwd=ROOT, check=True, stdout=subprocess.PIPE if capture else None
    )
    return result.stdout


def build():
    if os.name != "nt" or f"host: {TARGET}" not in run(
        "rustc", "-vV", capture=True
    ).decode():
        raise SystemExit("Use the Windows x64 MSVC toolchain.")
    # Keep local paths out of panic strings and other compiler-generated text.
    home = Path.home()
    target = Path(os.environ.get("CARGO_TARGET_DIR", ROOT / "target")).resolve()
    entries = [(home, "/build/user"), (ROOT, "/src/nacar"), (target, "/build/target")]
    flags = [f"--remap-path-prefix={src}={dest}" for src, dest in entries]
    flags += [f"--remap-path-prefix={p.as_posix()}={d}" for p, d in entries[:2][::-1]]
    os.environ["CARGO_ENCODED_RUSTFLAGS"] = "\x1f".join(flags)
    os.environ.pop("RUSTFLAGS", None)
    os.environ.pop("CARGO_BUILD_TARGET", None)

    run("cargo", "fmt", "--check")
    run("cargo", "clippy", "--locked", "--release", "--all-targets", "--", "-D", "warnings")
    run("cargo", "test", "--release", "--locked")
    run("cargo", "build", "--release", "--locked", "--no-default-features")
    metadata = json.loads(run(
        "cargo", "metadata", "--locked", "--no-default-features",
        "--format-version", "1", "--filter-platform", TARGET, capture=True
    ))
    return target / "release", metadata


def third_party(packages):
    """Gather the exact license files shipped with the resolved crates."""
    texts = {}
    listing = []
    for package in sorted(packages, key=lambda x: (x["name"], x["version"])):
        name, version = package["name"], package["version"]
        if name == "nacar":
            continue
        if name in {"reqwest", "tiny_http"}:
            raise ValueError(f"Unexpected sign-in dependency: {name}")
        label = f"{name} {version}"
        listing.append(f"{label} | {package['license']} | https://crates.io/crates/{name}/{version}")
        base = Path(package["manifest_path"]).parent
        files = sorted(p for p in base.iterdir() if p.is_file()
                       and re.match(r"^(licen[cs]e|notice|copyright|copying)", p.name, re.I))
        if not files and name in {"webview2-com", "webview2-com-macros", "webview2-com-sys"}:
            files = [ROOT / "licenses/webview2-rs.txt"]
        if not files:
            raise ValueError(f"Review license for {label}")
        for path in files:
            text = path.read_text(encoding="utf-8-sig").strip()
            texts.setdefault(text, []).append(label)
    output = ["Nácar | Windows build dependencies and license notices", *listing]
    for path in sorted((ROOT / "licenses").glob("WebView2-*.txt")):
        output.extend(["\nMicrosoft WebView2 Loader | " + path.name, path.read_text("utf-8-sig")])
    for text, labels in texts.items():
        output.extend(["\n" + "-" * 72, ", ".join(labels), "", text])
    return ("\n".join(output) + "\n").encode()


def check_payload(name, data):
    for marker in ["identitytoolkit.googleapis.com", ".firebaseapp.com", "C:\\Users\\",
                   "-----BEGIN " + "PRIVATE KEY-----", "-----BEGIN RSA " + "PRIVATE KEY-----"]:
        if any(marker.encode(enc) in data for enc in ["utf-8", "utf-16le"]):
            raise ValueError(f"Review unexpected build content in {name}")
    if re.search(rb"AIza[0-9A-Za-z_-]{35}|gh[pousr]_[0-9A-Za-z]{30,}", data):
        raise ValueError(f"Review possible key in {name}")


def main():
    os.chdir(ROOT)
    version = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))["package"]["version"]
    binary, metadata = build()
    files = {
        "Nacar.exe": (binary / "nacar.exe").read_bytes(),
        "puente.exe": (binary / "puente.exe").read_bytes(),
        "README.txt": (ROOT / "docs/portable.txt").read_bytes(),
        "ACCESO.md": (ROOT / "docs/acceso.md").read_bytes(),
        "DESIGN.md": (ROOT / "docs/design.md").read_bytes(),
        "NAVEGADOR.md": (ROOT / "docs/es.md").read_bytes(),
        "BROWSER.md": (ROOT / "docs/browser.md").read_bytes(),
        "PRIVACY.md": (ROOT / "docs/privacy.md").read_bytes(),
        "LICENSE": (ROOT / "LICENSE").read_bytes(),
        "THIRD_PARTY_NOTICES.txt": third_party(metadata["packages"]),
    }
    extension = ROOT / "extension"
    manifest = json.loads((extension / "manifest.json").read_text("utf-8"))
    if manifest.get("version_name", manifest["version"]) != version:
        raise ValueError("Update extension version to match Cargo.toml")
    for item in ["manifest.json", "form-policy.js", "field.js", "worker.js",
                 "modes.js", "options.js", "options.css", "options.html", "16.png", "32.png",
                 "48.png", "128.png", "_locales/en/messages.json", "_locales/es/messages.json"]:
        files[f"extension/{item}"] = (extension / item).read_bytes()
    for name, data in files.items():
        check_payload(name, data)

    OUT.mkdir(exist_ok=True)
    artifact = OUT / f"Nacar-v{version}-windows-x64.zip"
    with zipfile.ZipFile(artifact, "w", zipfile.ZIP_DEFLATED) as archive:
        for name, data in sorted(files.items()):
            # Fixed ZIP metadata. The MSVC toolchain may still produce different binaries.
            info = zipfile.ZipInfo("Nacar/" + name, (2026, 1, 1, 0, 0, 0))
            archive.writestr(info, data, compress_type=zipfile.ZIP_DEFLATED)
    with zipfile.ZipFile(artifact) as archive:
        if archive.testzip() or any(
            archive.read("Nacar/" + name) != data for name, data in files.items()
        ):
            raise ValueError("Archive verification failed")
    digest = hashlib.sha256(artifact.read_bytes()).hexdigest()
    checksum = f"{digest}  {artifact.name}\n"
    (OUT / "SHA256SUMS.txt").write_text(checksum, encoding="ascii", newline="\n")
    print(checksum)


if __name__ == "__main__":
    main()
