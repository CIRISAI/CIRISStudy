# SPLIT1_STAKE: whether heavy scalar partners close the proton at the engine's unification point

Written and committed ALONE, before `split.rs` or `tests/split.rs` exist and before any number below has been computed by the engine. Reviewed adversarially before this commit (the `T_SUSY` window, both regimes of the loop, the solve, four plants and two verdict rules were changed). What it follows: `SPECTRUM1_RESULTS.md` (3851 survivors on a grid whose scalar mass already reached 20 TeV; `p -> K+ nu-bar` at most `4.52e28` yr; `mu` from 2.6 to 19 TeV) and `TRIPLET1_RESULTS.md`. Equations, inputs and the three survival conditions are SPECTRUM1's (`SPECTRUM1_STAKE.md` E1 to E7), unchanged; the triplet mass is `M_HC = M_U` as in E7, so the two campaigns compare like with like (the lifetime scales as `M_HC^2`).

## What is new

**The Higgsino mass is an input.** SPECTRUM1 scanned the Higgs soft masses on a coarse grid and read `mu` from electroweak symmetry breaking, so `mu` followed the scalar mass. Here `mu` is chosen and the Higgs soft-mass ratio `rho^2` is solved so that the self-consistent spectrum (`spectrum_self_consistent`, its final pass) returns that `mu`:

1. Evaluate `mu(rho^2)` at 81 values of `rho^2` evenly spaced on `[-4, 16]`. A value where the spectrum returns an error (no electroweak symmetry breaking, a negative mass squared) is undefined.
2. A bracket is two neighbouring defined values with `mu - mu_target` of opposite sign. Bisect each bracket to `1e-10` relative in `rho^2`.
3. If there are several roots, the point is the one with the smallest `|rho^2 - 1|`. The number of roots is recorded. A grid point with no bracket has no root.

**The grid** (all products, `mu > 0`):

| axis | values |
|---|---|
| `M_1/2` (GeV) | 10 log-spaced from 250 to 250 000 |
| `m_0` (GeV) | 12 log-spaced from 1 000 to 2 000 000 |
| `mu` (GeV) | 1 000, 2 000, 4 000, 8 000, 16 000, 32 000 |
| `a = A_0/m_0` | `-2, 0` |
| `Delta` | `0, 1` |

`2 880` points. Reported with every table: the tuning ratio `m_0^2/mu^2` of each point shown.

**Two arms.** Arm 1 keeps all three conditions: (i) electroweak symmetry breaking, (ii) `Delta_b` in `[0.14, 0.26]`, (iii) `T_SUSY` in `[522, 1724]` GeV. Arm 2 drops (ii). "The scalar scale" of a point is the geometric mean of the soft right-handed stop and stau masses at the partner scale `Q` (`state.mu3`, `state.me3`), the two masses the proton coefficient reads.

## Arithmetic before the run

