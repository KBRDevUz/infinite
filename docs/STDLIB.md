# Standard library — experimental

All functions are built in, no imports required. Use `inf builtins` for the current signatures. `int` is checked i64, `float` is finite binary64 (not exact decimal arithmetic), `floats` is an immutable vector of finite floats (max 4096). All angles are radians unless stated. Domain, bounds, overflow and non-finite outputs are runtime errors. Finance helpers are mathematical models, not currency accounting: no exact decimals, fees, taxes or financial advice. Examples are exercised in the integration suite.

## math

| Function | Signature | Description | Example |
|---|---|---|---|
| `math.abs` | `(float) -> float` | f64 abs; invalid/non-finite results error. | `math.abs(-2.5)` |
| `math.sqrt` | `(float) -> float` | f64 sqrt; invalid/non-finite results error. | `math.sqrt(9.0)` |
| `math.cbrt` | `(float) -> float` | f64 cbrt; invalid/non-finite results error. | `math.cbrt(-8.0)` |
| `math.exp` | `(float) -> float` | f64 exp; invalid/non-finite results error. | `math.exp(0.0)` |
| `math.exp2` | `(float) -> float` | f64 exp2; invalid/non-finite results error. | `math.exp2(3.0)` |
| `math.expm1` | `(float) -> float` | f64 expm1; invalid/non-finite results error. | `math.expm1(0.0)` |
| `math.ln` | `(float) -> float` | f64 ln; invalid/non-finite results error. | `math.ln(1.0)` |
| `math.log2` | `(float) -> float` | f64 log2; invalid/non-finite results error. | `math.log2(8.0)` |
| `math.log10` | `(float) -> float` | f64 log10; invalid/non-finite results error. | `math.log10(100.0)` |
| `math.log1p` | `(float) -> float` | f64 log1p; invalid/non-finite results error. | `math.log1p(0.0)` |
| `math.sin` | `(float) -> float` | f64 sin; invalid/non-finite results error. | `math.sin(0.0)` |
| `math.cos` | `(float) -> float` | f64 cos; invalid/non-finite results error. | `math.cos(0.0)` |
| `math.tan` | `(float) -> float` | f64 tan; invalid/non-finite results error. | `math.tan(0.0)` |
| `math.asin` | `(float) -> float` | f64 asin; invalid/non-finite results error. | `math.asin(0.0)` |
| `math.acos` | `(float) -> float` | f64 acos; invalid/non-finite results error. | `math.acos(1.0)` |
| `math.atan` | `(float) -> float` | f64 atan; invalid/non-finite results error. | `math.atan(0.0)` |
| `math.sinh` | `(float) -> float` | f64 sinh; invalid/non-finite results error. | `math.sinh(0.0)` |
| `math.cosh` | `(float) -> float` | f64 cosh; invalid/non-finite results error. | `math.cosh(0.0)` |
| `math.tanh` | `(float) -> float` | f64 tanh; invalid/non-finite results error. | `math.tanh(0.0)` |
| `math.asinh` | `(float) -> float` | f64 asinh; invalid/non-finite results error. | `math.asinh(0.0)` |
| `math.acosh` | `(float) -> float` | f64 acosh; invalid/non-finite results error. | `math.acosh(1.0)` |
| `math.atanh` | `(float) -> float` | f64 atanh; invalid/non-finite results error. | `math.atanh(0.0)` |
| `math.floor` | `(float) -> float` | f64 floor; invalid/non-finite results error. | `math.floor(-1.2)` |
| `math.ceil` | `(float) -> float` | f64 ceil; invalid/non-finite results error. | `math.ceil(-1.2)` |
| `math.round` | `(float) -> float` | f64 round; invalid/non-finite results error. | `math.round(2.5)` |
| `math.trunc` | `(float) -> float` | f64 trunc; invalid/non-finite results error. | `math.trunc(-2.9)` |
| `math.fract` | `(float) -> float` | f64 fract; invalid/non-finite results error. | `math.fract(2.25)` |
| `math.degrees` | `(float) -> float` | f64 degrees; invalid/non-finite results error. | `math.degrees(0.0)` |
| `math.radians` | `(float) -> float` | f64 radians; invalid/non-finite results error. | `math.radians(180.0)` |
| `math.reciprocal` | `(float) -> float` | f64 reciprocal; invalid/non-finite results error. | `math.reciprocal(4.0)` |
| `math.sign` | `(float) -> float` | f64 sign; invalid/non-finite results error. | `math.sign(-4.0)` |
| `math.pow` | `(float, float) -> float` | Two-argument pow. | `math.pow(2.0, 3.0)` |
| `math.log` | `(float, float) -> float` | Two-argument log. | `math.log(8.0, 2.0)` |
| `math.atan2` | `(float, float) -> float` | Two-argument atan2. | `math.atan2(1.0, 1.0)` |
| `math.hypot` | `(float, float) -> float` | Two-argument hypot. | `math.hypot(3.0, 4.0)` |
| `math.min` | `(float, float) -> float` | Two-argument min. | `math.min(2.0, -1.0)` |
| `math.max` | `(float, float) -> float` | Two-argument max. | `math.max(2.0, -1.0)` |
| `math.mod` | `(float, float) -> float` | Two-argument mod. | `math.mod(-3.0, 5.0)` |
| `math.copy_sign` | `(float, float) -> float` | Two-argument copy_sign. | `math.copy_sign(3.0, -1.0)` |
| `math.pi` | `() -> float` | π constant. | `math.pi()` |
| `math.e` | `() -> float` | Euler constant. | `math.e()` |
| `math.tau` | `() -> float` | 2π. | `math.tau()` |
| `math.clamp` | `(float, float, float) -> float` | Clamp value to ordered bounds. | `math.clamp(8.0, 0.0, 5.0)` |
| `math.lerp` | `(float, float, float) -> float` | Linear interpolation (allows extrapolation). | `math.lerp(2.0, 6.0, 0.25)` |
| `math.fma` | `(float, float, float) -> float` | Fused multiply-add. | `math.fma(2.0, 3.0, 4.0)` |
| `math.approx` | `(float, float, float) -> bool` | Absolute tolerance comparison. | `math.approx(1.0, 1.01, 0.02)` |
| `math.square` | `(float) -> float` | Square. | `math.square(5.0)` |
| `math.cube` | `(float) -> float` | Cube. | `math.cube(3.0)` |
| `math.percent` | `(float, float) -> float` | Percentage of value. | `math.percent(200.0, 15.0)` |
| `math.normalize` | `(float, float, float) -> float` | Map input from range to normalized coordinate. | `math.normalize(5.0, 0.0, 10.0)` |
| `math.smoothstep` | `(float, float, float) -> float` | Cubic interpolation with clamped coordinate. | `math.smoothstep(5.0, 0.0, 10.0)` |

