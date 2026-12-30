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

## General differential equations

- `ode.solve(formula, initial, start, end, samples, method)`: fixed Euler, midpoint, Heun or RK4. Explicit coupled equations may be time-dependent and nonlinear. A higher-order explicit ODE can be expressed as a first-order system, e.g. `"y1; y0 neg"` is y''=-y.
- `ode.adaptive(formula, initial, start, end, samples, [atol, rtol])`: adaptive explicit RK4 step doubling with Richardson correction, normalized error estimate and bounded retries. Output is uniformly sampled, not the internal step trajectory.
- `ode.stiff(...)`: adaptive backward Euler, finite-difference Newton Jacobian and step doubling; may reject difficult or singular systems. First-order accuracy, not an equivalent of a full BDF/Radau library.
- Formula syntax: semicolon-separated postfix expressions, one per initial state component. Tokens are finite numeric literals, `t`, `y0`..`y15`, `pi`; binary `+ - * / ^ min max`; unary `neg abs sqrt sin cos tan exp ln sinh cosh tanh`. No arbitrary code evaluation, file access, recursion or callbacks in formula strings. Example `"t y0 * 1 y0 - *"`. A negative literal is one token. Unknown tokens/stack errors/state indices reject.
- General systems: dimension 1..16, up to 256 tokens per equation, total source <=16 KiB, 4096 scalar outputs including initial state, step and evaluation caps. Output flattened in time-major order; each row consists of the state vector. Signed time intervals supported. Tolerances must be finite and positive; relative <=1. Finite precision prevents arbitrarily fine time grids or exact solutions.
- `ode.linear_bvp([p,q,r],[a,b],[ya,yb],cells)`: central differences for y'' + p y' + q y = r, fixed endpoint values on increasing interval, 2..65 cells. Reject singular systems.
- `ode.heat(initial,diffusivity,dt_over_dx2,steps)`: one-dimensional uniform-grid heat equation, fixed endpoint temperatures, explicit centered stencil; enforce 0 <= diffusivity * dt/dx^2 <= 0.5. Time-major output includes initial state. This is not a general PDE solver.

These are numerical solvers and do not cover all differential equations. Nonlinear boundary-value problems beyond two-state bracketed shooting, DAEs, delay/stochastic equations, higher-dimensional unstructured PDEs, event root finding, symbolic differential equations, higher-order stiff methods and validated error bounds remain future work.

### Shooting, wave and 2D heat

- `ode.shoot(formula,[start,end],[left,right],[low,high],samples,tolerance)` solves a two-component IVP repeatedly with RK4 and bracketed bisection on the second initial component. For y''=f(t,y,y'), use two postfix expressions beginning with y1. The first initial component is left; seek the initial second component giving final first component right. Returns the first component at samples+1 uniform points. The bracket must straddle the discrete residual (or meet tolerance); one shared expression work budget and max 64 bisection iterations. Residual tolerance is not a guarantee of continuum solution error or uniqueness; refine the mesh and independently check.
- `ode.wave(initial,velocity,courant,dt,steps)`: centered explicit 1D wave equation with fixed endpoint displacement and zero endpoint velocity. Courant=c*dt/dx in [0,1], positive dt; first step uses initial velocity and half of the centered spatial acceleration. Output includes the initial grid followed by each step.
- `ode.heat2d(initial,width,rx,ry,steps)`: row-major rectangular heat grid at least 3×3, fixed perimeter, rx=D*dt/dx² and ry=D*dt/dy² nonnegative with rx+ry <= 1/2. Includes initial state and successive flattened grids. Wave and heat cap all returned scalars at 4096. No unstructured meshes, arbitrary boundary conditions or adaptive PDE stepping.

For optional vector, geometry, units and exact decimal helpers, see [PROJECTS](PROJECTS.md).
