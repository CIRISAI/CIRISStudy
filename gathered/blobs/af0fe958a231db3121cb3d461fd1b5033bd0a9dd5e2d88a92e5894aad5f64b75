# CROSS-RATE-1: where the light levels cross, computed from the form and held to the walk

**FROZEN 2026-12-14 by the lead, after one adversarial review (the revision is `12079ec1`).** The draft as reviewed is `34d78900`. The review is
`cross_rate1_prefreeze/REVIEW.md`, unchanged as sent. The answer to each of its 22 findings is in
`cross_rate1_prefreeze/REVIEW_RESPONSE.md`: every finding is accepted and applied in this one pass. Campaign 131, with
135 beside it. Branch `unify/cross-rate1`, made from `origin/main` at `23c7b2d4`. No code for this stake exists, and
nothing has been built, computed or run for it. Records will be `conformance/unify/cross_rate1_runs/`.

## What is computed and what is run

- **Computed from a formula.** The six-spin form (`SixSpin.cluster_form`) is a finite sum: every momentum's two levels
  are closed (`CarrierSpectrum.W_levels`). At each mode, the form's crossing strength `t_x` is the root, found by
  bisection in the read's strength, at which two named light levels have equal rates. From it come `Gamma_x,form`, the
  laws `kappa` and `lambda`, `C_form`, and each sector's leading-order value.

  **This is the finding.** It is computed before any lane job and printed first.
- **Run.** Lane R's kernel answers the walk's own fidelities at 45 cells. Its crossing, interpolated between the
  strengths that bracket it, holds the form to the walk (gate G-CROSS-FORM). The run tests the form. It does not supply
  the crossing.

## Seen when this was written

**Every number of RANK-RATIO-1** (`RANK_RATIO1_RESULTS.md`, `RANK_RATIO1_AMEND1.md`, `rank_ratio1_runs/logs/`), each
counting zero. In particular:

- All eight lines R-NOT-READ. The E3 lines stopped on G-SAME for `e_3`: fourth order at 36 of 72, 90 of 108 and 36 of
  108 modes; median `p` `3.447`, `3.906`, `2.901`. The E2 lines stopped on the mass order. At box 15, 18 of 72 modes
  entered: `E2O2` at strength `1/2`, `E2O1` at `3/4`.
- The entering counts for `E2O2`, `E2O1`, `E3O2`, `E3O1` on boxes 15, 21 and 27 at strengths `3/4, 1/2, 1/4`, as in
  `RANK_RATIO1_RESULTS.md`.
- The content names after amendment 1: `o_1` pair 1 odd, `o_2` pair 2 odd, `e_2` pair 2 even, at 9 of 9 cells on every
  box.
- `e_2`'s law at 72 of 72, 90 of 108 and 72 of 108.
- The crossing cells: 7, 5 and 5 of 9.
- G-EVEN's median angle between `u_1` and `u_-1`:
  - box 15: `1.3304e-2, 2.6602e-2, 5.3151e-2`;
  - box 21: `2.0637e-2, 4.1279e-2, 8.2597e-2`;
  - box 27: `1.0689e-2, 2.1378e-2, 4.2753e-2`;

  at `eps L = 0.020508, 0.041016, 0.082031`. The ratio `theta / (eps L)` is `0.649`, `1` and `0.521` on 15, 21 and 27.
- G-EVEN's smallest pair-1 split on box 21: `8.462e-6, 3.384e-5, 1.353e-4` at the three turns, a factor 4 per doubling
  of the turn.
- G-HEAVY to `1.110e-15`. G-FORM's medians `0.97198` to `1.03169`.
- The form's heavy level over `Gamma_b`: `1.21611`, `1.20201`, `1.16644`.
- `o_2 / o_1`: `3.9927`, `4.0053`, `3.9996`.
- The cost per request: `0.038`, `0.091`, `0.131` s. The second read: 36 of 36 tables equal.
- From MIRROR-1 (`MIRROR1_RESULTS.md`), box 21, turn `1/512`, strength `1/2`:
  - `o_1` `3.421e-6`, `e_2` `1.828e-6`;
  - orders `p = 1.998` and `3.837`, `q = 1.093` and `-0.929`;
  - `e_2`'s per-mode `p` from `2.763` to `3.993`, `q` up to `0.062`.

