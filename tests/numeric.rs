use infinite::{check, run, run_ir, run_optimized};

fn example(expr: &str) -> String {
    let source = format!("fn main(){{print({expr});}}");
    check(&source).unwrap();
    let ast = run(&source).unwrap();
    assert_eq!(ast, run_ir(&source).unwrap(), "{expr}");
    assert_eq!(ast, run_optimized(&source).unwrap(), "{expr}");
    ast.trim_end().into()
}

#[test]
fn bigint_parse() {
    assert_eq!(
        example("bigint.parse(\"123456789012345678901234567890\")"),
        "123456789012345678901234567890"
    );
}

#[test]
fn bigint_from_int() {
    assert_eq!(example("bigint.from_int(-42)"), "-42");
}

#[test]
fn bigint_to_int() {
    assert_eq!(
        example("bigint.to_int(bigint.parse(\"9223372036854775807\"))"),
        "9223372036854775807"
    );
}

#[test]
fn bigint_to_string() {
    assert_eq!(
        example("bigint.to_string(bigint.parse(\"-1000\"))"),
        "-1000"
    );
}

#[test]
fn bigint_abs() {
    assert_eq!(example("bigint.abs(bigint.parse(\"-99\"))"), "99");
}

#[test]
fn bigint_neg() {
    assert_eq!(example("bigint.neg(bigint.parse(\"-99\"))"), "99");
}

#[test]
fn bigint_add() {
    assert_eq!(
        example("bigint.add(bigint.parse(\"999999999999999999999\"), bigint.parse(\"1\"))"),
        "1000000000000000000000"
    );
}

#[test]
fn bigint_sub() {
    assert_eq!(
        example("bigint.sub(bigint.parse(\"1000000000000000000000\"), bigint.parse(\"1\"))"),
        "999999999999999999999"
    );
}

#[test]
fn bigint_mul() {
    assert_eq!(example("bigint.mul(bigint.parse(\"100000000000000000000\"), bigint.parse(\"100000000000000000000\"))"), "10000000000000000000000000000000000000000");
}

#[test]
fn bigint_gcd() {
    assert_eq!(
        example("bigint.gcd(bigint.parse(\"12345678901234567890\"), bigint.parse(\"90\"))"),
        "90"
    );
}

#[test]
fn bigint_div() {
    assert_eq!(
        example("bigint.div(bigint.parse(\"-100000000000000000000\"), bigint.parse(\"3\"))"),
        "-33333333333333333333"
    );
}

#[test]
fn bigint_rem() {
    assert_eq!(
        example("bigint.rem(bigint.parse(\"-100000000000000000000\"), bigint.parse(\"3\"))"),
        "-1"
    );
}

#[test]
fn bigint_lcm() {
    assert_eq!(
        example("bigint.lcm(bigint.parse(\"12\"), bigint.parse(\"18\"))"),
        "36"
    );
}

#[test]
fn bigint_pow() {
    assert_eq!(
        example("bigint.pow(bigint.parse(\"2\"), 100)"),
        "1267650600228229401496703205376"
    );
}

#[test]
fn bigint_digits() {
    assert_eq!(
        example("bigint.digits(bigint.parse(\"123456789012345678901234567890\"))"),
        "30"
    );
}

#[test]
fn bigint_sign() {
    assert_eq!(example("bigint.sign(bigint.parse(\"-100\"))"), "-1");
}

#[test]
fn bigint_is_zero() {
    assert_eq!(example("bigint.is_zero(bigint.parse(\"-000\"))"), "true");
}

#[test]
fn bigint_is_even() {
    assert_eq!(
        example("bigint.is_even(bigint.parse(\"12345678901234567890\"))"),
        "true"
    );
}

#[test]
fn bigint_cmp() {
    assert_eq!(
        example("bigint.cmp(bigint.parse(\"-3\"), bigint.parse(\"-2\"))"),
        "-1"
    );
}

#[test]
fn bigint_min() {
    assert_eq!(
        example("bigint.min(bigint.parse(\"-3\"), bigint.parse(\"1\"))"),
        "-3"
    );
}

