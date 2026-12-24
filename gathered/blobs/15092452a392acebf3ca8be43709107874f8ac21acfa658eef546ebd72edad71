# DIAL-1 stake: can a slow drive move where a read falls?

Frozen 2026-12-02 after one adversarial review (a Sonnet reader; its runs were off this stake's point: 8 modes per axis, `Phi` 1.5 and 3, other strengths and cycle counts). The review overturned three things in the draft, and they are changed here before any staked run: the direction of the axis drive's shift depends on `Phi` and is not staked; the drives are weakened so that the run sits where the shift is linear; and the swinging drive is read by a fit over its phase. Campaign 105.

## The question

A read's placement among the beat's three frames is, in the frame's wager, a particle's step bits.
The beat is far too fast to address. The question is whether something slow can move the
placement's share: a drive that lasts many beats and knows nothing of the beat's inside, set at a
chosen phase of the history.

## The model

S1R's modes, beat and read with exact turns (`engine/kernel/SPEC_S1R.md` §1, §2; 4,096 modes; beat P's
fifteen sub-steps; `g = 1 - cos`; `n` at 60 degrees), the history moving as there: `delta_t = (Phi / T)
(1 + t / T)`, `h_t = (2 / T)(1.5 - t / T)`, `Phi = 2`; `T = 128, 256, 512` beats; `D_T(place) = T (P(place) - P(0))`,
`D = 2 D_512 - D_256`; the fractions `F_1 = D(5) / D(15)`, `F_2 = D(10) / D(15)`. Undriven they are `0.333129`
and `0.666519` (BEAT-CYCLE-1, R1). A drive multiplies the turn of some sub-steps in beat `t` by
`1 + eps c(t)`:
- **A, the even drive:** every sub-step; `c(t) = cos(2 pi 4 t / T + phi)`, `phi = 0, pi/2`; `eps = 0.06`.
- **B, the still axis drive:** only the sub-steps along axis 1; `c = 1`; `eps = 0.03` and `0.06`.
- **C, the swinging axis drive:** only the sub-steps along axis 1; `c(t) = cos(2 pi 4 t / T + phi)`,
  `eps = 0.05`, `phi = 0, pi/2, pi, 3 pi/2`. Its mean over the history is zero.

## Paper results (before the run)

To first order in `1 / T` a placement's `D` is the sum, over the sub-steps before the read, of the
mean over modes of that sub-step's phase times the mode's later response `W`. If every axis's
sub-steps carry the same function of that axis's momentum, `W` is symmetric in the axes whatever
the history does, and each frame carries a third. So **an even drive cannot move the fractions,
at any strength or phase.** It can change `D(15)` itself.
It can change `D(15)` itself. At finite `T` the Richardson remainder leaves a small shift that grows
with the drive's strength and frequency; the bar below is set by it.
An axis drive breaks the symmetry: the three frames hold axis 1 as two unit steps, one double
step, and two unit steps, so a heavier axis 1 changes the frames' shares at first order in `eps`.
The size and the direction depend on the later response `W` and on `Phi` (the review's runs found the
direction reversing between `Phi = 1.5` and `3`); neither is staked. For the swinging drive the shift
is linear in the drive while the drive is weak, so over the drive's phase it is a sinusoid: its
size is set by the history and its sign by the phase at which the drive is set.

## The instrument (`engine/crates/holon-closure/examples/dial1.rs`)

The run of BEAT-CYCLE-1's R1 with the drive added. For each case: `D(15)`, `F_1`, `F_2`, and the shifts
`dF_1`, `dF_2` from the undriven values computed in the same run.

## Staked

- **D0.** Undriven: `F_1`, `F_2` equal `0.333129`, `0.666519` to the six figures.
- **D1, the even drive.** For `phi = 0` and `pi/2`: `|dF_1|` and `|dF_2|` below `0.0007` (0.2 % of a third,
  R2's bar). Reported: the change in `D(15)`.
- **D2, the still axis drive.** At `eps = 0.06` the larger of `|dF_1|`, `|dF_2|` exceeds `0.0007` and is
  more than four times the largest shift of D1. That same shift at `eps = 0.06` is between 1.6 and
  2.4 times its value at `eps = 0.03`. Reported: the signs.
- **D3, the swinging axis drive.** Fit `dF_1(phi) = a cos phi + b sin phi + c` to the four phases. The
  amplitude `sqrt(a^2 + b^2)` exceeds `0.0007`, and the part the fit cannot hold (the alternating
  component, `(dF_1(0) - dF_1(pi/2) + dF_1(pi) - dF_1(3 pi/2)) / 4`) is under 30 % of the amplitude.
  Reported: `a`, `b`, `c` for `F_1` and `F_2`.
- **Plant.** The still drive on all three axes alike (`eps = 0.06`) is a rescaling of `Phi` to `2.12`:
  `|dF_1|`, `|dF_2|` below `0.0007`.
- **Branches**, the first that applies. B1: D0 or the plant fails: instrument fault. B3: D1 fails:
  the even drive moved the share beyond the remainder, with the values. B4: D2 or D3 fails: an
  uneven slow drive does not move the share as argued, with the values. B2: all hold: in the model
  a slow drive moves a read's placement share if and only if it treats the axes unequally, and a
  swinging one by an amount and sign set by its phase.

## What it decides, and what it does not

Whether the model has a slow handle on the step bits, and what kind. On B2 the handle is
unevenness between the axes, which cuts both ways. If charge is the placement share, an uneven
slow influence would shift individual shares; whether the total over a family stays neutral is
not tested here. The measured neutrality of ordinary matter (the proton's and electron's charges
cancel to about one part in `1e21`, a figure from memory and not yet opened) would bound any such
shift that does not cancel, and the frame then owes a reason the shares are exact. The run does
not say that any laboratory field acts as such a drive, and it is not an experiment on matter.
