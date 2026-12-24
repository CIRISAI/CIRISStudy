# RENT-CUT-1 stake: a maintained state on the walk, its upkeep, and its decay when the upkeep stops

Frozen 2026-12-02 after one adversarial review (a Sonnet reader; its checks were run off this stake's point, at 8 modes per axis with other constants; findings folded in). Written before any number below is computed by machine at the staked point. Campaign 104.
The protocol is proposed bet 10 of `conformance/materials/vendored/materials_mechanism_bet.md`:
hold a state by paying for it, predict its decay from data taken while it is held, cut the
payment, compare.

## The model

The modes, the beat and the read are S1R's (`engine/kernel/SPEC_S1R.md` §1, §2) with exact turns:
4,096 modes, `k_a = 2 pi (m_a + 1/2) / 16`; a flavour vector `f` per mode, start `f = n = (sin 60deg, 0,
cos 60deg)`; beat P's fifteen sub-steps, each turning `f` about flavour axis 2 by `delta g(c k_a)`,
`g = 1 - cos`; one read per beat before sub-step 0, keeping the part of `f` along `n` and multiplying
the rest by `exp(-h)`. Here nothing changes through the history: `delta = 0.02` and `h = 0.02` in
every beat. Call one beat's map `M` (linear in `f`).
**The upkeep** is a pump after each beat: `f <- f + a (n - f)`, `a = 0.01`. **The held quantity** is
`rho`, the mean over modes of `f . n`. **The rent** of a beat is what the pump adds to `rho`:
`a (1 - rho_before)`.

## Paper results (before the run)

With the pump on, a beat is `f <- (1 - a) M f + a n`. So the steady state is `f_ss = a sum_j ((1 - a) M)^j n`.
Let `C(t)` be the mean of `n . M^t n` (the unpaid decay from a full start). Then:
- held: `rho_ss = a sum_j (1 - a)^j C(j)`;
- a small push `f <- f + eps n` while held relaxes as `chi(t) = eps (1 - a)^t C(t)`;
- after the cut: `rho_cut(t) = a sum_j (1 - a)^j C(j + t)`.
So **the decay after the cut is fixed by the response to a push taken while the state is held:**
`rho_cut(t) = (a / eps) (1 - a)^(-t) sum_j chi(j + t)`. And the first beat after the cut loses exactly
the rent: `rho_ss - rho_cut(1) = a (1 - rho_cut(1))`.
Both follow from the pump and the beat being linear (the second also needs the held state to
have settled). `chi` is a computed response to a push, not a measurement of fluctuations. They are
the algebra of the bet's protocol, in a model where it is exact; the run checks them on the engine's own walk and measures what
the argument does not give: how the decay goes.

## The instrument (`engine/crates/holon-closure/examples/rent_cut1.rs`)

1. Held: 4,000 beats with the pump. 2. The push: after the 4,000th pump a copy of the state gets
`f <- f + eps n`, `eps = 1` (the model is linear, so the push need not be small); both copies run 6,000
more held beats with the same pump; `chi(t)` is the difference of their `rho`.
3. The prediction for `t = 1..500` from `chi` alone (the sum over `j` up to `5,500`), computed and
written out before step 4 runs. 4. The cut: from the held state, 5,000 beats with no pump.
5. The restore: the pump back on for 4,000 beats.

## Staked

- **H1 held.** Over the last 100 held beats `rho` changes by less than `1e-12`.
- **H2 the books.** `|(rho_ss - rho_cut(1)) - a (1 - rho_cut(1))| < 1e-12`.
- **H3 the decay, predicted.** For every `t = 1..500`, `|rho_cut(t) - rho_pred(t)| < 1e-10`.
- **H4 the restore.** After step 5, `rho` is within `1e-12` of `rho_ss`.
- **Reported, with my expectation.** `rho_ss`; the rent per beat; the beats for `rho_cut` to fall to
  a half, a tenth and a hundredth of `rho_ss`; `rho_cut(5000) / rho_ss`. I expect the decay not to be
  one rate: the modes of small momentum turn slowly and keep `f` near `n` far longer than the rest,
  so a residue outlasts the bulk. I do not know its size.
- **Plant (i), a pump that is not linear:** `f <- f + a (1 - f . n) (n - f)`. H3 must fail (largest
  difference above `1e-6`); H2 fails with it.
- **Plant (ii), the wrong upkeep in the prediction:** the prediction made with `a = 0.011`. H3 must
  fail.
- **Plant (iii), a history that moves:** `delta` and `h` multiplied by `(1 + t / 10000)`, `t` counted
  from 0 at the start of step 2 and again from 0 at the start of step 4. H3 must fail.
- **Branches.** B1: H1 fails, or any plant does not fail H3: instrument fault. B3: H1 holds, the
  three plants convict, and H2, H3 or H4 fails: the paper results are wrong, with the values. B2:
  H1 to H4 hold and the plants convict: on the walk the protocol's algebra holds exactly, and the
  run's table says how the decay goes and how long a residue lasts.

## What it decides, and what it does not

Whether the kernel's walk carries the rent-cut protocol exactly, and the shape of the decay. It is
a linear model: H2 and H3 are forced by that, and H4 by the beat shrinking every state; the plants
show what breaks them. It is a check of the protocol's algebra on the engine's walk, not a test of
bet 10's claim: that needs the bench experiment, with noise and a fluctuation measurement. It says
nothing about any sample of material.
