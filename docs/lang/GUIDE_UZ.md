# INFINITE dasturlash tili — to'liq amaliy qo'llanma (o'zbekcha)

Bu qo'llanma experimental 0.1.0-alpha.1 toolchain uchun. Hozirgi tilga tegishli
426 operatsiyaning **har birining signature, tavsif, to'g'ri va xato chaqiruvi**
[REFERENCE.md](REFERENCE.md) da. [LANGUAGE.md](LANGUAGE.md) tilning normativ
sintaksis va semantikasini belgilaydi. [ERRORS_UZ.md](ERRORS_UZ.md) dagi kodlar
ataylab to'g'ri yoki xato; CI bu farqni sinaydi. Quyidagi `inf` kod bloklari ham
uchta ijro rejimida avtomatik tekshiriladi.

## 1. O'rnatish va birinchi dastur

[GitHub Releases](https://github.com/KBRDevUz/infinite/releases) dan o'z OS/arxitekturangiz
uchun arxivni oling; uning SHA-256 qiymatini yonidagi .sha256 bilan solishtiring.
Windows x64 da `inf.exe`, Linux x86_64 va macOS ARM64 da `./inf` ishlatiladi.
Arxivni ochib, shu papkada terminalni ishga tushiring. Bash terminalida
`chmod +x inf` faqat executable huquqi yo'qolgan bo'lsa kerak.
PowerShell da SHA-256: `Get-FileHash .\infinite-engines-windows-amd64.zip -Algorithm SHA256`;
Linux da `sha256sum -c <archive>.sha256`, macOS da `shasum -a 256 -c <archive>.sha256`.

`hello.infy` deb saqlang. Bitta `fn main()` bo'lishi kerak; bu kirish nuqtasi,
parametr olmaydi, unit qaytaradi.

<!-- inf:ok -->
```inf
// Bu izoh: ijro etilmaydi.
fn main() {
    print("Salom, INFINITE!");
    print(6 * 7);
}
```

```powershell
.\inf.exe version
.\inf.exe check hello.infy
.\inf.exe run hello.infy
.\inf.exe run-ir hello.infy
.\inf.exe run-opt hello.infy
.\inf.exe build hello.infy -o hello.exe
.\hello.exe
```

```sh
./inf version
./inf check hello.infy
./inf run hello.infy
./inf run-ir hello.infy
./inf run-opt hello.infy
./inf build hello.infy -o hello-native
./hello-native
```

| Buyruq | Nima qiladi |
|---|---|
| `help`, `--help` | CLI sintaksisi |
| `version`, `--version` | Toolchain versiyasi |
| `doctor` | OS/arxitektura va rustc mavjudligi |
| `builtins` | Runtime'dagi real API signature va tavsiflari |
| `check file.infy` | Parse + static type/flow tekshiruv; dasturni bajarmaydi |
| `run file.infy` | AST interpreter (reference semantics) |
| `ir file.infy` | Verified typed stack IR ni chiqaradi |
| `run-ir file.infy` | Mustaqil stack VM |
| `ir-opt file.infy` | Optimallashtirilgan, qayta tekshirilgan IR |
| `run-opt file.infy` | Optimizatsiyalangan VM |
| `emit-rust file.infy` | Rust manba kodini stdout'ga beradi |
| `build file.infy -o app.exe` | Host uchun native dastur; o'rnatilgan rustc kerak |
| `new folder` | Yangi offline loyiha |
| `lock [project]` | Mahalliy package graph uchun SHA-256 lock |
| `source-map [project]` | Link qilingan manba qatorlarini xaritalash |
| `web-build entry style -o folder` | Statik HTML/CSS/SCSS/JS assetlari |
| `serve source.infy port --route ...` | Faqat trusted loopback HTTP adapter |

Native compiler chiqishni avtomatik ishga tushirmaydi, bor fayl ustiga yozmaydi.
Generated Rust kodi va host toolchain ishlatiladi; direct LLVM/Cranelift API yoki
cross-compilation emas. `run`, `run-ir`, `run-opt` uchun rustc shart emas.
Platforma arxivlaridagi native namunalarga ham rustc kerak emas.

## 2. Turlar va o'zgaruvchilar

| Tur | Ta'rif | Konstruktor / literal |
|---|---|---|
| int | Checked signed i64 | `42`, `-7` |
| float | Finite IEEE-754 binary64 | `2.5`, `1e3` |
| bool | Mantiqiy | `true`, `false` |
| string | UTF-8 | `"Salom"` |
| floats | O'zgarmas float vektori | `[1.0,2.0]`, `[]` |
| bigint | 16384 decimal raqamgacha aniq butun | `bigint.parse("123")` |
| decimal | 4096 kasr scale gacha aniq o'nlik | `decimal.parse("0.01")` |
| rational | Aniqlik bilan qisqartirilgan kasr | `rational.from_int(1,3)` |
| complex | Real/imaginary finite binary64 | `complex.new(2.0,3.0)` |
| matrix | Dense 1..128 × 1..128 | `matrix.new(1,2,[1.0,2.0])` |
| array<T> | Bir xil turli o'zgarmas massiv | `array.new::<int>(1,2)` |
| unit | Faqat qaytish qiymati yo'q funksiyalar | `return;` |

Let bilan tip inferred bo'lishi mumkin; annotation aniq tipni tekshiradi.
`mut` faqat binding'ni o'zgartiradi, massiv yoki matritsa elementiga mut reference bermaydi.
O'zgaruvchi nomi ASCII harf yoki underscore bilan boshlanadi. Matnlar Unicode bo'lishi mumkin.

<!-- inf:ok -->
```inf
fn main() {
    let id: int = 7;
    let name = "INFINITE";
    let active: bool = true;
    let mut count: int = 1;
    count = count + 1;
    let value = convert.float(id) / 2.0;
    print(name);
    print(count);
    print(value);
    print(active);
}
```

## 3. Operatorlar, shartlar va loop

Prioritet pastdan yuqoriga: OR, AND, equality, comparison, +/-, star/slash/remainder,
unary minus/not, call/group. Bir xil prioritet chapdan o'ngga.
Int bo'linish nol tomon truncation; aralash int/float avtomatik cast yo'q.
`&&` va `||` short-circuit; shartlar bool.

<!-- inf:ok -->
```inf
fn main() {
    let mut i = 1;
    let mut sum = 0;
    while i <= 5 {
        sum = sum + i;
        i = i + 1;
    }
    if sum == 15 && !(sum < 10) {
        print("OK");
    } else {
        print("Xato");
    }
    print(sum);
    print(false && (1 / 0 == 0));
}
```

Har bir blok lexical scope. Ichki binding tashqi nomni vaqtincha shadow qilishi
mumkin; bir scope ichidagi takror nom xato. `for`, `break`, `continue`, `switch`
va ternary operator hozir mavjud emas; bounded `while` hamda `if/else` ishlating.

## 4. Funksiya yaratish

`fn name(param: type, ...) -> type { ... }`. Parametr o'zgarmas. Tur ko'rsatilmasa
unit; non-unit funksiya har bir mumkin bo'lgan yo'lda return qilishi kerak.
Funksiyalar oldin/keyin e'lon qilinishi mumkin, closure/capture yo'q.

<!-- inf:ok -->
```inf
fn add(a: int, b: int) -> int {
    return a + b;
}
fn factorial(n: int) -> int {
    if n <= 1 {
        return 1;
    } else {
        return n * factorial(n - 1);
    }
}
fn greet(name: string) {
    print("Salom " + name);
    return;
}
fn main() {
    greet("Doniyor");
    print(add(2, 3));
    print(factorial(5));
}
```

Rekursiya depth 64. Bounded loop va recursion: 200000 step, rejimlar step'ni
turlicha sanashi mumkin. Native kod ham checked arithmetic va work guard'ni saqlaydi.

## 5. Generic funksiyalar, array va move

Generic `fn first<T>` konkret tip bilan monomorphization qilinadi.
Call `first::<int>(...)`: inference, traits, overload yo'q.
To'liq 21 ta array amali [REFERENCE.md#array](REFERENCE.md#array).
Index 0 dan; slice [start,end). Array literal int uchun `array.new::<int>`,
`[1,2]` invalid, float vector `[1.0,2.0]` alohida tip.

<!-- inf:ok -->
```inf
fn first<T>(items: array<T>) -> T {
    return array.first::<T>(items);
}
fn identity<T>(x: T) -> T {
    return move x;
}
fn main() {
    let original = array.new::<int>(3, 4, 5);
    let mut updated = array.push::<int>(original, 6);
    updated = array.set::<int>(updated, 0, 9);
    print(original);
    print(updated);
    print(first::<int>(updated));
    print(identity::<string>("Generic"));
    let owned = move updated;
    updated = array.new::<int>(1);
    print(owned);
    print(updated);
}
```

Ordinary read immutable storage bilan ulashishi mumkin. `move` source binding'ni
invalid qiladi; mutable bo'lsa qayta qiymat berib ishlatish mumkin. Bu literal
ownership uniqueness, borrow/reference yoki lifetime checker emas.
Array uzunligi 4096, logical aggregate per-value payload 4 MiB. Nested array
yo'q, `array<floats>` va `array<matrix>` mumkin.

## 6. Hisob-kitob: qaysi tipni tanlash?

- `int` kichik count va indeks; overflow aniqlanadi.
- `bigint` ulkan butun son; `decimal` aniq pul yoki o'nlik ifoda (bounded),
  `rational` aniq kasr. Decimal bo'lish uchun alohida scale.
- `float` trigonometrik, log, statistika, signal, ODE va PDE hisoblari —
  taxminiy natija, relative/absolute tolerance bilan tekshiriladi.
- `matrix` dense linear algebra. Shape mosligi va system condition muhim.
- `complex` haqiqiy/mavhum komponent, ordering yo'q.

<!-- inf:ok -->
```inf
fn main() {
    let big = bigint.parse("999999999999999999999999");
    print(big + bigint.from_int(1));
    let price = decimal.parse("19.99");
    print(price * decimal.from_int(3));
    print(decimal.div(decimal.parse("1"), decimal.parse("3"), 6));
    print(rational.from_int(1, 3) + rational.from_int(1, 6));
    print(complex.abs(complex.new(3.0, 4.0)));
    let a = matrix.new(2, 2, [2.0, 0.0, 0.0, 3.0]);
    print(matrix.det(a));
    print(matrix.solve(a, matrix.new(2, 1, [4.0, 9.0])));
}
```

## 7. Matematika, statistika, muhandislik

[REFERENCE.md](REFERENCE.md) dagi namespace'lar:

- math (51): algebra, log/exp, trigonometrik, radian/degree, interpolatsiya.
- int (20), bits (9), convert (6): checked integer, bit va aniq conversion.
- list (16), stats (14): float vector, aggregate, population/sample statistika.
- geometry (12), finance (7), units (7), text (12): geometriya, moliyaviy
  model, birlik konversiyasi va UTF-8 matn.
- bigint (23), decimal (18), matrix (27), rational (25), complex (27):
  kengaytirilgan qiymat turlari va ularning operatsiyalari.
- poly (21), numeric (8), special (14), dist (41), signal (14), robust (15):
  polinom, sampled numerics, maxsus funksiyalar, ehtimollik, FFT, robust statistika.
- ode (11), web (3), ui (3), array (21): sonli tenglamalar, statik UI va
  typed immutable kolleksiyalar.

<!-- inf:ok -->
```inf
fn main() {
    let samples: floats = [2.0, 4.0, 6.0, 8.0];
    print(stats.mean(samples));
    print(stats.sample_variance(samples));
    print(geometry.circle_area(2.0));
    print(math.approx(0.1 + 0.2, 0.3, 0.0000001));
    print(robust.mad(samples));
}
```

Batafsil aniqlik, argument sohasi va algoritm cheklovlari [SCIENCE.md](SCIENCE.md)
va [STDLIB.md](STDLIB.md) da. Solishtirish uchun aniq natija talab qilinadigan
muammolarda float'ni decimal yoki rational bilan aralashtirmang.

## 8. Differensial tenglamalar

`ode.solve` formula — postfix/RPN. Har state uchun nuqta-vergul bilan ajratilgan
ifoda, y0..y15 va t. Ikkinchi tartibdagi y''=-y tenglama y'=v, v'=-y
first-order tizimiga aylanadi. `"y1; y0 neg"` shu tizim.
Time-major flatten: [y0(t0),y1(t0),y0(t1),y1(t1),...].

<!-- inf:ok -->
```inf
fn main() {
    let system = "y1; y0 neg";
    let trajectory = ode.solve(system, [1.0, 0.0], 0.0, 1.0, 8, "rk4");
    print(trajectory);
    print(ode.adaptive("t y0 * 1 y0 - *", [0.2], 0.0, 3.0, 8,
        [0.00000001, 0.00000001]));
    print(ode.stiff("y0 -1000 *", [1.0], 0.0, 1.0, 5,
        [0.000001, 0.00001]));
}
```

<!-- inf:ok -->
```inf
fn main() {
    print(ode.shoot("y1; 0", [0.0,1.0], [0.0,2.0], [0.0,4.0], 4, 0.0000001));
    print(ode.linear_bvp([0.0,0.0,2.0], [0.0,1.0], [0.0,1.0], 10));
    print(ode.heat([0.0,1.0,0.0], 1.0, 0.1, 4));
    print(ode.wave([0.0,1.0,0.0], [0.0,0.0,0.0], 0.5, 1.0, 2));
    print(ode.heat2d([0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0], 3, 0.1, 0.1, 2));
}
```

`ode.solve` fixed Euler/midpoint/Heun/RK4; `adaptive` step doubling RK4;
`stiff` implicit backward Euler. Chegaralar: max 16 state, 4096 scalar output,
formula/work cap. Heat 1D effective ratio <= 0.5, 2D rx+ry <= 0.5,
wave Courant <= 1. BVP shooting bracket kerak. Qadamni yarmiga bo'lib convergence
tekshiring. Barcha mumkin bo'lgan differensial tenglamalar, symbolic/DAE/SDE,
unstructured PDE va universal aniqlik kafolati hozir yo'q.

## 9. Mahalliy paket va loyiha

```sh
inf new calculator
inf check calculator
inf run-opt calculator
inf lock calculator
inf source-map calculator
inf build calculator -o calculator-native
```

```toml
[package]
name = "calculator"
version = "0.1.0"
kind = "bin"
entry = "src/main.infy"

[dependencies]
calc = "vendor/calc"
```

`vendor/calc/inf.toml` o'z name/version bilan `kind = "lib"`,
`entry = "src/lib.infy"`. Kutubxona main e'lon qilmaydi. Ildiz loyiha esa
main e'lon qiladi va `calc.add(...)` kabi alias orqali chaqiradi.
Dependency qo'shilsa/o'zgarsa `inf lock calculator` bilan tasdiqlang.
Manifest version aynan X.Y.Z: tilning project manifesti prerelease string
qabul qilmaydi (compiler Cargo versiyasi bilan adashtirmang).
No remote registry, import statement, arbitrary filesystem path, build script.
[PROJECTS.md](PROJECTS.md) da barcha manifest qoidalari.

## 10. UI yozish: INFINITE, HTML, CSS, SCSS, JavaScript

<!-- inf:ok -->
```inf
fn main() {
    let title = ui.element("h1", "Scientific calculator", "title");
    let label = ui.element("p", "Natija < 100", "summary");
    let body = ui.group("main", title + label, "workspace");
    print(ui.document("INFINITE app", body, false));
}
```

```css
.workspace { max-width: 60rem; margin: auto; padding: 2rem; }
.title { font-size: 2rem; color: #2563eb; }
.summary { line-height: 1.5; }
```

```sh
inf web-build examples/web/main.infy examples/web/app.css -o dist
inf web-build examples/web/main.infy examples/web/app.scss -o dist-scss --sass sass
inf web-build external.html style.css -o dist-external --script app.js
```

Output: index.html, app.css va optional app.js. Kiritilgan Sass executable
ishonchli va avval o'rnatilgan bo'lishi kerak. Tashqi frontend tili avval o'z
compiler'i yordamida HTML/CSS/JS assetga aylantiriladi; INFINITE TypeScript,
Flutter, SwiftUI, Qt va boshqa source tillarni bevosita kompilyatsiya qilmaydi.
Native widget, WebView bridge, event binding va accessibility runtime kelajakda.
`ui.element` matnni escape qiladi; `ui.group` va `ui.document` ga faqat ishonchli
HTML fragment. `web.json_quote`, `web.url_encode`, `web.html_escape` turli
kontekstlar uchun, bir-birining o'rnini bosmaydi.

## 11. Local backend va host embedding

<!-- inf:ok -->
```inf
fn health(query: string, body: string) -> string {
    return "OK";
}
fn echo(query: string, body: string) -> string {
    return web.json_quote(body);
}
fn main() {
    print(health("", ""));
    print(echo("", "Salom"));
}
```

```sh
inf serve examples/backend/main.infy 8080 --route GET /health health text --max-requests 100
curl http://127.0.0.1:8080/health
```

GET/POST, faqat 127.0.0.1. Handler doim `(string,string)->string`; query va body
qabul qiladi. POST uchun 32–128 belgili random bearer tokenni host environment'ga
o'rnating va `--token-env INFINITE_HTTP_TOKEN` belgilang. Token mavjud bo'lsa
hamma route auth talab qiladi. Tokenni repo/kodga yozmang. `--route` allowlist,
`text/html/json` output formatlari. Arbitrary request handler, TLS, DB,
session, public hosting, WebSocket yo'q. `Backend` Rust API typed allowlisted
export'larni fresh VM frame'da chaqirishi mumkin; host auth, permission,
transport va isolation uchun mas'ul. [APPLICATIONS.md](APPLICATIONS.md).

## 12. Xatoni topish, test va xavfsizlik

1. `inf check file.infy` — grammar, tip, scope, function call, move-flow.
2. `inf run file.infy` — reference execution; domain/overflow xatolar.
3. `inf run-ir` va `inf run-opt` bilan output mosligini tekshiring.
4. `inf build` va native output bilan taqqoslang; native error line/column
   linked project'da `source-map` orqali topiladi.
5. Numerical tolerance natijani mashhur analytic javob yoki boshqa ishonchli
   kutubxona bilan solishtiring, convergence test qiling.
6. `cargo fmt --all -- --check`, `cargo clippy --all-targets -- -D warnings`,
   `cargo test --all-targets` — Rust toolchain contributor tekshiruvlari.

[ERRORS_UZ.md](ERRORS_UZ.md) to'g'ri/xato kod namunalari. Limitlar: call depth 64,
200000 step, 1 MiB output, alohida aggregate heavy builtin weight, per-value
chegaralar. Ular OS process sandbox, hard wall-time, native heap isolation
yoki to'liq xavfsizlik auditi emas. Ishonchsiz .infy kodni public multi-user
serverda shu process ichida ishga tushirmang. Full borrow checker, remote package
registry, native GUI, universal solver, mobile targets va tashqi runtimes hali
qo'llab-quvvatlanmaydi.

## INFINITE Build

```sh
inf build my_app -o my_app.infapp
inf build main.infy -o my_app.infapp --engine infinite
inf build my_app -o native_app.infapp --engine rust
inf app-run my_app.infapp --no-open
```

Auto rejimi mos kichik INFINITE loyihasini VM asosida paketlaydi. Alohida Rust kompilyatori kerak emas; runtime o‘zi hozir Rust’da yozilgan. `ui/index.html` mavjud bo‘lsa o‘z UI fayllari saqlanadi, aks holda oq-qora natija oynasi yaratiladi. 5 MB umumiy kod/UI chegarasi, mustaqil per-file va parser limitlari amal qiladi. O‘yinlar va katta ilovalar uchun Rust dasturini alohida ishlab chiqing. Batafsil [BUILD](BUILD.md).
