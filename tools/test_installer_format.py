import struct
import tempfile
import unittest
from pathlib import Path
from installer_format import MAGIC, decode, encode, make_installer, read_installer, is_windows_gui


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
    
    def test_pe_gui_subsystem_rejects_console_and_truncated_images(self):
        image = bytearray(256)
        image[:2] = b"MZ"
        struct.pack_into("<I", image, 60, 64)
        image[64:68] = b"PE\0\0"
        struct.pack_into("<H", image, 64 + 24, 0x20B)
        struct.pack_into("<H", image, 64 + 92, 2)
        self.assertTrue(is_windows_gui(image))
        self.assertFalse(is_windows_gui(image[:100]))
        struct.pack_into("<H", image, 64 + 92, 3)
        self.assertFalse(is_windows_gui(image))
        struct.pack_into("<H", image, 64 + 92, 2)
        struct.pack_into("<H", image, 64 + 24, 0x10B)
        self.assertFalse(is_windows_gui(image))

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
