"""Build the four Windows package variants from the tested local ZIP."""
import hashlib
import json
import os
from pathlib import Path
import re
import sys
import tomllib
import uuid
from xml.dom import minidom
from xml.etree import ElementTree as ET
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "dist"
VERSION = tomllib.loads((ROOT / "Cargo.toml").read_text("utf8"))["package"]["version"]
PREFIX = f"Nacar-v{VERSION}"
PORTABLE = OUT / f"{PREFIX}-windows-x64.zip"
PROGRAMS = ("Nacar.exe", "puente.exe")
GENERATED = {"AppxBlockMap.xml", "[Content_Types].xml"}
ASSETS = {"Assets/Small.png", "Assets/Medium.png", "Assets/Store.png"}


def require(condition, error):
    if not condition:
        raise ValueError(error)


def digest(path):
    return f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n"


def setting(name):
    value = os.environ.get(name, "")
    require(value and value.strip() == value and value.isprintable(), f"Missing or invalid {name}")
    return value


def store_version(version):
    stable = re.fullmatch(r"(\d+)\.(\d+)\.(\d+)", version)
    beta = re.fullmatch(r"2\.0\.0-beta\.(\d+)", version)
    if beta:
        parts = (1, 99, int(beta[1]))
    else:
        require(stable, "Review prerelease version mapping")
        parts = tuple(map(int, stable.groups()))
        require(parts[:2] != (1, 99), "1.99 is reserved for 2.0 previews")
    require(parts[0] and max(parts) <= 65535, "Invalid Store version")
    return ".".join(map(str, (*parts, 0)))


def get_manifest(channel):
    doc = minidom.parse(str(ROOT / "packaging/AppxManifest.xml"))
    identity, = doc.getElementsByTagName("Identity")
    title, = doc.getElementsByTagName("DisplayName")
    owner, = doc.getElementsByTagName("PublisherDisplayName")
    original = identity.getAttribute("Version")
    extension = json.loads((ROOT / "extension/manifest.json").read_text("utf8"))
    require(extension.get("version_name", extension["version"]) == VERSION, "Extension mismatch")
    expected = extension["version"] if "-" in VERSION else VERSION + ".0"
    require(original == expected and identity.getAttribute("ProcessorArchitecture") == "x64",
            "Review desktop identity version or architecture")
    if channel == "local":
        identity.setAttribute("Publisher", os.getenv("NACAR_LOCAL_PUBLISHER", "CN=Nacar"))
    elif channel == "signpath":
        publisher = setting("SIGNPATH_PUBLISHER")
        require(publisher.startswith("CN=") and publisher != "CN=Nacar", "Development publisher")
        identity.setAttribute("Publisher", publisher)
    elif channel in ("store-test", "store"):
        if channel == "store-test":
            name, publisher, display, brand = ("Nacar.StoreTest", "CN=Nacar.StoreTest",
                                                "Nacar Test", "Nácar (test)")
        else:
            name, publisher = setting("STORE_IDENTITY_NAME"), setting("STORE_PUBLISHER")
            display, brand = setting("STORE_PUBLISHER_DISPLAY_NAME"), setting("STORE_DISPLAY_NAME")
            require(re.fullmatch(r"[a-zA-Z0-9.-]{3,50}", name)
                    and name not in ("Nacar.Desktop", "Nacar.StoreTest"), "Use reserved Store identity")
            require(re.fullmatch(r"CN=[a-fA-F0-9-]{36}", publisher), "Use Partner Center publisher")
            uuid.UUID(publisher[3:])
        identity.setAttribute("Name", name)
        identity.setAttribute("Publisher", publisher)
        identity.setAttribute("Version", store_version(VERSION))
        owner.firstChild.data = display
        title.firstChild.data = brand
        doc.getElementsByTagName("uap:VisualElements")[0].setAttribute("DisplayName", brand)
    else:
        raise ValueError("Invalid channel")
    return doc.toxml(encoding="utf-8")


def destination(channel):
    return {
        "local": OUT / f"{PREFIX}-unsigned.msix",
        "signpath": OUT / "request/Nacar.msix",
        "store-test": OUT / "store-test" / f"{PREFIX}-store-test.msix",
        "store": OUT / "store" / f"{PREFIX}-store.msix",
    }[channel]


def members(archive):
    names = archive.namelist()
    require(len(names) == len(set(n.casefold() for n in names)), "Duplicate entry")
    require(sum(i.file_size for i in archive.infolist()) < 128 * 1024**2, "Unexpected size")
    for name in names:
        require(all(re.fullmatch(r"[\w.\[\] -]+", p) and not p.endswith((" ", "."))
                    for p in name.split("/")), "Unsafe archive path")
    require(archive.testzip() is None, "Archive CRC failure")
    return set(names)


def portable_files():
    require(digest(PORTABLE) == (OUT / "SHA256SUMS.txt").read_text("ascii"), "ZIP hash mismatch")
    with ZipFile(PORTABLE) as src:
        names = members(src)
        require(all(name.startswith("Nacar/") for name in names), "Unexpected ZIP root")
        files = {name[6:]: src.read(name) for name in names}
    require({n for n in files if n.lower().endswith((".exe", ".dll"))} == set(PROGRAMS),
            "Unexpected executable inventory")
    require(files["extension/manifest.json"] == (ROOT / "extension/manifest.json").read_bytes(),
            "Extension differs from source")
    return files


def check_provider(xml, exe):
    manifest = ET.fromstring(xml)
    servers = manifest.findall(".//{*}ExeServer")
    source = ROOT / "src/passkey.rs"
    if not source.exists():
        require(not servers, "Unexpected provider")
        return
    server, = servers
    require(server.get("Executable") == "Nacar.exe"
            and server.get("Arguments") == "--passkey-provider", "Wrong COM server")
    guid = uuid.UUID(server.find("{*}Class").get("Id"))
    clsid = re.search(r"const CLSID: GUID = GUID::from_u128\(0x([0-9a-f_]+)\)", source.read_text("utf8"))
    require(clsid and int(clsid[1], 16) == guid.int and guid.bytes_le in exe, "Provider CLSID mismatch")


def main(action, channel, stage):
    files = portable_files()
    files["AppxManifest.xml"] = get_manifest(channel)
    check_provider(files["AppxManifest.xml"], files["Nacar.exe"])
    dest = destination(channel)
    if action == "stage":
        require(not any(stage.iterdir()), "Expected empty build directory")
        for name, data in files.items():
            path = stage / name
            path.parent.mkdir(exist_ok=True, parents=True)
            with path.open("xb") as item:
                item.write(data)
        dest.parent.mkdir(parents=True, exist_ok=True)
        print(dest)
        return
    require(action == "check", "Invalid mode")
    with ZipFile(dest) as msix:
        require(members(msix) == set(files) | GENERATED | ASSETS, "Unexpected MSIX contents")
        for name, data in files.items():
            require(msix.read(name) == data, f"Payload mismatch in {name}")
        for name in ASSETS:
            require(msix.read(name) == (stage / name).read_bytes(), "Unexpected asset")
    sums = digest(PORTABLE) + digest(dest)
    if channel == "local":
        (OUT / f"SHA256SUMS-v{VERSION}.txt").write_text(sums, encoding="ascii", newline="\n")
    print(sums)


if __name__ == "__main__":
    main(sys.argv[1], sys.argv[2], Path(sys.argv[3]))
