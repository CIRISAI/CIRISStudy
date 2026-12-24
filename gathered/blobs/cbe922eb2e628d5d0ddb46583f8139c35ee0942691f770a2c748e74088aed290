# JOIN_INPUTS1 stake: the joining relation with the Higgs value and the neutrino coupling as stated inputs

Frozen 2026-12-02, before any number below is computed by machine. An adversarial reader reviewed the draft (compile check and hand arithmetic only, nothing run); its fixes, made before the run, are: the Y5 paper values rounded to their printed digits with a tolerance of 1e-5, the V2, Y1, Y2 and Y5 statements relabelled as instrument checks, the paper digits of the interval corrected, the scope of "what it decides" restated (the Dirac-mass interval is staked, the exclusion of v = 246 GeV is not), and the plants described as tests of the test expressions.

Campaigns 72 and 83.
Arithmetic on the joining relation of `engine/crates/holon-closure/src/frame.rs`; no claim about nature beyond the statements below.

## The question

FRAME-JOIN-1 (`FRAME_JOIN1_RESULTS.md`) fixed two inputs of the joining relation by choice and did not scan them: the Higgs value `v = 174` GeV and a neutrino Dirac coupling of one (`m = v^2/M*`, `DERIVE_N_NOTE.md`, "The seesaw chain"). This stake writes both as explicit inputs and asks, for each, what the joining ratio `r = N_pred / N_meas` does and which values the band `[1/2, 2]` leaves.

## The model

The relation is `frame.rs` `joining_constant` and `final_horizon_from_epoch`, unchanged: `N_pred = sqrt(3/8pi) (M_Pl/v)^4 / (h n*)`, `h = 1.66 sqrt(g*)`.
Written with the coupling `y_nu` as an input the heavy-neutrino relation is `m = y_nu^2 v^2 / M*`, `M* = T*`, `rho_Lambda = m^4`, so
`N_pred = sqrt(3/8pi) (M_Pl / (y_nu v))^4 / (h n*)`. The coupling and the Higgs value enter only as the product `m_D = y_nu v`, the Dirac mass, and `N_pred` goes as `m_D^-4`.
The engine function takes `v` only; the example passes `v_eff = y_nu v` to it and cross-checks against the closed form above written out in the example.

Fixed inputs, each from a record:
- `n* = 1.68561e4` frames per Hubble time, `g* = 228.75`, `v = 174` GeV, `sin^2 beta = 0.9996`, `m~ = 2.24` meV: the primary row of `FRAME_JOIN1_RUN.txt` (line "root 0 (primary: largest): n* = 1.68561e4 ... T* = M = 1.8767e16 GeV") and `FRAME_JOIN1_RESULTS.md`.
- `N_meas = 1.026028e61`: `FRAME_SUMMARY.txt` (`n_final`), from `Universe::new(67.4, 0.685)`.
- `r_1 = N_pred / N_meas = 1.92861` at `y_nu = 1`, `v = 174`: `FRAME_JOIN1_RUN.txt`, "N_pred = 1.97881e61 r = N_pred/N_meas = 1.92861".
- The value of `v` the record uses: `v = 174` GeV. The record's reason (`FRAME_JOIN1_STAKE.md`, R1 and the line after the table): the seesaw Dirac mass is `y_nu v_EW / sqrt 2 = y_nu x 174` with `v_EW = 246`; in the supersymmetric case `v_u = 174 sin beta`, which moves `v^4` by `0.08 %` and is carried through the washout strength `K` only, not through the joining constant. The record's own plant P-v ran `v = 246` as a wrong variant, `r = 0.48273`, outside the band.
- The coupling the frame's own spectra give: the record's run prints `lambda^2(m~ = 2.24 meV) = 1.389` for the primary row (`FRAME_JOIN1_RUN.txt`, the line after "N_pred = 1.97881e61"). Its code (`engine/crates/holon-baryo/examples/frame_join.rs`, variable `lam2`) is `lambda^2 = m~ T* / (v^2 sin^2 beta)` with `m~ = 2.24` meV, the lightest neutrino of the frame's normal-ordering spectrum (`m1`, from `N_meas` through `lightest_mass_mev`), `T* = M`. So the coupling the spectra give is `y_spec = sqrt(1.389) = 1.1786`. The rows for `m~ = m2 = 8.94` meV and `m3 = 50.18` meV use `lambda^2 = m~ T* / (v^2 sin^2 beta)` in the same way. The `m3` row belongs to the washout strength `K = 64`, which another stake reserves; this stake uses `m1` and `m2` only.

