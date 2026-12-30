use infinite::{check, run, run_ir, run_optimized};
fn example(expr: &str) -> String {
    let source = format!("fn main(){{print({expr});}}");
    check(&source).unwrap();
    let result = run(&source).unwrap();
    assert_eq!(result, run_ir(&source).unwrap(), "{expr}");
    assert_eq!(result, run_optimized(&source).unwrap(), "{expr}");
    result.trim_end().into()
}

#[test]
fn rational_new() {
    assert_eq!(
        example("rational.new(bigint.from_int(12), bigint.from_int(-18))"),
        "-2/3"
    );
}

#[test]
fn rational_from_int() {
    assert_eq!(example("rational.from_int(6, 8)"), "3/4");
}

#[test]
fn rational_from_bigint() {
    assert_eq!(
        example("rational.from_bigint(bigint.parse(\"12345678901234567890\"))"),
        "12345678901234567890/1"
    );
}

#[test]
fn rational_from_decimal() {
    assert_eq!(
        example("rational.from_decimal(decimal.parse(\"0.125\"))"),
        "1/8"
    );
}

#[test]
fn rational_parse() {
    assert_eq!(example("rational.parse(\"-30/-45\")"), "2/3");
}

#[test]
fn rational_numerator() {
    assert_eq!(example("rational.numerator(rational.from_int(2, 3))"), "2");
}

#[test]
fn rational_denominator() {
    assert_eq!(
        example("rational.denominator(rational.from_int(2, 3))"),
        "3"
    );
}

#[test]
fn rational_to_string() {
    assert_eq!(
        example("rational.to_string(rational.from_int(2, 3))"),
        "2/3"
    );
}

#[test]
fn rational_abs() {
    assert_eq!(example("rational.abs(rational.from_int(-2,3))"), "2/3");
}

#[test]
fn rational_neg() {
    assert_eq!(example("rational.neg(rational.from_int(-2,3))"), "2/3");
}

#[test]
fn rational_add() {
    assert_eq!(
        example("rational.add(rational.from_int(2, 3), rational.from_int(1, 6))"),
        "5/6"
    );
}

#[test]
fn rational_sub() {
    assert_eq!(
        example("rational.sub(rational.from_int(2, 3), rational.from_int(1, 6))"),
        "1/2"
    );
}

#[test]
fn rational_mul() {
    assert_eq!(
        example("rational.mul(rational.from_int(2, 3), rational.from_int(1, 6))"),
        "1/9"
    );
}

#[test]
fn rational_div() {
    assert_eq!(
        example("rational.div(rational.from_int(2, 3), rational.from_int(1, 6))"),
        "4/1"
    );
}

#[test]
fn rational_reciprocal() {
    assert_eq!(
        example("rational.reciprocal(rational.from_int(2, 3))"),
        "3/2"
    );
}

#[test]
fn rational_pow() {
    assert_eq!(example("rational.pow(rational.from_int(2, 3), -3)"), "27/8");
}

#[test]
fn rational_trunc() {
    assert_eq!(example("rational.trunc(rational.from_int(-7,3))"), "-2");
}

#[test]
fn rational_floor() {
    assert_eq!(example("rational.floor(rational.from_int(-7,3))"), "-3");
}

#[test]
fn rational_ceil() {
    assert_eq!(example("rational.ceil(rational.from_int(-7,3))"), "-2");
}

#[test]
fn rational_to_decimal() {
    assert_eq!(
        example("rational.to_decimal(rational.from_int(1,3),5)"),
        "0.33333"
    );
}

#[test]
fn rational_is_zero() {
    assert_eq!(example("rational.is_zero(rational.from_int(0,-2))"), "true");
}

#[test]
fn rational_is_integer() {
    assert_eq!(
        example("rational.is_integer(rational.from_int(6,3))"),
        "true"
    );
}

#[test]
fn rational_cmp() {
    assert_eq!(
        example("rational.cmp(rational.from_int(2, 3), rational.from_int(1, 6))"),
        "1"
    );
}

#[test]
fn rational_min() {
    assert_eq!(
        example("rational.min(rational.from_int(2, 3), rational.from_int(1, 6))"),
        "1/6"
    );
}

