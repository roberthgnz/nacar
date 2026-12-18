"""Sanity checks for the staged/tracked distribution. No network access."""
from pathlib import Path
import base64
import hashlib
import json
import re
import subprocess
import sys

ROOT = Path(__file__).resolve().parents[1]
files = subprocess.check_output(
    ["git", "ls-files", "-z"], cwd=ROOT
).decode().strip("\0").split("\0")
blocked = re.compile(
    r"(^|/)(?:target|node_modules|dist|Vista|testbed)/|"
    r"(^|/)(?:firebase\.local\.json|firebase-public\.json|\.firebaserc|"
    r"preferences\.json|nacar\.host\.json|\.env[^/]*)$|"
    r"\.(?:nacar|csv|kdbx|exe|dll|zip|msix|msixbundle|cer|pem|pfx|p12|key|snk|p7b|msixupload|appx|dmp|har|log)$",
    re.I,
)
private = re.compile(
    rb"-----BEGIN (?:RSA |EC |OPENSSH )?PRIVATE KEY-----|"
    rb"AIza[0-9A-Za-z_-]{35}|gh[pousr]_[0-9A-Za-z]{30,}|"
    rb"github_pat_[0-9A-Za-z_]{40,}|[A-Za-z]:[\\/]Users[\\/][^\\/\s]{2,}[\\/]",
    re.I,
)
errors = []
for name in files:
    data = (ROOT / name).read_bytes()
    if blocked.search(name) or private.search(data):
        errors.append(f"Review private or generated content in {name}")

manifest = json.loads((ROOT / "extension/manifest.json").read_text("utf-8"))
digest = hashlib.sha256(base64.b64decode(manifest["key"], validate=True)).hexdigest()
extension_id = "".join(chr(ord("a") + int(c, 16)) for c in digest[:32])
if f"chrome-extension://{extension_id}/" not in (ROOT / "src/lib.rs").read_text("utf-8"):
    errors.append("Extension and native host IDs disagree")
if (sorted(manifest["permissions"]) != ["activeTab", "nativeMessaging", "storage"]
        or manifest.get("optional_permissions") != ["privacy"]
        or manifest.get("externally_connectable")
        or manifest.get("web_accessible_resources")
        or manifest.get("host_permissions")):
    errors.append("Review extension permissions")
messages = []
for lang in ("es", "en"):
    catalog = ROOT / f"extension/_locales/{lang}/messages.json"
    messages.append(set(json.loads(catalog.read_text("utf-8"))))
if messages[0] != messages[1]:
    errors.append("The extension language catalogs differ")
if errors:
    sys.exit("\n".join(errors))
print(f"Checked {len(files)} tracked files and extension {extension_id}")