#[test]
fn bigint_max() {
    assert_eq!(
        example("bigint.max(bigint.parse(\"-3\"), bigint.parse(\"1\"))"),
        "1"
    );
}

#[test]
fn bigint_factorial() {
    assert_eq!(
        example("bigint.factorial(30)"),
        "265252859812191058636308480000000"
    );
}

#[test]
fn bigint_binomial() {
    assert_eq!(
        example("bigint.binomial(100, 50)"),
        "100891344545564193334812497256"
    );
}

#[test]
fn decimal_parse() {
    assert_eq!(example("decimal.parse(\"00012.34000\")"), "12.34");
}

#[test]
fn decimal_from_int() {
    assert_eq!(example("decimal.from_int(-123)"), "-123");
}

#[test]
fn decimal_from_bigint() {
    assert_eq!(
        example("decimal.from_bigint(bigint.parse(\"123456789012345678901234567890\"))"),
        "123456789012345678901234567890"
    );
}

#[test]
fn decimal_to_string() {
    assert_eq!(
        example("decimal.to_string(decimal.parse(\"-0.00100\"))"),
        "-0.001"
    );
}

#[test]
fn decimal_abs() {
    assert_eq!(example("decimal.abs(decimal.parse(\"-1.25\"))"), "1.25");
}

#[test]
fn decimal_neg() {
    assert_eq!(example("decimal.neg(decimal.parse(\"1.25\"))"), "-1.25");
}

#[test]
fn decimal_add() {
    assert_eq!(
        example("decimal.add(decimal.parse(\"0.1\"), decimal.parse(\"0.2\"))"),
        "0.3"
    );
}

#[test]
fn decimal_sub() {
    assert_eq!(example("decimal.sub(decimal.parse(\"100000000000000000000.00001\"), decimal.parse(\"0.00002\"))"), "99999999999999999999.99999");
}

#[test]
fn decimal_mul() {
    assert_eq!(
        example("decimal.mul(decimal.parse(\"12.345\"), decimal.parse(\"2.5\"))"),
        "30.8625"
    );
}

#[test]
fn decimal_div() {
    assert_eq!(
        example("decimal.div(decimal.parse(\"1\"), decimal.parse(\"3\"), 12)"),
        "0.333333333333"
    );
}

#[test]
fn decimal_round() {
    assert_eq!(
        example("decimal.round(decimal.parse(\"2.345\"), 2)"),
        "2.34"
    );
}

#[test]
fn decimal_scale() {
    assert_eq!(example("decimal.scale(decimal.parse(\"1.2300\"))"), "2");
}

#[test]
fn decimal_trunc() {
    assert_eq!(example("decimal.trunc(decimal.parse(\"-12.99\"))"), "-12");
}

#[test]
fn decimal_is_zero() {
    assert_eq!(
        example("decimal.is_zero(decimal.parse(\"-0.000\"))"),
        "true"
    );
}

#[test]
fn decimal_cmp() {
    assert_eq!(
        example("decimal.cmp(decimal.parse(\"0.09\"), decimal.parse(\"0.1\"))"),
        "-1"
    );
}

#[test]
fn decimal_sign() {
    assert_eq!(example("decimal.sign(decimal.parse(\"-0.2\"))"), "-1");
}

#[test]
fn decimal_min() {
    assert_eq!(
        example("decimal.min(decimal.parse(\"0.09\"), decimal.parse(\"0.1\"))"),
        "0.09"
    );
}

#[test]
fn decimal_max() {
    assert_eq!(
        example("decimal.max(decimal.parse(\"0.09\"), decimal.parse(\"0.1\"))"),
        "0.1"
    );
}

#[test]
fn matrix_new() {
    assert_eq!(
        example("matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0])"),
        "[[1, 2], [3, 4]]"
    );
}

#[test]
fn matrix_zeros() {
    assert_eq!(example("matrix.zeros(2, 3)"), "[[0, 0, 0], [0, 0, 0]]");
}

#[test]
fn matrix_identity() {
    assert_eq!(example("matrix.identity(2)"), "[[1, 0], [0, 1]]");
}

#[test]
fn matrix_diagonal() {
    assert_eq!(example("matrix.diagonal([2.0, 3.0])"), "[[2, 0], [0, 3]]");
}