#[test]
fn rational_max() {
    assert_eq!(
        example("rational.max(rational.from_int(2, 3), rational.from_int(1, 6))"),
        "2/3"
    );
}

#[test]
fn complex_new() {
    assert_eq!(example("complex.new(3.0, 4.0)"), "3+4i");
}

#[test]
fn complex_from_real() {
    assert_eq!(example("complex.from_real(3.0)"), "3+0i");
}

#[test]
fn complex_zero() {
    assert_eq!(example("complex.zero()"), "0+0i");
}

#[test]
fn complex_one() {
    assert_eq!(example("complex.one()"), "1+0i");
}

#[test]
fn complex_i() {
    assert_eq!(example("complex.i()"), "0+1i");
}

#[test]
fn complex_real() {
    assert_eq!(example("complex.real(complex.new(3.0, 4.0))"), "3");
}

#[test]
fn complex_imag() {
    assert_eq!(example("complex.imag(complex.new(3.0, 4.0))"), "4");
}

#[test]
fn complex_abs() {
    assert_eq!(example("complex.abs(complex.new(3.0, 4.0))"), "5");
}

#[test]
fn complex_arg() {
    assert_eq!(example("complex.arg(complex.from_real(2.0))"), "0");
}

#[test]
fn complex_is_zero() {
    assert_eq!(example("complex.is_zero(complex.zero())"), "true");
}

#[test]
fn complex_conj() {
    assert_eq!(example("complex.conj(complex.new(3.0, 4.0))"), "3-4i");
}

#[test]
fn complex_neg() {
    assert_eq!(example("complex.neg(complex.new(3.0, 4.0))"), "-3-4i");
}

#[test]
fn complex_add() {
    assert_eq!(
        example("complex.add(complex.new(3.0, 4.0), complex.new(1.0, 2.0))"),
        "4+6i"
    );
}

#[test]
fn complex_sub() {
    assert_eq!(
        example("complex.sub(complex.new(3.0, 4.0), complex.new(1.0, 2.0))"),
        "2+2i"
    );
}

#[test]
fn complex_mul() {
    assert_eq!(
        example("complex.mul(complex.new(3.0, 4.0), complex.new(1.0, 2.0))"),
        "-5+10i"
    );
}

#[test]
fn complex_div() {
    assert_eq!(
        example("complex.div(complex.new(4.0,6.0),complex.from_real(2.0))"),
        "2+3i"
    );
}

#[test]
fn complex_scale() {
    assert_eq!(example("complex.scale(complex.new(3.0, 4.0),2.0)"), "6+8i");
}

#[test]
fn complex_reciprocal() {
    assert_eq!(
        example("complex.reciprocal(complex.from_real(2.0))"),
        "0.5+0i"
    );
}

#[test]
fn complex_polar() {
    assert_eq!(example("complex.polar(2.0,0.0)"), "2+0i");
}

#[test]
fn complex_exp() {
    assert_eq!(example("complex.exp(complex.zero())"), "1+0i");
}

#[test]
fn complex_log() {
    assert_eq!(example("complex.log(complex.one())"), "0+0i");
}

#[test]
fn complex_sqrt() {
    assert_eq!(example("complex.sqrt(complex.new(-4.0,0.0))"), "0+2i");
}

#[test]
fn complex_sin() {
    assert_eq!(example("complex.sin(complex.zero())"), "0+0i");
}

#[test]
fn complex_cos() {
    assert_eq!(example("complex.cos(complex.zero())"), "1-0i");
}

#[test]
fn complex_tan() {
    assert_eq!(example("complex.tan(complex.zero())"), "0+0i");
}

#[test]
fn complex_pow_int() {
    assert_eq!(example("complex.pow_int(complex.i(),2)"), "-1+0i");
}

#[test]
fn complex_to_vector() {
    assert_eq!(
        example("complex.to_vector(complex.new(3.0, 4.0))"),
        "[3, 4]"
    );
}

#[test]
fn poly_normalize() {
    assert_eq!(example("poly.normalize([1.0,2.0,0.0])"), "[1, 2]");
}

#[test]
fn poly_monic() {
    assert_eq!(example("poly.monic([1.0,2.0,0.0])"), "[0.5, 1]");
}

#[test]
fn poly_degree() {
    assert_eq!(example("poly.degree([1.0, 2.0, 3.0])"), "2");
}

