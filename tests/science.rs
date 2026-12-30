//! Fixed reference values calculated with SciPy/NumPy; no dependency at runtime.
use infinite::{check, run, run_ir, run_optimized};
fn close(actual: f64, expected: f64) {
    let tolerance = 2.0e-10 * expected.abs().max(1.0e-5);
    assert!(
        (actual - expected).abs() <= tolerance,
        "actual {actual}, expected {expected}, tolerance {tolerance}"
    );
}
fn example(expr: &str) -> String {
    let source = format!("fn main(){{print({expr});}}");
    check(&source).unwrap();
    let ast = run(&source).unwrap();
    assert_eq!(ast, run_ir(&source).unwrap(), "{expr}");
    assert_eq!(ast, run_optimized(&source).unwrap(), "{expr}");
    ast.trim_end().to_owned()
}
fn scalar(expr: &str, expected: f64) {
    close(example(expr).parse().unwrap(), expected);
}
fn vector(expr: &str, expected: &[f64]) {
    let result = example(expr);
    let inner = result.strip_prefix('[').unwrap().strip_suffix(']').unwrap();
    let actual = inner
        .split(',')
        .map(|part| part.trim().parse::<f64>().unwrap())
        .collect::<Vec<_>>();
    assert_eq!(actual.len(), expected.len(), "{expr}");
    for (a, b) in actual.into_iter().zip(expected) {
        close(a, *b);
    }
}

#[test]
fn special_log_gamma() {
    scalar("special.log_gamma(2.7)", 0.43482055365510464);
}

#[test]
fn special_gamma() {
    scalar("special.gamma(4.5)", 11.63172839656745);
}

#[test]
fn special_log_beta() {
    scalar("special.log_beta(2.3,4.1)", -3.4111403361947072);
}

#[test]
fn special_beta() {
    scalar("special.beta(2.3,4.1)", 0.03300354377385548);
}

#[test]
fn special_gamma_p() {
    scalar("special.gamma_p(2.5,3.2)", 0.7307812010128965);
}

#[test]
fn special_gamma_q() {
    scalar("special.gamma_q(2.5,3.2)", 0.2692187989871035);
}

#[test]
fn special_beta_i() {
    scalar("special.beta_i(2.3,4.1,0.4)", 0.6108245199235385);
}

#[test]
fn special_erf() {
    scalar("special.erf(-1.3)", -0.9340079449406524);
}

#[test]
fn special_erfc() {
    scalar("special.erfc(3.0)", 2.2090496998585445e-05);
}

#[test]
fn special_expit() {
    scalar("special.expit(-3.0)", 0.04742587317756678);
}

#[test]
fn special_logit() {
    scalar("special.logit(0.8)", 1.3862943611198908);
}

#[test]
fn special_softplus() {
    scalar("special.softplus(-3.0)", 0.04858735157374206);
}

#[test]
fn special_logaddexp() {
    scalar("special.logaddexp(1000.0,999.0)", 1000.3132616875182);
}

#[test]
fn special_sinc() {
    scalar("special.sinc(0.25)", 0.9003163161571061);
}

#[test]
fn dist_normal_pdf() {
    scalar("dist.normal_pdf(1.3,1.0,2.0)", 0.19723966545394445);
}

#[test]
fn dist_normal_cdf() {
    scalar("dist.normal_cdf(1.3,1.0,2.0)", 0.5596176923702425);
}

#[test]
fn dist_normal_sf() {
    scalar("dist.normal_sf(1.3,1.0,2.0)", 0.4403823076297575);
}

#[test]
fn dist_normal_quantile() {
    scalar("dist.normal_quantile(0.91,1.0,2.0)", 3.681510067380433);
}

#[test]
fn dist_uniform_pdf() {
    scalar("dist.uniform_pdf(1.3,-2.0,4.0)", 0.16666666666666666);
}

#[test]
fn dist_uniform_cdf() {
    scalar("dist.uniform_cdf(1.3,-2.0,4.0)", 0.5499999999999999);
}