#[test]
fn matrix_rows() {
    assert_eq!(
        example("matrix.rows(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))"),
        "2"
    );
}

#[test]
fn matrix_cols() {
    assert_eq!(
        example("matrix.cols(matrix.new(1, 3, [1.0, 2.0, 3.0]))"),
        "3"
    );
}

#[test]
fn matrix_get() {
    assert_eq!(
        example("matrix.get(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), 1, 0)"),
        "3"
    );
}

#[test]
fn matrix_set() {
    assert_eq!(
        example("matrix.set(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), 0, 1, 8.0)"),
        "[[1, 8], [3, 4]]"
    );
}

#[test]
fn matrix_transpose() {
    assert_eq!(
        example("matrix.transpose(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))"),
        "[[1, 3], [2, 4]]"
    );
}

#[test]
fn matrix_add() {
    assert_eq!(example("matrix.add(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]))"), "[[3, 2], [3, 6]]");
}

#[test]
fn matrix_sub() {
    assert_eq!(example("matrix.sub(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]))"), "[[-1, 2], [3, 2]]");
}

#[test]
fn matrix_mul() {
    assert_eq!(example("matrix.mul(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]))"), "[[2, 4], [6, 8]]");
}

#[test]
fn matrix_hadamard() {
    assert_eq!(example("matrix.hadamard(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]))"), "[[2, 0], [0, 8]]");
}

#[test]
fn matrix_scale() {
    assert_eq!(
        example("matrix.scale(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), 2.0)"),
        "[[2, 4], [6, 8]]"
    );
}

#[test]
fn matrix_mul_vector() {
    assert_eq!(
        example("matrix.mul_vector(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), [1.0, 2.0])"),
        "[5, 11]"
    );
}

#[test]
fn matrix_trace() {
    assert_eq!(
        example("matrix.trace(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))"),
        "5"
    );
}

#[test]
fn matrix_norm() {
    assert_eq!(example("matrix.norm(matrix.new(1, 2, [3.0, 4.0]))"), "5");
}

#[test]
fn matrix_sum() {
    assert_eq!(
        example("matrix.sum(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))"),
        "10"
    );
}

#[test]
fn matrix_mean() {
    assert_eq!(
        example("matrix.mean(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))"),
        "2.5"
    );
}

#[test]
fn matrix_det() {
    assert_eq!(
        example("matrix.det(matrix.new(2, 2, [2.0, 0.0, 0.0, 3.0]))"),
        "6"
    );
}

#[test]
fn matrix_solve() {
    assert_eq!(
        example(
            "matrix.solve(matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]), matrix.new(2, 1, [4.0, 6.0]))"
        ),
        "[[2], [3]]"
    );
}

#[test]
fn matrix_inverse() {
    assert_eq!(
        example("matrix.inverse(matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]))"),
        "[[0.5, 0], [0, 0.5]]"
    );
}

#[test]
fn matrix_rank() {
    assert_eq!(
        example("matrix.rank(matrix.new(2, 2, [1.0, 2.0, 2.0, 4.0]), 0.0000001)"),
        "1"
    );
}

#[test]
fn matrix_pow() {
    assert_eq!(
        example("matrix.pow(matrix.new(2, 2, [2.0, 0.0, 0.0, 2.0]), 3)"),
        "[[8, 0], [0, 8]]"
    );
}

#[test]
fn matrix_flatten() {
    assert_eq!(
        example("matrix.flatten(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]))"),
        "[1, 2, 3, 4]"
    );
}

#[test]
fn matrix_row() {
    assert_eq!(
        example("matrix.row(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), 1)"),
        "[3, 4]"
    );
}

#[test]
fn matrix_col() {
    assert_eq!(
        example("matrix.col(matrix.new(2, 2, [1.0, 2.0, 3.0, 4.0]), 0)"),
        "[1, 3]"
    );
}

use infinite::numeric::{bigint::BigInt, decimal::Decimal, matrix::Matrix};

