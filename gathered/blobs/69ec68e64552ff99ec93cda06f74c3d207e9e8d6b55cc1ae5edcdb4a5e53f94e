# RCA-GAUGE-CONE-1, Amendment 1: the observables' definitions, one gate's bar, the convergence rule

**Date:** 2026-12-15. **Stake:** `RCA_GAUGE_CONE1_STAKE.md` (frozen `f349de5c`).
**Committed alone, before the instrument exists. Seen so far: nothing.** No value of `U(k)`, no band, no stiffness has been computed. This amendment is the session's; the ruling on it is the research lead's. The results record reports the branch under the stake as frozen and under this amendment, side by side.

The stake names its observables and leaves their definitions to the instrument. They are fixed here.

## A1. The operator

Index `spin * 3 + copy`. A hop on axis `a` of weight `w` is `S = exp(-i w k_a sigma_a) (x) I_3`. The encounter is `E = L1 L0`, with `L0` the real rotation by `theta q` on the planes `(up, c), (down, c)` and `L1` the real rotation by `theta mix` on the planes `(up, c), (down, c + 1 mod 3)`, both `[a', b'] = [c a - s b, s a + c b]`. `U(k) = step_14 ... step_0`, `step_h = E S_h` on hops 2, 3, 7, 8, 12, 13 (`PAIR_B`) and `S_h` otherwise. Eigenvalues are `exp(-i omega_n)`, `omega_n` in `(-pi, pi)`. The sea `F` is `omega_n < 0`; `E` is the rest.

## A2. The charged speed

`m_e = omega_e(0)`, the lowest positive quasienergy. With `kappa = 2 pi / L`:
`c_axis^2(L) = (omega_e(kappa x)^2 - m_e^2) / kappa^2`, `c_diag^2(L) = (omega_e(kappa (1,1,1))^2 - m_e^2) / (3 kappa^2)`, where `omega_e(k)` is the lowest positive quasienergy at `k`. The `y` and `z` axes are recorded with `x`.

## A3. The response

The field is held over a beat, so the stroboscopic dynamics is that of `H_eff = i log U` with `k -> k - A`. Sums over `k` run on the `L^3` grid `k = 2 pi n / L`.

- **Static.** For `A_x(r) = a cos(q y)` entered on every `x` hop, `E_sea(a) = E_sea(0) + a^2 E_2 + ...` is the sum of the sea's quasienergies, read by second-order perturbation of the eigenvalues of `U` (sea-to-sea pairs entered in their pairwise-summed regular form). `K_xx(0, q y) = 4 E_2 / V`. For uniform `A`, `K_xx(0, 0) = (1/V) d^2 E_sea / dA^2`.
- **Dynamic.** `h_mn = <m| d_x H_eff |n>`, `Delta = omega_m - omega_n`, `n` in `F`, `m` in `E`. `Z_E(Omega) = (1/V) sum 2 |h_mn|^2 / (Delta (Delta^2 - Omega^2))`, which is `(K_xx(Omega, 0) - K_xx(0, 0)) / Omega^2` in the sign convention where a stable sea has `Z_E > 0`.
- **Magnetic.** `Z_B(q) = (K_xx(0, q y) - K_xx(0, 0)) / q^2`. The staked values are at `q = 0.001` and `Omega = 0.001`.

## A4. Gate G-GC1, its bar

On an `L^3` torus a uniform `A` is a twist, not a gauge, and `K_xx(0, 0) = (1/V) sum_k sum_F d_x^2 omega_n(k)` is the twist curvature: zero in the twist average, of order `exp(-L / xi)` on one grid. The staked bar `1e-11` on the grid sum is recorded as staked. The gauge identity that holds at every `L` is tested with a derived bar:

- **G-GC1a (as staked):** `|K_xx(0, 0)| < 1e-11` on the grid; axes alike to `1e-10`.
- **G-GC1b (Ward identity, per `k`):** the diamagnetic plus paramagnetic sum at each `k` equals the second difference of `sum_F omega_n(k)` at step `h = 1e-3` with one Richardson step. Bar `1e-7` absolute: truncation `h^4` and rounding `1e-15 / h^2 = 1e-9`, times the 12 states and hop weights.
- **P-GC1** is unchanged.

Under this amendment G-GC1 is green when G-GC1b is green and the axes are alike; G-GC1a's number is reported either way.

## A5. Gate G-GC3, the instrument against the whole operator

At `L_y = 12` and fixed `(k_x, k_z)`, the full `72 x 72` operator with `a cos(q y)` on the `x` hops, `q = 2 pi / 12`, is diagonalised at `a = 0, +-3e-3, +-6e-3`. The Richardson second difference of its sea sum equals the perturbative `E_2` summed over the 12 `k_y` to `1e-6`. **P-GC3:** the perturbative sum with the wrong sign on one `x` hop differs by more than `1e-3`.

## A6. Convergence, and the third branch

A quantity `x` converges when `|x(24) - x(18)| <= |x(18) - x(12)|` and `|x(24) - x(18)| / |x(24)| < 0.01`. The stake's two read branches both ask convergence, so one more is needed for exactly one to fire:

- **`VOLUME-DRIFT`:** all gates green, all plants convicted, and `c_gamma` or `c_e` not converged. The table is recorded; the read is the next even volume's.

## A7. Instrument

Node host `conformance/unify/rca_gauge_cone1/run.mjs`: the referee's `6 x 6` algebra in double precision, and the kernel `engine/kernel/kernel_relational_simd.wasm` (sha256 `9bbe340a...d6cdd`) for G-GC0.
