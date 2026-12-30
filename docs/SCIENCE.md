# Scientific library — experimental

The five modules operate on existing `float`, `floats` and `int` types; no implicit conversions or external numerical runtime. See [STDLIB](STDLIB.md) for all signatures and examples. All floating values are IEEE-754 binary64: approximation, cancellation, rounding and tail underflow are possible. These are not arbitrary-precision numerical functions, a validated scientific-computing package or a security sandbox.

## Special functions and probability

- `special.gamma(x)`, `log_gamma(x)`: positive real arguments in [1e-6, 1e6]; gamma itself errors on overflow. Euler beta and incomplete gamma/beta shapes are in [1e-6, 10000]. Incomplete gamma takes x >= 0; incomplete beta takes x in [0,1]. Series and modified-Lentz fractions use a fixed iteration cap of 10,000 and report nonconvergence. Complementary gamma tails are evaluated directly when the upper-tail fraction is selected. Very small tails can underflow; subtractive branches may lose relative accuracy. Inputs near singular boundaries or extreme parameter combinations may be less accurate than the reference cases.
- `dist.*`: first argument is x (or p for quantiles), then distribution parameters. Normal/lognormal use location and positive standard deviation (lognormal location is the mean of log X). Logistic/laplace use location and positive scale. Uniform takes lower and upper bound with finite positive width. Exponential and gamma use **rate**, not scale; Weibull uses shape and scale, beta uses two shapes. Chi-square uses df (df/2 must satisfy shape bound); Student t and F degrees of freedom are real in [0.001,1000].
- Continuous densities are zero outside support; infinite endpoint densities are errors. CDFs use support boundary values. Quantiles require 0 < p < 1 except uniform, which permits both endpoints. Normal/lognormal quantiles reject smaller tails below 1e-300. Finite underflow may yield zero; no guarantee of accurate extreme tails for every parameter.
- Binomial is (k,n,p), n in [0,4096]; Poisson is (k,rate), k <= 4096 and rate in [0,4096]; geometric is (k,p) with p in (0,1] and support starting at 1. These return deterministic masses/CDFs, not random samples.

## Signal processing

`signal.fft` accepts real vectors and returns interleaved [re0,im0,re1,im1,...] complex bins. `fft_complex` and `ifft` take interleaved pairs. Forward sign is negative, inverse sign positive with 1/N scaling. Radix-2 lengths must be powers of two from 1 to 1024. `magnitude`, `phase`, `power` consume complex pairs (power is unnormalized magnitude squared). No implicit sampling rate or physical units.

Full convolution/correlation output length is n+m-1, limited to 4096 and at most 1,048,576 pair operations; correlation orders lags from -(m-1) to n-1. Moving average uses valid windows with matching work cap. EMA seeds with first sample, alpha in [0,1]. Windows are symmetric, length 1..4096.

## Robust data analysis

MAD is the unscaled median absolute deviation; IQR uses linear percentile interpolation. Trim/winsor fractions in [0,0.5) remove/replace floor(n*fraction) items per tail. Skewness and excess kurtosis use population moments. Ties use average one-based ranks; Spearman is rank correlation. Constant data has undefined standardized moments, correlation, and R². Linear fit returns [intercept,slope] and rejects constant predictors. Entropy normalizes nonnegative weights, in nats. Histogram accepts finite lo < hi; ignores outside values and includes hi in last bin. No missing-data imputation or NaN.

## Differential equations

`ode.euler_poly` and `ode.rk4_poly` solve autonomous scalar IVPs y' = p(y) with a supplied ascending-coefficient polynomial of at most 32 effective coefficients, nonzero signed step, initial y, and 0..4095 steps. Returns all samples including initial value. `ode.rk4_harmonic` solves y'=v, v'=-omega² y with initial y/v, nonnegative frequency, signed step and 0..2047 steps; returns interleaved [y,v] at each step. These are fixed-step methods, not adaptive or stiff solvers; caller must choose suitable step and independently check accuracy/stability. No arbitrary callback functions yet.

## Verification

The integration suite contains one independent numeric reference per new function (fixed reference values generated using SciPy/NumPy during development; no runtime dependency), plus tails, normalization, monotonicity, transform roundtrip, Parseval, direct DFT, regression and ODE convergence tests. AST, verified VM and optimized VM outputs are compared; the native executable fixture contains every registered builtin. Tests do not prove correctness for every floating input.
