# SELECT-1 — Consumer-Selected Closure as Compression, Tested on the Renderer (`ACUITY-B`): PREREGISTRATION

*Frozen 2026-11-28, committed alone before any code or sweep data (GitHub issue #4).
`OBJECT.md` (CORRECTION 2026-09-25, 2026-11-15) defines a tier as a closed view that its
CONSUMER carries. This freeze tests the compression form of the selection rule (Issue #4 §2)
on planted coupled/decoupled carriers and runs the first forward engine reading on
`holon-render`'s `ACUITY-B` scene (Issue #4 §3a: bits allocator vs. geometric box allocator
at equal work).*

## 1. Selection Rule (Compression Form)

Given a consumer target series $Y_t$ (held-out half of a trajectory, length $N$) and a
candidate closed summary $S_t$, fit linear-Gaussian predictors of $Y_{t+1}$ on the training
half without $S_t$ (`RSS_without`) and with $S_t$ (`RSS_with`) and evaluate on the held-out
half:

$$\Delta L(S) = \frac{N}{2} \log_2 \frac{\text{RSS}_{\text{without}}}{\text{RSS}_{\text{with}}} \quad \text{(bits)}$$

- **Derived threshold:** `threshold = 3.0 * max_{r=1..20} ΔL(S_shuffled^(r))` where each
  `S_shuffled^(r)` is a time-shuffled copy of $S_t$ on the same split (null floor derived
  per case, never a hard-typed constant).
- **Decision:** $S$ is **CARRIED** iff `ΔL(S) > threshold` (and `ΔL(S) > 1e-9` resolution
  floor).

## 2. Forward Engine Reading (`ACUITY-B`, Issue #4 §3a)

Carrier: `holon-render`'s 64-atom periodic 3D hydrogen lattice (`N_SIDE = 4`, `SUBSTEPS = 64`,
`FRAMES = 32`), with the 8 interior atoms inside the central `AcuityFrame` as the declared
consumer. Evaluated at two densities: `spacing = 3.0` bohr (dense interacting regime where
unobserved atoms strongly perturb the observed core) and `spacing = 10.0` bohr (the default
ACUITY-B scene).

For fine-atom budgets `k ∈ {8, 12, 16, 20, 24, 32, 40, 48, 56}` (always including the 8
observed atoms plus `k - 8` unobserved atoms):
- **Box allocator:** selects the `k - 8` unobserved atoms with smallest Chebyshev distance
  from the frame center (equivalent to expanding `AcuityFrame::half`).
- **Bits allocator (`SELECT-1`):** runs an 8-frame full pilot window, computes `ΔL_i` (bits
  added by unobserved atom `i`'s displacement to predicting the observed atoms' next-frame
  velocity increments on the held-out pilot half), ranks unobserved atoms descending by
  `ΔL_i`, and selects the top `k - 8` atoms as fine (`Sim::set_acuity_mask`).

Both allocators are run on the exact same `32`-frame evaluation window from the same
post-pilot checkpoint and graded against the full `64`-atom simulation (`RMS` deviation of
the 8 observed atoms in bohr, plus G1 momentum and G2 ledger gates).

## 3. Stakes, Each With Its Kill

| stake | criterion | kill |
|---|---|---|
| **SEL-1 — Compression rule & plants** | On `10` independent seeds, planted coupled summary **P-COUPLED** is marked `CARRIED` on `10/10` (`100%`) AND planted decoupled closed oscillator **P-DECOUPLED** is marked `REJECTED` on `10/10` (`100%`). | `< 10/10` on either plant → **KILLED** (instrument defective; SEL-2 is **VOID**). |
| **SEL-2 — `ACUITY-B` bits vs. box allocator (§3a)** | G1 (momentum) and G2 (energy ledger) pass on `100%` (`18/18`) of budget points (`9` budgets × `2` allocators) at `spacing = 3.0` bohr; AND across the intermediate budgets `k ∈ {12, 16, 20, 24, 32}`, the bits allocator achieves strictly lower mean observed-atom RMS deviation than the box allocator (`mean_rms_bits < mean_rms_box` at equal pair work). | G1 or G2 fails → **VOID**; `mean_rms_bits >= mean_rms_box` at equal work → **KILLED** (verbatim Issue #4 §3a kill: bits allocator does no better than box). |
| **SEL-3 — Default `10.0` bohr scene** | Same `9`-budget curve traced at `spacing = 10.0` bohr with G1/G2 passing `18/18` and both allocators' RMS and pair-saving curves reported (informational regime check: `0` violations of G1/G2). | Any G1/G2 failure → **KILLED**. |

## 4. Plants

- **P-COUPLED:** carrier is a `200`-step 2-variable linear-Gaussian autoregressive process
  where `Y_{t+1} = 0.6 Y_t + 0.5 S_t + noise` (`sigma = 0.1`); the coupling sector (`0.5 S_t`)
  is nonzero by construction. Must be `CARRIED` (`ΔL > 3 * max_null`) on `10/10` seeds.
- **P-DECOUPLED:** carrier is the same `200`-step process with an independent closed
  oscillator `S_t = cos(0.3 t + phi)` (`0.0` coupling into `Y_{t+1}`); the closed sector is
  nonzero in `S` and zero in `Y`'s dynamics by construction. Must be `REJECTED` on `10/10`
  seeds.

## 5. Out of Scope

Modifying `holon-render`'s force laws, ledger equations, or three-/four-body transition
accounting; running the off-grid lattice gas or CIRISKernel minimal-summary legs (separate
follow-ups).

---
witness: `Closed` (Object.lean), `mean_reading_le` (SceneCert.lean); SEL-1..SEL-3 are measured gates
**misfits:** M-PLANT-OBS, M-PLANT-SECTOR, M-FLOOR-UNSTAKED, M-EMPTY-SECTOR, M-STALE-INSTRUMENT, M-PLACEMENT-LOTTERY, M-BAR-FROM-THE-READ, M-VOLUME-SCALE, M-COND-PROBE — contacted and cited.
Carrier-sector statement (M-PLANT-SECTOR): every plant (P-COUPLED, P-DECOUPLED) names its carrier (`200`-step linear-Gaussian AR series) and the sector it acts on (nonzero `0.5 S_t` coupling vs. zero-coupling closed cosine oscillator), each nonzero in its declared sector by construction.
