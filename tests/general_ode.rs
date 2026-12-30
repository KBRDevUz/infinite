use infinite::{numeric::ivp, run, run_ir, run_optimized};

fn close(actual: f64, expected: f64, tolerance: f64) {
    assert!(
        (actual - expected).abs() <= tolerance,
        "{actual} differs from {expected} by more than {tolerance}"
    );
}

#[test]
fn arbitrary_time_dependent_coupled_system() {
    let result = ivp::fixed("y1; t neg", &[1.0, 0.0], 0.0, 2.0, 20, "rk4").unwrap();
    assert_eq!(result.len(), 42);
    close(result[40], 1.0 - 8.0 / 6.0, 1e-12);
    close(result[41], -2.0, 1e-12);
}

#[test]
fn adaptive_nonlinear_exponential_and_backward() {
    let forward = ivp::adaptive("y0", &[1.0], 0.0, 2.0, 8, &[1e-10, 1e-10], false).unwrap();
    close(forward[8], 2.0_f64.exp(), 2e-8);
    let back = ivp::adaptive("y0", &[forward[8]], 2.0, 0.0, 8, &[1e-10, 1e-10], false).unwrap();
    close(back[8], 1.0, 2e-8);
    let logistic = ivp::adaptive("y0 1 y0 - *", &[0.2], 0.0, 3.0, 8, &[1e-9, 1e-9], false).unwrap();
    close(logistic[8], 1.0 / (1.0 + 4.0 * (-3.0_f64).exp()), 2e-8);
}

#[test]
fn stiff_decay_is_stable() {
    let result = ivp::adaptive("y0 -1000 *", &[1.0], 0.0, 1.0, 10, &[1e-6, 1e-5], true).unwrap();
    assert!(result[10].abs() < 1e-6);
}

#[test]
fn all_fixed_schemes_and_zero_duration() {
    for method in ["euler", "midpoint", "heun", "rk4"] {
        let result = ivp::fixed("2", &[3.0], 0.0, 4.0, 4, method).unwrap();
        assert_eq!(result, [3.0, 5.0, 7.0, 9.0, 11.0]);
        assert_eq!(
            ivp::fixed("2", &[3.0], 1.0, 1.0, 2, method).unwrap(),
            [3.0, 3.0, 3.0]
        );
    }
}

#[test]
fn malformed_and_nonfinite_formulas_rejected() {
    for formula in [
        "",
        "y0 +",
        "y1",
        "1 2",
        "NaN",
        "1 0 /",
        "-1 sqrt",
        "system('x')",
        "t; t",
    ] {
        assert!(
            ivp::fixed(formula, &[1.0], 0.0, 1.0, 1, "rk4").is_err(),
            "{formula}"
        );
    }
    assert!(ivp::fixed("y0", &[1.0], 0.0, 1.0, 4096, "rk4").is_err());
    assert!(ivp::fixed("0", &[1.0], 0.0, 1.0, 1, "unknown").is_err());
    assert!(ivp::adaptive("0", &[1.0], 0.0, 1.0, 1, &[0.0, 1e-6], false).is_err());
}

#[test]
fn bounded_linear_bvp_and_heat_equation() {
    let result = ivp::linear_bvp(&[0.0, 0.0, 2.0], &[0.0, 1.0], &[0.0, 1.0], 10).unwrap();
    for (i, v) in result.iter().enumerate() {
        close(*v, (i as f64 / 10.0).powi(2), 1e-12);
    }
    let heat = ivp::heat(&[0.0, 1.0, 0.0], 1.0, 0.1, 2).unwrap();
    assert_eq!(heat.len(), 9);
    close(heat[7], 0.64, 1e-12);
    assert!(ivp::heat(&[0.0, 1.0, 0.0], 1.0, 0.6, 2).is_err());
}

#[test]
fn all_engines_agree_on_new_solvers() {
    let source = r#"fn main(){
        print(ode.solve("y0", [1.0], 0.0, 1.0, 4, "rk4"));
        print(ode.adaptive("t", [0.0], 0.0, 1.0, 4, [0.000001,0.000001]));
        print(ode.stiff("y0 -10 *", [1.0], 0.0, 1.0, 4, [0.00001,0.00001]));
        print(ode.linear_bvp([0.0,0.0,2.0],[0.0,1.0],[0.0,1.0],4));
        print(ode.heat([0.0,1.0,0.0],1.0,0.1,2));
    }"#;
    let expected = run(source).unwrap();
    assert_eq!(expected, run_ir(source).unwrap());
    assert_eq!(expected, run_optimized(source).unwrap());
}

#[test]
fn nonlinear_shooting_known_solution_and_bracket_errors() {
    // y(t)=exp(t), y''=y^2*exp(-t); non-linear in y.
    let result = ivp::shooting(
        "y1; y0 y0 * t neg exp *",
        &[0.0, 1.0],
        &[1.0, 1.0_f64.exp()],
        &[0.5, 1.5],
        100,
        1e-8,
    )
    .unwrap();
    close(result[100], 1.0_f64.exp(), 1e-8);
    close(result[50], 0.5_f64.exp(), 1e-6);
    assert!(ivp::shooting("y1; 0", &[0.0, 1.0], &[0.0, 2.0], &[0.0, 1.0], 10, 1e-8).is_err());
    assert!(ivp::shooting("y1; 0", &[0.0, 1.0], &[0.0, 2.0], &[1.0, 0.0], 10, 1e-8).is_err());
}

#[test]
fn wave_stencil_and_two_dimensional_heat() {
    let wave = ivp::wave(&[0.0, 1.0, 0.0], &[0.0, 0.0, 0.0], 0.5, 1.0, 2).unwrap();
    assert_eq!(wave, [0.0, 1.0, 0.0, 0.0, 0.75, 0.0, 0.0, 0.125, 0.0]);
    assert!(ivp::wave(&[0.0, 1.0, 0.0], &[0.0; 3], 1.01, 1.0, 2).is_err());
    assert!(ivp::wave(&[0.0, 1.0, 0.0], &[1.0, 0.0, 0.0], 0.5, 1.0, 2).is_err());
    let heat = ivp::heat2d(
        &[0.0, 0.0, 0.0, 0.0, 1.0, 0.0, 0.0, 0.0, 0.0],
        3,
        0.1,
        0.1,
        2,
    )
    .unwrap();
    close(heat[13], 0.6, 1e-12);
    close(heat[22], 0.36, 1e-12);
    assert!(ivp::heat2d(&[0.0; 9], 3, 0.3, 0.3, 1).is_err());
    assert!(ivp::heat2d(&[0.0; 9], 0, 0.1, 0.1, 1).is_err());
}

#[test]
fn additional_solver_engine_parity() {
    let src = r#"fn main(){
        print(ode.shoot("y1; 0",[0.0,1.0],[0.0,2.0],[0.0,4.0],4,0.0000001));
        print(ode.wave([0.0,1.0,0.0],[0.0,0.0,0.0],0.5,1.0,2));
        print(ode.heat2d([0.0,0.0,0.0,0.0,1.0,0.0,0.0,0.0,0.0],3,0.1,0.1,2));
    }"#;
    let expected = run(src).unwrap();
    assert_eq!(expected, run_ir(src).unwrap());
    assert_eq!(expected, run_optimized(src).unwrap());
}