The proton coefficient is `C ~ f(mu, a, b)/M_HC`, `a`, `b` the squared soft masses of the right-handed stop and stau (`loop_f`). Two regimes: with both far above `mu^2`, `f = mu ln(a/b)/(a - b)`, which is `mu/m^2` at `a = b = m^2`, no logarithm; with the stau below `mu` (SPECTRUM1's usual case, stau near 1 to 2 TeV), `f ~ mu ln(a/mu^2)/(a - mu^2)` and the stop alone sets the scale. The lifetime goes as `1/f^2`.

The gluino term of `Delta_b` is `(2 alpha_s/3 pi) tan beta M_3 mu I ~ 0.9 M_3 mu / max(m^2, M_3^2)`.

`T_SUSY = mu (M_2/M_3)^(28/19) [...]` with `(M_2/M_3)^(28/19) ~ 0.2` and the bracket between about 0.5 and 1.5 (its exponents are 3/19 and 4/19), so condition (iii) holds `mu` between about 2 and 19 TeV, as SPECTRUM1 found (2.6 to 19). The grid's `mu = 1 000` and `32 000` are outside it on purpose, so the window is not a grid edge.

Arm 1: (ii) needs `0.9 M_3 mu / max(m^2, M_3^2) >= 0.14`, so `m^2 <= 6.4 M_3 mu` and `M_3 <= 6.4 mu`: `m^2/mu <= 41 mu`, at most about 780 TeV at `mu = 19` TeV. At a SPECTRUM1 median-like point (`mu = 6` TeV, stop 5.9 TeV, stau 1.9 TeV) `f = 0.14` per TeV for `4.7e27` yr; `f = 1/780` per TeV gives `4.7e27 (0.14 * 780)^2 = 5.6e31` yr, a factor about 100 under `5.9e33`. The margin is two orders in a rough estimate: H1 is at risk.

Arm 2: `5.9e33` yr needs `f = 0.14/1120 = 1.24e-4` per TeV, so `m^2 = 8 060 mu` TeV: `m = 127` TeV at `mu = 2` TeV, `254` at `8`, `360` at `16`. There `Delta_b <= 0.9 mu/m`, at most about `0.04`.

## Stakes, with the MISS branch of each

- **H1 (heavy scalars do not close it while the bottom mass is kept).** HIT iff arm 1 has survivors and none has `tau(p -> K+ nu-bar) >= 5.9e33` yr. MISS: any survivor at or above it; each is reported with its spectrum, and it is the model's rescue. No verdict if arm 1 has no survivor (the two-way intersections are then reported).
- **H2 (how far arm 1 reaches).** The longest lifetime over arm-1 survivors lies in `[1e29, 5.9e33)` yr. MISS: below `1e29`. (At or above `5.9e33` is H1's MISS and H2 has no verdict.) No verdict if arm 1 has no survivor.
- **H3 (they do close it when the bottom condition is dropped).** HIT iff arm 2 has at least one survivor with `tau >= 5.9e33` yr. MISS: none; the longest lifetime and its point are reported.
- **H4 (where).** Over arm-2 survivors that clear, the smallest scalar scale lies in `[60, 600]` TeV. MISS: outside; reported. No verdict if H3 is MISS.
- **H5 (the bottom mass then needs another source).** Over arm-2 survivors that clear, the largest `Delta_b` is below `0.10`. MISS: at or above. No verdict if H3 is MISS.
- **Not staked, reported:** the tree-level Higgs mass (the engine has no loop correction to it, and scalars near 100 TeV move it by tens of GeV); the gluino and lightest-partner masses at the clearing points; the fraction of grid points with a root; the number of points with more than one root.

## Plants (each a test, written before the module)

- **P-root.** At three points with a root and `m_0^2/mu^2 < 1e4` (`M_1/2 = 1 000`, `a = 0`, `Delta = 1`, and `(m_0, mu)` = `(4 000, 2 000)`, `(8 000, 4 000)`, `(16 000, 8 000)`; if one has no root the test names the nearest grid point that has), the solved `rho^2` returns the chosen `mu` to `1e-6` relative.
- **P-old.** At one SPECTRUM1 survivor (the median-lifetime one of `triplet::survivors()`), taking `mu` from its record and solving returns a root within `1e-3` of its own `rho^2`, and at that root the lifetime agrees with its record to `1e-2` relative.
- **P-loop.** `loop_f(mu, m^2, m^2 (1 + 1e-6))` times `m^2/mu` is within `1e-3` of 1 for `mu = 3 000`, `m = 300 000`; and `loop_f(6 000, 5 900^2, 1 900^2)` is `0.14e-3` per GeV to 10 %.
- **P-decouple.** Between the two solved points `(M_1/2, mu, a, Delta) = (1 000, 4 000, 0, 1)` at `m_0 = 32 000` and at `m_0 = 320 000` (not grid values; solved the same way), the lifetime ratio lies in `[1e3, 1e5]` and `Delta_b` falls by a ratio above 20. If either point has no root the test fails and names it.
- **P-solver.** A solver planted to return the first bracket's midpoint without bisecting fails P-root.
- **P-triplet.** Doubling `M_HC` multiplies the lifetime by 4 to `1e-9` relative.

## Credit, to be checked before any results line cites it

Heavy scalars reviving the minimal supersymmetric SU(5) against `p -> K+ nu-bar` (Hisano, Kobayashi, Kuwahara, Nagata, 2013), and the tension between the bottom threshold of Yukawa unification and proton decay in SO(10) (Dermisek, Mafi, Raby, 2000; Blazek, Dermisek, Raby, 2002). Recalled, not opened.

## Amendment, before the run (after the plants' first run: 5 of 6 passed, P-decouple found no root)

The solve as frozen cannot find a root at heavy scalars, which is the campaign's whole region. At `m_0 = 32 000`, `mu = 4 000` the Higgsino mass falls from above the target to zero inside one step of the `rho^2` scan (the step moves `mu^2` by `0.25 m_0^2`), so the root lies between a defined value and an undefined one, and step 2 asked for two defined neighbours. No scan number has been computed. The rule changes as follows; nothing else does.

2'. A bracket is two neighbouring values of the scan where either (a) both are defined and `mu − mu_target` has opposite signs, or (b) one is defined with `mu > mu_target` and the other is undefined (the edge of electroweak symmetry breaking, where `mu` falls to zero). In the bisection an undefined midpoint counts as below the target. Bisect until `|mu − mu_target| <= 1e-9 mu_target` at a defined midpoint or 200 halvings, whichever is first (the frozen `1e-10` in `rho^2` moves `mu` by up to `1e-10 m_0^2/(2 mu^2)` relative, `8e-4` at the grid's corner, so the stop is now on `mu` itself).

2''. A bracket gives a root only if its best defined midpoint has `|mu − mu_target| <= 1e-6 mu_target`. This guards case (b): where the spectrum is undefined for another reason (a negative mass squared), `mu` does not pass through the target and the bracket is discarded. The roots counted in step 3 are the brackets that pass.

P-root, P-old, P-solver and P-decouple are unchanged and now test this rule. Reported with the run: how many roots came from case (b).
