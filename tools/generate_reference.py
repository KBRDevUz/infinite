"""Generate the checked API reference from the source registry and native fixtures."""
import argparse
import json
from pathlib import Path
import re

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "docs" / "lang" / "REFERENCE.md"
NOTES = {
    "math": "Haqiqiy sonlar: trigonometrik argumentlar radianlarda; logarifm asosi va ildiz sohasi tekshiriladi.",
    "int": "64 bitli butun sonlar: sig'imdan oshish va nolga bo'lish xato. Ulkan sonlar uchun bigint.",
    "bits": "Butun sonlarning bit amallari; pozitsiyalar va siljitish miqdori tekshiriladi.",
    "convert": "Turlarni oshkora almashtirish; yozuv, qiymat sohasi va sig'im chegaralari muhim.",
    "list": "O'zgarmas float vektorlari (floats); indeks 0 dan, o'lcham 4096 gacha.",
    "stats": "O'rtacha, tarqalish, kvantil va korrelyatsiya; namuna yetarliligi va doimiy vektorlarni tekshiring.",
    "geometry": "Geometrik o'lchamlar va formulalar; radius/uzunliklarning manfiy bo'lmasligini tekshiring.",
    "finance": "Moliyaviy matematik modellar. Taxminiy float natija, audit yoki pul hisobi uchun decimal ishlating.",
    "units": "O'lchov birliklari o'rtasida oshkora konversiyalar; birlik nomlarini signature/izohdan tekshiring.",
    "text": "UTF-8 matn amallari; indekslar Unicode belgilariga asoslanadi, hajm chegaralangan.",
    "bigint": "16384 o'nlik raqamgacha aniq butun arifmetika; parse orqali matndan quriladi.",
    "decimal": "Aniq o'nlik arifmetika; bo'lishda scale beriladi, half-even yaxlitlash qo'llanadi.",
    "matrix": "1..128 o'lchamli zich matritsa; row-major qiymatlar, 0-asosli indekslar, mos shakllar.",
    "rational": "Qisqargan aniq kasrlar, maxraj nol bo'lmasin; aniq natija bigint chegaralari ichida.",
    "complex": "Kompleks son (real, imaginary), finite binary64; tartiblash yo'q.",
    "poly": "Polinom koeffitsiyentlari kichik darajadan kattasiga qarab; hisoblash, hosila va interpolatsiya.",
    "numeric": "Diskret sonli usullar; qadam, namunalar, interpolatsiya va integral xatolarini baholang.",
    "special": "Maxsus matematik funksiyalar; parametr chegaralari va konvergentsiya uchun SCIENCE.md.",
    "dist": "Taqsimot zichligi, massa, CDF va kvantillar; ehtimol va parametrlar sohasiga rioya qiling.",
    "signal": "FFT va signal ishlovi; kompleks juftliklar va ikki darajali FFT uzunliklari.",
    "robust": "Robust statistika, regressiya, rank, histogram; bo'sh/doimiy vektorlar ba'zi amallarda xato.",
    "ode": "Differensial tenglamalarning sonli yechimlari; formulalar, chegaralar va barqarorlik SCIENCE.md da.",
    "web": "HTML matn, JSON string va URL komponenti uchun alohida kontekstga mos kodlash.",
    "ui": "HTML kompozitsiyasi; element matnni escape qiladi, group/document faqat ishonchli markup qabul qiladi.",
    "parallel": "Bounded row-partitioned matrix multiplication; one to eight worker threads.",
    "array": "Generic immutable massiv: aniq T, 0-asosli indeks, [start,end) slice. O'zgartirish yangi qiymat qaytaradi.",
}


def fixture_examples():
    examples = {}
    for path in sorted((ROOT / "tests" / "fixtures").glob("native*.infy")):
        for line in path.read_text(encoding="utf-8").splitlines():
            match = re.fullmatch(r"\s*print\(([a-z]+\.[a-z_0-9]+)(?:::<\w+>)?\(.*\)\);\s*", line)
            if match:
                expression = line.strip()[6:-2]
                examples.setdefault(match[1], expression)
    return examples