## Disclosure

I have seen `FRAME_JOIN1_RESULTS.md` and `FRAME_JOIN1_RUN.txt` before writing this: `r_1 = 1.92861`, `r(v = 246) = 0.48273`, `lambda^2 = 1.389`. The staked values below follow from those and from arithmetic. I have not seen any number this stake computes beyond them.

## Paper results (before the run)

1. **Scaling in `v`.** At fixed `n*`, `r` goes as `v^-4`: `r(246) / r(174) = (174/246)^4 = 0.2502975`. With `r_1 = 1.92861` this gives `r(v = 246) = 0.482726`, below the lower edge `0.5` by `3.5 %`. The record's `3.9952` is the inverse of this ratio.
2. **Scaling in `y_nu`.** At fixed `n*` and `v`, `r(y_nu) = r_1 y_nu^-4`. At `y_nu = 2^(1/4)` the ratio is `1/2` exactly, `r = 0.964305`; at `y_nu = 1.1` it is `1.1^-4 = 0.683013`.
3. **One parameter, not two.** `r` depends on `y_nu v` only: `r(v = 246, y_nu = 1) = r(v = 174, y_nu = 246/174 = 1.413793)`.
4. **The band in the Dirac mass.** `r in [1/2, 2]` is `m_D = y_nu v in [(r_1/2)^(1/4), (2 r_1)^(1/4)] x 174 GeV`, that is `(r_1/2)^(1/4) = 0.990954`, `(2 r_1)^(1/4) = 1.401421`, so `m_D in [172.426, 243.847]` GeV. At `v = 174` the band in `y_nu` is `[0.990954, 1.401421]`. `y_nu = 1` at `v = 174` is inside, `m_D = 246` GeV is `0.9 %` above the upper end.
5. **The coupling that gives r = 1.** `r = 1` at `y_nu = r_1^(1/4) = 1.178450` (`v = 174`). The spectrum's `y_spec = 1.1786` equals this to `9e-5`.
6. **An identity, stated as one.** For `y_nu` set by `y_nu^2 = m~ T* / (v^2 sin^2 beta)` with `T* = M_Pl / sqrt(h n*)`, `N_pred = sqrt(3/8pi) M_Pl^2 sin^4 beta / m~^2` for every `n*`, and `N_meas = sqrt(3/8pi) M_Pl^2 / m_light^2` with `m_light = lightest_mass_mev(N_meas) = 2.24036` meV. Therefore `r(y_spec) = sin^4 beta (m_light / m~)^2` for every `n*`: `0.99952` at `m~ = 2.24` meV, `0.062750` at `m~ = 8.94` meV. With the coupling taken from the spectrum the relation returns its own lightest neutrino; the horizon ratio at that coupling is `1` up to `sin^4 beta` and the rounding of `m~`. It is a consistency of two statements of the frame, not a test, and the stake says so. The informative quantity is the coupling interval of paper result 4: the relation reads the measured horizon for a heavy-neutrino Dirac coupling between `0.991` and `1.401` at `v = 174`.

## Staked

Tolerances are from the arithmetic alone: `1e-6` relative where a statement is pure scaling, `1e-9` where it is an identity of the floating-point function, and the printed digits of the record where a recorded number is reproduced.

- **V1.** `r(v = 174, y_nu = 1)` at `n* = 1.68561e4` equals `1.92861` within `1e-5` relative.
- **V2 (instrument check, B0).** `r(246) / r(174) = 0.2502975` within `1e-6` relative (the engine function, `v_eff = 246` against `174`).
- **V3.** `r(v = 246, y_nu = 1) = 0.48273` within `3e-5` relative.
- **V4.** The band edges in `m_D`: `172.426` and `243.847` GeV, each within `1e-4` relative; `174` inside and `246` outside.
- **Y1 (instrument check, B0).** `r(y_nu) / r(1) = y_nu^-4` within `1e-6` relative at `y_nu = 0.9, 1.1, 2^(1/4), 1.5`.
- **Y2 (instrument check, B0).** `r(v = 246, y_nu = 1) = r(v = 174, y_nu = 246/174)` within `1e-9` relative, and the engine function agrees with the closed form of the model section within `1e-9` relative at `(v, y_nu) = (174, 1), (246, 1), (174, 1.1786)`.
- **Y3.** `y_needed = r_1^(1/4) = 1.178450` within `1e-4` relative; the band in `y_nu` at `v = 174` is `[0.990954, 1.401421]`, each edge within `1e-4`.
- **Y4.** `y_spec^2 = 2.24 meV T* / (174^2 x 0.9996)` with `T* = epoch_temperature_gev(1.68561e4, 228.75)` equals `1.389` within `7e-4` (absolute; the record prints three decimals).