#[test]
fn dist_uniform_quantile() {
    scalar("dist.uniform_quantile(0.91,-2.0,4.0)", 3.46);
}

#[test]
fn dist_exponential_pdf() {
    scalar("dist.exponential_pdf(1.3,1.7)", 0.18649110247636938);
}

#[test]
fn dist_exponential_cdf() {
    scalar("dist.exponential_cdf(1.3,1.7)", 0.8902993514844886);
}

#[test]
fn dist_exponential_quantile() {
    scalar("dist.exponential_quantile(0.91,1.7)", 1.4164385933246308);
}

#[test]
fn dist_logistic_pdf() {
    scalar("dist.logistic_pdf(1.3,1.0,2.0)", 0.1242995033387715);
}

#[test]
fn dist_logistic_cdf() {
    scalar("dist.logistic_cdf(1.3,1.0,2.0)", 0.5374298453437496);
}

#[test]
fn dist_logistic_quantile() {
    scalar("dist.logistic_quantile(0.91,1.0,2.0)", 5.627269858361262);
}

#[test]
fn dist_laplace_pdf() {
    scalar("dist.laplace_pdf(1.3,1.0,2.0)", 0.21517699410626445);
}

#[test]
fn dist_laplace_cdf() {
    scalar("dist.laplace_cdf(1.3,1.0,2.0)", 0.5696460117874711);
}

#[test]
fn dist_laplace_quantile() {
    scalar("dist.laplace_quantile(0.91,1.0,2.0)", 4.429596856183855);
}

#[test]
fn dist_weibull_pdf() {
    scalar("dist.weibull_pdf(1.3,1.7,2.1)", 0.3717520400293271);
}

#[test]
fn dist_weibull_cdf() {
    scalar("dist.weibull_cdf(1.3,1.7,2.1)", 0.35758319447996323);
}

#[test]
fn dist_weibull_quantile() {
    scalar("dist.weibull_quantile(0.91,1.7,2.1)", 3.5214160352179857);
}

#[test]
fn dist_lognormal_pdf() {
    scalar("dist.lognormal_pdf(1.3,0.2,0.8)", 0.3824345455356966);
}

#[test]
fn dist_lognormal_cdf() {
    scalar("dist.lognormal_cdf(1.3,0.2,0.8)", 0.531068207081189);
}

#[test]
fn dist_lognormal_quantile() {
    scalar("dist.lognormal_quantile(0.91,0.2,0.8)", 3.57013720187983);
}

#[test]
fn dist_gamma_pdf() {
    scalar("dist.gamma_pdf(1.3,2.5,1.7)", 0.4609038407599604);
}

#[test]
fn dist_gamma_cdf() {
    scalar("dist.gamma_cdf(1.3,2.5,1.7)", 0.5093420213228869);
}

#[test]
fn dist_gamma_sf() {
    scalar("dist.gamma_sf(1.3,2.5,1.7)", 0.49065797867711314);
}

#[test]
fn dist_beta_pdf() {
    scalar("dist.beta_pdf(0.4,2.3,4.1)", 1.8896713991720806);
}

#[test]
fn dist_beta_cdf() {
    scalar("dist.beta_cdf(0.4,2.3,4.1)", 0.6108245199235385);
}

#[test]
fn dist_chi_square_pdf() {
    scalar("dist.chi_square_pdf(1.3,5.0)", 0.10289930141124483);
}

#[test]
fn dist_chi_square_cdf() {
    scalar("dist.chi_square_cdf(1.3,5.0)", 0.0650683209062623);
}

#[test]
fn dist_chi_square_sf() {
    scalar("dist.chi_square_sf(1.3,5.0)", 0.9349316790937376);
}

#[test]
fn dist_student_t_pdf() {
    scalar("dist.student_t_pdf(1.3,6.0)", 0.1605768145195448);
}

#[test]
fn dist_student_t_cdf() {
    scalar("dist.student_t_cdf(1.3,6.0)", 0.8793474126886069);
}

#[test]
fn dist_student_t_sf() {
    scalar("dist.student_t_sf(1.3,6.0)", 0.12065258731139306);
}