## int

| Function | Signature | Description | Example |
|---|---|---|---|
| `int.abs` | `(int) -> int` | Checked integer operation. | `int.abs(-12)` |
| `int.neg` | `(int) -> int` | Checked integer operation. | `int.neg(-4)` |
| `int.add` | `(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.add(12, 5)` |
| `int.sub` | `(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.sub(12, 5)` |
| `int.mul` | `(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.mul(12, 5)` |
| `int.div` | `(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.div(12, 5)` |
| `int.rem` | `(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.rem(12, 5)` |
| `int.div_euclid` | `(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.div_euclid(-12, 5)` |
| `int.rem_euclid` | `(int, int) -> int` | Checked integer operation; overflow/zero divisor errors. | `int.rem_euclid(-12, 5)` |
| `int.min` | `(int, int) -> int` | Integer minimum. | `int.min(4, 9)` |
| `int.max` | `(int, int) -> int` | Integer maximum. | `int.max(4, 9)` |
| `int.pow` | `(int, int) -> int` | Checked nonnegative integer power. | `int.pow(3, 4)` |
| `int.gcd` | `(int, int) -> int` | Greatest common divisor. | `int.gcd(48, 18)` |
| `int.lcm` | `(int, int) -> int` | Least common multiple. | `int.lcm(12, 18)` |
| `int.factorial` | `(int) -> int` | Checked factorial, 0..20. | `int.factorial(10)` |
| `int.fibonacci` | `(int) -> int` | Checked Fibonacci, 0..92. | `int.fibonacci(10)` |
| `int.binomial` | `(int, int) -> int` | Checked combination count; n at most 10000. | `int.binomial(10, 3)` |
| `int.is_prime` | `(int) -> bool` | Deterministic primality test for nonnegative i64. | `int.is_prime(104729)` |
| `int.is_even` | `(int) -> bool` | Parity. | `int.is_even(10)` |
| `int.is_odd` | `(int) -> bool` | Parity. | `int.is_odd(-3)` |