V1 and Y4 are the statements that can fail against the record. V3, V4 and Y3 are arithmetic on V1; the new content is the Dirac-mass interval and the interval in `y_nu`.
- **Y5 (instrument check, B0).** `r(y_spec) = sin^4 beta (m_light/m~)^2`: `0.99952` at `m~ = 2.24` meV and `0.062750` at `m~ = 8.94` meV, the identity holds within `1e-9` relative and the staked paper value within `1e-5` relative, at each of the three recorded roots `n* = 1.68561e4, 7.30602e3, 4.05537e4` (the identity does not depend on `n*`).

## Plants (all must be caught or the run is not read)

- **P-v3:** `v` entering as the third power, `N_pred ~ v^-3`. The V2 test applied to it must FAIL: its ratio is `(174/246)^3 = 0.3539`, `41 %` from `0.2502975`.
- **P-y2:** `y_nu` entering as the second power. The Y1 test at `y_nu = 2^(1/4)` must FAIL: it gives `r_1 / sqrt 2`, not `r_1 / 2`.
- **P-mix:** `y_spec` computed with `T*` at `g* = 106.75` while the join uses `g* = 228.75`. The Y5 test must FAIL: `r` is `0.6831` times the identity value (`T*` goes as `g*^(-1/4)`, `r` as `T*^-2`).

P-v3 and P-y2 test the test expressions (they are local re-implementations of the scaling, not the engine function); P-mix uses the real code path.

## Branches (first that applies, exhaustive)

- **B0, instrument fault:** V1, V2, Y1, Y2 or Y5 fails, or a plant is not caught. The run is not read.
- **B1, `v = 174` holds, `v = 246` does not, at fixed `n*`:** `r(174)` in `[1/2, 2]` and `r(246) < 1/2`. At `y_nu = 1` the band holds for the record's `v` and not for `246` GeV. The band in the Dirac mass is `[172.426, 243.847]` GeV, and the reading of `y_nu` free is that the relation reads the measured horizon for `y_nu` between `0.991` and `1.401`. Expected by the paper results.
- **B2, both in the band:** `r(174)` in `[1/2, 2]` and `r(246) >= 1/2`. Possible only for `r_1 >= 1.9976`.
- **B3, the record is not reproduced:** `r(174)` outside `[1/2, 2]`.

The verdict on the coupling from the spectra: Y5 holding means `r(y_spec) = 1` to `sin^4 beta` and the rounding of `m~`, reported as the identity of paper result 6; it is inside the band by construction.

## What it decides, and what it does not

`r(v)` is the derivative of the joining relation at the primary row's `n*` with the Dirac coupling held at one; it is not a re-solve. Raising `v` to 246 GeV also moves the washout strength `K = m~/m*`, since `m*` goes as `v^2`: with `m~` held at the frame's spectrum, `K` falls to `(174/246)^2 = 0.50` of itself and `n*` moves; with `y_nu` and the heavy mass held, `m~` goes as `v^2` too and `K` stays. Neither is re-solved here. The staked quantity is the interval of the Dirac mass `m_D = y_nu v` (172.4 to 243.8 GeV) at the recorded `n*`. Whether `v = 246` GeV is excluded is not decided here; that needs the two-sector walk at the moved `K`.

## Order of work

1. This stake, alone. 2. The example `engine/crates/holon-closure/examples/join_inputs1.rs` (reuses `frame.rs`: `joining_constant`, `final_horizon_from_epoch`, `epoch_temperature_gev`, `lightest_mass_mev`, `Universe`, `PLANCK_MASS_GEV`). 3. One run through `grace-sched`. 4. `JOIN_INPUTS1_RESULTS.md`.