#[test]
fn dist_f_pdf() {
    scalar("dist.f_pdf(1.3,5.0,8.0)", 0.3461305868073763);
}

#[test]
fn dist_f_cdf() {
    scalar("dist.f_cdf(1.3,5.0,8.0)", 0.6475850219170058);
}

#[test]
fn dist_binomial_pmf() {
    scalar("dist.binomial_pmf(3,10,0.4)", 0.21499084799999976);
}

#[test]
fn dist_binomial_cdf() {
    scalar("dist.binomial_cdf(3,10,0.4)", 0.3822806015999999);
}

#[test]
fn dist_poisson_pmf() {
    scalar("dist.poisson_pmf(3,2.4)", 0.20901416437880638);
}

#[test]
fn dist_poisson_cdf() {
    scalar("dist.poisson_cdf(3,2.4)", 0.778722911036317);
}

#[test]
fn dist_geometric_pmf() {
    scalar("dist.geometric_pmf(3,0.4)", 0.144);
}

#[test]
fn dist_geometric_cdf() {
    scalar("dist.geometric_cdf(3,0.4)", 0.784);
}

#[test]
fn signal_fft() {
    vector(
        "signal.fft([1.0,2.0,-1.0,4.0])",
        &[6.0, 0.0, 2.0, 2.0, -6.0, 0.0, 2.0, -2.0],
    );
}

#[test]
fn signal_fft_complex() {
    vector(
        "signal.fft_complex([1.0,2.0,3.0,-1.0])",
        &[4.0, 1.0, -2.0, 3.0],
    );
}

#[test]
fn signal_ifft() {
    vector(
        "signal.ifft([6.0,0.0,2.0,2.0,-6.0,0.0,2.0,-2.0])",
        &[1.0, 0.0, 2.0, 0.0, -1.0, 0.0, 4.0, 0.0],
    );
}

#[test]
fn signal_magnitude() {
    vector("signal.magnitude([3.0,4.0,0.0,-2.0])", &[5.0, 2.0]);
}

#[test]
fn signal_phase() {
    vector(
        "signal.phase([3.0,4.0,0.0,-2.0])",
        &[0.9272952180016122, -std::f64::consts::FRAC_PI_2],
    );
}

#[test]
fn signal_power() {
    vector("signal.power([3.0,4.0,0.0,-2.0])", &[25.0, 4.0]);
}

#[test]
fn signal_convolve() {
    vector(
        "signal.convolve([1.0,2.0,-1.0,4.0],[2.0,-1.0,3.0])",
        &[2.0, 3.0, -1.0, 15.0, -7.0, 12.0],
    );
}

#[test]
fn signal_correlate() {
    vector(
        "signal.correlate([1.0,2.0,-1.0,4.0],[2.0,-1.0,3.0])",
        &[3.0, 5.0, -3.0, 17.0, -6.0, 8.0],
    );
}

#[test]
fn signal_moving_average() {
    vector(
        "signal.moving_average([1.0,2.0,-1.0,4.0],2)",
        &[1.5, 0.5, 1.5],
    );
}

#[test]
fn signal_ema() {
    vector(
        "signal.ema([1.0,2.0,-1.0,4.0],0.5)",
        &[1.0, 1.5, 0.25, 2.125],
    );
}

#[test]
fn signal_hann() {
    vector("signal.hann(5)", &[0.0, 0.5, 1.0, 0.5, 0.0]);
}

#[test]
fn signal_hamming() {
    vector(
        "signal.hamming(5)",
        &[0.08000000000000002, 0.54, 1.0, 0.54, 0.08000000000000002],
    );
}

#[test]
fn signal_blackman() {
    vector(
        "signal.blackman(5)",
        &[
            -1.3877787807814457e-17,
            0.34,
            0.9999999999999999,
            0.34,
            -1.3877787807814457e-17,
        ],
    );
}

#[test]
fn signal_autocorrelate() {
    vector(
        "signal.autocorrelate([1.0,2.0,-1.0,4.0])",
        &[4.0, 7.0, -4.0, 22.0, -4.0, 7.0, 4.0],
    );
}