#[test]
fn poly_eval() {
    assert_eq!(example("poly.eval([1.0, 2.0, 3.0],2.0)"), "17");
}

#[test]
fn poly_eval_many() {
    assert_eq!(
        example("poly.eval_many([1.0, 2.0, 3.0],[0.0,1.0,2.0])"),
        "[1, 6, 17]"
    );
}

#[test]
fn poly_add() {
    assert_eq!(example("poly.add([1.0, 2.0, 3.0],[1.0,1.0])"), "[2, 3, 3]");
}

#[test]
fn poly_sub() {
    assert_eq!(example("poly.sub([1.0, 2.0, 3.0],[1.0,1.0])"), "[0, 1, 3]");
}

#[test]
fn poly_mul() {
    assert_eq!(
        example("poly.mul([1.0, 2.0, 3.0],[1.0,1.0])"),
        "[1, 3, 5, 3]"
    );
}

#[test]
fn poly_scale() {
    assert_eq!(example("poly.scale([1.0, 2.0, 3.0],2.0)"), "[2, 4, 6]");
}

#[test]
fn poly_derivative() {
    assert_eq!(example("poly.derivative([1.0, 2.0, 3.0])"), "[2, 6]");
}

#[test]
fn poly_integral() {
    assert_eq!(
        example("poly.integral([1.0, 2.0, 3.0],4.0)"),
        "[4, 1, 1, 1]"
    );
}

#[test]
fn poly_definite_integral() {
    assert_eq!(
        example("poly.definite_integral([1.0, 2.0, 3.0],0.0,1.0)"),
        "3"
    );
}

#[test]
fn poly_quotient() {
    assert_eq!(example("poly.quotient([3.0,3.0,1.0],[1.0,1.0])"), "[2, 1]");
}

#[test]
fn poly_remainder() {
    assert_eq!(example("poly.remainder([3.0,3.0,1.0],[1.0,1.0])"), "[1]");
}

#[test]
fn poly_compose() {
    assert_eq!(
        example("poly.compose([1.0,0.0,1.0],[1.0,1.0])"),
        "[2, 2, 1]"
    );
}

#[test]
fn poly_shift() {
    assert_eq!(example("poly.shift([0.0,0.0,1.0],2.0)"), "[4, 4, 1]");
}

#[test]
fn poly_pow() {
    assert_eq!(example("poly.pow([1.0,1.0],3)"), "[1, 3, 3, 1]");
}

#[test]
fn poly_from_roots() {
    assert_eq!(example("poly.from_roots([2.0,3.0])"), "[6, -5, 1]");
}

#[test]
fn poly_real_roots() {
    assert_eq!(example("poly.real_roots([-4.0,0.0,1.0])"), "[-2, 2]");
}

#[test]
fn poly_interpolate() {
    assert_eq!(
        example("poly.interpolate([0.0,1.0,2.0],[1.0,4.0,9.0])"),
        "[1, 2, 1]"
    );
}

#[test]
fn poly_bisect() {
    assert_eq!(example("poly.bisect([-4.0,0.0,1.0],1.0,3.0,0.000001)"), "2");
}

#[test]
fn numeric_trapezoid() {
    assert_eq!(
        example("numeric.trapezoid([0.0,1.0,2.0],[0.0,1.0,4.0])"),
        "3"
    );
}

#[test]
fn numeric_cumulative_trapezoid() {
    assert_eq!(
        example("numeric.cumulative_trapezoid([0.0,1.0,2.0],[0.0,1.0,4.0])"),
        "[0, 0.5, 3]"
    );
}

#[test]
fn numeric_simpson() {
    assert_eq!(example("numeric.simpson([0.0,0.0,3.0],1.0)"), "1");
}

#[test]
fn numeric_gradient() {
    assert_eq!(
        example("numeric.gradient([0.0,1.0,2.0],[0.0,1.0,4.0])"),
        "[1, 2, 3]"
    );
}

#[test]
fn numeric_linear() {
    assert_eq!(
        example("numeric.linear([0.0,1.0,2.0],[0.0,1.0,4.0],1.5)"),
        "2.5"
    );
}