## bits

| Function | Signature | Description | Example |
|---|---|---|---|
| `bits.and` | `(int, int) -> int` | Bitwise signed 64-bit. | `bits.and(12, 10)` |
| `bits.or` | `(int, int) -> int` | Bitwise signed 64-bit. | `bits.or(12, 10)` |
| `bits.xor` | `(int, int) -> int` | Bitwise signed 64-bit. | `bits.xor(12, 10)` |
| `bits.not` | `(int) -> int` | Bitwise complement. | `bits.not(0)` |
| `bits.count_ones` | `(int) -> int` | Count bits. | `bits.count_ones(15)` |
| `bits.leading_zeros` | `(int) -> int` | Count bits. | `bits.leading_zeros(1)` |
| `bits.trailing_zeros` | `(int) -> int` | Count bits. | `bits.trailing_zeros(8)` |
| `bits.shl` | `(int, int) -> int` | Bitwise left shift; shift 0..63 (bits may be discarded). | `bits.shl(3, 4)` |
| `bits.shr` | `(int, int) -> int` | Arithmetic right shift; shift 0..63. | `bits.shr(48, 4)` |

## convert

| Function | Signature | Description | Example |
|---|---|---|---|
| `convert.float` | `(int) -> float` | Convert i64 to f64 (large integers may round). | `convert.float(42)` |
| `convert.int` | `(float) -> int` | Truncate f64 to i64 with range check. | `convert.int(-3.9)` |
| `convert.parse_int` | `(string) -> int` | Parse signed decimal integer. | `convert.parse_int("42")` |
| `convert.parse_float` | `(string) -> float` | Parse finite float. | `convert.parse_float("1.25")` |
| `convert.int_string` | `(int) -> string` | Format integer. | `convert.int_string(42)` |
| `convert.float_string` | `(float) -> string` | Format float. | `convert.float_string(1.25)` |

## list

| Function | Signature | Description | Example |
|---|---|---|---|
| `list.len` | `(floats) -> int` | Vector length. | `list.len([1.0, 2.0])` |
| `list.get` | `(floats, int) -> float` | Get zero-based element. | `list.get([1.0, 2.0], 1)` |
| `list.sum` | `(floats) -> float` | Compensated sum. | `list.sum([1.0, 2.0, 3.0])` |
| `list.product` | `(floats) -> float` | Product (empty = 1). | `list.product([2.0, 3.0, 4.0])` |
| `list.min` | `(floats) -> float` | Minimum, error on empty. | `list.min([3.0, -2.0, 5.0])` |
| `list.max` | `(floats) -> float` | Maximum, error on empty. | `list.max([3.0, -2.0, 5.0])` |
| `list.sort` | `(floats) -> floats` | Sorted copy. | `list.sort([3.0, 1.0, 2.0])` |
| `list.reverse` | `(floats) -> floats` | Reversed copy. | `list.reverse([1.0, 2.0])` |
| `list.push` | `(floats, float) -> floats` | Append to copy. | `list.push([1.0], 2.0)` |
| `list.concat` | `(floats, floats) -> floats` | Concatenate copies. | `list.concat([1.0], [2.0])` |
| `list.scale` | `(floats, float) -> floats` | Scale each element. | `list.scale([1.0, 2.0], 3.0)` |
| `list.add` | `(floats, floats) -> floats` | Element-wise addition. | `list.add([1.0, 2.0], [3.0, 4.0])` |
| `list.sub` | `(floats, floats) -> floats` | Element-wise subtraction. | `list.sub([3.0, 4.0], [1.0, 2.0])` |
| `list.dot` | `(floats, floats) -> float` | Dot product. | `list.dot([1.0, 2.0], [3.0, 4.0])` |
| `list.norm` | `(floats) -> float` | Euclidean norm. | `list.norm([3.0, 4.0])` |
| `list.range` | `(float, float, float) -> floats` | Half-open floating range; nonzero step, capped 4096. | `list.range(1.0, 4.0, 1.0)` |