#[test]
fn robust_mad() {
    scalar("robust.mad([1.0,2.0,3.0,4.0,30.0])", 1.0);
}

#[test]
fn robust_iqr() {
    scalar("robust.iqr([1.0,2.0,3.0,4.0,30.0])", 2.0);
}

#[test]
fn robust_trimmed_mean() {
    scalar("robust.trimmed_mean([1.0,2.0,3.0,4.0,30.0],0.2)", 3.0);
}

#[test]
fn robust_winsorized_mean() {
    scalar("robust.winsorized_mean([1.0,2.0,3.0,4.0,30.0],0.2)", 3.0);
}

#[test]
fn robust_skewness() {
    scalar(
        "robust.skewness([1.0,2.0,3.0,4.0,30.0])",
        1.4693506324933336,
    );
}

#[test]
fn robust_excess_kurtosis() {
    scalar(
        "robust.excess_kurtosis([1.0,2.0,3.0,4.0,30.0])",
        0.20927170115560356,
    );
}

#[test]
fn robust_rank() {
    vector("robust.rank([3.0,1.0,3.0,2.0])", &[3.5, 1.0, 3.5, 2.0]);
}

#[test]
fn robust_spearman() {
    scalar(
        "robust.spearman([1.0,2.0,3.0,4.0,30.0],[2.0,4.0,6.0,8.0,10.0])",
        0.9999999999999999,
    );
}

#[test]
fn robust_entropy() {
    scalar("robust.entropy([1.0,2.0,3.0,4.0])", 1.2798542258336676);
}

#[test]
fn robust_histogram() {
    vector(
        "robust.histogram([0.0,1.0,2.0,3.0,4.0],4,0.0,4.0)",
        &[1.0, 1.0, 1.0, 2.0],
    );
}

#[test]
fn robust_linear_fit() {
    vector(
        "robust.linear_fit([0.0,1.0,2.0,3.0],[2.0,4.0,6.0,8.0])",
        &[2.0, 2.0],
    );
}

#[test]
fn robust_linear_r2() {
    scalar("robust.linear_r2([0.0,1.0,2.0,3.0],[2.0,4.0,6.0,8.0])", 1.0);
}

#[test]
fn robust_rmse() {
    scalar(
        "robust.rmse([1.0,2.0,3.0],[1.0,4.0,4.0])",
        1.2909944487358056,
    );
}

#[test]
fn robust_mae() {
    scalar("robust.mae([1.0,2.0,3.0],[1.0,4.0,4.0])", 1.0);
}

#[test]
fn robust_zscore() {
    vector(
        "robust.zscore([1.0,2.0,3.0,4.0])",
        &[
            -1.3416407864998738,
            -0.4472135954999579,
            0.4472135954999579,
            1.3416407864998738,
        ],
    );
}

#[test]
fn ode_euler_poly() {
    vector(
        "ode.euler_poly([0.0,1.0],1.0,0.25,4)",
        &[1.0, 1.25, 1.5625, 1.953125, 2.44140625],
    );
}

#[test]
fn ode_rk4_poly() {
    vector(
        "ode.rk4_poly([0.0,1.0],1.0,0.25,4)",
        &[
            1.0,
            1.2840169270833335,
            1.6486994690365264,
            2.116958025916204,
            2.7182099392013246,
        ],
    );
}

#[test]
fn ode_rk4_harmonic() {
    vector(
        "ode.rk4_harmonic(1.0,0.0,2.0,0.1,2)",
        &[
            1.0,
            0.0,
            0.9800666666666666,
            -0.39733333333333337,
            0.9210622266666666,
            -0.7788263111111111,
        ],
    );
}

use infinite::numeric::{dist, ode, robust, signal, special};