#[test]
fn numeric_resample() {
    assert_eq!(
        example("numeric.resample([0.0,1.0,2.0],[0.0,1.0,4.0],[0.5,1.5])"),
        "[0.5, 2.5]"
    );
}

#[test]
fn numeric_central_difference() {
    assert_eq!(
        example("numeric.central_difference([0.0,1.0,4.0],1.0)"),
        "[2]"
    );
}

#[test]
fn numeric_second_difference() {
    assert_eq!(
        example("numeric.second_difference([0.0,1.0,4.0],1.0)"),
        "[2]"
    );
}

use infinite::numeric::{
    bigint::BigInt, complex::Complex, polynomial, rational::Rational, sampled,
};

#[test]
fn rational_i128_oracle_and_canonicalization() {
    for a in -12i64..=12 {
        for b in 1i64..=13 {
            let c = 3 * b - 17;
            let d = 2 * b + 1;
            let x = Rational::new(BigInt::from_i64(a), BigInt::from_i64(b)).unwrap();
            let y = Rational::new(BigInt::from_i64(c), BigInt::from_i64(d)).unwrap();
            assert_eq!(x.compare(&y).unwrap(), (a * d).cmp(&(c * b)));
            for (result, n, den) in [
                (x.add(&y).unwrap(), a * d + c * b, b * d),
                (x.sub(&y).unwrap(), a * d - c * b, b * d),
                (x.mul(&y).unwrap(), a * c, b * d),
            ] {
                let rn = result.numerator().to_i64().unwrap() as i128;
                let rd = result.denominator().to_i64().unwrap() as i128;
                assert!(rd > 0);
                assert_eq!(rn * i128::from(den), i128::from(n) * rd);
                assert_eq!(
                    result.numerator().gcd(result.denominator()).unwrap(),
                    BigInt::one()
                );
            }
            if c != 0 {
                let result = x.div(&y).unwrap();
                assert_eq!(
                    i128::from(result.numerator().to_i64().unwrap()) * i128::from(b * c),
                    i128::from(a * d) * i128::from(result.denominator().to_i64().unwrap())
                );
            }
        }
    }
}

#[test]
fn rational_large_cross_cancellation_and_comparison() {
    let a = BigInt::parse(&"9".repeat(2100)).unwrap();
    let b = BigInt::parse(&format!("1{}", "0".repeat(2100))).unwrap();
    let x = Rational::new(a.clone(), b.clone()).unwrap();
    let y = Rational::new(a.sub(&BigInt::one()).unwrap(), b).unwrap();
    assert_eq!(x.compare(&y).unwrap(), std::cmp::Ordering::Greater);
    assert_eq!(x.mul(&x.reciprocal().unwrap()).unwrap().to_string(), "1/1");
}

#[test]
fn complex_identities_and_scaled_division() {
    fn near(a: Complex, b: Complex) {
        assert!((a.real() - b.real()).abs() < 1e-11);
        assert!((a.imag() - b.imag()).abs() < 1e-11);
    }
    for re in -4..=4 {
        for im in -4..=4 {
            let z = Complex::new(f64::from(re) * 0.25, f64::from(im) * 0.25).unwrap();
            let root = z.sqrt().unwrap();
            near(root.times(root).unwrap(), z);
            if !z.is_zero() {
                near(z.log().unwrap().exp().unwrap(), z);
                near(z.times(z.reciprocal().unwrap()).unwrap(), Complex::one());
            }
        }
    }
    let z = Complex::new(1e308, 1e308).unwrap();
    near(z.over(z).unwrap(), Complex::one());
    let root = z.sqrt().unwrap();
    assert!(root.real().is_finite() && root.imag().is_finite());
    assert!(Complex::zero().log().is_err());
}

#[test]
fn polynomial_division_reconstruction_and_interpolation() {
    let a = [-4.0, 2.0, 1.0, 7.0, -8.0];
    let b = [2.0, -3.0, 2.0];
    let (q, r) = polynomial::div_rem(&a, &b).unwrap();
    let reconstructed = polynomial::add(&polynomial::mul(&q, &b).unwrap(), &r).unwrap();
    assert!(r.len() < b.len());
    for (x, y) in reconstructed.iter().zip(a) {
        assert!((x - y).abs() < 1e-12);
    }
    let xs = [-2.0, -0.5, 1.0, 3.0, 4.0];
    let ys = polynomial::eval_many(&a, &xs).unwrap();
    let p = polynomial::interpolate(&xs, &ys).unwrap();
    for (x, y) in p.iter().zip(a) {
        assert!((x - y).abs() < 1e-10);
    }
    let root = polynomial::bisect(&[-2.0, 0.0, 1.0], 1.0, 2.0, 1e-12).unwrap();
    assert!((root - 2.0_f64.sqrt()).abs() < 1e-12);
}

