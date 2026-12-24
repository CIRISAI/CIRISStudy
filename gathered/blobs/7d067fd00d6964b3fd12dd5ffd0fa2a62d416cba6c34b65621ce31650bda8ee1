# COSMO-POINT-1: the frame's background as one point against the survey's distances

FROZEN 2026-12-09 after one adversarial review by a fresh reader, its fixes applied in one pass. The draft as
reviewed and the review are `cosmo_point1_prefreeze/STAKE_DRAFT_as_reviewed.md` and `cosmo_point1_prefreeze/REVIEW.md`;
the review found 4 blockers and 13 further points, each answered in section 8. No code for this stake exists and no
distance has been computed at point F. The background half of campaign 58. Records will be
`conformance/unify/cosmo_point1_runs/`.

## 0. The spine and the record, read first

- `StraightLine.lambda_cell_area`, `StraightLine.step11_cell_and_two_portions`: dark energy as a count of frames,
  `Lambda x cell area = 3 / N^2`, and `w = -1`.
- `Locks.dark_to_baryon`, `Forced.dark_ratio_and_neutron`: `16/3`, the sixteen's squared charge against the
  proton's. Point F reads it as `omega_c / omega_b = 16/3`, the mass reading whose derivation is owed to campaigns
  139 and 136.
- `TABLE_ROWS1_NOTE.md`, section 5b: from `eta = 6.10e-10` alone, `Omega_b h^2 = 0.02232` and
  `Omega_c h^2 = 0.11905`; with the dark-energy scale, `h = 0.673` and a share of `0.687`.
- `NU_GAPS1_STAKE.md`: the lightest neutrino is the dark-energy scale, `m1 = M_Pl (3 / 8 pi)^(1/4) / sqrt N`,
  `2.2404` meV at the measured `N = 1.026028e61`; the second and third are `4 m1` and `(12 + 6 sqrt 3) m1`.
- `COSMOLOGY_THRESHOLDS_RULINGS.md` (2026-12-09): the steelman's neutrino clause as written and its reading.

**What has been seen before this freeze:** the published statements that the survey's distances sit `2.3` sigma from
the CMB's fixed-dark-energy fit (arXiv:2503.14738) and `2.2` sigma with the Lyman-alpha full shape added
(arXiv:2607.27410). The reviewer's checks, all off point F: at the CMB's 2018 point read as this stake's draft read
a point, `chi2 = 32.3` on the 13 distances, `21.7` above the survey's own fit; moving that point's share by its own
published error of `0.0073` gives `15.3` and `61.2`. At point F only `h`, `m1` and the densities of section 2 have
been computed. No distance and no `chi2` at point F, Z or F1 exists.

## 1. The question

The published bounds on the neutrino sum come from a model with free background numbers. The frame's background
has two measured numbers, the baryon count and the horizon, and nothing fitted to distances. **How far is that
point from the survey's distance table, once the errors of its two measured numbers are carried?**

## 2. Definitions

- **Constants.** `M_Pl = 1.220890e28` eV; the critical density at `h = 1`, `8.09616e-11 eV^4`
  (`1.05371e-5 GeV cm^-3`, `hbar c = 1.973269804e-5` eV cm); `T0 = 2.7255` K, `k_B = 8.617333262e-5` eV/K;
  `T_nu = (4/11)^(1/3) T0 (3.044/3)^(1/4)`.
- **The model.** Flat; photons at `T0`; three neutrinos at `T_nu`, each mass's density by the exact Fermi-Dirac
  integral; baryons; cold dark matter; a constant dark energy.
- **Point F, the frame's.** Measured: `omega_b = 0.02232` (from `eta = 6.10e-10` and `T0`) and `N = 1.026028e61`.
  From them: `omega_c = (16/3) omega_b = 0.119040`; `m1 = 2.240357` meV, `4 m1`, `(12 + 6 sqrt 3) m1`, sum
  `61.3685` meV; `rho_Lambda = m1^4`, `0.311163` of the critical density at `h = 1`; and
  `h^2 = rho_Lambda / rho_c100 + omega_b + omega_c + omega_nu + omega_gamma`. Hand values: `h = 0.673208`, share
  `0.686579`, `Omega_m = 0.313367` (baryons, dark matter and neutrinos), `omega_nu = 0.0006607`,
  `omega_gamma = 2.4729e-5`. The closure root is held to `1e-13` in `h`.