fn relative(actual: f64, expected: f64) {
    assert!(actual.is_finite());
    assert!(
        (actual / expected - 1.0).abs() < 2.0e-9,
        "actual {actual}, expected {expected}"
    );
}
#[test]
fn gamma_reference_grid_and_complements() {
    for (a, x, p, q) in [
        (0.1, 0.0001, 0.41846137523796295, 0.5815386247620371),
        (23.5, 30.0, 0.9034337126976626, 0.09656628730233736),
        (1000.0, 990.0, 0.3795213785379639, 0.620478621462036),
        (0.5, 400.0, 1.0, 5.395865611607819e-176),
    ] {
        relative(special::gamma_p(a, x).unwrap(), p);
        relative(special::gamma_q(a, x).unwrap(), q);
        close(
            special::gamma_p(a, x).unwrap() + special::gamma_q(a, x).unwrap(),
            1.0,
        );
    }
}
#[test]
fn beta_reference_grid_and_symmetry() {
    for (a, b, x, p) in [
        (0.2, 0.3, 0.99, 0.8917401841503535),
        (500.0, 700.0, 0.4, 0.1205162890894316),
        (2.0, 3.0, 1e-7, 5.999999200000029e-14),
    ] {
        relative(special::beta_i(a, b, x).unwrap(), p);
        close(
            special::beta_i(a, b, x).unwrap() + special::beta_i(b, a, 1.0 - x).unwrap(),
            1.0,
        );
    }
}
#[test]
fn normal_extreme_tail_reference() {
    for (p, z) in [
        (1e-12, -7.034483825301131),
        (1e-100, -21.273453560965322),
        (1e-250, -33.79958617269484),
        (1e-300, -37.0470962993612),
    ] {
        let actual = dist::normal_quantile(p, 0.0, 1.0).unwrap();
        close(actual, z);
        relative(dist::normal_cdf(actual, 0.0, 1.0).unwrap(), p);
    }
    relative(
        dist::normal_sf(12.0, 0.0, 1.0).unwrap(),
        1.776482112077653e-33,
    );
    assert_eq!(dist::normal_quantile(0.5, 123.0, 2.0).unwrap(), 123.0);
}
#[test]
fn stable_extreme_arguments() {
    close(special::softplus(1000.0).unwrap(), 1000.0);
    assert_eq!(special::expit(-1000.0).unwrap(), 0.0);
    relative(special::erf(1e-200).unwrap(), 1.1283791670955126e-200);
    assert_eq!(special::erfc(-1000.0).unwrap(), 2.0);
    close(
        dist::normal_cdf(1e308, -1e308, 1e308).unwrap(),
        0.9772498680518208,
    );
    assert_eq!(dist::gamma_cdf(1e308, 3.0, 2.0).unwrap(), 1.0);
}
#[test]
fn density_integrals_and_cdf_monotonicity() {
    let n = 2000;
    let h = 16.0 / n as f64;
    let mut sum = 0.0;
    let mut previous = 0.0;
    for i in 0..=n {
        let x = -8.0 + h * i as f64;
        let p = dist::normal_cdf(x, 0.0, 1.0).unwrap();
        assert!(p >= previous);
        previous = p;
        let weight = if i == 0 || i == n { 0.5 } else { 1.0 };
        sum += weight * dist::normal_pdf(x, 0.0, 1.0).unwrap() * h;
    }
    close(sum, 1.0);
}
#[test]
fn distribution_mass_and_degenerate_parameters() {
    let bin = (0..=20)
        .map(|k| dist::binomial_pmf(k, 20, 0.3).unwrap())
        .sum::<f64>();
    close(bin, 1.0);
    let poi = (0..=60)
        .map(|k| dist::poisson_pmf(k, 10.0).unwrap())
        .sum::<f64>();
    close(poi, 1.0);
    let geom = (1..=200)
        .map(|k| dist::geometric_pmf(k, 0.25).unwrap())
        .sum::<f64>();
    close(geom, 1.0);
    assert_eq!(dist::binomial_pmf(0, 0, 0.5).unwrap(), 1.0);
    assert_eq!(special::log_gamma(1.0).unwrap(), 0.0);
    assert_eq!(special::log_gamma(2.0).unwrap(), 0.0);
    assert!(dist::binomial_pmf(0, 4096, 1e-20).unwrap() <= 1.0);
    assert!(dist::poisson_pmf(0, 1e-20).unwrap() <= 1.0);
    assert_eq!(dist::binomial_cdf(-1, 5, 0.5).unwrap(), 0.0);
    assert_eq!(dist::binomial_cdf(5, 5, 0.5).unwrap(), 1.0);
    assert_eq!(dist::poisson_pmf(0, 0.0).unwrap(), 1.0);
    assert_eq!(dist::geometric_pmf(2, 1.0).unwrap(), 0.0);
}
#[test]
fn quantile_round_trips() {
    for p in [0.0001, 0.1, 0.5, 0.9, 0.9999] {
        close(
            dist::uniform_cdf(dist::uniform_quantile(p, -4.0, 6.0).unwrap(), -4.0, 6.0).unwrap(),
            p,
        );
        close(
            dist::exponential_cdf(dist::exponential_quantile(p, 1.2).unwrap(), 1.2).unwrap(),
            p,
        );
        close(
            dist::logistic_cdf(dist::logistic_quantile(p, 2.0, 3.0).unwrap(), 2.0, 3.0).unwrap(),
            p,
        );
        close(
            dist::laplace_cdf(dist::laplace_quantile(p, 2.0, 3.0).unwrap(), 2.0, 3.0).unwrap(),
            p,
        );
        close(
            dist::weibull_cdf(dist::weibull_quantile(p, 0.7, 1.3).unwrap(), 0.7, 1.3).unwrap(),
            p,
        );
        close(
            dist::lognormal_cdf(dist::lognormal_quantile(p, 0.2, 0.7).unwrap(), 0.2, 0.7).unwrap(),
            p,
        );
    }
}
#[test]
fn fft_direct_dft_reference() {
    let x = [1.0, 2.0, -3.0, 4.0, 5.0, -6.0, 7.0, 8.0];
    let actual = signal::fft(&x).unwrap();
    for (k, bin) in actual.as_chunks::<2>().0.iter().enumerate() {
        let (mut re, mut im) = (0.0, 0.0);
        for (j, &sample) in x.iter().enumerate() {
            let a = -std::f64::consts::TAU * (j * k) as f64 / x.len() as f64;
            re += sample * a.cos();
            im += sample * a.sin();
        }
        // Direct DFT cancellation near zero can differ by several ulps.
        assert!((bin[0] - re).abs() < 1e-12);
        assert!((bin[1] - im).abs() < 1e-12);
    }
}
#[test]
fn fft_max_size_roundtrip_and_parseval() {
    let x = (0..1024)
        .map(|i| ((i as f64) * 0.13).sin() + 0.2 * ((i as f64) * 0.51).cos())
        .collect::<Vec<_>>();
    let f = signal::fft(&x).unwrap();
    let y = signal::ifft(&f).unwrap();
    for (a, b) in x.iter().zip(y.as_chunks::<2>().0) {
        assert!((a - b[0]).abs() < 1e-12);
        assert!(b[1].abs() < 1e-12);
    }
    close(
        signal::power(&f).unwrap().iter().sum::<f64>() / x.len() as f64,
        x.iter().map(|x| x * x).sum(),
    );
}
#[test]
fn convolution_and_window_invariants() {
    assert_eq!(
        signal::convolve(&[1.0, 2.0], &[1.0]).unwrap(),
        vec![1.0, 2.0]
    );
    assert_eq!(signal::fft(&[2.0]).unwrap(), vec![2.0, 0.0]);
    assert_eq!(signal::hann(1).unwrap(), vec![1.0]);
    let y = signal::hann(64).unwrap();
    for (a, b) in y.iter().zip(y.iter().rev()) {
        assert!((a - b).abs() < 1e-12);
    }
    assert_eq!(
        signal::convolve(&[1.0; 2048], &[1.0; 2048]).unwrap_err(),
        "convolution size/work limit exceeded"
    );
}
#[test]
fn robust_statistics_and_regression_invariants() {
    assert_eq!(
        robust::rank(&[0.0, -0.0, 1.0]).unwrap(),
        vec![1.5, 1.5, 3.0]
    );
    close(
        robust::spearman(&[1.0, 2.0, 3.0], &[3.0, 2.0, 1.0]).unwrap(),
        -1.0,
    );
    close(robust::entropy(&[1e308, 1e308]).unwrap(), 2.0_f64.ln());
    close(robust::rmse(&[1e308, 1e308], &[0.0, 0.0]).unwrap(), 1e308);
    assert_eq!(
        robust::linear_fit(&[1.0, 2.0, 3.0], &[2.0, 2.0, 2.0]).unwrap(),
        vec![2.0, 0.0]
    );
    assert_eq!(
        robust::histogram(&[0.0, 1.0, 2.0, 3.0, 4.0, -1.0, 5.0], 4, 0.0, 4.0).unwrap(),
        vec![1.0, 1.0, 1.0, 2.0]
    );
}
#[test]
fn rk4_converges_and_harmonic_energy() {
    let exact = 1.0_f64.exp();
    let euler = ode::euler_poly(&[0.0, 1.0], 1.0, 0.1, 10).unwrap()[10];
    let coarse = ode::rk4_poly(&[0.0, 1.0], 1.0, 0.1, 10).unwrap()[10];
    let fine = ode::rk4_poly(&[0.0, 1.0], 1.0, 0.05, 20).unwrap()[20];
    assert!((fine - exact).abs() < (coarse - exact).abs() / 10.0);
    assert!((coarse - exact).abs() < (euler - exact).abs());
    let h = ode::rk4_harmonic(1.0, 0.0, 1.0, 0.01, 1000).unwrap();
    for p in h.as_chunks::<2>().0 {
        assert!((p[0] * p[0] + p[1] * p[1] - 1.0).abs() < 1e-8);
    }
}
#[test]
fn bounded_science_domain_errors_agree() {
    for expression in [
        "special.gamma(0.0)",
        "special.gamma(1000.0)",
        "special.beta_i(1.0,1.0,1.1)",
        "special.gamma_p(0.0,1.0)",
        "special.logit(1.0)",
        "dist.normal_pdf(1.0,0.0,0.0)",
        "dist.normal_quantile(0.0,0.0,1.0)",
        "dist.uniform_pdf(0.0,1.0,1.0)",
        "dist.weibull_pdf(0.0,0.5,1.0)",
        "dist.beta_pdf(1.0,1.0,0.5)",
        "dist.poisson_cdf(4097,2.0)",
        "dist.binomial_pmf(0,4097,0.5)",
        "dist.geometric_cdf(1,0.0)",
        "signal.fft([1.0,2.0,3.0])",
        "signal.ifft([1.0])",
        "signal.hann(-1)",
        "signal.moving_average([1.0],0)",
        "signal.ema([1.0],2.0)",
        "robust.zscore([1.0,1.0])",
        "robust.entropy([-1.0,2.0])",
        "robust.linear_fit([1.0,1.0],[1.0,2.0])",
        "robust.histogram([1.0],0,0.0,1.0)",
        "ode.rk4_poly([1.0],0.0,0.0,4)",
        "ode.rk4_harmonic(1.0,0.0,1.0,0.1,2048)",
    ] {
        let source = format!("fn main(){{print({expression});}}");
        check(&source).unwrap();
        let err = run(&source).unwrap_err();
        assert_eq!(
            err.message,
            run_ir(&source).unwrap_err().message,
            "{expression}"
        );
        assert_eq!(
            err.message,
            run_optimized(&source).unwrap_err().message,
            "{expression}"
        );
    }
}
#[test]
fn direct_numeric_api_rejects_nonfinite_inputs() {
    assert!(special::gamma_p(1.0, f64::NAN).is_err());
    assert!(dist::normal_pdf(f64::INFINITY, 0.0, 1.0).is_err());
    assert!(signal::fft(&[f64::NAN]).is_err());
    assert!(robust::mae(&[f64::INFINITY], &[0.0]).is_err());
    assert!(ode::rk4_poly(&[1.0], f64::NAN, 0.1, 1).is_err());
}