#[test]
fn bigint_i128_oracle() {
    // Deterministic signed multi-limb inputs, independent i128 arithmetic oracle.
    let mut seed = 7u64;
    for _ in 0..400 {
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let a = i128::from(seed as i64);
        seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1);
        let b = i128::from(seed as i64);
        let x = BigInt::parse(&a.to_string()).unwrap();
        let y = BigInt::parse(&b.to_string()).unwrap();
        assert_eq!(x.add(&y).unwrap().to_string(), (a + b).to_string());
        assert_eq!(x.sub(&y).unwrap().to_string(), (a - b).to_string());
        assert_eq!(x.mul(&y).unwrap().to_string(), (a * b).to_string());
        assert_eq!(x.cmp(&y), a.cmp(&b));
        if b != 0 {
            let (q, r) = x.div_rem(&y).unwrap();
            assert_eq!(q.to_string(), (a / b).to_string());
            assert_eq!(r.to_string(), (a % b).to_string());
        }
    }
}

#[test]
fn bigint_long_division_identity() {
    let a = BigInt::parse(&"9876543210123456789".repeat(100)).unwrap();
    let b = BigInt::parse(&"1234567890".repeat(85)).unwrap();
    let (q, r) = a.div_rem(&b).unwrap();
    assert!(r >= BigInt::zero() && r < b);
    assert_eq!(q.mul(&b).unwrap().add(&r).unwrap(), a);
    let (q2, r2) = a.neg().div_rem(&b).unwrap();
    assert_eq!(q2, q.neg());
    assert_eq!(r2, r.neg());
}

#[test]
fn bigint_resource_limits_and_minimum() {
    let max = BigInt::parse(&"9".repeat(16384)).unwrap();
    assert_eq!(max.digits(), 16384);
    assert!(max.add(&BigInt::one()).is_err());
    assert!(max.mul(&BigInt::from_i64(2)).is_err());
    assert!(BigInt::parse(&"1".repeat(16385)).is_err());
    assert!(BigInt::one().pow(4097).is_err());
    assert_eq!(BigInt::from_i64(i64::MIN).to_i64().unwrap(), i64::MIN);
    assert!(BigInt::one().div_rem(&BigInt::zero()).is_err());
    for invalid in ["", "-", "+", "1_2", "1e2", " 12", "12.0", "1٢"] {
        assert!(BigInt::parse(invalid).is_err(), "{invalid}");
    }
}

#[test]
fn decimal_rounding_ties_even_both_signs() {
    for (input, expected) in [
        ("2.345", "2.34"),
        ("2.355", "2.36"),
        ("-2.345", "-2.34"),
        ("-2.355", "-2.36"),
        ("0.005", "0"),
        ("-0.005", "0"),
        ("0.015", "0.02"),
        ("-0.015", "-0.02"),
    ] {
        assert_eq!(
            Decimal::parse(input).unwrap().round(2).unwrap().to_string(),
            expected
        );
    }
    let a = Decimal::parse("0.01").unwrap();
    let b = Decimal::parse("2").unwrap();
    assert_eq!(a.div(&b, 3).unwrap().to_string(), "0.005");
    assert!(a.div(&Decimal::parse("0").unwrap(), 10).is_err());
    assert!(a.round(4097).is_err());
    assert!(Decimal::parse(&format!("0.{}", "0".repeat(4097))).is_err());
}

#[test]
fn decimal_fixed_scale_oracle() {
    // Compare exact arithmetic against scaled integer cents.
    for a in -30i64..30 {
        for b in -30i64..30 {
            let x = Decimal::parse(&format!("{a}.125")).unwrap_or_else(|_| panic!("{a}"));
            let y = Decimal::parse(&format!("{b}.250")).unwrap_or_else(|_| panic!("{b}"));
            // Negative whole values include a negative fractional magnitude.
            let xi = a * 1000 + if a < 0 { -125 } else { 125 };
            let yi = b * 1000 + if b < 0 { -250 } else { 250 };
            let coefficient = Decimal::parse(&format!(
                "{}{}.{:03}",
                if xi + yi < 0 { "-" } else { "" },
                (xi + yi).abs() / 1000,
                (xi + yi).abs() % 1000
            ))
            .unwrap();
            assert_eq!(x.add(&y).unwrap(), coefficient);
            assert_eq!(x.cmp(&y), xi.cmp(&yi));
        }
    }
}