- **Point Z.** Point F with massless neutrinos. **Point P, a control.** The CMB's 2018 point: `omega_b = 0.02237`,
  `omega_c = 0.1200`, `h = 0.6736`, one neutrino of `0.06` eV.
- **Family G.** The survey's own fixed-dark-energy fit: 2 numbers fitted, `Omega_m` (neutrino included) and
  `h r_d`, with one neutrino of `0.06` eV, `N_eff = 3.044` and `h = 0.68` in the radiation term.
- **The sound horizon.** `r_d = 147.05 Mpc x (omega_b / 0.02236)^-0.13 (omega_bc / 0.1432)^-0.23 (N_eff / 3.04)^-0.1`
  with `omega_bc = omega_b + omega_c` and `N_eff = 3.044` (arXiv:2503.14738, its equation for `r_d`). Its accuracy
  is carried as `sigma_rd = 0.1 %`: at the CMB's 2018 point the readings of its two slots span `147.07` to `147.24`
  Mpc against the published `147.09`. The equation's text is checked against the source when the instrument is
  built; a difference is fixed by an amendment committed alone.
- **Data D.** The survey's public table, 13 numbers in 7 redshift bins, and its covariance:
  `conformance/sources/desi_dr2/desi_gaussian_bao_ALL_GCcomb_mean.txt` (sha256 `9ac154ab...640585`) and
  `..._cov.txt` (sha256 `252a1432...86e509`), as downloaded on 2026-12-09 from the collaboration's public data
  release. Bins are uncorrelated with one another.
- **The covariance graded.** `C = C_D + J S J^T + sigma_rd^2 m m^T`. `S` is the diagonal of the measured errors of
  point F's two measured numbers: `omega_b`, `0.00015`; `ln rho_Lambda`, `0.0267`, the sum of the relative errors of
  the share (`0.0073 / 0.6847`) and of `H0^2` (`2 x 0.54 / 67.36`) in the CMB's 2018 fit, from which `N` was taken
  and which that fit moves together. `J` is the central-difference derivative of the 13 model values at point F in
  those two numbers; `m` is the 13 model values at point F.
- **The read.** `Dchi2_F = chi2_F - chi2_G,min`, both on `C`, with its tail probability `p_F` on 2 degrees of
  freedom. Reported and not graded: `chi2_F` on 13 degrees of freedom; the same with `C_D` alone; `chi2_Z`,
  `chi2_P`; and the 13 pulls at point F, bin by bin.

## 3. Instrument and gates (a red gate means no staked read is taken)

**Kernel tier.** No kernel lane carries a one-variable distance integral. As RANK-JOIN-1's closed forms: the
lane's host (Node) and a Rust referee in `holon-unify`, which agree to every printed figure. Rust is the referee.
Every build and run through the scheduler where it is in force:
`grace-sched run --owner holon --kind "COSMO-POINT-1" --peak 1 --priority low --wait 86400 -- <cmd>`.

- **G-C1, the survey's own fit.** On D with `C_D`, family G's minimum is at `Omega_m = 0.2975` and
  `h r_d = 101.54` Mpc, each within `0.1` of the published error (`0.0086` and `0.73`). The published figures are
  posterior means, so the margin is about half the tolerance.
- **G-C2, the integral.** Each distance at 2 Gauss-Legendre orders, 64 and 128 points, agrees to `1e-8` relative
  at all 7 redshifts.
- **G-C3, two instruments.** Host and referee agree to `1e-10` relative on all 13 model values at point F.
- **G-C4, the neutrinos.** (a) A test mass of 1 eV at redshift 0 gives `m n_nu` within `1e-5`, with
  `n_nu = 3 zeta(3) T_nu^3 / (2 pi^2)`. (b) At redshift `1e4` the three masses' density equals the massless density
  within `1e-4`. (c) The three masses' density over `sum / 93.14 eV` is `1.00269` within `1e-4`.
- **G-C5a, the formula's transcription.** At its reference point the formula returns `147.05` to `1e-10`, and at
  `omega_bc = 0.1300` it returns `147.05 x (0.13 / 0.1432)^-0.23` to `1e-10`.
- **G-C5b, the formula's accuracy.** At point P the formula is within `sigma_rd` of `147.09` Mpc.
- **G-C6, point F's construction.** `h`, the share, `Omega_m`, `m1` and `omega_nu` equal section 2's hand values to
  `1e-6` relative.
- **G-C7, the surface.** Point F's 13 values are reproduced by a member of family G to `1e-4` relative.

