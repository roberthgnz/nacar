"""Verify SignPath's output before building the public portable copy. Never sign locally."""
import os
from pathlib import Path
import re
import shutil
import struct
import subprocess
import sys
from zipfile import ZipFile, ZIP_DEFLATED

from check_msix import (GENERATED, OUT, PORTABLE, PREFIX, PROGRAMS, ROOT, VERSION,
                        digest, get_manifest, members, portable_files, require, setting)


def release_tag(ref):
    require(re.fullmatch(r"[1-9]\d*\.\d+\.\d+(?:-beta\.[1-9]\d*)?", VERSION), "Review version")
    require(ref == "refs/tags/v" + VERSION, "Tag must match Cargo.toml")
    return "true" if "-" in VERSION else "false"


def verify_pe(before, after):
    """Only allow the checksum, security directory, alignment and appended certificate."""
    require(before[:2] == b"MZ" and len(after) > len(before), "Missing PE signature")
    header = struct.unpack_from("<I", before, 60)[0]
    optional = header + 24
    require(before[header:header+6] == b"PE\0\0\x64\x86" and
            struct.unpack_from("<H", before, optional)[0] == 0x20b, "Expected x64 PE32+")
    checksum = optional + 64
    table = optional + 112 + 8 * 4
    require(before[table:table+8] == bytes(8), "Input must be unsigned")
    offset, length = struct.unpack_from("<II", after, table)
    require(offset == (len(before) + 7) & ~7 and length >= 8 and
            offset + length == len(after), "Invalid certificate table")
    normalized = bytearray(after[:offset])
    for start, count in ((checksum, 4), (table, 8)):
        normalized[start:start+count] = before[start:start+count]
    require(normalized == before.ljust(offset, b"\0"), "Executable changed beyond signing")


def compare_package(unsigned, signed, files):
    with ZipFile(unsigned) as src, ZipFile(signed) as result:
        names = members(src)
        require(members(result) == names | {"AppxSignature.p7x"} and
                "AppxSignature.p7x" not in names, "Unexpected signed package members")
        require(result.read("AppxSignature.p7x").startswith(b"PKCX"), "No MSIX signature")
        for name in sorted(names - GENERATED):
            old, new = src.read(name), result.read(name)
            if name in files:
                require(files[name] == old, "Different portable and MSIX input")
            if name in PROGRAMS:
                verify_pe(old, new)
                files[name] = new
            else:
                require(old == new, f"Unexpected changes in {name}")
        require(set(files) <= names, "Missing portable content")


def publish_files():
    release_tag(setting("GITHUB_REF"))
    require(re.fullmatch(r"[0-9a-fA-F]{64}", setting("SIGNPATH_CERT_SHA256")), "Missing trusted pin")
    files = portable_files()
    signed = ROOT / "returned/Nacar.msix"
    unsigned = OUT / "request/Nacar.msix"
    # Check the package identity even if the signer uses a certificate shared across projects.
    with ZipFile(unsigned) as src:
        require(src.read("AppxManifest.xml") == get_manifest("signpath"), "Unexpected publisher")
    compare_package(unsigned, signed, files)
    verified = OUT / "checked"
    verified.mkdir()
    for name in PROGRAMS:
        (verified / name).write_bytes(files[name])
    subprocess.run(["pwsh", "-NoProfile", "-NonInteractive", "-File",
                    ROOT / "scripts/verify_signatures.ps1"], check=True, cwd=ROOT)
    final = OUT / "public"
    final.mkdir()
    portable = final / PORTABLE.name
    package = final / f"{PREFIX}-windows-x64.msix"
    shutil.copyfile(signed, package)
    with ZipFile(portable, "w", ZIP_DEFLATED) as z:
        for name in sorted(files):
            z.writestr("Nacar/" + name, files[name])
    with ZipFile(portable) as z:
        require({name[6:]: z.read(name) for name in members(z)} == files, "ZIP verification failed")
    (final / "SHA256SUMS.txt").write_text(digest(portable) + digest(package), "ascii", newline="\n")


if __name__ == "__main__":
    if sys.argv[1:] == ["tag"]:
        preview = release_tag(setting("GITHUB_REF"))
        with Path(setting("GITHUB_OUTPUT")).open("a", encoding="utf8") as output:
            print(f"version={VERSION}\npreview={preview}", file=output)
    elif sys.argv[1:] == ["verify"]:
        publish_files()
    else:
        sys.exit("Use tag or verify")
