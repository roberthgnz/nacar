"""Offline release checks. No keys, installations, signing calls or Store requests."""
import os
import struct
import unittest
from io import BytesIO
from unittest.mock import patch
from xml.etree import ElementTree as ET
from zipfile import ZipFile

from check_msix import ROOT, VERSION, PROGRAMS, get_manifest, store_version, portable_files
from signed_release import compare_package, release_tag, verify_pe


class Distribution(unittest.TestCase):
    def test_metadata(self):
        tree = ET.parse(ROOT / "packaging/signpath.xml")
        package, = tree.findall(".//{*}msix-file")
        self.assertEqual(package.get("path"), "Nacar.msix")
        self.assertIsNotNone(package.find("{*}authenticode-sign"))
        files = package.findall("{*}pe-file")
        self.assertCountEqual([f.get("path") for f in files], PROGRAMS)
        for f in files:
            self.assertEqual(f.get("product-name"), "Nácar")
            self.assertEqual(f.get("product-version"), "$"+"{version}")
            self.assertEqual(f.get("file-version"), "$"+"{version}")
            self.assertIsNotNone(f.find("{*}authenticode-sign"))

    def test_tag(self):
        self.assertEqual(release_tag("refs/tags/v"+VERSION), str("-" in VERSION).lower())
        for ref in ["refs/heads/v"+VERSION, "refs/tags/v"+VERSION+".1", "refs/tags/v0"]:
            with self.assertRaises(ValueError):
                release_tag(ref)

    def test_test_identity_is_separate(self):
        with patch.dict(os.environ, {}, clear=True):
            doc = ET.fromstring(get_manifest("store-test"))
            identity = doc.find("{*}Identity")
            self.assertEqual(identity.get("Name"), "Nacar.StoreTest")
            self.assertTrue(identity.get("Version").endswith(".0"))
            for channel in ("store", "signpath"):
                with self.assertRaises(ValueError):
                    get_manifest(channel)

    def test_store_identity(self):
        with patch.dict(os.environ, STORE_IDENTITY_NAME="Example.Nacar",
                        STORE_PUBLISHER="CN=1cc54150-50d5-473c-854d-be6198a1ea83",
                        STORE_DISPLAY_NAME="Nácar", STORE_PUBLISHER_DISPLAY_NAME="Example & Co"):
            doc = ET.fromstring(get_manifest("store"))
            self.assertEqual(doc.find("{*}Identity").get("Name"), "Example.Nacar")
            self.assertEqual(doc.find(".//{*}PublisherDisplayName").text, "Example & Co")
            os.environ["STORE_IDENTITY_NAME"] = "Nacar.StoreTest"
            with self.assertRaises(ValueError):
                get_manifest("store")

    def test_store_order(self):
        self.assertEqual(store_version("2.0.0-beta.4"), "1.99.4.0")
        self.assertEqual(store_version("2.0.0"), "2.0.0.0")
        with self.assertRaises(ValueError):
            store_version("2.0.0-beta.65536")

    def test_reject_unsigned_or_modified_exe(self):
        for exe in PROGRAMS:
            data = portable_files()[exe]
            with self.assertRaises(ValueError):
                verify_pe(data, data)
            with self.assertRaises(ValueError):
                verify_pe(data, data + bytes(8))

    def test_comparison_only_allows_signature_fields(self):
        # Exercise only the pre-verification byte comparison. Windows still has
        # to validate trust, timestamp and certificate pin before publication.
        data = portable_files()["Nacar.exe"]
        optional = struct.unpack_from("<I", data, 60)[0] + 24
        aligned = (len(data) + 7) & ~7
        sample = bytearray(data.ljust(aligned + 8, bytes(1)))
        struct.pack_into("<II", sample, optional + 144, aligned, 8)
        verify_pe(data, sample)
        sample[-9 - (aligned - len(data))] ^= 1
        with self.assertRaises(ValueError):
            verify_pe(data, sample)

    def test_reject_unsigned_package(self):
        archive = BytesIO()
        with ZipFile(archive, "w") as z:
            z.writestr("AppxManifest.xml", b"untrusted")
        with self.assertRaises(ValueError):
            compare_package(BytesIO(archive.getvalue()), BytesIO(archive.getvalue()), {})


if __name__ == "__main__":
    unittest.main()
