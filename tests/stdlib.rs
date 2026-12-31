use infinite::{check, run, run_ir, run_optimized};

fn example(expr: &str) -> String {
    let source = format!("fn main() {{ print({expr}); }}");
    check(&source).unwrap();
    let ast = run(&source).unwrap();
    assert_eq!(ast, run_ir(&source).unwrap(), "{expr}");
    assert_eq!(ast, run_optimized(&source).unwrap(), "{expr}");
    ast.trim_end().to_string()
}

#[test]
fn math_abs() {
    let actual: f64 = example("math.abs(-2.5)").parse().unwrap();
    let expected: f64 = 2.5;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_sqrt() {
    let actual: f64 = example("math.sqrt(9.0)").parse().unwrap();
    let expected: f64 = 3.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_cbrt() {
    let actual: f64 = example("math.cbrt(-8.0)").parse().unwrap();
    let expected: f64 = -2.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_exp() {
    let actual: f64 = example("math.exp(0.0)").parse().unwrap();
    let expected: f64 = 1.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_exp2() {
    let actual: f64 = example("math.exp2(3.0)").parse().unwrap();
    let expected: f64 = 8.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_expm1() {
    let actual: f64 = example("math.expm1(0.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_ln() {
    let actual: f64 = example("math.ln(1.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_log2() {
    let actual: f64 = example("math.log2(8.0)").parse().unwrap();
    let expected: f64 = 3.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_log10() {
    let actual: f64 = example("math.log10(100.0)").parse().unwrap();
    let expected: f64 = 2.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_log1p() {
    let actual: f64 = example("math.log1p(0.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_sin() {
    let actual: f64 = example("math.sin(0.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_cos() {
    let actual: f64 = example("math.cos(0.0)").parse().unwrap();
    let expected: f64 = 1.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_tan() {
    let actual: f64 = example("math.tan(0.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_asin() {
    let actual: f64 = example("math.asin(0.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_acos() {
    let actual: f64 = example("math.acos(1.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_atan() {
    let actual: f64 = example("math.atan(0.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_sinh() {
    let actual: f64 = example("math.sinh(0.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_cosh() {
    let actual: f64 = example("math.cosh(0.0)").parse().unwrap();
    let expected: f64 = 1.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_tanh() {
    let actual: f64 = example("math.tanh(0.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_asinh() {
    let actual: f64 = example("math.asinh(0.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_acosh() {
    let actual: f64 = example("math.acosh(1.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_atanh() {
    let actual: f64 = example("math.atanh(0.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_floor() {
    let actual: f64 = example("math.floor(-1.2)").parse().unwrap();
    let expected: f64 = -2.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_ceil() {
    let actual: f64 = example("math.ceil(-1.2)").parse().unwrap();
    let expected: f64 = -1.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_round() {
    let actual: f64 = example("math.round(2.5)").parse().unwrap();
    let expected: f64 = 3.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_trunc() {
    let actual: f64 = example("math.trunc(-2.9)").parse().unwrap();
    let expected: f64 = -2.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_fract() {
    let actual: f64 = example("math.fract(2.25)").parse().unwrap();
    let expected: f64 = 0.25;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_degrees() {
    let actual: f64 = example("math.degrees(0.0)").parse().unwrap();
    let expected: f64 = 0.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_radians() {
    let actual: f64 = example("math.radians(180.0)").parse().unwrap();
    let expected: f64 = std::f64::consts::PI;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_reciprocal() {
    let actual: f64 = example("math.reciprocal(4.0)").parse().unwrap();
    let expected: f64 = 0.25;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_sign() {
    let actual: f64 = example("math.sign(-4.0)").parse().unwrap();
    let expected: f64 = -1.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_pow() {
    let actual: f64 = example("math.pow(2.0, 3.0)").parse().unwrap();
    let expected: f64 = 8.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_log() {
    let actual: f64 = example("math.log(8.0, 2.0)").parse().unwrap();
    let expected: f64 = 3.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_atan2() {
    let actual: f64 = example("math.atan2(1.0, 1.0)").parse().unwrap();
    let expected: f64 = std::f64::consts::FRAC_PI_4;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_hypot() {
    let actual: f64 = example("math.hypot(3.0, 4.0)").parse().unwrap();
    let expected: f64 = 5.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_min() {
    let actual: f64 = example("math.min(2.0, -1.0)").parse().unwrap();
    let expected: f64 = -1.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_max() {
    let actual: f64 = example("math.max(2.0, -1.0)").parse().unwrap();
    let expected: f64 = 2.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_mod() {
    let actual: f64 = example("math.mod(-3.0, 5.0)").parse().unwrap();
    let expected: f64 = 2.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_copy_sign() {
    let actual: f64 = example("math.copy_sign(3.0, -1.0)").parse().unwrap();
    let expected: f64 = -3.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_pi() {
    let actual: f64 = example("math.pi()").parse().unwrap();
    let expected: f64 = std::f64::consts::PI;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_e() {
    let actual: f64 = example("math.e()").parse().unwrap();
    let expected: f64 = std::f64::consts::E;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_tau() {
    let actual: f64 = example("math.tau()").parse().unwrap();
    let expected: f64 = std::f64::consts::TAU;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_clamp() {
    let actual: f64 = example("math.clamp(8.0, 0.0, 5.0)").parse().unwrap();
    let expected: f64 = 5.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_lerp() {
    let actual: f64 = example("math.lerp(2.0, 6.0, 0.25)").parse().unwrap();
    let expected: f64 = 3.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_fma() {
    let actual: f64 = example("math.fma(2.0, 3.0, 4.0)").parse().unwrap();
    let expected: f64 = 10.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_approx() {
    assert_eq!(example("math.approx(1.0, 1.01, 0.02)"), "true");
}

#[test]
fn math_square() {
    let actual: f64 = example("math.square(5.0)").parse().unwrap();
    let expected: f64 = 25.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_cube() {
    let actual: f64 = example("math.cube(3.0)").parse().unwrap();
    let expected: f64 = 27.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_percent() {
    let actual: f64 = example("math.percent(200.0, 15.0)").parse().unwrap();
    let expected: f64 = 30.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_normalize() {
    let actual: f64 = example("math.normalize(5.0, 0.0, 10.0)").parse().unwrap();
    let expected: f64 = 0.5;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn math_smoothstep() {
    let actual: f64 = example("math.smoothstep(5.0, 0.0, 10.0)").parse().unwrap();
    let expected: f64 = 0.5;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn int_abs() {
    assert_eq!(example("int.abs(-12)"), "12");
}

#[test]
fn int_neg() {
    assert_eq!(example("int.neg(-4)"), "4");
}

#[test]
fn int_add() {
    assert_eq!(example("int.add(12, 5)"), "17");
}

#[test]
fn int_sub() {
    assert_eq!(example("int.sub(12, 5)"), "7");
}

#[test]
fn int_mul() {
    assert_eq!(example("int.mul(12, 5)"), "60");
}

#[test]
fn int_div() {
    assert_eq!(example("int.div(12, 5)"), "2");
}

#[test]
fn int_rem() {
    assert_eq!(example("int.rem(12, 5)"), "2");
}

#[test]
fn int_div_euclid() {
    assert_eq!(example("int.div_euclid(-12, 5)"), "-3");
}

#[test]
fn int_rem_euclid() {
    assert_eq!(example("int.rem_euclid(-12, 5)"), "3");
}

#[test]
fn int_min() {
    assert_eq!(example("int.min(4, 9)"), "4");
}

#[test]
fn int_max() {
    assert_eq!(example("int.max(4, 9)"), "9");
}

#[test]
fn int_pow() {
    assert_eq!(example("int.pow(3, 4)"), "81");
}

#[test]
fn int_gcd() {
    assert_eq!(example("int.gcd(48, 18)"), "6");
}

#[test]
fn int_lcm() {
    assert_eq!(example("int.lcm(12, 18)"), "36");
}

#[test]
fn int_factorial() {
    assert_eq!(example("int.factorial(10)"), "3628800");
}

#[test]
fn int_fibonacci() {
    assert_eq!(example("int.fibonacci(10)"), "55");
}

#[test]
fn int_binomial() {
    assert_eq!(example("int.binomial(10, 3)"), "120");
}

#[test]
fn int_is_prime() {
    assert_eq!(example("int.is_prime(104729)"), "true");
}

#[test]
fn int_is_even() {
    assert_eq!(example("int.is_even(10)"), "true");
}

#[test]
fn int_is_odd() {
    assert_eq!(example("int.is_odd(-3)"), "true");
}

#[test]
fn bits_and() {
    assert_eq!(example("bits.and(12, 10)"), "8");
}

#[test]
fn bits_or() {
    assert_eq!(example("bits.or(12, 10)"), "14");
}

#[test]
fn bits_xor() {
    assert_eq!(example("bits.xor(12, 10)"), "6");
}

#[test]
fn bits_not() {
    assert_eq!(example("bits.not(0)"), "-1");
}

#[test]
fn bits_count_ones() {
    assert_eq!(example("bits.count_ones(15)"), "4");
}

#[test]
fn bits_leading_zeros() {
    assert_eq!(example("bits.leading_zeros(1)"), "63");
}

#[test]
fn bits_trailing_zeros() {
    assert_eq!(example("bits.trailing_zeros(8)"), "3");
}

#[test]
fn bits_shl() {
    assert_eq!(example("bits.shl(3, 4)"), "48");
}

#[test]
fn bits_shr() {
    assert_eq!(example("bits.shr(48, 4)"), "3");
}

#[test]
fn convert_float() {
    let actual: f64 = example("convert.float(42)").parse().unwrap();
    let expected: f64 = 42.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn convert_int() {
    assert_eq!(example("convert.int(-3.9)"), "-3");
}

#[test]
fn convert_parse_int() {
    assert_eq!(example("convert.parse_int(\"42\")"), "42");
}

#[test]
fn convert_parse_float() {
    let actual: f64 = example("convert.parse_float(\"1.25\")").parse().unwrap();
    let expected: f64 = 1.25;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn convert_int_string() {
    assert_eq!(example("convert.int_string(42)"), "42");
}

#[test]
fn convert_float_string() {
    assert_eq!(example("convert.float_string(1.25)"), "1.25");
}

#[test]
fn list_len() {
    assert_eq!(example("list.len([1.0, 2.0])"), "2");
}

#[test]
fn list_get() {
    let actual: f64 = example("list.get([1.0, 2.0], 1)").parse().unwrap();
    let expected: f64 = 2.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn list_sum() {
    let actual: f64 = example("list.sum([1.0, 2.0, 3.0])").parse().unwrap();
    let expected: f64 = 6.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn list_product() {
    let actual: f64 = example("list.product([2.0, 3.0, 4.0])").parse().unwrap();
    let expected: f64 = 24.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn list_min() {
    let actual: f64 = example("list.min([3.0, -2.0, 5.0])").parse().unwrap();
    let expected: f64 = -2.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn list_max() {
    let actual: f64 = example("list.max([3.0, -2.0, 5.0])").parse().unwrap();
    let expected: f64 = 5.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn list_sort() {
    assert_eq!(example("list.sort([3.0, 1.0, 2.0])"), "[1, 2, 3]");
}

#[test]
fn list_reverse() {
    assert_eq!(example("list.reverse([1.0, 2.0])"), "[2, 1]");
}

#[test]
fn list_push() {
    assert_eq!(example("list.push([1.0], 2.0)"), "[1, 2]");
}

#[test]
fn list_concat() {
    assert_eq!(example("list.concat([1.0], [2.0])"), "[1, 2]");
}

#[test]
fn list_scale() {
    assert_eq!(example("list.scale([1.0, 2.0], 3.0)"), "[3, 6]");
}

#[test]
fn list_add() {
    assert_eq!(example("list.add([1.0, 2.0], [3.0, 4.0])"), "[4, 6]");
}

#[test]
fn list_sub() {
    assert_eq!(example("list.sub([3.0, 4.0], [1.0, 2.0])"), "[2, 2]");
}

#[test]
fn list_dot() {
    let actual: f64 = example("list.dot([1.0, 2.0], [3.0, 4.0])").parse().unwrap();
    let expected: f64 = 11.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn list_norm() {
    let actual: f64 = example("list.norm([3.0, 4.0])").parse().unwrap();
    let expected: f64 = 5.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn list_range() {
    assert_eq!(example("list.range(1.0, 4.0, 1.0)"), "[1, 2, 3]");
}

#[test]
fn stats_mean() {
    let actual: f64 = example("stats.mean([1.0, 2.0, 3.0])").parse().unwrap();
    let expected: f64 = 2.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_median() {
    let actual: f64 = example("stats.median([1.0, 4.0, 2.0, 3.0])")
        .parse()
        .unwrap();
    let expected: f64 = 2.5;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_quantile() {
    let actual: f64 = example("stats.quantile([1.0, 2.0, 3.0, 4.0], 0.25)")
        .parse()
        .unwrap();
    let expected: f64 = 1.75;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_variance() {
    let actual: f64 = example("stats.variance([1.0, 2.0, 3.0])").parse().unwrap();
    let expected: f64 = 0.6666666666666666;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_sample_variance() {
    let actual: f64 = example("stats.sample_variance([1.0, 2.0, 3.0])")
        .parse()
        .unwrap();
    let expected: f64 = 1.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_stddev() {
    let actual: f64 = example("stats.stddev([1.0, 2.0, 3.0])").parse().unwrap();
    let expected: f64 = 0.816496580927726;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_sample_stddev() {
    let actual: f64 = example("stats.sample_stddev([1.0, 2.0, 3.0])")
        .parse()
        .unwrap();
    let expected: f64 = 1.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_range() {
    let actual: f64 = example("stats.range([1.0, 5.0, 2.0])").parse().unwrap();
    let expected: f64 = 4.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_rms() {
    let actual: f64 = example("stats.rms([3.0, 4.0])").parse().unwrap();
    let expected: f64 = 3.5355339059327378;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_covariance() {
    let actual: f64 = example("stats.covariance([1.0, 2.0, 3.0], [2.0, 4.0, 6.0])")
        .parse()
        .unwrap();
    let expected: f64 = 1.3333333333333333;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_correlation() {
    let actual: f64 = example("stats.correlation([1.0, 2.0, 3.0], [2.0, 4.0, 6.0])")
        .parse()
        .unwrap();
    let expected: f64 = 1.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_weighted_mean() {
    let actual: f64 = example("stats.weighted_mean([10.0, 20.0], [1.0, 3.0])")
        .parse()
        .unwrap();
    let expected: f64 = 17.5;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_geometric_mean() {
    let actual: f64 = example("stats.geometric_mean([2.0, 8.0])").parse().unwrap();
    let expected: f64 = 4.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn stats_harmonic_mean() {
    let actual: f64 = example("stats.harmonic_mean([2.0, 6.0])").parse().unwrap();
    let expected: f64 = 3.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_circle_area() {
    let actual: f64 = example("geometry.circle_area(2.0)").parse().unwrap();
    let expected: f64 = 12.566370614359172;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_circle_perimeter() {
    let actual: f64 = example("geometry.circle_perimeter(2.0)").parse().unwrap();
    let expected: f64 = 12.566370614359172;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_rectangle_area() {
    let actual: f64 = example("geometry.rectangle_area(3.0, 4.0)")
        .parse()
        .unwrap();
    let expected: f64 = 12.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_rectangle_perimeter() {
    let actual: f64 = example("geometry.rectangle_perimeter(3.0, 4.0)")
        .parse()
        .unwrap();
    let expected: f64 = 14.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_triangle_area() {
    let actual: f64 = example("geometry.triangle_area(3.0, 4.0)").parse().unwrap();
    let expected: f64 = 6.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_sphere_volume() {
    let actual: f64 = example("geometry.sphere_volume(3.0)").parse().unwrap();
    let expected: f64 = 113.09733552923255;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_sphere_area() {
    let actual: f64 = example("geometry.sphere_area(2.0)").parse().unwrap();
    let expected: f64 = 50.26548245743669;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_cylinder_volume() {
    let actual: f64 = example("geometry.cylinder_volume(2.0, 3.0)")
        .parse()
        .unwrap();
    let expected: f64 = 37.69911184307752;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_cone_volume() {
    let actual: f64 = example("geometry.cone_volume(2.0, 3.0)").parse().unwrap();
    let expected: f64 = 12.566370614359172;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_box_volume() {
    let actual: f64 = example("geometry.box_volume(2.0, 3.0, 4.0)")
        .parse()
        .unwrap();
    let expected: f64 = 24.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_distance2() {
    let actual: f64 = example("geometry.distance2(0.0, 0.0, 3.0, 4.0)")
        .parse()
        .unwrap();
    let expected: f64 = 5.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn geometry_heron() {
    let actual: f64 = example("geometry.heron(3.0, 4.0, 5.0)").parse().unwrap();
    let expected: f64 = 6.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn finance_simple_interest() {
    let actual: f64 = example("finance.simple_interest(1000.0, 0.05, 2.0)")
        .parse()
        .unwrap();
    let expected: f64 = 100.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn finance_future_value() {
    let actual: f64 = example("finance.future_value(1000.0, 0.1, 2.0)")
        .parse()
        .unwrap();
    let expected: f64 = 1210.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn finance_present_value() {
    let actual: f64 = example("finance.present_value(1210.0, 0.1, 2.0)")
        .parse()
        .unwrap();
    let expected: f64 = 1000.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn finance_payment() {
    let actual: f64 = example("finance.payment(1200.0, 0.0, 12.0)")
        .parse()
        .unwrap();
    let expected: f64 = 100.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn finance_npv() {
    let actual: f64 = example("finance.npv(0.0, [-100.0, 50.0, 60.0])")
        .parse()
        .unwrap();
    let expected: f64 = 10.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn finance_return_rate() {
    let actual: f64 = example("finance.return_rate(100.0, 120.0)")
        .parse()
        .unwrap();
    let expected: f64 = 0.2;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn finance_percent_change() {
    let actual: f64 = example("finance.percent_change(100.0, 120.0)")
        .parse()
        .unwrap();
    let expected: f64 = 20.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn units_c_to_f() {
    let actual: f64 = example("units.c_to_f(0.0)").parse().unwrap();
    let expected: f64 = 32.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn units_f_to_c() {
    let actual: f64 = example("units.f_to_c(212.0)").parse().unwrap();
    let expected: f64 = 100.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn units_c_to_k() {
    let actual: f64 = example("units.c_to_k(0.0)").parse().unwrap();
    let expected: f64 = 273.15;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn units_km_to_miles() {
    let actual: f64 = example("units.km_to_miles(1.609344)").parse().unwrap();
    let expected: f64 = 1.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn units_miles_to_km() {
    let actual: f64 = example("units.miles_to_km(1.0)").parse().unwrap();
    let expected: f64 = 1.609344;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn units_kg_to_lb() {
    let actual: f64 = example("units.kg_to_lb(0.45359237)").parse().unwrap();
    let expected: f64 = 1.0;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn units_lb_to_kg() {
    let actual: f64 = example("units.lb_to_kg(1.0)").parse().unwrap();
    let expected: f64 = 0.45359237;
    assert!((actual - expected).abs() <= 1e-10 * (1.0_f64 + expected.abs()));
}

#[test]
fn text_len() {
    assert_eq!(example("text.len(\"salom 🌟\")"), "7");
}

#[test]
fn text_bytes() {
    assert_eq!(example("text.bytes(\"é\")"), "2");
}

#[test]
fn text_upper() {
    assert_eq!(example("text.upper(\"salom\")"), "SALOM");
}

#[test]
fn text_lower() {
    assert_eq!(example("text.lower(\"SALOM\")"), "salom");
}

#[test]
fn text_trim() {
    assert_eq!(example("text.trim(\"  salom  \")"), "salom");
}

#[test]
fn text_contains() {
    assert_eq!(example("text.contains(\"INFINITE\", \"FIN\")"), "true");
}

#[test]
fn text_starts_with() {
    assert_eq!(example("text.starts_with(\"INFINITE\", \"IN\")"), "true");
}

#[test]
fn text_ends_with() {
    assert_eq!(example("text.ends_with(\"INFINITE\", \"ITE\")"), "true");
}

#[test]
fn text_repeat() {
    assert_eq!(example("text.repeat(\"ab\", 3)"), "ababab");
}

#[test]
fn text_slice() {
    assert_eq!(example("text.slice(\"salom\", 1, 3)"), "al");
}

#[test]
fn text_replace() {
    assert_eq!(example("text.replace(\"a-b-a\", \"a\", \"x\")"), "x-b-x");
}

#[test]
fn text_reverse() {
    assert_eq!(example("text.reverse(\"abc\")"), "cba");
}

#[test]
fn registry_is_unique_and_covered() {
    let names: std::collections::HashSet<_> =
        infinite::stdlib::BUILTINS.iter().map(|b| b.name).collect();
    assert_eq!(names.len(), 405);
    assert_eq!(names.len(), infinite::stdlib::BUILTINS.len());
    let fixtures = [
        include_str!("fixtures/native_conformance.infy"),
        include_str!("fixtures/native_additional_ode.infy"),
    ];
    for name in names {
        assert!(
            fixtures
                .iter()
                .any(|fixture| fixture.contains(&format!("{name}("))),
            "missing native fixture: {name}"
        );
    }
}