#[test]
fn numerical_accuracy_and_irregular_grid() {
    let samples: Vec<_> = (0..=100).map(|i| (f64::from(i) / 100.0).powi(3)).collect();
    assert!((sampled::simpson(&samples, 0.01).unwrap() - 0.25).abs() < 1e-12);
    let x = [0.0, 0.25, 1.0, 3.0];
    let y = x.map(|v| v * v);
    let g = sampled::gradient(&x, &y).unwrap();
    assert!((g[1] - 0.5).abs() < 1e-12);
    assert!((g[2] - 2.0).abs() < 1e-12);
    assert_eq!(sampled::linear(&x, &y, 1.0).unwrap(), 1.0);
}

#[test]
fn advanced_numeric_domains_and_limits() {
    for expr in [
        "rational.from_int(1,0)",
        "rational.reciprocal(rational.from_int(0,1))",
        "rational.pow(rational.from_int(1,1),4097)",
        "complex.log(complex.zero())",
        "complex.div(complex.one(),complex.zero())",
        "complex.arg(complex.zero())",
        "complex.polar(-1.0,0.0)",
        "complex.pow_int(complex.one(),4097)",
        "poly.eval([],1.0)",
        "poly.quotient([1.0],[0.0])",
        "poly.interpolate([1.0,1.0],[1.0,2.0])",
        "poly.bisect([1.0,0.0,1.0],-1.0,1.0,0.001)",
        "numeric.simpson([1.0,2.0,3.0,4.0],1.0)",
        "numeric.linear([0.0,0.0],[1.0,2.0],0.0)",
        "numeric.linear([0.0,1.0],[1.0,2.0],2.0)",
    ] {
        let source = format!("fn main(){{print({expr});}}");
        check(&source).unwrap();
        let a = run(&source).unwrap_err();
        let b = run_ir(&source).unwrap_err();
        let c = run_optimized(&source).unwrap_err();
        assert_eq!((a.span, &a.message), (b.span, &b.message), "{expr}");
        assert_eq!((a.span, &a.message), (c.span, &c.message), "{expr}");
    }
    assert!(polynomial::normalize(&[1.0; 257]).is_err());
    assert!(polynomial::power(&[1.0, 1.0], 256).is_err());
}

#[test]
fn rational_and_complex_first_class_operators() {
    let source = r#"
        fn increment(x:rational)->rational{return x+rational.from_int(1,3);}
        fn square(x:complex)->complex{return x*x;}
        fn main(){
            let a:rational=rational.from_int(1,2);
            print(increment(a));
            print(a/rational.from_int(3,4));
            print(a>rational.from_int(1,3));
            print(a==rational.from_int(2,4));
            print(-a);
            let c:complex=complex.new(1.0,2.0);
            print(square(c));
            print(c+complex.one());
            print(c/complex.from_real(2.0));
            print(-c);
        }
    "#;
    let expected = "5/6\n2/3\ntrue\ntrue\n-1/2\n-3+4i\n2+2i\n0.5+1i\n-1-2i\n";
    assert_eq!(run(source).unwrap(), expected);
    assert_eq!(run_ir(source).unwrap(), expected);
    assert_eq!(run_optimized(source).unwrap(), expected);
    for bad in [
        "complex.one()<complex.zero()",
        "rational.from_int(1,2)%rational.from_int(1,3)",
        "complex.one()+1.0",
    ] {
        assert!(check(&format!("fn main(){{print({bad});}}")).is_err());
    }
}

#[test]
fn license_metadata_and_text_are_consistent() {
    assert_eq!(env!("CARGO_PKG_LICENSE"), "MIT");
    assert!(include_str!("../LICENSE").starts_with("MIT License"));
    assert!(include_str!("../LICENSE").contains("THE SOFTWARE IS PROVIDED"));
}