#[test]
fn first_class_numeric_values_and_operators() {
    let source = r#"
        fn square(n: bigint)->bigint{return n*n;}
        fn total(a:decimal,b:decimal)->decimal{return a+b;}
        fn main(){
            let n:bigint=bigint.parse("99999999999999999999");
            print(square(n));
            print(n>bigint.from_int(1));
            print(-bigint.from_int(5));
            print(total(decimal.parse("0.1"),decimal.parse("0.2")));
            print(decimal.parse("1.0")==decimal.parse("1.000"));
            print(decimal.parse("-0.1")<decimal.parse("0"));
            let m:matrix=matrix.identity(2);
            print(m*m+m);
            print(-m);
        }
    "#;
    let expected="9999999999999999999800000000000000000001\ntrue\n-5\n0.3\ntrue\ntrue\n[[2, 0], [0, 2]]\n[[-1, -0], [-0, -1]]\n";
    assert_eq!(run(source).unwrap(), expected);
    assert_eq!(run_ir(source).unwrap(), expected);
    assert!(check("fn main(){print(decimal.from_int(1)/decimal.from_int(3));}").is_err());
    assert!(check("fn main(){print(bigint.from_int(1)+1);}").is_err());
    assert!(check("fn main(){print(matrix.identity(2)<matrix.identity(2));}").is_err());
}

#[test]
fn matrix_pivot_and_inverse_residual() {
    let a = Matrix::new(3, 3, vec![0.0, 2.0, 1.0, 1.0, 1.0, 0.0, 2.0, 0.0, 1.0]).unwrap();
    let inv = a.inverse().unwrap();
    let product = a.mul(&inv).unwrap();
    for i in 0..3 {
        for j in 0..3 {
            let expected = if i == j { 1.0 } else { 0.0 };
            assert!((product.get(i, j).unwrap() - expected).abs() < 1e-12);
        }
    }
    assert!((a.determinant().unwrap() + 4.0).abs() < 1e-12);
    let b = Matrix::new(3, 2, vec![2.0, 4.0, 3.0, 6.0, 1.0, 2.0]).unwrap();
    let x = a.solve(&b).unwrap();
    let actual = a.mul(&x).unwrap();
    for (a, b) in actual.data().iter().zip(b.data()) {
        assert!((a - b).abs() < 1e-12);
    }
}

#[test]
fn numeric_domain_errors_are_identical() {
    for expr in [
        "bigint.div(bigint.from_int(1),bigint.from_int(0))",
        "bigint.to_int(bigint.parse(\"9223372036854775808\"))",
        "decimal.div(decimal.from_int(1),decimal.from_int(0),2)",
        "decimal.round(decimal.from_int(1),4097)",
        "matrix.new(2,2,[1.0])",
        "matrix.zeros(129,1)",
        "matrix.inverse(matrix.zeros(2,2))",
        "matrix.get(matrix.identity(2),-1,0)",
        "matrix.mul(matrix.zeros(2,3),matrix.zeros(2,3))",
        "matrix.rank(matrix.identity(2),-1.0)",
    ] {
        let source = format!("fn main(){{print({expr});}}");
        check(&source).unwrap();
        let a = run(&source).unwrap_err();
        let b = run_ir(&source).unwrap_err();
        assert_eq!(a.message, b.message, "{expr}");
        assert_eq!(a.span, b.span, "{expr}");
    }
}

#[test]
fn larger_exact_numbers_and_matrices_agree_across_engines() {
    let source = format!(
        "fn main(){{print(bigint.parse(\"{}\") + bigint.from_int(1));print(decimal.parse(\"0.{}1\"));print(matrix.rows(matrix.identity(128)));}}",
        "9".repeat(5000),
        "0".repeat(1500)
    );
    let expected = format!("1{}\n0.{}1\n128\n", "0".repeat(5000), "0".repeat(1500));
    assert_eq!(run(&source).unwrap(), expected);
    assert_eq!(run_ir(&source).unwrap(), expected);
    assert_eq!(infinite::run_optimized(&source).unwrap(), expected);
}