**The first draft's arithmetic, counting zero.** At that cell, `a = 2.45e-2`. With MIRROR-1's `q`, the two levels meet
at `Gamma_x = 6.0e-2`, between strengths `1/4` and `1/2`.

**What the review saw, word for word from its header.** "Nothing was built or run. No crossing, `C`, `kappa` or `lambda`
was computed at any staked cell. Each number marked (arith) is arithmetic on numbers already in the record ... The widths
below come from the design only: the five `ln Gamma_b`, the three `ln theta`, the three `ln L`, and the leading-order
`|q_o - q_e| = 2`. None of them uses a read value."

Its arithmetic is in `REVIEW.md`, each item marked (arith). Among it:
- `kappa = 0.909` at leading order from MIRROR-1's medians.
- The extrapolated asks `theta_sec = 0.33, 0.79, 1.44` rad.
- `delta_lambda >= 0.42` and `delta_kappa >= 0.17` from the first draft's widths.
- The cost of `25,920` requests a read.

**The forecast, from these numbers, counting zero.** X-ONE on both lines, as the first draft forecast. The review's
`kappa = 0.909` sits `0.09` from 1. This revision's zero cells are derived from the read (section 2), and their size is
not known before it.

## 0. The spine and the record, read first

witness: `CIRISHolon.StraightLine.step6_sixteen`
witness: `CIRISHolon.SixSpin.secular_det`
witness: `CIRISHolon.SixSpin.cluster_form`
witness: `CIRISHolon.MirrorSpin.worn_of_copy`
witness: `CIRISHolon.MirrorFamilies.odd_is_class_difference`
witness: `CIRISHolon.CarrierSpectrum.W_levels`

Notation: `c_t = 1 - sqrt(1 - t)` is the read's kept-branch factor at strength `t`, and `c` alone is a copy number.

- **Step 6** (`StraightLine.step6_sixteen`). The keystone holds three copies of the sixteen, and one read gives one copy a
  mass. The two light families' masses are owed (campaign 131).
- **The levels** (`SixSpin.secular_det`, `SixSpin.cluster_form`). Next to the six copies the kept map's levels are those
  of `H = (1 - c_t G) diag(z_c)`, `G = U A^-1 V / 2L`, `A = 1 - c_t R_reg(z)`.
  - `R_reg(z)` is a sum over the block's `2L` momenta.
  - Each momentum's two levels are `e^{± i Phi}` exactly (`CarrierSpectrum.W_levels`), so `R_reg` is a rational
    function of `z` with `4L` closed poles.
  - The light levels are its roots near the six poles. The record has no closed form for those roots, so the form
    computes them, mode by mode. The hypotheses of `cluster_form` (an invertible `A` and the six poles `D`) are
    constructed by that computation.
- **The names** (`MirrorFamilies.odd_is_class_difference`; RANK-RATIO-1 amendment 1). A level is named by its content:
  pair 1 odd, pair 2 odd, pair 2 even, and the rest, with the margin `theta^2`. This stake reads two crossings, each
  between two named levels, and no lone copy.
- **The two laws, and the variable of each (finding B1).**
  - **The odd level runs through the spin angle.** The read reaches an odd pair through the difference of its two spin
    vectors. `MirrorSpin.worn_of_copy` gives the copy-index square: the pair `c` is worn at `c^2` times the first. The
    rate is first order in the read and second order in the angle (`SIX_SPIN_FORM.md`, "The sizes of the two laws"):
    `r_o = a theta^2 Gamma`, with `theta` the angle between `u_c` and `u_-c`.
  - **The even level runs through the turn's level shifts.** The read wears the even three "only as far as the turn's
    levels move them onto it between reads" (`SIX_SPIN_FORM.md`). That is the split `D` between their levels and the
    heavy copy's, `D = |E_+2 - E_0|` for pair 2. The levels are second order in the turn (`MIRROR1_STAKE.md` section 0;
    the record's split grows 4 times per doubling of the turn), and the even rate is fourth order in the turn and one
    over the read: `r_e = b D^2 / Gamma`.
  - **The crossing.** `a theta^2 Gamma = b D^2 / Gamma` gives `Gamma_x = C chi`, with `chi = D / theta` and
    `C = (b/a)^(1/2)`. That holds at leading order. The variable of the crossing is `chi`, not `theta` alone.