## 4. Plants (each must turn its gate red; each is nonzero in the sector the plant acts on)

- **P-C1:** the two ratios of the bin at redshift `0.51` exchanged in the data. G-C1 must fail.
- **P-C2:** `w = -0.9` in the model. G-C1 must fail.
- **P-C3:** 1 quadrature order cut to 4 points. G-C2 must fail.
- **P-C4:** the referee's neutrinos made massless. G-C3 must fail.
- **P-C5:** the exponent of `omega_bc` given the opposite sign. G-C5a must fail.
- **P-C6:** a synthetic data vector equal to point F's model values must give `chi2_F = 0`; and the same with 1
  published error added to the Lyman-alpha bin's first entry alone must give `chi2_F = 1 / (1 - r^2)` on `C_D` to
  `1e-8`, `r` that bin's correlation in the file.
- **P-C7:** `omega_c = 5.364 omega_b`. G-C6 must fail.
- **P-C8:** the lightest neutrino's momentum dropped. G-C4 (c) must fail.

## 5. Forecast, before the run

TENSION, in its lower half. The CMB's point with no errors carried stands `21.7` above the survey's fit; the
errors of point F's two measured numbers are as large as the survey's own, and carrying them returns the read to
the size the survey reports against the CMB, `2.3` sigma.

## 6. Outcomes: exactly one, on `p_F`; NOT READ takes precedence

1. **NOT READ.** A gate of section 3 is red or a plant is not caught.
2. **FITS.** `p_F >= 0.0455003` (inside 2 sigma).
3. **TENSION.** `0.0026998 <= p_F < 0.0455003` (2 to 3 sigma).
4. **AGAINST.** `5.733e-7 <= p_F < 0.0026998` (3 to 5 sigma).
5. **EXCLUDED.** `p_F < 5.733e-7` (beyond 5 sigma).

## 7. What the outcome states, and what it does not

- It gives the background half of campaign 58: the frame's point, with the errors of its measured numbers, against
  the distances. The bound recomputed with the frame's own perturbations stays campaign 58's.
- The steelman's clause and its reading of 2026-12-09 are unchanged by any outcome.
- `chi2_F - chi2_Z` is what the frame's neutrinos cost in the distances; `chi2_F - chi2_P` is the frame's point
  against the CMB's; the 13 pulls say which bins carry the difference.
- It moves no row of the fair table.
- The survey's later Lyman-alpha values (arXiv:2607.27410) and the CMB's acoustic angle at point F are each their
  own stake: the first needs that paper's covariance read at the source, the second a recombination calculation at
  `3e-4`.

## 8. The review's findings and where each is answered

R1 the measured numbers' errors (the covariance graded); R2 point F defined once, by `N` and the record's
`omega_b` (section 2, with hand values); R3 (G-C4, P-C8); R4 (the sound horizon, `sigma_rd`, G-C5a, G-C5b, P-C5);
R5 (the read on 2 degrees of freedom, G-C7); R6 (section 5); R7 (section 0); R8 (section 7); R9 (point P); R10
(G-C6, P-C7); R11 (data D by file and digest, family G's settings, the root's tolerance); R12 (P-C6); R13 (G-C1);
R14 (P-C1, G-C2); R15 (section 6); R16 (section 7, the later values left to their own stake); R17 (the scheduler
line).

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-BAR-FROM-THE-READ, M-DEVICE-CLASS, M-SPINE-UNREAD, M-PROVENANCE-OVERREACH.

- M-PLANT-OBS, M-PLANT-SECTOR: each plant is built for this instrument and is nonzero in the sector the plant acts on.
- M-BAR-FROM-THE-READ: the edges are the tail probabilities of 2, 3 and 5 sigma, and the errors carried are the
  published ones, all fixed before any distance is computed at point F.
- M-DEVICE-CLASS: two instruments, host and referee, compared in G-C3; no device-specific value enters.
- M-SPINE-UNREAD: section 0 reads step 11 and the locks; the run reads the point they name against a table of
  distances, which no theorem of the spine fixes.
- M-PROVENANCE-OVERREACH: the digests say which bytes were read and nothing more. That the two files are the
  survey's table is checked by G-C1, which must return the survey's published fit from them.

witness: `CIRISHolon.StraightLine.lambda_cell_area`, `CIRISHolon.StraightLine.step11_cell_and_two_portions`,
`CIRISHolon.Locks.dark_to_baryon`, `CIRISHolon.Forced.dark_ratio_and_neutron`.
