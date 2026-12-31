import tempfile
import json
import zipfile
import xml.etree.ElementTree as ET
import unittest
from pathlib import Path
from package_extensions import ROOT,registry,verify

class ExtensionTests(unittest.TestCase):
    def test_editor_integration_sources(self):
        catalog=json.loads((ROOT/"Extension/extensions.json").read_text(encoding="utf-8"))["editors"]
        self.assertEqual(len({e["brand"] for e in catalog}),8)
        for row in catalog:
            self.assertTrue((ROOT/"page/assets/brands"/row["brand"]).is_file())
        sublime=ROOT/"Extension/sublime"
        build=json.loads((sublime/"INFINITE.sublime-build").read_text(encoding="utf-8"))
        self.assertEqual(build["cmd"],["inf","check","$file"])
        self.assertEqual({v["cmd"][1] for v in build["variants"]},{"run","run-opt","inspect","run-ir"})
        for snippet in sublime.glob("*.sublime-snippet"):
            self.assertEqual(ET.parse(snippet).getroot().findtext("scope"),"source.infinite")
        udl=ET.parse(ROOT/"Extension/notepadpp/infinite-udl.xml").getroot()
        self.assertEqual(udl.find("UserLang").get("ext"),"infy infinite")
        self.assertTrue(udl.find(".//Keywords[@name='Keywords4']").text)
        self.assertTrue(udl.find(".//WordsStyle[@name='KEYWORDS4']") is not None)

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
            # Mixed-case new Sublime snippets must not change archive order
            # when pathlib uses Windows' case-insensitive native comparison.
            config=json.loads((ROOT/"Extension/extensions.json").read_text(encoding="utf-8"))["editors"]
            for row in config:
                if row["kind"]=="zip":
                    with zipfile.ZipFile(a/row["tag"]/row["asset"]) as archive:
                        names=archive.namelist()
                        self.assertEqual(names,sorted(n for n in names if n!="LICENSE")+["LICENSE"])
            p=a/"vsc.0.2.5"/"infinite-language.vsix"
            p.write_bytes(b"corrupt")
            with self.assertRaises(ValueError):
                verify(a,first,catalog)
if __name__=="__main__":
    unittest.main()
