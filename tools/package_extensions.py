"""Reproducible, independently versioned editor release packages."""
import hashlib
import io
import json
from pathlib import Path
import re
import shutil
import tempfile
import zipfile
from installer_format import LANGS, deterministic_entry, make_vsix, normalized_asset

ROOT=Path(__file__).resolve().parents[1]
MAX=8*1024*1024
IDS={"code","cursor","codium","subl","vim","nvim","emacs","notepad++"}

def source_config(root=ROOT):
    config=json.loads((root/"Extension/extensions.json").read_text(encoding="utf-8"))
    rows=config["editors"]
    if config["schema"]!=1 or {r["id"] for r in rows}!=IDS or len(rows)!=len(IDS):
        raise ValueError("Invalid extension catalog")
    tags=set()
    for r in rows:
        if (not re.fullmatch(r"[a-z]+\.[0-9]+\.[0-9]+\.[0-9]+",r["tag"])
                or r["tag"] in tags or not re.fullmatch(r"[A-Za-z0-9_.-]+",r["asset"])
                or r["kind"] not in {"vsix","zip","single"}
                or not re.fullmatch("[a-z]+",r["source"])):
            raise ValueError("Invalid extension record")
        tags.add(r["tag"])
    return rows

def digest(data):
    return hashlib.sha256(data).hexdigest()

def registry(root, directory, catalog):
    """Build identical bytes on all hosts; catalog comes from the actual CLI."""
    directory.mkdir(parents=True)
    rows=source_config(root)
    records=[]
    with tempfile.TemporaryDirectory() as temporary:
        vs=Path(temporary)/"vscode"
        shutil.copytree(root/"Extension/vscode",vs)
        (vs/"catalog.txt").write_bytes(catalog.replace(b"\r\n",b"\n"))
        shared=Path(temporary)/"infinite-language.vsix"
        make_vsix(vs,shared)
        for row in rows:
            release=directory/row["tag"]
            release.mkdir()
            asset=release/row["asset"]
            source=root/"Extension"/row["source"]
            if row["kind"]=="vsix":
                shutil.copyfile(shared,asset)
            elif row["kind"]=="single":
                asset.write_bytes(normalized_asset(source/row["asset"]))
            else:
                with zipfile.ZipFile(asset,"x",zipfile.ZIP_STORED) as archive:
                    # Native WindowsPath ordering case-folds names; ZIP member
                    # order must instead be identical on every runner.
                    for f in sorted(source.rglob("*"), key=lambda p:p.relative_to(source).as_posix()):
                        if f.is_file():
                            if f.is_symlink():
                                raise ValueError("Linked extension asset")
                            deterministic_entry(archive,f.relative_to(source).as_posix(),normalized_asset(f))
                    deterministic_entry(archive,"LICENSE",normalized_asset(root/"LICENSE"))
            data=asset.read_bytes()
            if not 0<len(data)<=MAX:
                raise ValueError("Invalid extension asset size")
            h=digest(data)
            (release/(row["asset"]+".sha256")).write_bytes(f"{h}  {row['asset']}\n".encode("ascii"))
            records.append("\t".join([row["id"],row["tag"],row["asset"],h,str(len(data)),row["kind"]]))
    result=("INFINITE-EXTENSIONS 1\n"+"\n".join(records)+"\n").encode("ascii")
    (directory/"REGISTRY.tsv").write_bytes(result)
    verify(directory,result,catalog,root)
    return result

def verify(directory, expected, catalog, root=ROOT):
    if (directory/"REGISTRY.tsv").read_bytes()!=expected:
        raise ValueError("Extension registry differs from installer pin")
    rows=expected.decode("ascii").splitlines()
    if not rows or rows[0]!="INFINITE-EXTENSIONS 1":
        raise ValueError("Invalid extension registry")
    config=source_config(root)
    if len(rows)!=len(config)+1:
        raise ValueError("Incomplete extension registry")
    if {p.name for p in directory.iterdir()}!={"REGISTRY.tsv"}|{r["tag"] for r in config}:
        raise ValueError("Unexpected extension artifact directory")
    for line,row in zip(rows[1:],config,strict=True):
        id_,tag,asset,h,size,kind=line.split("\t")
        if (id_,tag,asset,kind)!=(row["id"],row["tag"],row["asset"],row["kind"]):
            raise ValueError("Extension identity mismatch")
        folder=directory/tag
        if {p.name for p in folder.iterdir()}!={asset,asset+".sha256"}:
            raise ValueError("Unexpected extension assets")
        data=(folder/asset).read_bytes()
        if digest(data)!=h or len(data)!=int(size) or not 0<len(data)<=MAX:
            raise ValueError("Extension digest or length mismatch")
        if (folder/(asset+".sha256")).read_bytes()!=f"{h}  {asset}\n".encode("ascii"):
            raise ValueError("Extension checksum file mismatch")
        if kind in {"zip","vsix"}:
            with zipfile.ZipFile(io.BytesIO(data)) as archive:
                if archive.testzip() is not None or len(set(archive.namelist()))!=len(archive.namelist()):
                    raise ValueError("Invalid extension archive")
                if kind=="vsix":
                    if archive.read("extension/catalog.txt")!=catalog.replace(b"\r\n",b"\n"):
                        raise ValueError("Stale VSIX catalog")
                    manifest=json.loads(archive.read("extension/package.json"))
                    if manifest["version"]!=tag.split(".",1)[1]:
                        raise ValueError("VSIX version mismatch")
                    if manifest["contributes"]["languages"][0]["extensions"] != [".infy", ".infinite"]:
                        raise ValueError("Invalid VSIX source extensions")
                    required={"extension/package.json","extension/extension.js","extension/editor-tools.js","extension/syntax.json","extension/language-configuration.json","extension/snippets/infinite.json","extension/themes/infinite-dark.json","extension/themes/infinite-light.json"}
                    required|={f"extension/package.nls.{lang}.json" for lang in LANGS if lang!="en"}
                    if not required<=set(archive.namelist()):
                        raise ValueError("Missing VSIX asset")
                    for n in (32,128):
                        png=archive.read(f"extension/icons/infinite-{n}.png")
                        if png[:8]!=b"\x89PNG\r\n\x1a\n" or int.from_bytes(png[16:20],"big")!=n or int.from_bytes(png[20:24],"big")!=n:
                            raise ValueError("Invalid VSIX icon")
                else:
                    required={"LICENSE"}
                    if id_=="subl":
                        required|={"INFINITE.sublime-syntax","INFINITE.sublime-build","main.sublime-snippet","function.sublime-snippet","condition.sublime-snippet","recovery.sublime-snippet"}
                    else:
                        required|={"syntax/infinite.vim","ftdetect/infinite.vim","ftplugin/infinite.vim"}
                    if not required<=set(archive.namelist()):
                        raise ValueError("Incomplete editor package")
        elif id_=="notepad++":
            import xml.etree.ElementTree as ET
            if ET.fromstring(data).find("UserLang").get("ext")!="infy infinite":
                raise ValueError("Notepad++ syntax missing")
        elif id_=="emacs" and b"(define-derived-mode infinite-mode" not in data:
            raise ValueError("Emacs mode missing")
    return config