## stats

| Function | Signature | Description | Example |
|---|---|---|---|
| `stats.mean` | `(floats) -> float` | Arithmetic mean. | `stats.mean([1.0, 2.0, 3.0])` |
| `stats.median` | `(floats) -> float` | Median. | `stats.median([1.0, 4.0, 2.0, 3.0])` |
| `stats.quantile` | `(floats, float) -> float` | Linear interpolated quantile q in [0,1]. | `stats.quantile([1.0, 2.0, 3.0, 4.0], 0.25)` |
| `stats.variance` | `(floats) -> float` | Population variance. | `stats.variance([1.0, 2.0, 3.0])` |
| `stats.sample_variance` | `(floats) -> float` | Sample variance. | `stats.sample_variance([1.0, 2.0, 3.0])` |
| `stats.stddev` | `(floats) -> float` | Population standard deviation. | `stats.stddev([1.0, 2.0, 3.0])` |
| `stats.sample_stddev` | `(floats) -> float` | Sample standard deviation. | `stats.sample_stddev([1.0, 2.0, 3.0])` |
| `stats.range` | `(floats) -> float` | Max minus min. | `stats.range([1.0, 5.0, 2.0])` |
| `stats.rms` | `(floats) -> float` | Root mean square. | `stats.rms([3.0, 4.0])` |
| `stats.covariance` | `(floats, floats) -> float` | Population covariance. | `stats.covariance([1.0, 2.0, 3.0], [2.0, 4.0, 6.0])` |
| `stats.correlation` | `(floats, floats) -> float` | Pearson correlation; nonzero variances. | `stats.correlation([1.0, 2.0, 3.0], [2.0, 4.0, 6.0])` |
| `stats.weighted_mean` | `(floats, floats) -> float` | Nonnegative weighted mean (positive total weight). | `stats.weighted_mean([10.0, 20.0], [1.0, 3.0])` |
| `stats.geometric_mean` | `(floats) -> float` | Geometric mean for positive values. | `stats.geometric_mean([2.0, 8.0])` |
| `stats.harmonic_mean` | `(floats) -> float` | Harmonic mean for positive values. | `stats.harmonic_mean([2.0, 6.0])` |

## geometry

| Function | Signature | Description | Example |
|---|---|---|---|
| `geometry.circle_area` | `(float) -> float` | Circle area; radius ≥ 0. | `geometry.circle_area(2.0)` |
| `geometry.circle_perimeter` | `(float) -> float` | Circle circumference. | `geometry.circle_perimeter(2.0)` |
| `geometry.rectangle_area` | `(float, float) -> float` | Rectangle area. | `geometry.rectangle_area(3.0, 4.0)` |
| `geometry.rectangle_perimeter` | `(float, float) -> float` | Rectangle perimeter. | `geometry.rectangle_perimeter(3.0, 4.0)` |
| `geometry.triangle_area` | `(float, float) -> float` | Triangle area from base/height. | `geometry.triangle_area(3.0, 4.0)` |
| `geometry.sphere_volume` | `(float) -> float` | Sphere volume. | `geometry.sphere_volume(3.0)` |
| `geometry.sphere_area` | `(float) -> float` | Sphere surface area. | `geometry.sphere_area(2.0)` |
| `geometry.cylinder_volume` | `(float, float) -> float` | Cylinder volume. | `geometry.cylinder_volume(2.0, 3.0)` |
| `geometry.cone_volume` | `(float, float) -> float` | Cone volume. | `geometry.cone_volume(2.0, 3.0)` |
| `geometry.box_volume` | `(float, float, float) -> float` | Rectangular prism volume. | `geometry.box_volume(2.0, 3.0, 4.0)` |
| `geometry.distance2` | `(float, float, float, float) -> float` | 2D point distance. | `geometry.distance2(0.0, 0.0, 3.0, 4.0)` |
| `geometry.heron` | `(float, float, float) -> float` | Triangle area from valid sides. | `geometry.heron(3.0, 4.0, 5.0)` |

