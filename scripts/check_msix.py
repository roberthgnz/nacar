"""Verify the unsigned MSIX against the tested portable payload without installing it."""
import hashlib
import json
from pathlib import Path
import re
import sys
import tomllib
import uuid
from xml.etree import ElementTree
from zipfile import ZipFile

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "dist"


def require(condition, error):
    if not condition:
        raise ValueError(error)


def digest(path):
    return f"{hashlib.sha256(path.read_bytes()).hexdigest()}  {path.name}\n"


def main(publisher):
    version = tomllib.loads((ROOT / "Cargo.toml").read_text("utf-8"))["package"]["version"]
    portable = OUT / f"Nacar-v{version}-windows-x64.zip"
    msix = OUT / f"Nacar-v{version}-unsigned.msix"
    require(digest(portable) == (OUT / "SHA256SUMS.txt").read_text("ascii"), "ZIP hash mismatch")
    with ZipFile(portable) as src, ZipFile(msix) as dest:
        require(src.testzip() is None and dest.testzip() is None, "Archive CRC failure")
        require(len(set(dest.namelist())) == len(dest.namelist()), "Duplicate package file")
        payload = {name.removeprefix("Nacar/") for name in src.namelist()}
        extra = {"Assets/Small.png", "Assets/Medium.png", "Assets/Store.png",
                 "AppxManifest.xml", "AppxBlockMap.xml", "[Content_Types].xml"}
        require(set(dest.namelist()) == payload | extra, "Unexpected MSIX contents or signature")
        for name in payload:
            require(src.read("Nacar/" + name) == dest.read(name), f"Payload mismatch in {name}")
        manifest = ElementTree.fromstring(dest.read("AppxManifest.xml"))
        identity = manifest.find("{*}Identity")
        extension = json.loads(dest.read("extension/manifest.json"))
        require(identity.get("Name") == "Nacar.Desktop" and identity.get("Publisher") == publisher
                and identity.get("Version") == extension["version"]
                and identity.get("ProcessorArchitecture") == "x64", "Package identity mismatch")
        com = manifest.find(".//{*}ExeServer")
        require(com.get("Executable") == "Nacar.exe", "Wrong COM server")
        guid = uuid.UUID(com.find("{*}Class").get("Id"))
        rust = (ROOT / "src/passkey.rs").read_text("utf-8")
        clsid = re.search(r"const CLSID: GUID = GUID::from_u128\(0x([0-9a-f_]+)\)", rust)
        require(clsid and int(clsid[1], 16) == guid.int, "Provider CLSID mismatch")
        require(guid.bytes_le in dest.read("Nacar.exe"), "Provider CLSID missing in binary")
    sums = digest(portable) + digest(msix)
    (OUT / f"SHA256SUMS-v{version}.txt").write_text(sums, encoding="ascii", newline="\n")
    print(sums)


if __name__ == "__main__":
    main(sys.argv[1] if len(sys.argv) > 1 else "CN=Nacar")