def generate():
    source = (ROOT / "src" / "stdlib.rs").read_text(encoding="utf-8")
    pattern = re.compile(
        r'Builtin\s*\{\s*name:\s*"([^"]+)",\s*params:\s*&\[([^\]]*)\],\s*'
        r'result:\s*Type::(\w+),\s*description:\s*"((?:\\.|[^"\\])*)"',
        re.S,
    )
    registry = pattern.findall(source)
    if len(registry) != len(re.findall(r'\bname:\s*"[a-z]+\.[a-z_0-9]+"', source)):
        raise ValueError("Could not parse every fixed registry entry")
    examples = fixture_examples()
    sections = {}
    for name, parameters, result, description in registry:
        types = re.findall(r"Type::(\w+)", parameters)
        signature = f"{name}({', '.join(t.lower() for t in types)}) -> {result.lower()}"
        wrong = f"{name}()" if types else f"{name}(true)"
        sections.setdefault(name.split(".")[0], []).append(
            (signature, json.loads('"' + description + '"'), examples[name], wrong)
        )
    # The parametric signatures are maintained in GENERICS.md; the Rust
    # documentation test compares these with the real runtime catalog.
    generics = (ROOT / "docs" / "lang" / "GENERICS.md").read_text(encoding="utf-8")
    array_rows = []
    for line in generics.splitlines():
        match = re.fullmatch(r"\| (\w+) \| (\(.+?\) -> [^|]+) \| ([^|]+) \|", line)
        if not match:
            continue
        name, signature, description = match.groups()
        full_name = f"array.{name}"
        good = examples[full_name].replace("ga,", "array.new::<int>(1,2,3),").replace("ga)", "array.new::<int>(1,2,3))")
        if name == "new":
            good = "array.new::<int>(1,2,3)"
        wrong = "array.new::<int>(true)" if name == "new" else f"{full_name}::<int>()"
        array_rows.append((f"{full_name}::<T>{signature}", description, good, wrong))
    sections["array"] = array_rows
    lines = [
        "# INFINITE — barcha ichki funksiyalar / Complete API reference",
        "",
        f"**{len(registry)} fixed signatures + {len(array_rows)} generic operations = {len(registry)+len(array_rows)} named operations.**",
        "",
        "Har bir qatordagi to'g'ri ifodani `fn main() { print(IFODA); }` ichiga qo'ying.",
        "Xato ustunidagi chaqiruv statik tekshiruvda rad etilishi kerak (argument soni yoki turi).",
        "Registry descriptions are preserved in English to match `inf builtins`. O'zbekcha izoh va qo'shimcha misollar: [GUIDE_UZ](GUIDE_UZ.md).",
        "Sohaga oid xatolar (nolga bo'lish, indeks, invalid tolerance) to'g'ri signature bo'lsa ham ijro vaqtida yuz beradi.",
        "Qarang: [ERRORS_UZ](ERRORS_UZ.md), [SCIENCE](SCIENCE.md), [GENERICS](GENERICS.md), [STDLIB](STDLIB.md), [APPLICATIONS](APPLICATIONS.md).",
        "",
        "Bu fayl `python tools/generate_reference.py` bilan generatsiya qilinadi. Rust documentation testi",
        "barcha signature larni haqiqiy catalog bilan taqqoslaydi, valid misollarni AST/IR/optimized VM da bajaradi, invalid misollarni tekshiradi.",
        "",
        "## Namespace index",
        "",
    ]
    for namespace, rows in sections.items():
        lines.append(f"- [{namespace}](#{namespace}) — {len(rows)}")
    for namespace, rows in sections.items():
        lines.extend(["", f"## {namespace}", "", NOTES[namespace], "",
                      "| Signature | Description | To'g'ri expression | Xato expression |",
                      "|---|---|---|---|"])
        for signature, description, good, wrong in rows:
            if any("|" in item or "`" in item for item in (signature, description, good, wrong)):
                raise ValueError(f"Unsupported Markdown table character: {signature}")
            lines.append(f"| `{signature}` | {description} | `{good}` | `{wrong}` |")
    return "\n".join(lines) + "\n"


def main():
    parser = argparse.ArgumentParser()
    parser.add_argument("--check", action="store_true")
    args = parser.parse_args()
    generated = generate()
    if args.check:
        if OUT.read_text(encoding="utf-8") != generated:
            raise SystemExit("REFERENCE.md is stale; regenerate it.")
    else:
        OUT.write_text(generated, encoding="utf-8")


if __name__ == "__main__":
    main()
