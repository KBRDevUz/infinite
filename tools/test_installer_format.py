import struct
import tempfile
import unittest
from pathlib import Path
from installer_format import MAGIC, decode, encode, make_installer, read_installer


class InstallerFormatTests(unittest.TestCase):
    def test_all_host_containers(self):
        with tempfile.TemporaryDirectory() as tmp:
            base = Path(tmp)
            for system, signature, suffix in (
                ("Windows", b"MZfake", ".exe"), ("Linux", b"\x7fELFfake", ""),
                ("Darwin", b"\xcf\xfa\xed\xfefake", ""),
            ):
                root = base / system
                root.mkdir()
                (root / f"uninstall{suffix}").write_bytes(signature)
                (root / "docs").mkdir()
                (root / "docs" / "START.md").write_text("INFINITE", encoding="utf-8")
                output = base / (system + ".installer")
                make_installer(output, root / f"uninstall{suffix}", encode(root), system)
                self.assertEqual(read_installer(output, system)["docs/START.md"], b"INFINITE")
    
    def test_traversal_duplicate_truncation_and_trailing_data(self):
        def record(name, content):
            return struct.pack("<HI", len(name), len(content)) + name + content
        for records in (
            [record(b"../evil", b"bad")],
            [record(b"A", b"x"), record(b"a", b"y")],
            [record(b"CON.txt", b"x")],
            [record(b".INFINITE-INSTALL", b"x")],
            [record(b".infinite-transaction", b"x")],
            [record(b".infinite-path-added", b"x")],
            [record(b"x", b"good")[:-1]],
        ):
            with self.assertRaises(ValueError):
                decode(MAGIC + struct.pack("<I", len(records)) + b"".join(records))
        with self.assertRaises(ValueError):
            decode(MAGIC + struct.pack("<I", 1) + record(b"good", b"x") + b"trailing")


if __name__ == "__main__":
    unittest.main()
