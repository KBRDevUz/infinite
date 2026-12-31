import tempfile
import unittest
from pathlib import Path
from package_extensions import ROOT,registry,verify

class ExtensionTests(unittest.TestCase):
    def test_reproducible_separate_packages_and_pins(self):
        with tempfile.TemporaryDirectory() as temp:
            a=Path(temp)/"a";b=Path(temp)/"b"
            catalog=b"math.pi() -> float -- pi\n"
            first=registry(ROOT,a,catalog)
            second=registry(ROOT,b,catalog)
            self.assertEqual(first,second)
            for p in a.rglob("*"):
                if p.is_file():
                    self.assertEqual(p.read_bytes(),(b/p.relative_to(a)).read_bytes())
            self.assertEqual(len(verify(a,first,catalog)),8)
            p=a/"vsc.0.2.2"/"infinite-language.vsix"
            p.write_bytes(b"corrupt")
            with self.assertRaises(ValueError):
                verify(a,first,catalog)
if __name__=="__main__":
    unittest.main()