- **Which variable each law tracks is computed before the run (gate G-VAR).** On the box of 21, at its middle turn, the
  form is evaluated twice:
  - once with the spin vectors of the turn and the levels of half the turn;
  - once the other way round.

  The odd level's rate must follow the spin vectors and the even level's the levels, each by the exponent above
  (section 4).
- **Equal values of both variables are not possible.** Each box has one turn parameter. `theta` and `D` both scale with
  the turn, but their ratio at a given turn is fixed by the box: `theta / (eps L) = 0.649, 1, 0.521` in the record. So the
  boxes are compared at **equal `chi`**, the crossing's own variable. The odd and even laws are then each printed per
  box in their own variable.

## 1. The question

The odd level of each copy pair and the pair-2 even level cross. Computed by the form:
- At what rate of the read do they cross, as a function of `chi`?
- Is the rate per unit `chi` free of the box?

Run on the kernel: does the walk's own crossing agree with the form's? With the crossing, what does the leading order
give for each measured sector, within the range the read covers?

## 2. Definitions, fixed before any run

- **Carrier.** V-C turned along direction 1 by `+eps`, branch C (copies `-3 .. 2`), as RANK-RATIO-1.
- **Boxes.** `L = 15, 21, 27`. G-COUNT gives 72, 108 and 108 mirror modes.
- **Turns at equal `chi`.**
  - `chi_L(eps)` is the median over the mirror modes of `|E_+2 - E_0| / theta_c=1`, from the referee's levels and spin
    vectors (`br3ref mirror`'s `.ref`, written with no lane job).
  - On box 21 the turns are `eps_j = 2^j / 1024`, RANK-RATIO-1's, so `chi_j = chi_21(2^j / 1024)`.
  - On 15 and 27, `eps_{L,j}` is the root of `chi_L(eps) = chi_j`, found by bisection in `eps` on the referee's
    arithmetic to relative `1e-9`.
  - Both are computed by the referee before any lane job, printed, and committed as `turns.txt` ahead of the first lane
    job.
- **The read.** Channel (a), C1, spin axis `(1,1,1)/sqrt 3`, place 0, read first and then the walk, tokens `54 b mod 2L`,
  512 beats.
  - Five strengths: `t = 7/8, 3/4, 1/2, 1/4, 1/8`.
  - `Gamma_b(t, L) = -ln[(1 - 3 c_t / L)^2 + 3 t / L^2]`, RANK-RATIO-1's closed form, which G-HEAVY holds:

  | box | `7/8` | `3/4` | `1/2` | `1/4` | `1/8` |
  |---|---|---|---|---|---|
  | 15 | `2.6162e-1` | `1.9845e-1` | `1.1323e-1` | `5.0808e-2` | `2.4293e-2` |
  | 21 | `1.8659e-1` | `1.4232e-1` | `8.1787e-2` | `3.6883e-2` | `1.7673e-2` |
  | 27 | `1.4490e-1` | `1.1086e-1` | `6.3974e-2` | `2.8936e-2` | `1.3882e-2` |

- **Cells.** 3 boxes by 3 turns by 5 strengths, 45 cells.
- **Starts and names.** `o_1`, `o_2`, `e_2`, built by `MIRROR1_STAKE.md` section 2 and named by amendment 1.
- **Modes of `e_2` (finding M7).** A mode enters a line's crossing only if both of these hold:
  - `e_2` follows its law there: `3.5 < p < 4.5` over the three turns at strength `1/2`;
  - the form's level nearest `e_2` carries the name pair 2 even at that mode.

  The count of modes excluded is printed per box.
- **The two lines (finding M6).**
  - X1: `o_1` (pair 1 odd) against `e_2` (pair 2 even), with `a_1` = the median over the entering modes of
    `G_{o_1} / (Gamma_b theta^2)`.
  - X2: `o_2` (pair 2 odd) against `e_2`, with `a_2` from `o_2` and the pair-2 angle.

  At leading order `o_2 = 4 o_1` (`MirrorSpin.second_is_four_times_first`), so `C_2 / C_1 = 1/2`. X1 and X2 are one
  reading at two offsets, and both are printed.
- **The form's crossing (finding M1), at a mode and `(L, j)`.** `t_x` is the strength in `[1/8, 7/8]` at which the form's
  two named levels have equal rates `-2 ln |z|`.
  - Bisection in `t` to relative `1e-9`, with the names recomputed at each `t` by amendment 1's rule.
  - The crossing is bracketed when the order of the two levels differs at `t = 1/8` and `t = 7/8`.
  - `Gamma_x,form = Gamma_b(t_x, L)`, and `Gamma_x,form(L, j)` is the median over the entering modes where it is
    bracketed.
- **The kernel's crossing (finding M2), at a mode and `(L, j)`.** The two adjacent staked strengths between which the
  order of `G_o` and `G_e` flips.
  - `ln Gamma_x` is the point where the straight lines through the two strengths' `ln G` against `ln Gamma_b` meet.
  - Its median over the entering modes is `Gamma_x,kern(L, j)`.
  - The five-point least-squares crossing is printed beside as a check, and the gap between the two is added to the
    width.
- **The widths, from the read (finding M3).** Each `(L, j)` cell has a median `m` over `n` per-mode values. Its width is
  `w = 1.58 (Q3 - Q1) / sqrt(n)`, the median's interval from the interquartile range.
  - For the form's crossing, `delta_x = w_form + |ln Gamma_x,kern - ln Gamma_x,form|`: the form's own scatter plus its
    measured departure from the walk.
  - For the kernel's crossing, `w_kern + |ln Gamma_x,kern - ln Gamma_x,lsq|`: its scatter plus the departure between its
    two locators.
- **The laws.** The joint least-squares fit over the 9 cells is
  `ln Gamma_x,form(L, j) = A + kappa ln chi_j + lambda ln L`. With `chi` equal across boxes by construction, `ln chi` and
  `ln L` are uncorrelated in the design.
  - Each slope's zero cell is `delta = max_i delta_x,i x sum_i |v_i|`, with `v_i` its least-squares weights.
  - `kappa`'s cell is centred on 1: `|kappa - 1| < delta_kappa`.
  - `lambda`'s cell is centred on 0: `|lambda| < delta_lambda`.
  - The allowed drift of the crossing across the boxes is `(27/15)^delta_lambda`, printed with the branch.
- **`C` at a reference (findings M4, S5).** `chi_0 = chi_21(1/512)`, the middle turn of box 21.
  - `C_form(chi_0) = exp(A + kappa ln chi_0 + lambda ln 21) / chi_0`.
  - Its band is the intercept's width at `chi_0`, `max_i delta_x,i x sum_i |u_i|`, with `u_i` the weights of the least-squares
    value at `(chi_0, 21)`.
  - `kappa` is printed as computed. `Gamma_x = C chi` is the leading order; the next order is `kappa - 1`.
- **The leading order's value for each sector (findings B2, S4).** For a sector with measured `m_2/m_3` and `m_1/m_2`
  (both band sets and both readings, as RANK-RATIO-1):
  - `theta_sec = ((m_2/m_3) / a_line)^(1/2)`;
  - `chi_sec = d_L theta_sec`, with `d_L = D / theta^2` on box `L`, read from the referee;
  - `Gamma_sec = C_form chi_sec (m_2/m_1)^(1/2)`.

  The even-first mass order is built into `Gamma_sec`. It is a value of the leading-order laws, and it carries a guard:
  - `theta_sec` is "beyond the read" past the largest angle read on that box, and `Gamma_sec` past `Gamma_b(7/8, L)`;
  - a value beyond the read is printed labelled "extrapolation of the leading-order laws", and no branch and no
    statement rests on it;
  - beside it is printed `theta_sec` with `m_3` taken as the form's heavy level in place of `Gamma_b`.
- **The measured ratios.** arXiv:2510.01312v2, the paper's own 1 sigma, carried as relative widths in quadrature:

  | set | sector | `m_2/m_3` | width | `m_1/m_2` | width |
  |---|---|---|---|---|---|
  | record point, Table 6, tan beta 50 (primary) | up | `2.6544e-3` | `0.0278` | `1.9787e-3` | `0.0329` |
  | record point | down | `1.5405e-2` | `0.0240` | `5.0000e-2` | `0.0240` |
  | record point | charged leptons | `5.0653e-2` | `0.00549` | `4.7448e-3` | `0.00507` |
  | Standard Model, Table 2, `1e16` GeV (beside) | up | `3.2555e-3` | `0.0233` | `1.9793e-3` | `0.0320` |
  | Standard Model | down | `2.1287e-2` | `0.0184` | `5.0388e-2` | `0.0218` |
  | Standard Model | charged leptons | `5.8870e-2` | `0.00481` | `4.7467e-3` | `0.00478` |

  Reading A takes a rate as a mass. Reading B takes a rate as a squared coupling, with each mass ratio entering squared.

## 3. Instrument and kernel tier

- **Kernel and runner.** Lane R's certified kernel `kernel.wasm` `6e83934a..0481` and its runner `mr1_run.mjs`
  `ce93adce..a5be`, at 2 threads.
- **Referee.** `br3ref mirror` and `br1ref` as RANK-RATIO-1 built them (`unify/rank-ratio1-run`, `5492e85e..`,
  `f28aae44..`).
- **The form.** `six_spin/sixspin_box.mjs` with amendment 1's content weights. Its crossing bisection is a new mode of
  the script, `cross`, written after the freeze. Its pin to `sixspin.txt` and `kept_branch.txt` (G-FORM-PIN) is
  unchanged.
- **Host and driver.** A new host `cross_rate1_runs/tools/cross_host.mjs` on `ratio_host.mjs`, and a driver on
  RANK-RATIO-1's. Their digests are bound at the run branch's first commit.
- **Order of the run.** The form's crossings and laws are computed first and committed. The lanes follow. No Python
  enters the repository.
- **Every job** runs through
  `grace-sched run --owner holon --kind "c131 cross-rate1 <stage>" --peak 1.5 --priority low --wait 86400 -- nice -n 19 <command>`,
  one at a time.
- **The kernel's tables are read twice,** in order, and compared on canonical digests.

## 4. Gates

A red gate of the whole read stops both lines. A gate marked *per line* stops only its own line (finding S2). G-SAME red
for `e_2` stops both lines, since both take `e_2` (finding M7).

- **RANK-RATIO-1's gates, on this stake's 45 cells:**
  - G-COUNT: EXACT, 72, 108 and 108 mirror modes, and 0 on the boxes of 9 and 18.
  - G-ZERO at five strengths: `abs(ln F(512)) <= 4L x 2^-52 x 512`.
  - G-HEAVY at five strengths: within `4L x 2^-52`.
  - G-EVEN: within `4 x 4L x 2^-52`.
  - G-TURN: EXACT.
  - G-BITS: 96 of 96 on each box.
  - G-FORM-PIN: EXACT.
  - G-ONE: `o_1`, `o_2` and `e_2` one rate at more than half of the modes, at every cell.
  - G-SAME with amendment 1's labels and margin.
  - G-FORM: medians in `[0.875, 1.125]`.
- **G-REPLAY.** The 9 box-21 cells at strengths `3/4, 1/2, 1/4` reproduce RANK-RATIO-1's canonical digests
  (`rank_ratio1_runs/logs/canon1_L21.txt` on `unify/rank-ratio1-run`): 9 of 9. EXACT.
- **G-CHI.** The measured `chi` at each box and turn equals its target within relative `1e-9`. The bar is the
  bisection's own tolerance. G-CHI red stops the read; it is a fault of the turn's bisection, not a law of `chi`
  (finding S6).
- **G-VAR.** At box 21, turn `1/512`, strength `1/2`, the form is evaluated with the spin vectors and the levels taken
  from different turns, `1/512` and `1/1024`.
  - The odd level's rate must move by `4^(±1)` within `0.125` when the spin vectors' turn halves or doubles: `theta^2`,
    the factor `4`.
  - It must move by at most `0.125` when the levels' turn changes.
  - The even level's rate must move by `16^(±1)` within `0.125` when the levels' turn changes: `D^2`, with `D` going as
    the turn squared.

  The `0.125` is the one-rate condition's width, the bar G-FORM uses.
- **G-BRACKET** (*per line*). At each of the 9 `(L, j)` cells, the form's crossing is bracketed at more than half of the
  entering modes, and so is the kernel's.
- **G-CROSS-FORM** (*per line*). At each of the 9 cells,
  `|ln Gamma_x,kern - ln Gamma_x,form| <= w_kern + w_form + 0.11778`.
  - `0.11778 = ln 1.125` is the one-rate width of a kernel rate, carried to the crossing at `|q_o - q_e| >= 2`.
  - Two rates each within `ln 1.125` move the crossing's log by at most `2 ln 1.125 / 2`.

## 5. Plants

Each plant is built for this instrument and pre-checked on its carrier before any line is read. Each is nonzero in the
sector the plant acts on. A plant fails when its gate or line stays as it was with the fault planted; 0 of them are left
so. Plants named *a check of the host* act after the computation.

| plant | the fault | gate or line | it fails when |
|---|---|---|---|
| RANK-RATIO-1's P-COUNT, P-ZERO, P-HEAVY, P-EVEN, P-TURN, P-BITS, P-FORM-PIN, P-ONE, P-SAME, P-LABEL, P-FORM | as there | as there | as there |
| P-REPLAY | one bit of one replayed table flipped | G-REPLAY | 9 of 9 equal |
| P-CHI | box 27 at box 21's turns `2^j / 1024` | G-CHI | G-CHI passes on 27 |
| P-VAR | the odd level's spin vectors and levels both taken at `1/1024` | G-VAR | the odd rate's move matches the spin-vector rule |
| P-BRACKET (finding M5) | every odd start's kernel rate times `(Gamma_b(1/8, L) / Gamma_b(7/8, L))^2` at every mode, and the same factor on the form's odd level | G-BRACKET | G-BRACKET stays green on either line |
| P-CROSS | the kernel's crossing taken at the adjacent strength pair one step above the true one | G-CROSS-FORM | G-CROSS-FORM stays green at every cell |
| P-BOX-CARRIER | box 27's form crossings computed at RANK-RATIO-1's turns (`21 x 2^j / (1024 x 27)`), whose `chi` differs from the target; the expected move of `lambda` is printed before | every line | `lambda` stays inside its zero cell, or the line does not fire X-BOX |
| P-LAW (a check of the host) | each `Gamma_x,form` times `chi^D`, `D = (2 delta_kappa + 1) sgn(kappa~ - 1)` with `sgn(0) = +1`, `delta_kappa` the unplanted value, `kappa~` the unplanted `kappa` | every line | `kappa` moves by other than `D` within `1e-12`, or the line does not fire X-LAW |
| P-BOX (a check of the host) | each `Gamma_x,form` times `L^D`, `D = (2 delta_lambda + 1) sgn(lambda~)` with the unplanted `delta_lambda` and `sgn(0) = +1` | every line not X-LAW | `lambda` moves by other than `D` within `1e-12`, or the line does not fire X-BOX |
| P-SECTOR (a check of the host) | `C_form` times 2 | every line | a printed `Gamma_sec` moves by other than a factor 2 within `1e-12` |

## 6. The lines

Two lines, X1 and X2, each with this table, taken in order; exactly one branch fires on each line. Printed beside every
branch:
- the counts tried: 2 lines (one reading at two offsets), 9 `(L, j)` cells, 5 strengths, 3 sectors, 2 band sets,
  2 readings of a rate;
- the excluded `e_2` modes;
- both crossings at every cell, the widths, `kappa`, `lambda`, the allowed drift and `C_form(chi_0)` with its band.

| branch | fires when | what it states |
|---|---|---|
| **X-NOT-READ** | a gate of the whole read red, or one of the line's per-line gates red | the line takes no read; the gate is printed |
| **X-LAW** (finding S1) | `|kappa - 1| >= delta_kappa` | the crossing goes as `chi^kappa`, `kappa` printed: the leading order's exponent 1 is not this carrier's at these turns |
| **X-BOX** | `|lambda| >= delta_lambda` | at equal `chi`, the crossing moves with the box, `lambda` printed |
| **X-ONE** | none of the above | the crossing is `Gamma_x = C chi`, with `C_form(chi_0)` one number of this carrier and read (the regime below), free of the box to within `(27/15)^delta_lambda` |

**Under X-ONE**, each sector's leading-order values `theta_sec`, `chi_sec` and `Gamma_sec` are printed with their bands
and the guard of section 2. Only values within the read's range are stated as this carrier's.

**Forecast.** X-ONE on X1 and X2, counting zero (see "Seen").

## 7. What each outcome states, and what it owes

- **X-ONE.**
  - It states: on this carrier and read the odd and even light levels cross at `C_form chi`, computed by the form and held
    to the walk by G-CROSS-FORM.
  - Where a sector's leading-order values lie within the read's range, it states the angle and the read's rate they give.
  - It owes:
    - the read's own rate and the hand's turn (campaigns 44, 133, 38, 130, 136), set against those values;
    - the word's spin for the spread between sectors (Candidate B);
    - the mixing (135);
    - the threshold corrections (136).
- **X-BOX.**
  - It states: at equal `chi`, the crossing moves with the box, `lambda` as printed.
  - It owes: the source, each candidate a run of its own. The candidates are:
    - the form's explicit `1 / 2L`;
    - the token track, fixed at 0 on 27 and moving on 15 and 21;
    - the next order in `chi`;
    - the read's rate with no box.
- **X-LAW.**
  - It states: the crossing's exponent in `chi` at these turns is `kappa`.
  - It owes: the next order of the two laws, from the form.
- **X-NOT-READ.** The gate that stopped the line, with its numbers.
- No outcome moves a row of the fair table by itself. The breaking of a democratic matrix into light families is the
  flavour-democracy programme's (Fritzsch and Xing; Harari, Haut and Weyers), credited by name. `PRIOR_ART.md` is read
  for a crossing of two light levels before any page calls it new.

## 8. Cost

- **The run.** 15 cells on each box, at 432, 648 and 648 requests a cell: 25,920 requests a read, 51,840 for the two
  reads. At `0.038`, `0.091` and `0.131` s a request at 2 threads, that is about 2,400 s a read.
- **Around it.** 15 G-ZERO jobs, the plant jobs and 6 referee jobs of 96 requests.
- **The form.** 45 form jobs, plus the crossing bisections: at most 30 form evaluations per mode, for 288 modes at each of
  the 3 turns.
- **The turns' bisection** runs on the referee alone.
- Nothing runs on the device.

misfits: M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL, M-PARITY-PROTECT, M-BAR-FROM-THE-READ, M-OPTIMUM-AS-VALUE,
M-VOLUME-SCALE, M-REGIME, M-BARE-CHARGE, M-PROVENANCE-OVERREACH, M-DEVICE-CLASS

- **M-PLANT-OBS, M-PLANT-SECTOR, M-CONTROL-CANNOT-FAIL.** Section 5 gives each plant with its gate or line, its sector and
  its failing outcome. The host checks are named as such, with shifts fixed from the unplanted widths.
- **M-PARITY-PROTECT.** The mirror names the levels, and the read takes the walk's inexact mirror.
- **M-BAR-FROM-THE-READ.**
  - The bands are the paper's 1 sigma.
  - The widths are the medians' intervals over the modes, plus the measured departures between locators.
  - G-VAR's and G-CROSS-FORM's `0.125` comes from the one-rate condition. G-CHI's `1e-9` comes from the bisection.
  - None is placed after a value of this stake is seen.
- **M-OPTIMUM-AS-VALUE.** No sweep meets a sector. `C` is a located crossing. Each sector's value is a leading-order
  formula's, guarded by the read's range.
- **M-VOLUME-SCALE.** The lattice's size is `lambda`'s variable over three boxes at equal `chi`.
- **M-REGIME.** The regime is stated below.
- **M-BARE-CHARGE.** "Charged leptons" names a sector; no charge is read.
- **M-PROVENANCE-OVERREACH.** Each digest names what it digests.
- **M-DEVICE-CLASS.** The lines' kernel half is read on the kernel's WebAssembly, bit for bit with the referee under
  G-BITS.

**The hypotheses this read constructs.**
- `cluster_form`'s `A` and `D`, by the form, mode by mode.
- `Gamma != 0`, the read on at five strengths.
- The first order in the angle of `worn_of_copy`'s pairs, at the staked turns. There the record's angle is linear in the
  turn to `1.2e-3`.

**The regime of every number here.**
- The walk: V-C turned along direction 1 by `+eps` at the turns of `turns.txt` (box 21 at `2^j / 1024`; 15 and 27 at
  equal `chi`), branch C.
- The boxes: 15, 21 and 27, with 72, 108 and 108 mirror modes.
- The read: 512 beats, the read first and then the walk at place 0, channel (a), spin axis `(1,1,1)/sqrt 3`, strengths
  `7/8, 3/4, 1/2, 1/4, 1/8`, token tracks `24 b mod 30`, `12 b mod 42`, `0`.
- The rates: light rates over beats 64 to 512, the heavy rate over beat 1 at `eps = 0`, in units of the beat.
- The measured side: the paper's Table 6 at `2e16` GeV, tan beta 50, partners at 3 TeV, zero threshold corrections
  (primary), and Table 2 at `1e16` GeV (beside), each at 1 sigma.