## finance

| Function | Signature | Description | Example |
|---|---|---|---|
| `finance.simple_interest` | `(float, float, float) -> float` | Interest principal × decimal rate × periods. | `finance.simple_interest(1000.0, 0.05, 2.0)` |
| `finance.future_value` | `(float, float, float) -> float` | Compound future value, decimal per-period rate. | `finance.future_value(1000.0, 0.1, 2.0)` |
| `finance.present_value` | `(float, float, float) -> float` | Discounted present value. | `finance.present_value(1210.0, 0.1, 2.0)` |
| `finance.payment` | `(float, float, float) -> float` | Fixed-period payment, rate decimal; positive whole periods. | `finance.payment(1200.0, 0.0, 12.0)` |
| `finance.npv` | `(float, floats) -> float` | NPV with first cash flow at time zero. | `finance.npv(0.0, [-100.0, 50.0, 60.0])` |
| `finance.return_rate` | `(float, float) -> float` | Simple fractional return. | `finance.return_rate(100.0, 120.0)` |
| `finance.percent_change` | `(float, float) -> float` | Percentage change. | `finance.percent_change(100.0, 120.0)` |

## units

| Function | Signature | Description | Example |
|---|---|---|---|
| `units.c_to_f` | `(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.c_to_f(0.0)` |
| `units.f_to_c` | `(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.f_to_c(212.0)` |
| `units.c_to_k` | `(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.c_to_k(0.0)` |
| `units.km_to_miles` | `(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.km_to_miles(1.609344)` |
| `units.miles_to_km` | `(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.miles_to_km(1.0)` |
| `units.kg_to_lb` | `(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.kg_to_lb(0.45359237)` |
| `units.lb_to_kg` | `(float) -> float` | Unit conversion; temperature conversions are algebraic. | `units.lb_to_kg(1.0)` |

## text

| Function | Signature | Description | Example |
|---|---|---|---|
| `text.len` | `(string) -> int` | Unicode scalar count (not grapheme count). | `text.len("salom 🌟")` |
| `text.bytes` | `(string) -> int` | UTF-8 byte count. | `text.bytes("é")` |
| `text.upper` | `(string) -> string` | Unicode uppercase. | `text.upper("salom")` |
| `text.lower` | `(string) -> string` | Unicode lowercase. | `text.lower("SALOM")` |
| `text.trim` | `(string) -> string` | Trim whitespace. | `text.trim("  salom  ")` |
| `text.contains` | `(string, string) -> bool` | Substring presence. | `text.contains("INFINITE", "FIN")` |
| `text.starts_with` | `(string, string) -> bool` | Prefix test. | `text.starts_with("INFINITE", "IN")` |
| `text.ends_with` | `(string, string) -> bool` | Suffix test. | `text.ends_with("INFINITE", "ITE")` |
| `text.repeat` | `(string, int) -> string` | Repeat text with size check. | `text.repeat("ab", 3)` |
| `text.slice` | `(string, int, int) -> string` | Half-open Unicode scalar slice. | `text.slice("salom", 1, 3)` |
| `text.replace` | `(string, string, string) -> string` | Replace nonempty needle with size check. | `text.replace("a-b-a", "a", "x")` |
| `text.reverse` | `(string) -> string` | Reverse Unicode scalars. | `text.reverse("abc")` |

