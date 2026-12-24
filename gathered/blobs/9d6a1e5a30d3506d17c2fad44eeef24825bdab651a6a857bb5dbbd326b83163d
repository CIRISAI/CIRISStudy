# DRIFT-1 amendment 1 (2026-12-04, before any code): the time boundary

Committed alone, after the freeze and before the instrument. The stake reports a sudden turn-on of the drive without
staking it. A drive that is the same everywhere in space and changes at one moment is a boundary in time. Theorem T2
applies to it exactly: lattice momentum is conserved across it, and the quasi-energy is not. What the boundary can do
is split a pattern between the two bands at its own momentum: the part that stays in its band goes on (refracted in
time), and the part thrown into the other band moves the other way (reflected in time). This amendment makes that a
staked read.

**TB reads (exact walker and the two-band mode rule; all 108 patterns, each axis, `eps` in {0.0125, 0.025, 0.05}).**
- `R_k(eps)`: the weight in the other band just after a sudden turn-on from 0 to `eps`.
- `R_k(eps, tau)`: the same for a linear turn-on over `tau` beats, `tau` in {1, 2, 4, 8, 16, 64}.
- The velocity of the reflected part against minus the velocity of the transmitted part.

**Derived (gated, not predicted).** To lowest order `R_k(eps) = eps^2 |k_a <u_-|d_a u_+>|^2`, the stake's own
dressing overlap (plant 14 uses it). Gate G-TB: the walker's `R_k` at sudden turn-on equals the mode rule to the
packet tolerance of section 7. Momentum before and after: the stake's G-K.

**Staked (blind).**
- TB1: `R_k(0.05)/R_k(0.025)` lies in `[3.6, 4.4]` for every pattern whose `R_k(0.025)` is above `1e-10`. Branches:
  TB-QUADRATIC; TB-NOT (pairs listed).
- TB2: `R_k(eps, tau)` falls with `tau`: for every pattern read, `R(tau = 16) <= R(tau = 1)/10`. Branches: TB-FAST-ONLY
  (met: reflection needs a change faster than the pattern's own period); TB-SLOW-TOO (not met, patterns listed);
  TB-UNLISTED (opens a new stake).
- TB3: the reflected part's velocity is minus the transmitted part's to `1e-9` in each component. Branches:
  TB-RETRACES; TB-TURNS (the angle between them is reported).

**Values this adds to section 14.** The largest and median `R_k` at each `eps`; the `tau` at which `R` has fallen to a
tenth, in beats and as a fraction of the pattern's period; the same for the reference pattern at light's speed.

**Plants.** (17) the turn-on labelled sudden is made over two beats: G-TB red. (18) the reflected weight read in the
same band: TB3 and G-TB red.

**Not claimed.** Nothing here says what physical switch is this drive. A published optical time reflection is a change
of a material's index everywhere at once; that is a boundary of the same kind for light in a material, and no number
here is a prediction for it.
