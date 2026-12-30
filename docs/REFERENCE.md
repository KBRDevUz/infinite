# INFINITE — barcha ichki funksiyalar / Complete API reference

**405 fixed signatures + 21 generic operations = 426 named operations.**

Har bir qatordagi to'g'ri ifodani `fn main() { print(IFODA); }` ichiga qo'ying.
Xato ustunidagi chaqiruv statik tekshiruvda rad etilishi kerak (argument soni yoki turi).
Registry descriptions are preserved in English to match `inf builtins`. O'zbekcha izoh va qo'shimcha misollar: [GUIDE_UZ](GUIDE_UZ.md).
Sohaga oid xatolar (nolga bo'lish, indeks, invalid tolerance) to'g'ri signature bo'lsa ham ijro vaqtida yuz beradi.
Qarang: [ERRORS_UZ](ERRORS_UZ.md), [SCIENCE](SCIENCE.md), [GENERICS](GENERICS.md), [STDLIB](STDLIB.md), [APPLICATIONS](APPLICATIONS.md).

Bu fayl `python tools/generate_reference.py` bilan generatsiya qilinadi. Rust documentation testi
barcha signature larni haqiqiy catalog bilan taqqoslaydi, valid misollarni AST/IR/optimized VM da bajaradi, invalid misollarni tekshiradi.

## Namespace index

- [math](#math) — 51
- [int](#int) — 20
- [bits](#bits) — 9
- [convert](#convert) — 6
- [list](#list) — 16
- [stats](#stats) — 14
- [geometry](#geometry) — 12
- [finance](#finance) — 7
- [units](#units) — 7
- [text](#text) — 12
- [bigint](#bigint) — 23
- [decimal](#decimal) — 18
- [matrix](#matrix) — 27
- [parallel](#parallel) — 1
- [rational](#rational) — 25
- [complex](#complex) — 27
- [poly](#poly) — 21
- [numeric](#numeric) — 8
- [special](#special) — 14
- [dist](#dist) — 41
- [signal](#signal) — 14
- [robust](#robust) — 15
- [ode](#ode) — 11
- [web](#web) — 3
- [ui](#ui) — 3
- [array](#array) — 21

## math

Haqiqiy sonlar: trigonometrik argumentlar radianlarda; logarifm asosi va ildiz sohasi tekshiriladi.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `math.abs(float) -> float` | f64 abs; invalid/non-finite results error. | `math.abs(-2.5)` | `math.abs()` |
| `math.sqrt(float) -> float` | f64 sqrt; invalid/non-finite results error. | `math.sqrt(9.0)` | `math.sqrt()` |
| `math.cbrt(float) -> float` | f64 cbrt; invalid/non-finite results error. | `math.cbrt(-8.0)` | `math.cbrt()` |
| `math.exp(float) -> float` | f64 exp; invalid/non-finite results error. | `math.exp(0.0)` | `math.exp()` |
| `math.exp2(float) -> float` | f64 exp2; invalid/non-finite results error. | `math.exp2(3.0)` | `math.exp2()` |
| `math.expm1(float) -> float` | f64 expm1; invalid/non-finite results error. | `math.expm1(0.0)` | `math.expm1()` |
| `math.ln(float) -> float` | f64 ln; invalid/non-finite results error. | `math.ln(1.0)` | `math.ln()` |
| `math.log2(float) -> float` | f64 log2; invalid/non-finite results error. | `math.log2(8.0)` | `math.log2()` |
| `math.log10(float) -> float` | f64 log10; invalid/non-finite results error. | `math.log10(100.0)` | `math.log10()` |
| `math.log1p(float) -> float` | f64 log1p; invalid/non-finite results error. | `math.log1p(0.0)` | `math.log1p()` |
| `math.sin(float) -> float` | f64 sin; invalid/non-finite results error. | `math.sin(0.0)` | `math.sin()` |
| `math.cos(float) -> float` | f64 cos; invalid/non-finite results error. | `math.cos(0.0)` | `math.cos()` |
| `math.tan(float) -> float` | f64 tan; invalid/non-finite results error. | `math.tan(0.0)` | `math.tan()` |
| `math.asin(float) -> float` | f64 asin; invalid/non-finite results error. | `math.asin(0.0)` | `math.asin()` |
| `math.acos(float) -> float` | f64 acos; invalid/non-finite results error. | `math.acos(1.0)` | `math.acos()` |
| `math.atan(float) -> float` | f64 atan; invalid/non-finite results error. | `math.atan(0.0)` | `math.atan()` |
| `math.sinh(float) -> float` | f64 sinh; invalid/non-finite results error. | `math.sinh(0.0)` | `math.sinh()` |
| `math.cosh(float) -> float` | f64 cosh; invalid/non-finite results error. | `math.cosh(0.0)` | `math.cosh()` |
| `math.tanh(float) -> float` | f64 tanh; invalid/non-finite results error. | `math.tanh(0.0)` | `math.tanh()` |
| `math.asinh(float) -> float` | f64 asinh; invalid/non-finite results error. | `math.asinh(0.0)` | `math.asinh()` |
| `math.acosh(float) -> float` | f64 acosh; invalid/non-finite results error. | `math.acosh(1.0)` | `math.acosh()` |
| `math.atanh(float) -> float` | f64 atanh; invalid/non-finite results error. | `math.atanh(0.0)` | `math.atanh()` |
| `math.floor(float) -> float` | f64 floor; invalid/non-finite results error. | `math.floor(-1.2)` | `math.floor()` |
| `math.ceil(float) -> float` | f64 ceil; invalid/non-finite results error. | `math.ceil(-1.2)` | `math.ceil()` |
| `math.round(float) -> float` | f64 round; invalid/non-finite results error. | `math.round(2.5)` | `math.round()` |
| `math.trunc(float) -> float` | f64 trunc; invalid/non-finite results error. | `math.trunc(-2.9)` | `math.trunc()` |
| `math.fract(float) -> float` | f64 fract; invalid/non-finite results error. | `math.fract(2.25)` | `math.fract()` |
| `math.degrees(float) -> float` | f64 degrees; invalid/non-finite results error. | `math.degrees(0.0)` | `math.degrees()` |
| `math.radians(float) -> float` | f64 radians; invalid/non-finite results error. | `math.radians(180.0)` | `math.radians()` |
| `math.reciprocal(float) -> float` | f64 reciprocal; invalid/non-finite results error. | `math.reciprocal(4.0)` | `math.reciprocal()` |
| `math.sign(float) -> float` | f64 sign; invalid/non-finite results error. | `math.sign(-4.0)` | `math.sign()` |
| `math.pow(float, float) -> float` | Two-argument pow. | `math.pow(2.0, 3.0)` | `math.pow()` |
| `math.log(float, float) -> float` | Two-argument log. | `math.log(8.0, 2.0)` | `math.log()` |
| `math.atan2(float, float) -> float` | Two-argument atan2. | `math.atan2(1.0, 1.0)` | `math.atan2()` |
| `math.hypot(float, float) -> float` | Two-argument hypot. | `math.hypot(3.0, 4.0)` | `math.hypot()` |
| `math.min(float, float) -> float` | Two-argument min. | `math.min(2.0, -1.0)` | `math.min()` |
| `math.max(float, float) -> float` | Two-argument max. | `math.max(2.0, -1.0)` | `math.max()` |
| `math.mod(float, float) -> float` | Two-argument mod. | `math.mod(-3.0, 5.0)` | `math.mod()` |
| `math.copy_sign(float, float) -> float` | Two-argument copy_sign. | `math.copy_sign(3.0, -1.0)` | `math.copy_sign()` |
| `math.pi() -> float` | π constant. | `math.pi()` | `math.pi(true)` |
| `math.e() -> float` | Euler constant. | `math.e()` | `math.e(true)` |
| `math.tau() -> float` | 2π. | `math.tau()` | `math.tau(true)` |
| `math.clamp(float, float, float) -> float` | Clamp value to ordered bounds. | `math.clamp(8.0, 0.0, 5.0)` | `math.clamp()` |
| `math.lerp(float, float, float) -> float` | Linear interpolation (allows extrapolation). | `math.lerp(2.0, 6.0, 0.25)` | `math.lerp()` |
| `math.fma(float, float, float) -> float` | Fused multiply-add. | `math.fma(2.0, 3.0, 4.0)` | `math.fma()` |
| `math.approx(float, float, float) -> bool` | Absolute tolerance comparison. | `math.approx(1.0, 1.01, 0.02)` | `math.approx()` |
| `math.square(float) -> float` | Square. | `math.square(5.0)` | `math.square()` |
| `math.cube(float) -> float` | Cube. | `math.cube(3.0)` | `math.cube()` |
| `math.percent(float, float) -> float` | Percentage of value. | `math.percent(200.0, 15.0)` | `math.percent()` |
| `math.normalize(float, float, float) -> float` | Map input from range to normalized coordinate. | `math.normalize(5.0, 0.0, 10.0)` | `math.normalize()` |
| `math.smoothstep(float, float, float) -> float` | Cubic interpolation with clamped coordinate. | `math.smoothstep(5.0, 0.0, 10.0)` | `math.smoothstep()` |

## int

64 bitli butun sonlar: sig'imdan oshish va nolga bo'lish xato. Ulkan sonlar uchun bigint.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `int.abs(int) -> int` | Checked integer operation. | `int.abs(-12)` | `int.abs()` |
| `int.neg(int) -> int` | Checked integer operation. | `int.neg(-4)` | `int.neg()` |
| `int.add(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.add(12, 5)` | `int.add()` |
| `int.sub(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.sub(12, 5)` | `int.sub()` |
| `int.mul(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.mul(12, 5)` | `int.mul()` |
| `int.div(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.div(12, 5)` | `int.div()` |
| `int.rem(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.rem(12, 5)` | `int.rem()` |
| `int.div_euclid(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.div_euclid(-12, 5)` | `int.div_euclid()` |
| `int.rem_euclid(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.rem_euclid(-12, 5)` | `int.rem_euclid()` |
| `int.min(int, int) -> int` | Integer minimum. | `int.min(4, 9)` | `int.min()` |
| `int.max(int, int) -> int` | Integer maximum. | `int.max(4, 9)` | `int.max()` |
| `int.pow(int, int) -> int` | Checked nonnegative integer power. | `int.pow(3, 4)` | `int.pow()` |
| `int.gcd(int, int) -> int` | Greatest common divisor. | `int.gcd(48, 18)` | `int.gcd()` |
| `int.lcm(int, int) -> int` | Least common multiple. | `int.lcm(12, 18)` | `int.lcm()` |
| `int.factorial(int) -> int` | Checked factorial, 0..20. | `int.factorial(10)` | `int.factorial()` |
| `int.fibonacci(int) -> int` | Checked Fibonacci, 0..92. | `int.fibonacci(10)` | `int.fibonacci()` |
| `int.binomial(int, int) -> int` | Checked combination count; n at most 10000. | `int.binomial(10, 3)` | `int.binomial()` |
| `int.is_prime(int) -> bool` | Deterministic primality test for nonnegative i64. | `int.is_prime(104729)` | `int.is_prime()` |
| `int.is_even(int) -> bool` | Parity. | `int.is_even(10)` | `int.is_even()` |
| `int.is_odd(int) -> bool` | Parity. | `int.is_odd(-3)` | `int.is_odd()` |

## bits

Butun sonlarning bit amallari; pozitsiyalar va siljitish miqdori tekshiriladi.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `bits.and(int, int) -> int` | Bitwise signed 64-bit. | `bits.and(12, 10)` | `bits.and()` |
| `bits.or(int, int) -> int` | Bitwise signed 64-bit. | `bits.or(12, 10)` | `bits.or()` |
| `bits.xor(int, int) -> int` | Bitwise signed 64-bit. | `bits.xor(12, 10)` | `bits.xor()` |
| `bits.not(int) -> int` | Bitwise complement. | `bits.not(0)` | `bits.not()` |
| `bits.count_ones(int) -> int` | Count bits. | `bits.count_ones(15)` | `bits.count_ones()` |
| `bits.leading_zeros(int) -> int` | Count bits. | `bits.leading_zeros(1)` | `bits.leading_zeros()` |
| `bits.trailing_zeros(int) -> int` | Count bits. | `bits.trailing_zeros(8)` | `bits.trailing_zeros()` |
| `bits.shl(int, int) -> int` | Bitwise left shift; shift 0..63 (bits may be discarded). | `bits.shl(3, 4)` | `bits.shl()` |
| `bits.shr(int, int) -> int` | Arithmetic right shift; shift 0..63. | `bits.shr(48, 4)` | `bits.shr()` |

## convert

Turlarni oshkora almashtirish; yozuv, qiymat sohasi va sig'im chegaralari muhim.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `convert.float(int) -> float` | Convert i64 to f64 (large integers may round). | `convert.float(42)` | `convert.float()` |
| `convert.int(float) -> int` | Truncate f64 to i64 with range check. | `convert.int(-3.9)` | `convert.int()` |
| `convert.parse_int(string) -> int` | Parse signed decimal integer. | `convert.parse_int("42")` | `convert.parse_int()` |
| `convert.parse_float(string) -> float` | Parse finite float. | `convert.parse_float("1.25")` | `convert.parse_float()` |
| `convert.int_string(int) -> string` | Format integer. | `convert.int_string(42)` | `convert.int_string()` |
| `convert.float_string(float) -> string` | Format float. | `convert.float_string(1.25)` | `convert.float_string()` |

## list

O'zgarmas float vektorlari (floats); indeks 0 dan, o'lcham 4096 gacha.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `list.len(floats) -> int` | Vector length. | `list.len([1.0, 2.0])` | `list.len()` |
| `list.get(floats, int) -> float` | Get zero-based element. | `list.get([1.0, 2.0], 1)` | `list.get()` |
| `list.sum(floats) -> float` | Compensated sum. | `list.sum([1.0, 2.0, 3.0])` | `list.sum()` |
| `list.product(floats) -> float` | Product (empty = 1). | `list.product([2.0, 3.0, 4.0])` | `list.product()` |
| `list.min(floats) -> float` | Minimum, error on empty. | `list.min([3.0, -2.0, 5.0])` | `list.min()` |
| `list.max(floats) -> float` | Maximum, error on empty. | `list.max([3.0, -2.0, 5.0])` | `list.max()` |
| `list.sort(floats) -> floats` | Sorted copy. | `list.sort([3.0, 1.0, 2.0])` | `list.sort()` |
| `list.reverse(floats) -> floats` | Reversed copy. | `list.reverse([1.0, 2.0])` | `list.reverse()` |
| `list.push(floats, float) -> floats` | Append to copy. | `list.push([1.0], 2.0)` | `list.push()` |
| `list.concat(floats, floats) -> floats` | Concatenate copies. | `list.concat([1.0], [2.0])` | `list.concat()` |
| `list.scale(floats, float) -> floats` | Scale each element. | `list.scale([1.0, 2.0], 3.0)` | `list.scale()` |
| `list.add(floats, floats) -> floats` | Element-wise addition. | `list.add([1.0, 2.0], [3.0, 4.0])` | `list.add()` |
| `list.sub(floats, floats) -> floats` | Element-wise subtraction. | `list.sub([3.0, 4.0], [1.0, 2.0])` | `list.sub()` |
| `list.dot(floats, floats) -> float` | Dot product. | `list.dot([1.0, 2.0], [3.0, 4.0])` | `list.dot()` |
| `list.norm(floats) -> float` | Euclidean norm. | `list.norm([3.0, 4.0])` | `list.norm()` |
| `list.range(float, float, float) -> floats` | Half-open floating range; nonzero step, capped 4096. | `list.range(1.0, 4.0, 1.0)` | `list.range()` |

## stats

O'rtacha, tarqalish, kvantil va korrelyatsiya; namuna yetarliligi va doimiy vektorlarni tekshiring.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `stats.mean(floats) -> float` | Arithmetic mean. | `stats.mean([1.0, 2.0, 3.0])` | `stats.mean()` |
| `stats.median(floats) -> float` | Median. | `stats.median([1.0, 4.0, 2.0, 3.0])` | `stats.median()` |
| `stats.quantile(floats, float) -> float` | Linear interpolated quantile q in [0,1]. | `stats.quantile([1.0, 2.0, 3.0, 4.0], 0.25)` | `stats.quantile()` |
| `stats.variance(floats) -> float` | Population variance. | `stats.variance([1.0, 2.0, 3.0])` | `stats.variance()` |
| `stats.sample_variance(floats) -> float` | Sample variance. | `stats.sample_variance([1.0, 2.0, 3.0])` | `stats.sample_variance()` |
| `stats.stddev(floats) -> float` | Population standard deviation. | `stats.stddev([1.0, 2.0, 3.0])` | `stats.stddev()` |
| `stats.sample_stddev(floats) -> float` | Sample standard deviation. | `stats.sample_stddev([1.0, 2.0, 3.0])` | `stats.sample_stddev()` |
| `stats.range(floats) -> float` | Max minus min. | `stats.range([1.0, 5.0, 2.0])` | `stats.range()` |
| `stats.rms(floats) -> float` | Root mean square. | `stats.rms([3.0, 4.0])` | `stats.rms()` |
| `stats.covariance(floats, floats) -> float` | Population covariance. | `stats.covariance([1.0, 2.0, 3.0], [2.0, 4.0, 6.0])` | `stats.covariance()` |
| `stats.correlation(floats, floats) -> float` | Pearson correlation; nonzero variances. | `stats.correlation([1.0, 2.0, 3.0], [2.0, 4.0, 6.0])` | `stats.correlation()` |
| `stats.weighted_mean(floats, floats) -> float` | Nonnegative weighted mean (positive total weight). | `stats.weighted_mean([10.0, 20.0], [1.0, 3.0])` | `stats.weighted_mean()` |
| `stats.geometric_mean(floats) -> float` | Geometric mean for positive values. | `stats.geometric_mean([2.0, 8.0])` | `stats.geometric_mean()` |
| `stats.harmonic_mean(floats) -> float` | Harmonic mean for positive values. | `stats.harmonic_mean([2.0, 6.0])` | `stats.harmonic_mean()` |

## geometry

Geometrik o'lchamlar va formulalar; radius/uzunliklarning manfiy bo'lmasligini tekshiring.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `geometry.circle_area(float) -> float` | Circle area; radius ≥ 0. | `geometry.circle_area(2.0)` | `geometry.circle_area()` |
| `geometry.circle_perimeter(float) -> float` | Circle circumference. | `geometry.circle_perimeter(2.0)` | `geometry.circle_perimeter()` |
| `geometry.rectangle_area(float, float) -> float` | Rectangle area. | `geometry.rectangle_area(3.0, 4.0)` | `geometry.rectangle_area()` |
| `geometry.rectangle_perimeter(float, float) -> float` | Rectangle perimeter. | `geometry.rectangle_perimeter(3.0, 4.0)` | `geometry.rectangle_perimeter()` |
| `geometry.triangle_area(float, float) -> float` | Triangle area from base/height. | `geometry.triangle_area(3.0, 4.0)` | `geometry.triangle_area()` |
| `geometry.sphere_volume(float) -> float` | Sphere volume. | `geometry.sphere_volume(3.0)` | `geometry.sphere_volume()` |
| `geometry.sphere_area(float) -> float` | Sphere surface area. | `geometry.sphere_area(2.0)` | `geometry.sphere_area()` |
| `geometry.cylinder_volume(float, float) -> float` | Cylinder volume. | `geometry.cylinder_volume(2.0, 3.0)` | `geometry.cylinder_volume()` |
| `geometry.cone_volume(float, float) -> float` | Cone volume. | `geometry.cone_volume(2.0, 3.0)` | `geometry.cone_volume()` |
| `geometry.box_volume(float, float, float) -> float` | Rectangular prism volume. | `geometry.box_volume(2.0, 3.0, 4.0)` | `geometry.box_volume()` |
| `geometry.distance2(float, float, float, float) -> float` | 2D point distance. | `geometry.distance2(0.0, 0.0, 3.0, 4.0)` | `geometry.distance2()` |
| `geometry.heron(float, float, float) -> float` | Triangle area from valid sides. | `geometry.heron(3.0, 4.0, 5.0)` | `geometry.heron()` |

## finance

Moliyaviy matematik modellar. Taxminiy float natija, audit yoki pul hisobi uchun decimal ishlating.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `finance.simple_interest(float, float, float) -> float` | Interest principal × decimal rate × periods. | `finance.simple_interest(1000.0, 0.05, 2.0)` | `finance.simple_interest()` |
| `finance.future_value(float, float, float) -> float` | Compound future value, decimal per-period rate. | `finance.future_value(1000.0, 0.1, 2.0)` | `finance.future_value()` |
| `finance.present_value(float, float, float) -> float` | Discounted present value. | `finance.present_value(1210.0, 0.1, 2.0)` | `finance.present_value()` |
| `finance.payment(float, float, float) -> float` | Fixed-period payment, rate decimal; positive whole periods. | `finance.payment(1200.0, 0.0, 12.0)` | `finance.payment()` |
| `finance.npv(float, floats) -> float` | NPV with first cash flow at time zero. | `finance.npv(0.0, [-100.0, 50.0, 60.0])` | `finance.npv()` |
| `finance.return_rate(float, float) -> float` | Simple fractional return. | `finance.return_rate(100.0, 120.0)` | `finance.return_rate()` |
| `finance.percent_change(float, float) -> float` | Percentage change. | `finance.percent_change(100.0, 120.0)` | `finance.percent_change()` |

## units

O'lchov birliklari o'rtasida oshkora konversiyalar; birlik nomlarini signature/izohdan tekshiring.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `units.c_to_f(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.c_to_f(0.0)` | `units.c_to_f()` |
| `units.f_to_c(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.f_to_c(212.0)` | `units.f_to_c()` |
| `units.c_to_k(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.c_to_k(0.0)` | `units.c_to_k()` |
| `units.km_to_miles(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.km_to_miles(1.609344)` | `units.km_to_miles()` |
| `units.miles_to_km(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.miles_to_km(1.0)` | `units.miles_to_km()` |
| `units.kg_to_lb(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.kg_to_lb(0.45359237)` | `units.kg_to_lb()` |
| `units.lb_to_kg(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.lb_to_kg(1.0)` | `units.lb_to_kg()` |

## text

UTF-8 matn amallari; indekslar Unicode belgilariga asoslanadi, hajm chegaralangan.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `text.len(string) -> int` | Unicode scalar count (not grapheme count). | `text.len("salom 🌟")` | `text.len()` |
| `text.bytes(string) -> int` | UTF-8 byte count. | `text.bytes("é")` | `text.bytes()` |
| `text.upper(string) -> string` | Unicode uppercase. | `text.upper("salom")` | `text.upper()` |
| `text.lower(string) -> string` | Unicode lowercase. | `text.lower("SALOM")` | `text.lower()` |
| `text.trim(string) -> string` | Trim whitespace. | `text.trim("  salom  ")` | `text.trim()` |
| `text.contains(string, string) -> bool` | Substring presence. | `text.contains("INFINITE", "FIN")` | `text.contains()` |
| `text.starts_with(string, string) -> bool` | Prefix test. | `text.starts_with("INFINITE", "IN")` | `text.starts_with()` |
| `text.ends_with(string, string) -> bool` | Suffix test. | `text.ends_with("INFINITE", "ITE")` | `text.ends_with()` |
| `text.repeat(string, int) -> string` | Repeat text with size check. | `text.repeat("ab", 3)` | `text.repeat()` |
| `text.slice(string, int, int) -> string` | Half-open Unicode scalar slice. | `text.slice("salom", 1, 3)` | `text.slice()` |
| `text.replace(string, string, string) -> string` | Replace nonempty needle with size check. | `text.replace("a-b-a", "a", "x")` | `text.replace()` |
| `text.reverse(string) -> string` | Reverse Unicode scalars. | `text.reverse("abc")` | `text.reverse()` |

## bigint

16384 o'nlik raqamgacha aniq butun arifmetika; parse orqali matndan quriladi.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `bigint.parse(string) -> bigint` | Parse signed base-10 integer (maximum 16384 digits). | `bigint.parse("123456789012345678901234567890")` | `bigint.parse()` |
| `bigint.from_int(int) -> bigint` | Convert checked int to bigint exactly. | `bigint.from_int(-42)` | `bigint.from_int()` |
| `bigint.to_int(bigint) -> int` | Checked conversion to int64. | `bigint.to_int(bigint.parse("9223372036854775807"))` | `bigint.to_int()` |
| `bigint.to_string(bigint) -> string` | Canonical base-10 representation. | `bigint.to_string(bigint.parse("-1000"))` | `bigint.to_string()` |
| `bigint.abs(bigint) -> bigint` | Exact signed magnitude operation. | `bigint.abs(bigint.parse("-99"))` | `bigint.abs()` |
| `bigint.neg(bigint) -> bigint` | Exact signed magnitude operation. | `bigint.neg(bigint.parse("-99"))` | `bigint.neg()` |
| `bigint.add(bigint, bigint) -> bigint` | Exact checked arbitrary-precision operation. | `bigint.add(bigint.parse("999999999999999999999"), bigint.parse("1"))` | `bigint.add()` |
| `bigint.sub(bigint, bigint) -> bigint` | Exact checked arbitrary-precision operation. | `bigint.sub(bigint.parse("1000000000000000000000"), bigint.parse("1"))` | `bigint.sub()` |
| `bigint.mul(bigint, bigint) -> bigint` | Exact checked arbitrary-precision operation. | `bigint.mul(bigint.parse("100000000000000000000"), bigint.parse("100000000000000000000"))` | `bigint.mul()` |
| `bigint.gcd(bigint, bigint) -> bigint` | Exact checked arbitrary-precision operation. | `bigint.gcd(bigint.parse("12345678901234567890"), bigint.parse("90"))` | `bigint.gcd()` |
| `bigint.div(bigint, bigint) -> bigint` | Integer quotient truncating toward zero. | `bigint.div(bigint.parse("-100000000000000000000"), bigint.parse("3"))` | `bigint.div()` |
| `bigint.rem(bigint, bigint) -> bigint` | Remainder with dividend sign. | `bigint.rem(bigint.parse("-100000000000000000000"), bigint.parse("3"))` | `bigint.rem()` |
| `bigint.lcm(bigint, bigint) -> bigint` | Nonnegative least common multiple. | `bigint.lcm(bigint.parse("12"), bigint.parse("18"))` | `bigint.lcm()` |
| `bigint.pow(bigint, int) -> bigint` | Integer exponentiation, 0..4096, digit cap applies. | `bigint.pow(bigint.parse("2"), 100)` | `bigint.pow()` |
| `bigint.digits(bigint) -> int` | Count magnitude digits. | `bigint.digits(bigint.parse("123456789012345678901234567890"))` | `bigint.digits()` |
| `bigint.sign(bigint) -> int` | Sign -1, 0 or 1. | `bigint.sign(bigint.parse("-100"))` | `bigint.sign()` |
| `bigint.is_zero(bigint) -> bool` | Canonical zero check. | `bigint.is_zero(bigint.parse("-000"))` | `bigint.is_zero()` |
| `bigint.is_even(bigint) -> bool` | Parity. | `bigint.is_even(bigint.parse("12345678901234567890"))` | `bigint.is_even()` |
| `bigint.cmp(bigint, bigint) -> int` | Exact three-way comparison. | `bigint.cmp(bigint.parse("-3"), bigint.parse("-2"))` | `bigint.cmp()` |
| `bigint.min(bigint, bigint) -> bigint` | Minimum. | `bigint.min(bigint.parse("-3"), bigint.parse("1"))` | `bigint.min()` |
| `bigint.max(bigint, bigint) -> bigint` | Maximum. | `bigint.max(bigint.parse("-3"), bigint.parse("1"))` | `bigint.max()` |
| `bigint.factorial(int) -> bigint` | Factorial (0..1500, digit cap applies). | `bigint.factorial(30)` | `bigint.factorial()` |
| `bigint.binomial(int, int) -> bigint` | Combination count (n≤10000, digit cap applies). | `bigint.binomial(100, 50)` | `bigint.binomial()` |

## decimal

Aniq o'nlik arifmetika; bo'lishda scale beriladi, half-even yaxlitlash qo'llanadi.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `decimal.parse(string) -> decimal` | Parse finite decimal without exponent; canonical trailing zeros removed. | `decimal.parse("00012.34000")` | `decimal.parse()` |
| `decimal.from_int(int) -> decimal` | Exact integer-to-decimal conversion. | `decimal.from_int(-123)` | `decimal.from_int()` |
| `decimal.from_bigint(bigint) -> decimal` | Exact bigint-to-decimal conversion. | `decimal.from_bigint(bigint.parse("123456789012345678901234567890"))` | `decimal.from_bigint()` |
| `decimal.to_string(decimal) -> string` | Canonical decimal text. | `decimal.to_string(decimal.parse("-0.00100"))` | `decimal.to_string()` |
| `decimal.abs(decimal) -> decimal` | Exact sign operation. | `decimal.abs(decimal.parse("-1.25"))` | `decimal.abs()` |
| `decimal.neg(decimal) -> decimal` | Exact sign operation. | `decimal.neg(decimal.parse("1.25"))` | `decimal.neg()` |
| `decimal.add(decimal, decimal) -> decimal` | Exact decimal operation within coefficient and scale bounds. | `decimal.add(decimal.parse("0.1"), decimal.parse("0.2"))` | `decimal.add()` |
| `decimal.sub(decimal, decimal) -> decimal` | Exact decimal operation within coefficient and scale bounds. | `decimal.sub(decimal.parse("100000000000000000000.00001"), decimal.parse("0.00002"))` | `decimal.sub()` |
| `decimal.mul(decimal, decimal) -> decimal` | Exact decimal operation within coefficient and scale bounds. | `decimal.mul(decimal.parse("12.345"), decimal.parse("2.5"))` | `decimal.mul()` |
| `decimal.div(decimal, decimal, int) -> decimal` | Division rounded half-even to requested number of fraction digits. | `decimal.div(decimal.parse("1"), decimal.parse("3"), 12)` | `decimal.div()` |
| `decimal.round(decimal, int) -> decimal` | Round half-even to requested fractional scale. | `decimal.round(decimal.parse("2.345"), 2)` | `decimal.round()` |
| `decimal.scale(decimal) -> int` | Canonical fraction digits. | `decimal.scale(decimal.parse("1.2300"))` | `decimal.scale()` |
| `decimal.trunc(decimal) -> bigint` | Truncate toward zero to bigint. | `decimal.trunc(decimal.parse("-12.99"))` | `decimal.trunc()` |
| `decimal.is_zero(decimal) -> bool` | Canonical zero check. | `decimal.is_zero(decimal.parse("-0.000"))` | `decimal.is_zero()` |
| `decimal.cmp(decimal, decimal) -> int` | Exact three-way comparison. | `decimal.cmp(decimal.parse("0.09"), decimal.parse("0.1"))` | `decimal.cmp()` |
| `decimal.sign(decimal) -> int` | Sign -1, 0 or 1. | `decimal.sign(decimal.parse("-0.2"))` | `decimal.sign()` |
| `decimal.min(decimal, decimal) -> decimal` | Minimum. | `decimal.min(decimal.parse("0.09"), decimal.parse("0.1"))` | `decimal.min()` |
| `decimal.max(decimal, decimal) -> decimal` | Maximum. | `decimal.max(decimal.parse("0.09"), decimal.parse("0.1"))` | `decimal.max()` |

## matrix

1..128 o'lchamli zich matritsa; row-major qiymatlar, 0-asosli indekslar, mos shakllar.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `matrix.new(int, int, floats) -> matrix` | Create row-major finite matrix, dimensions 1..128; input vector max 4096. | `matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0])` | `matrix.new()` |
| `matrix.zeros(int, int) -> matrix` | Zero matrix. | `matrix.zeros(2, 3)` | `matrix.zeros()` |
| `matrix.identity(int) -> matrix` | Identity matrix. | `matrix.identity(2)` | `matrix.identity()` |
| `matrix.diagonal(floats) -> matrix` | Construct diagonal matrix. | `matrix.diagonal([2.0, 3.0])` | `matrix.diagonal()` |
| `matrix.rows(matrix) -> int` | Row count. | `matrix.rows(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))` | `matrix.rows()` |
| `matrix.cols(matrix) -> int` | Column count. | `matrix.cols(matrix.new(1, 3, [1.0, 2.0, 3.0]))` | `matrix.cols()` |
| `matrix.get(matrix, int, int) -> float` | Zero-based row and column. | `matrix.get(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), 1, 0)` | `matrix.get()` |
| `matrix.set(matrix, int, int, float) -> matrix` | Return new matrix with one cell replaced. | `matrix.set(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), 0, 1, 8.0)` | `matrix.set()` |
| `matrix.transpose(matrix) -> matrix` | Transpose. | `matrix.transpose(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))` | `matrix.transpose()` |
| `matrix.add(matrix, matrix) -> matrix` | Shape-checked finite matrix add. | `matrix.add(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]))` | `matrix.add()` |
| `matrix.sub(matrix, matrix) -> matrix` | Shape-checked finite matrix sub. | `matrix.sub(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]))` | `matrix.sub()` |
| `matrix.mul(matrix, matrix) -> matrix` | Shape-checked finite matrix mul. | `matrix.mul(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]))` | `matrix.mul()` |
| `matrix.hadamard(matrix, matrix) -> matrix` | Shape-checked finite matrix hadamard. | `matrix.hadamard(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]))` | `matrix.hadamard()` |
| `matrix.scale(matrix, float) -> matrix` | Scalar multiplication. | `matrix.scale(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), 2.0)` | `matrix.scale()` |
| `matrix.mul_vector(matrix, floats) -> floats` | Matrix by column vector. | `matrix.mul_vector(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), [1.0, 2.0])` | `matrix.mul_vector()` |
| `matrix.trace(matrix) -> float` | Square-matrix trace. | `matrix.trace(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))` | `matrix.trace()` |
| `matrix.norm(matrix) -> float` | Frobenius norm. | `matrix.norm(matrix.new(1, 2, [3.0, 4.0]))` | `matrix.norm()` |
| `matrix.sum(matrix) -> float` | Sum of entries. | `matrix.sum(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))` | `matrix.sum()` |
| `matrix.mean(matrix) -> float` | Mean of entries. | `matrix.mean(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))` | `matrix.mean()` |
| `matrix.det(matrix) -> float` | Determinant by partial pivoting. | `matrix.det(matrix.new(2, 2, [2.0, 0.0, 0.0, 3.0]))` | `matrix.det()` |
| `matrix.solve(matrix, matrix) -> matrix` | Solve AX=B via partial-pivot Gauss-Jordan elimination. | `matrix.solve(matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]), matrix.new(2, 1, [4.0, 6.0]))` | `matrix.solve()` |
| `matrix.inverse(matrix) -> matrix` | Inverse of nonsingular square matrix. | `matrix.inverse(matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]))` | `matrix.inverse()` |
| `matrix.rank(matrix, float) -> int` | Numerical rank at explicit nonnegative absolute tolerance. | `matrix.rank(matrix.new(2, 2, [1.0, 2.0, 2.0, 4.0]), 0.0000001)` | `matrix.rank()` |
| `matrix.pow(matrix, int) -> matrix` | Square matrix exponent 0..64. | `matrix.pow(matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]), 3)` | `matrix.pow()` |
| `matrix.flatten(matrix) -> floats` | Row-major vector copy (max 4096 elements). | `matrix.flatten(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))` | `matrix.flatten()` |
| `matrix.row(matrix, int) -> floats` | Copy selected row. | `matrix.row(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), 1)` | `matrix.row()` |
| `matrix.col(matrix, int) -> floats` | Copy selected column. | `matrix.col(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), 0)` | `matrix.col()` |

## parallel

Bounded row-partitioned matrix multiplication; one to eight worker threads.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `parallel.matrix_mul(matrix, matrix, int) -> matrix` | Multiply matrices in up to eight scoped worker threads. | `parallel.matrix_mul(matrix.identity(2),matrix.identity(2),2)` | `parallel.matrix_mul()` |

## rational

Qisqargan aniq kasrlar, maxraj nol bo'lmasin; aniq natija bigint chegaralari ichida.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `rational.new(bigint, bigint) -> rational` | Reduce exact bigint numerator and denominator. | `rational.new(bigint.from_int(12), bigint.from_int(-18))` | `rational.new()` |
| `rational.from_int(int, int) -> rational` | Construct and reduce a fraction of checked integers. | `rational.from_int(6, 8)` | `rational.from_int()` |
| `rational.from_bigint(bigint) -> rational` | Convert bigint to an exact fraction with denominator one. | `rational.from_bigint(bigint.parse("12345678901234567890"))` | `rational.from_bigint()` |
| `rational.from_decimal(decimal) -> rational` | Convert a bounded decimal exactly. | `rational.from_decimal(decimal.parse("0.125"))` | `rational.from_decimal()` |
| `rational.parse(string) -> rational` | Parse an integer or numerator/denominator. | `rational.parse("-30/-45")` | `rational.parse()` |
| `rational.numerator(rational) -> bigint` | Return canonical numerator. | `rational.numerator(rational.from_int(2, 3))` | `rational.numerator()` |
| `rational.denominator(rational) -> bigint` | Return canonical denominator. | `rational.denominator(rational.from_int(2, 3))` | `rational.denominator()` |
| `rational.to_string(rational) -> string` | Canonical numerator/denominator text. | `rational.to_string(rational.from_int(2, 3))` | `rational.to_string()` |
| `rational.abs(rational) -> rational` | Exact abs. | `rational.abs(rational.from_int(-2,3))` | `rational.abs()` |
| `rational.neg(rational) -> rational` | Exact neg. | `rational.neg(rational.from_int(-2,3))` | `rational.neg()` |
| `rational.add(rational, rational) -> rational` | Exact reduced rational add. | `rational.add(rational.from_int(2, 3), rational.from_int(1, 6))` | `rational.add()` |
| `rational.sub(rational, rational) -> rational` | Exact reduced rational sub. | `rational.sub(rational.from_int(2, 3), rational.from_int(1, 6))` | `rational.sub()` |
| `rational.mul(rational, rational) -> rational` | Exact reduced rational mul. | `rational.mul(rational.from_int(2, 3), rational.from_int(1, 6))` | `rational.mul()` |
| `rational.div(rational, rational) -> rational` | Exact reduced rational div. | `rational.div(rational.from_int(2, 3), rational.from_int(1, 6))` | `rational.div()` |
| `rational.reciprocal(rational) -> rational` | Multiplicative inverse; zero is invalid. | `rational.reciprocal(rational.from_int(2, 3))` | `rational.reciprocal()` |
| `rational.pow(rational, int) -> rational` | Integer power from -4096 to 4096. | `rational.pow(rational.from_int(2, 3), -3)` | `rational.pow()` |
| `rational.trunc(rational) -> bigint` | Exact integer trunc. | `rational.trunc(rational.from_int(-7,3))` | `rational.trunc()` |
| `rational.floor(rational) -> bigint` | Exact integer floor. | `rational.floor(rational.from_int(-7,3))` | `rational.floor()` |
| `rational.ceil(rational) -> bigint` | Exact integer ceil. | `rational.ceil(rational.from_int(-7,3))` | `rational.ceil()` |
| `rational.to_decimal(rational, int) -> decimal` | Convert with explicit scale and half-even rounding. | `rational.to_decimal(rational.from_int(1,3),5)` | `rational.to_decimal()` |
| `rational.is_zero(rational) -> bool` | Test exact zero. | `rational.is_zero(rational.from_int(0,-2))` | `rational.is_zero()` |
| `rational.is_integer(rational) -> bool` | Test denominator one. | `rational.is_integer(rational.from_int(6,3))` | `rational.is_integer()` |
| `rational.cmp(rational, rational) -> int` | Exact ordered comparison without cross-product overflow. | `rational.cmp(rational.from_int(2, 3), rational.from_int(1, 6))` | `rational.cmp()` |
| `rational.min(rational, rational) -> rational` | Smaller exact fraction. | `rational.min(rational.from_int(2, 3), rational.from_int(1, 6))` | `rational.min()` |
| `rational.max(rational, rational) -> rational` | Larger exact fraction. | `rational.max(rational.from_int(2, 3), rational.from_int(1, 6))` | `rational.max()` |

## complex

Kompleks son (real, imaginary), finite binary64; tartiblash yo'q.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `complex.new(float, float) -> complex` | Finite real and imaginary components. | `complex.new(3.0, 4.0)` | `complex.new()` |
| `complex.from_real(float) -> complex` | Promote a finite real value explicitly. | `complex.from_real(3.0)` | `complex.from_real()` |
| `complex.zero() -> complex` | Return complex zero. | `complex.zero()` | `complex.zero(true)` |
| `complex.one() -> complex` | Return complex one. | `complex.one()` | `complex.one(true)` |
| `complex.i() -> complex` | Return complex i. | `complex.i()` | `complex.i(true)` |
| `complex.real(complex) -> float` | Return complex real. | `complex.real(complex.new(3.0, 4.0))` | `complex.real()` |
| `complex.imag(complex) -> float` | Return complex imag. | `complex.imag(complex.new(3.0, 4.0))` | `complex.imag()` |
| `complex.abs(complex) -> float` | Return complex abs. | `complex.abs(complex.new(3.0, 4.0))` | `complex.abs()` |
| `complex.arg(complex) -> float` | Principal argument in radians; zero is invalid. | `complex.arg(complex.from_real(2.0))` | `complex.arg()` |
| `complex.is_zero(complex) -> bool` | Test both components for zero. | `complex.is_zero(complex.zero())` | `complex.is_zero()` |
| `complex.conj(complex) -> complex` | Complex conj. | `complex.conj(complex.new(3.0, 4.0))` | `complex.conj()` |
| `complex.neg(complex) -> complex` | Complex neg. | `complex.neg(complex.new(3.0, 4.0))` | `complex.neg()` |
| `complex.add(complex, complex) -> complex` | Finite complex add. | `complex.add(complex.new(3.0, 4.0), complex.new(1.0, 2.0))` | `complex.add()` |
| `complex.sub(complex, complex) -> complex` | Finite complex sub. | `complex.sub(complex.new(3.0, 4.0), complex.new(1.0, 2.0))` | `complex.sub()` |
| `complex.mul(complex, complex) -> complex` | Finite complex mul. | `complex.mul(complex.new(3.0, 4.0), complex.new(1.0, 2.0))` | `complex.mul()` |
| `complex.div(complex, complex) -> complex` | Scaled complex division. | `complex.div(complex.new(4.0,6.0),complex.from_real(2.0))` | `complex.div()` |
| `complex.scale(complex, float) -> complex` | Multiply by a finite scalar. | `complex.scale(complex.new(3.0, 4.0),2.0)` | `complex.scale()` |
| `complex.reciprocal(complex) -> complex` | Multiplicative inverse. | `complex.reciprocal(complex.from_real(2.0))` | `complex.reciprocal()` |
| `complex.polar(float, float) -> complex` | Convert nonnegative radius and radians. | `complex.polar(2.0,0.0)` | `complex.polar()` |
| `complex.exp(complex) -> complex` | Principal or analytic complex exp. | `complex.exp(complex.zero())` | `complex.exp()` |
| `complex.log(complex) -> complex` | Principal or analytic complex log. | `complex.log(complex.one())` | `complex.log()` |
| `complex.sqrt(complex) -> complex` | Principal or analytic complex sqrt. | `complex.sqrt(complex.new(-4.0,0.0))` | `complex.sqrt()` |
| `complex.sin(complex) -> complex` | Principal or analytic complex sin. | `complex.sin(complex.zero())` | `complex.sin()` |
| `complex.cos(complex) -> complex` | Principal or analytic complex cos. | `complex.cos(complex.zero())` | `complex.cos()` |
| `complex.tan(complex) -> complex` | Principal or analytic complex tan. | `complex.tan(complex.zero())` | `complex.tan()` |
| `complex.pow_int(complex, int) -> complex` | Integer power from -4096 to 4096. | `complex.pow_int(complex.i(),2)` | `complex.pow_int()` |
| `complex.to_vector(complex) -> floats` | Return [real, imaginary]. | `complex.to_vector(complex.new(3.0, 4.0))` | `complex.to_vector()` |

## poly

Polinom koeffitsiyentlari kichik darajadan kattasiga qarab; hisoblash, hosila va interpolatsiya.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `poly.normalize(floats) -> floats` | Canonical normalize polynomial coefficients. | `poly.normalize([1.0,2.0,0.0])` | `poly.normalize()` |
| `poly.monic(floats) -> floats` | Canonical monic polynomial coefficients. | `poly.monic([1.0,2.0,0.0])` | `poly.monic()` |
| `poly.degree(floats) -> int` | Degree; zero polynomial has degree -1. | `poly.degree([1.0, 2.0, 3.0])` | `poly.degree()` |
| `poly.eval(floats, float) -> float` | Horner evaluation with ascending coefficients. | `poly.eval([1.0, 2.0, 3.0],2.0)` | `poly.eval()` |
| `poly.eval_many(floats, floats) -> floats` | Evaluate at bounded sample points. | `poly.eval_many([1.0, 2.0, 3.0],[0.0,1.0,2.0])` | `poly.eval_many()` |
| `poly.add(floats, floats) -> floats` | Polynomial add with finite coefficients. | `poly.add([1.0, 2.0, 3.0],[1.0,1.0])` | `poly.add()` |
| `poly.sub(floats, floats) -> floats` | Polynomial sub with finite coefficients. | `poly.sub([1.0, 2.0, 3.0],[1.0,1.0])` | `poly.sub()` |
| `poly.mul(floats, floats) -> floats` | Polynomial mul with finite coefficients. | `poly.mul([1.0, 2.0, 3.0],[1.0,1.0])` | `poly.mul()` |
| `poly.scale(floats, float) -> floats` | Scale all coefficients. | `poly.scale([1.0, 2.0, 3.0],2.0)` | `poly.scale()` |
| `poly.derivative(floats) -> floats` | Analytic first derivative coefficients. | `poly.derivative([1.0, 2.0, 3.0])` | `poly.derivative()` |
| `poly.integral(floats, float) -> floats` | Analytic antiderivative with supplied constant. | `poly.integral([1.0, 2.0, 3.0],4.0)` | `poly.integral()` |
| `poly.definite_integral(floats, float, float) -> float` | Evaluate antiderivative across limits. | `poly.definite_integral([1.0, 2.0, 3.0],0.0,1.0)` | `poly.definite_integral()` |
| `poly.quotient(floats, floats) -> floats` | Polynomial long division quotient. | `poly.quotient([3.0,3.0,1.0],[1.0,1.0])` | `poly.quotient()` |
| `poly.remainder(floats, floats) -> floats` | Polynomial long division remainder. | `poly.remainder([3.0,3.0,1.0],[1.0,1.0])` | `poly.remainder()` |
| `poly.compose(floats, floats) -> floats` | Compose p(q(x)). | `poly.compose([1.0,0.0,1.0],[1.0,1.0])` | `poly.compose()` |
| `poly.shift(floats, float) -> floats` | Substitute x + shift. | `poly.shift([0.0,0.0,1.0],2.0)` | `poly.shift()` |
| `poly.pow(floats, int) -> floats` | Nonnegative polynomial power up to 255. | `poly.pow([1.0,1.0],3)` | `poly.pow()` |
| `poly.from_roots(floats) -> floats` | Construct a monic polynomial from real roots. | `poly.from_roots([2.0,3.0])` | `poly.from_roots()` |
| `poly.real_roots(floats) -> floats` | Distinct real roots of degree at most two. | `poly.real_roots([-4.0,0.0,1.0])` | `poly.real_roots()` |
| `poly.interpolate(floats, floats) -> floats` | Newton interpolation through up to 64 distinct nodes. | `poly.interpolate([0.0,1.0,2.0],[1.0,4.0,9.0])` | `poly.interpolate()` |
| `poly.bisect(floats, float, float, float) -> float` | Find a bracketed polynomial root at explicit x tolerance. | `poly.bisect([-4.0,0.0,1.0],1.0,3.0,0.000001)` | `poly.bisect()` |

## numeric

Diskret sonli usullar; qadam, namunalar, interpolatsiya va integral xatolarini baholang.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `numeric.trapezoid(floats, floats) -> float` | Composite trapezoid on an increasing explicit grid. | `numeric.trapezoid([0.0,1.0,2.0],[0.0,1.0,4.0])` | `numeric.trapezoid()` |
| `numeric.cumulative_trapezoid(floats, floats) -> floats` | Prefix trapezoid integrals including initial zero. | `numeric.cumulative_trapezoid([0.0,1.0,2.0],[0.0,1.0,4.0])` | `numeric.cumulative_trapezoid()` |
| `numeric.simpson(floats, float) -> float` | Composite Simpson on an odd uniform sample grid. | `numeric.simpson([0.0,0.0,3.0],1.0)` | `numeric.simpson()` |
| `numeric.gradient(floats, floats) -> floats` | Uneven-grid gradient with one-sided endpoints. | `numeric.gradient([0.0,1.0,2.0],[0.0,1.0,4.0])` | `numeric.gradient()` |
| `numeric.linear(floats, floats, float) -> float` | Piecewise linear interpolation without extrapolation. | `numeric.linear([0.0,1.0,2.0],[0.0,1.0,4.0],1.5)` | `numeric.linear()` |
| `numeric.resample(floats, floats, floats) -> floats` | Piecewise linear interpolation at bounded query points. | `numeric.resample([0.0,1.0,2.0],[0.0,1.0,4.0],[0.5,1.5])` | `numeric.resample()` |
| `numeric.central_difference(floats, float) -> floats` | Interior central first derivative at uniform step. | `numeric.central_difference([0.0,1.0,4.0],1.0)` | `numeric.central_difference()` |
| `numeric.second_difference(floats, float) -> floats` | Interior central second derivative at uniform step. | `numeric.second_difference([0.0,1.0,4.0],1.0)` | `numeric.second_difference()` |

## special

Maxsus matematik funksiyalar; parametr chegaralari va konvergentsiya uchun SCIENCE.md.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `special.log_gamma(float) -> float` | Natural log of Gamma for positive x. | `special.log_gamma(2.7)` | `special.log_gamma()` |
| `special.gamma(float) -> float` | Gamma for positive x; overflow rejected. | `special.gamma(4.5)` | `special.gamma()` |
| `special.log_beta(float, float) -> float` | Natural log of Euler beta. | `special.log_beta(2.3,4.1)` | `special.log_beta()` |
| `special.beta(float, float) -> float` | Euler beta for positive shapes. | `special.beta(2.3,4.1)` | `special.beta()` |
| `special.gamma_p(float, float) -> float` | Regularized lower incomplete gamma P(a,x). | `special.gamma_p(2.5,3.2)` | `special.gamma_p()` |
| `special.gamma_q(float, float) -> float` | Regularized upper incomplete gamma Q(a,x). | `special.gamma_q(2.5,3.2)` | `special.gamma_q()` |
| `special.beta_i(float, float, float) -> float` | Regularized incomplete beta I_x(a,b). | `special.beta_i(2.3,4.1,0.4)` | `special.beta_i()` |
| `special.erf(float) -> float` | Error function. | `special.erf(-1.3)` | `special.erf()` |
| `special.erfc(float) -> float` | Complementary error function evaluated without lower-tail subtraction. | `special.erfc(3.0)` | `special.erfc()` |
| `special.expit(float) -> float` | Overflow-resistant logistic sigmoid. | `special.expit(-3.0)` | `special.expit()` |
| `special.logit(float) -> float` | Log odds for 0 < p < 1. | `special.logit(0.8)` | `special.logit()` |
| `special.softplus(float) -> float` | Stable log(1+exp(x)). | `special.softplus(-3.0)` | `special.softplus()` |
| `special.logaddexp(float, float) -> float` | Stable log(exp(a)+exp(b)). | `special.logaddexp(1000.0,999.0)` | `special.logaddexp()` |
| `special.sinc(float) -> float` | Normalized sinc sin(pi*x)/(pi*x). | `special.sinc(0.25)` | `special.sinc()` |

## dist

Taqsimot zichligi, massa, CDF va kvantillar; ehtimol va parametrlar sohasiga rioya qiling.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `dist.normal_pdf(float, float, float) -> float` | normal probability density. | `dist.normal_pdf(1.3,1.0,2.0)` | `dist.normal_pdf()` |
| `dist.normal_cdf(float, float, float) -> float` | normal lower-tail cumulative probability. | `dist.normal_cdf(1.3,1.0,2.0)` | `dist.normal_cdf()` |
| `dist.normal_sf(float, float, float) -> float` | normal upper-tail survival probability. | `dist.normal_sf(1.3,1.0,2.0)` | `dist.normal_sf()` |
| `dist.normal_quantile(float, float, float) -> float` | normal quantile at a probability. | `dist.normal_quantile(0.91,1.0,2.0)` | `dist.normal_quantile()` |
| `dist.uniform_pdf(float, float, float) -> float` | uniform probability density. | `dist.uniform_pdf(1.3,-2.0,4.0)` | `dist.uniform_pdf()` |
| `dist.uniform_cdf(float, float, float) -> float` | uniform lower-tail cumulative probability. | `dist.uniform_cdf(1.3,-2.0,4.0)` | `dist.uniform_cdf()` |
| `dist.uniform_quantile(float, float, float) -> float` | uniform quantile at a probability. | `dist.uniform_quantile(0.91,-2.0,4.0)` | `dist.uniform_quantile()` |
| `dist.exponential_pdf(float, float) -> float` | exponential probability density. | `dist.exponential_pdf(1.3,1.7)` | `dist.exponential_pdf()` |
| `dist.exponential_cdf(float, float) -> float` | exponential lower-tail cumulative probability. | `dist.exponential_cdf(1.3,1.7)` | `dist.exponential_cdf()` |
| `dist.exponential_quantile(float, float) -> float` | exponential quantile at a probability. | `dist.exponential_quantile(0.91,1.7)` | `dist.exponential_quantile()` |
| `dist.logistic_pdf(float, float, float) -> float` | logistic probability density. | `dist.logistic_pdf(1.3,1.0,2.0)` | `dist.logistic_pdf()` |
| `dist.logistic_cdf(float, float, float) -> float` | logistic lower-tail cumulative probability. | `dist.logistic_cdf(1.3,1.0,2.0)` | `dist.logistic_cdf()` |
| `dist.logistic_quantile(float, float, float) -> float` | logistic quantile at a probability. | `dist.logistic_quantile(0.91,1.0,2.0)` | `dist.logistic_quantile()` |
| `dist.laplace_pdf(float, float, float) -> float` | laplace probability density. | `dist.laplace_pdf(1.3,1.0,2.0)` | `dist.laplace_pdf()` |
| `dist.laplace_cdf(float, float, float) -> float` | laplace lower-tail cumulative probability. | `dist.laplace_cdf(1.3,1.0,2.0)` | `dist.laplace_cdf()` |
| `dist.laplace_quantile(float, float, float) -> float` | laplace quantile at a probability. | `dist.laplace_quantile(0.91,1.0,2.0)` | `dist.laplace_quantile()` |
| `dist.weibull_pdf(float, float, float) -> float` | weibull probability density. | `dist.weibull_pdf(1.3,1.7,2.1)` | `dist.weibull_pdf()` |
| `dist.weibull_cdf(float, float, float) -> float` | weibull lower-tail cumulative probability. | `dist.weibull_cdf(1.3,1.7,2.1)` | `dist.weibull_cdf()` |
| `dist.weibull_quantile(float, float, float) -> float` | weibull quantile at a probability. | `dist.weibull_quantile(0.91,1.7,2.1)` | `dist.weibull_quantile()` |
| `dist.lognormal_pdf(float, float, float) -> float` | lognormal probability density. | `dist.lognormal_pdf(1.3,0.2,0.8)` | `dist.lognormal_pdf()` |
| `dist.lognormal_cdf(float, float, float) -> float` | lognormal lower-tail cumulative probability. | `dist.lognormal_cdf(1.3,0.2,0.8)` | `dist.lognormal_cdf()` |
| `dist.lognormal_quantile(float, float, float) -> float` | lognormal quantile at a probability. | `dist.lognormal_quantile(0.91,0.2,0.8)` | `dist.lognormal_quantile()` |
| `dist.gamma_pdf(float, float, float) -> float` | gamma probability density. | `dist.gamma_pdf(1.3,2.5,1.7)` | `dist.gamma_pdf()` |
| `dist.gamma_cdf(float, float, float) -> float` | gamma lower-tail cumulative probability. | `dist.gamma_cdf(1.3,2.5,1.7)` | `dist.gamma_cdf()` |
| `dist.gamma_sf(float, float, float) -> float` | gamma upper-tail survival probability. | `dist.gamma_sf(1.3,2.5,1.7)` | `dist.gamma_sf()` |
| `dist.beta_pdf(float, float, float) -> float` | beta probability density. | `dist.beta_pdf(0.4,2.3,4.1)` | `dist.beta_pdf()` |
| `dist.beta_cdf(float, float, float) -> float` | beta lower-tail cumulative probability. | `dist.beta_cdf(0.4,2.3,4.1)` | `dist.beta_cdf()` |
| `dist.chi_square_pdf(float, float) -> float` | chi_square probability density. | `dist.chi_square_pdf(1.3,5.0)` | `dist.chi_square_pdf()` |
| `dist.chi_square_cdf(float, float) -> float` | chi_square lower-tail cumulative probability. | `dist.chi_square_cdf(1.3,5.0)` | `dist.chi_square_cdf()` |
| `dist.chi_square_sf(float, float) -> float` | chi_square upper-tail survival probability. | `dist.chi_square_sf(1.3,5.0)` | `dist.chi_square_sf()` |
| `dist.student_t_pdf(float, float) -> float` | student_t probability density. | `dist.student_t_pdf(1.3,6.0)` | `dist.student_t_pdf()` |
| `dist.student_t_cdf(float, float) -> float` | student_t lower-tail cumulative probability. | `dist.student_t_cdf(1.3,6.0)` | `dist.student_t_cdf()` |
| `dist.student_t_sf(float, float) -> float` | student_t upper-tail survival probability. | `dist.student_t_sf(1.3,6.0)` | `dist.student_t_sf()` |
| `dist.f_pdf(float, float, float) -> float` | f probability density. | `dist.f_pdf(1.3,5.0,8.0)` | `dist.f_pdf()` |
| `dist.f_cdf(float, float, float) -> float` | f lower-tail cumulative probability. | `dist.f_cdf(1.3,5.0,8.0)` | `dist.f_cdf()` |
| `dist.binomial_pmf(int, int, float) -> float` | Binomial P(X=k); n <= 4096. | `dist.binomial_pmf(3,10,0.4)` | `dist.binomial_pmf()` |
| `dist.binomial_cdf(int, int, float) -> float` | Binomial P(X<=k); n <= 4096. | `dist.binomial_cdf(3,10,0.4)` | `dist.binomial_cdf()` |
| `dist.poisson_pmf(int, float) -> float` | Poisson P(X=k), rate 0..4096. | `dist.poisson_pmf(3,2.4)` | `dist.poisson_pmf()` |
| `dist.poisson_cdf(int, float) -> float` | Poisson P(X<=k), k <= 4096 and rate 0..4096. | `dist.poisson_cdf(3,2.4)` | `dist.poisson_cdf()` |
| `dist.geometric_pmf(int, float) -> float` | Geometric trial count P(X=k), starting at one. | `dist.geometric_pmf(3,0.4)` | `dist.geometric_pmf()` |
| `dist.geometric_cdf(int, float) -> float` | Geometric trial count P(X<=k). | `dist.geometric_cdf(3,0.4)` | `dist.geometric_cdf()` |

## signal

FFT va signal ishlovi; kompleks juftliklar va ikki darajali FFT uzunliklari.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `signal.fft(floats) -> floats` | Radix-2 real FFT; interleaved real/imaginary output. | `signal.fft([1.0,2.0,-1.0,4.0])` | `signal.fft()` |
| `signal.fft_complex(floats) -> floats` | Radix-2 complex FFT on interleaved pairs. | `signal.fft_complex([1.0,2.0,3.0,-1.0])` | `signal.fft_complex()` |
| `signal.ifft(floats) -> floats` | Inverse complex FFT with 1/N normalization. | `signal.ifft([6.0,0.0,2.0,2.0,-6.0,0.0,2.0,-2.0])` | `signal.ifft()` |
| `signal.magnitude(floats) -> floats` | Magnitude of interleaved complex bins. | `signal.magnitude([3.0,4.0,0.0,-2.0])` | `signal.magnitude()` |
| `signal.phase(floats) -> floats` | Phase in radians of interleaved complex bins. | `signal.phase([3.0,4.0,0.0,-2.0])` | `signal.phase()` |
| `signal.power(floats) -> floats` | Unnormalized magnitude squared per complex bin. | `signal.power([3.0,4.0,0.0,-2.0])` | `signal.power()` |
| `signal.convolve(floats, floats) -> floats` | Full linear convolution; bounded product of lengths. | `signal.convolve([1.0,2.0,-1.0,4.0],[2.0,-1.0,3.0])` | `signal.convolve()` |
| `signal.correlate(floats, floats) -> floats` | Full real cross-correlation ordered by increasing lag. | `signal.correlate([1.0,2.0,-1.0,4.0],[2.0,-1.0,3.0])` | `signal.correlate()` |
| `signal.moving_average(floats, int) -> floats` | Valid sliding arithmetic average. | `signal.moving_average([1.0,2.0,-1.0,4.0],2)` | `signal.moving_average()` |
| `signal.ema(floats, float) -> floats` | Exponential moving average initialized at first sample. | `signal.ema([1.0,2.0,-1.0,4.0],0.5)` | `signal.ema()` |
| `signal.hann(int) -> floats` | Symmetric Hann window; length 1 returns [1]. | `signal.hann(5)` | `signal.hann()` |
| `signal.hamming(int) -> floats` | Symmetric Hamming window; length 1 returns [1]. | `signal.hamming(5)` | `signal.hamming()` |
| `signal.blackman(int) -> floats` | Symmetric Blackman window; length 1 returns [1]. | `signal.blackman(5)` | `signal.blackman()` |
| `signal.autocorrelate(floats) -> floats` | Full unnormalized real autocorrelation. | `signal.autocorrelate([1.0,2.0,-1.0,4.0])` | `signal.autocorrelate()` |

## robust

Robust statistika, regressiya, rank, histogram; bo'sh/doimiy vektorlar ba'zi amallarda xato.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `robust.mad(floats) -> float` | Median absolute deviation, unscaled. | `robust.mad([1.0,2.0,3.0,4.0,30.0])` | `robust.mad()` |
| `robust.iqr(floats) -> float` | Interquartile range using linear interpolation. | `robust.iqr([1.0,2.0,3.0,4.0,30.0])` | `robust.iqr()` |
| `robust.trimmed_mean(floats, float) -> float` | Mean after removing floor(n*fraction) values per tail. | `robust.trimmed_mean([1.0,2.0,3.0,4.0,30.0],0.2)` | `robust.trimmed_mean()` |
| `robust.winsorized_mean(floats, float) -> float` | Mean after replacing clipped tails by retained boundaries. | `robust.winsorized_mean([1.0,2.0,3.0,4.0,30.0],0.2)` | `robust.winsorized_mean()` |
| `robust.skewness(floats) -> float` | Population standardized third central moment. | `robust.skewness([1.0,2.0,3.0,4.0,30.0])` | `robust.skewness()` |
| `robust.excess_kurtosis(floats) -> float` | Population excess kurtosis (normal = 0). | `robust.excess_kurtosis([1.0,2.0,3.0,4.0,30.0])` | `robust.excess_kurtosis()` |
| `robust.rank(floats) -> floats` | One-based average ranks for ties. | `robust.rank([3.0,1.0,3.0,2.0])` | `robust.rank()` |
| `robust.spearman(floats, floats) -> float` | Pearson correlation of average ranks. | `robust.spearman([1.0,2.0,3.0,4.0,30.0],[2.0,4.0,6.0,8.0,10.0])` | `robust.spearman()` |
| `robust.entropy(floats) -> float` | Shannon entropy in nats; normalizes nonnegative weights. | `robust.entropy([1.0,2.0,3.0,4.0])` | `robust.entropy()` |
| `robust.histogram(floats, int, float, float) -> floats` | Equal-width counts; last bin includes right endpoint, outside ignored. | `robust.histogram([0.0,1.0,2.0,3.0,4.0],4,0.0,4.0)` | `robust.histogram()` |
| `robust.linear_fit(floats, floats) -> floats` | Simple least squares [intercept,slope]. | `robust.linear_fit([0.0,1.0,2.0,3.0],[2.0,4.0,6.0,8.0])` | `robust.linear_fit()` |
| `robust.linear_r2(floats, floats) -> float` | Coefficient of determination for simple regression. | `robust.linear_r2([0.0,1.0,2.0,3.0],[2.0,4.0,6.0,8.0])` | `robust.linear_r2()` |
| `robust.rmse(floats, floats) -> float` | Root mean squared error. | `robust.rmse([1.0,2.0,3.0],[1.0,4.0,4.0])` | `robust.rmse()` |
| `robust.mae(floats, floats) -> float` | Mean absolute error. | `robust.mae([1.0,2.0,3.0],[1.0,4.0,4.0])` | `robust.mae()` |
| `robust.zscore(floats) -> floats` | Population z scores; constant vectors rejected. | `robust.zscore([1.0,2.0,3.0,4.0])` | `robust.zscore()` |

## ode

Differensial tenglamalarning sonli yechimlari; formulalar, chegaralar va barqarorlik SCIENCE.md da.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `ode.euler_poly(floats, float, float, int) -> floats` | Euler trajectory for y prime = polynomial(y), including initial value. | `ode.euler_poly([0.0,1.0],1.0,0.25,4)` | `ode.euler_poly()` |
| `ode.rk4_poly(floats, float, float, int) -> floats` | Fixed-step RK4 trajectory for autonomous polynomial ODE. | `ode.rk4_poly([0.0,1.0],1.0,0.25,4)` | `ode.rk4_poly()` |
| `ode.rk4_harmonic(float, float, float, float, int) -> floats` | RK4 harmonic oscillator y double-prime=-omega squared*y; interleaved y,v. | `ode.rk4_harmonic(1.0,0.0,2.0,0.1,2)` | `ode.rk4_harmonic()` |
| `ode.solve(string, floats, float, float, int, string) -> floats` | General coupled ODE system, fixed Euler/midpoint/Heun/RK4, time-major state output. | `ode.solve("y1; y0 neg",[1.0,0.0],0.0,1.0,4,"rk4")` | `ode.solve()` |
| `ode.adaptive(string, floats, float, float, int, floats) -> floats` | General adaptive RK4 step-doubling with absolute/relative tolerance. | `ode.adaptive("t",[0.0],0.0,1.0,4,[0.000001,0.000001])` | `ode.adaptive()` |
| `ode.stiff(string, floats, float, float, int, floats) -> floats` | Adaptive implicit Euler/Newton integration for stiff systems. | `ode.stiff("y0 -10 *",[1.0],0.0,1.0,4,[0.00001,0.00001])` | `ode.stiff()` |
| `ode.linear_bvp(floats, floats, floats, int) -> floats` | Constant-coefficient second-order linear Dirichlet BVP via central differences. | `ode.linear_bvp([0.0,0.0,2.0],[0.0,1.0],[0.0,1.0],4)` | `ode.linear_bvp()` |
| `ode.heat(floats, float, float, int) -> floats` | One-dimensional heat equation with fixed boundaries and stable explicit stencil. | `ode.heat([0.0,1.0,0.0],1.0,0.1,2)` | `ode.heat()` |
| `ode.shoot(string, floats, floats, floats, int, float) -> floats` | Two-state nonlinear Dirichlet BVP via bracketed RK4 shooting. | `ode.shoot("y1; 0",[0.0,1.0],[0.0,2.0],[0.0,4.0],4,0.0000001)` | `ode.shoot()` |
| `ode.wave(floats, floats, float, float, int) -> floats` | One-dimensional centered wave stencil with fixed endpoints. | `ode.wave([0.0,1.0,0.0],[0.0,0.0,0.0],0.5,1.0,2)` | `ode.wave()` |
| `ode.heat2d(floats, int, float, float, int) -> floats` | Two-dimensional rectangular heat stencil with fixed perimeter. | `ode.heat2d([0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0],3,0.1,0.1,2)` | `ode.heat2d()` |

## web

HTML matn, JSON string va URL komponenti uchun alohida kontekstga mos kodlash.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `web.html_escape(string) -> string` | Escape text for HTML text and quoted attributes. | `web.html_escape("<x>&")` | `web.html_escape()` |
| `web.json_quote(string) -> string` | Encode a complete JSON string literal (not HTML or script source). | `web.json_quote("a b")` | `web.json_quote()` |
| `web.url_encode(string) -> string` | Percent-encode one UTF-8 URL component. | `web.url_encode("a/b")` | `web.url_encode()` |

## ui

HTML kompozitsiyasi; element matnni escape qiladi, group/document faqat ishonchli markup qabul qiladi.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `ui.element(string, string, string) -> string` | Allowlisted HTML text element with escaped content and class tokens. | `ui.element("p","<example>","text")` | `ui.element()` |
| `ui.group(string, string, string) -> string` | Allowlisted HTML container wrapping trusted markup, not user input. | `ui.group("main",ui.element("p","Hello",""),"app")` | `ui.group()` |
| `ui.document(string, string, bool) -> string` | HTML document with local CSS and optional trusted local script; CSP meta. | `ui.document("App",ui.element("h1","Hello",""),false)` | `ui.document()` |

## array

Generic immutable massiv: aniq T, 0-asosli indeks, [start,end) slice. O'zgartirish yangi qiymat qaytaradi.

| Signature | Description | To'g'ri expression | Xato expression |
|---|---|---|---|
| `array.new::<T>(T...) -> array<T>` | Construct from zero or more elements | `array.new::<int>(1,2,3)` | `array.new::<int>(true)` |
| `array.len::<T>(array<T>) -> int` | Number of elements | `array.len::<int>(array.new::<int>(1,2,3))` | `array.len::<int>()` |
| `array.is_empty::<T>(array<T>) -> bool` | Empty test | `array.is_empty::<int>(array.new::<int>(1,2,3))` | `array.is_empty::<int>()` |
| `array.get::<T>(array<T>, int) -> T` | Value at valid index | `array.get::<int>(array.new::<int>(1,2,3),1)` | `array.get::<int>()` |
| `array.set::<T>(array<T>, int, T) -> array<T>` | Replace indexed element | `array.set::<int>(array.new::<int>(1,2,3),0,9)` | `array.set::<int>()` |
| `array.push::<T>(array<T>, T) -> array<T>` | Append element | `array.push::<int>(array.new::<int>(1,2,3),4)` | `array.push::<int>()` |
| `array.pop::<T>(array<T>) -> array<T>` | Remove last; error if empty | `array.pop::<int>(array.new::<int>(1,2,3))` | `array.pop::<int>()` |
| `array.remove::<T>(array<T>, int) -> array<T>` | Remove indexed element | `array.remove::<int>(array.new::<int>(1,2,3),1)` | `array.remove::<int>()` |
| `array.insert::<T>(array<T>, int, T) -> array<T>` | Insert before index, length permits append | `array.insert::<int>(array.new::<int>(1,2,3),1,5)` | `array.insert::<int>()` |
| `array.concat::<T>(array<T>, array<T>) -> array<T>` | Concatenate | `array.concat::<int>(array.new::<int>(1,2,3),array.new::<int>(8))` | `array.concat::<int>()` |
| `array.slice::<T>(array<T>, int, int) -> array<T>` | Half-open range, start <= end <= length | `array.slice::<int>(array.new::<int>(1,2,3),1,3)` | `array.slice::<int>()` |
| `array.reverse::<T>(array<T>) -> array<T>` | Reverse order | `array.reverse::<int>(array.new::<int>(1,2,3))` | `array.reverse::<int>()` |
| `array.contains::<T>(array<T>, T) -> bool` | Member equality | `array.contains::<int>(array.new::<int>(1,2,3),2)` | `array.contains::<int>()` |
| `array.index_of::<T>(array<T>, T) -> int` | First matching index, -1 if missing | `array.index_of::<int>(array.new::<int>(1,2,3),3)` | `array.index_of::<int>()` |
| `array.count::<T>(array<T>, T) -> int` | Matching elements | `array.count::<int>(array.new::<int>(1,2,3),2)` | `array.count::<int>()` |
| `array.repeat::<T>(T, int) -> array<T>` | Repeat element count in 0..4096 | `array.repeat::<int>(7,3)` | `array.repeat::<int>()` |
| `array.swap::<T>(array<T>, int, int) -> array<T>` | Swap two valid indices | `array.swap::<int>(array.new::<int>(1,2,3),0,2)` | `array.swap::<int>()` |
| `array.first::<T>(array<T>) -> T` | First element; error if empty | `array.first::<int>(array.new::<int>(1,2,3))` | `array.first::<int>()` |
| `array.last::<T>(array<T>) -> T` | Last element; error if empty | `array.last::<int>(array.new::<int>(1,2,3))` | `array.last::<int>()` |
| `array.clear::<T>(array<T>) -> array<T>` | Empty array of same element type | `array.clear::<int>(array.new::<int>(1,2,3))` | `array.clear::<int>()` |
| `array.dedup::<T>(array<T>) -> array<T>` | Remove consecutive equal elements | `array.dedup::<int>(array.new::<int>(1,1,2,2))` | `array.dedup::<int>()` |
