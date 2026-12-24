# NU-GAPS-1 stake: the ratio of the two neutrino mass gaps, frozen before the next measurement

The second of the two open questions (`STEELMAN.md`, "The tower"). Written 2026-12-06, reviewed
once (`nu_gaps_prefreeze/REVIEW.md`, verdict "freeze after these fixes"; every fix is applied and
listed at the end), committed alone. No instrument is needed: every prediction below is a number
written here.

## What was already seen, in order

The rule below was found AFTER looking at the measured mass gaps. It earns nothing from any gap
already measured. The research lead keeps the record of the order, with times.

1. With the frame's identity value of the lightest mass, `m1 = 2.2404` meV, and the measured
   smaller gap `7.537e-5 eV^2`, the second mass is `8.966` meV, `4.002 +- 0.047` times `m1`.
2. With the measured larger gap `2.511e-3 eV^2`, the square roots of the three masses stand as
   `1 : 2.0005 : 4.7317 +- 0.012`.
3. `3 + 3^(1/2) = 4.73205` was found by scanning small forms `a + b c^(1/2)`. The family scanned
   was not recorded. The reviewer's reconstructions (285 to 390 forms) give the same single hit,
   with a chance expectation of 0.29 to 0.43.
4. Only then was a rule looked for. The reviewer enumerated 400 variants of the kind of rule below
   (velocity component, sign, exponent, which states, which way mass goes): 17 fit the second mass
   and exactly one, this one, also fits the third. The effective look-elsewhere factor is about 100
   to 400. **Both fits count as zero.**

`m1` does not depend on any measured gap: it comes from the measured horizon through the
dark-energy scale; the washout uses `m1` alone, and the joining constant uses no gap
(`FRAME_JOIN1_STAKE.md`, R2; checked in review). The walk's own value, `1.61` meV (the identity
value divided by `1.929^(1/2)`), is NOT used. At `1.61` meV the second prediction below would give a
smaller gap 48 % low, already dead. That the identity value is used is a choice, stated here.

## The rule

Paper 2 proves: patterns of period 8, 16 and 32 move at speed 1 along an axis; patterns of period 3
and 6 move at `(2/3)^(1/2)`, with components 0 and `+-3^(-1/2)` (on lattices whose size is a power of
two); patterns of period 4 move along one axis at speeds from 0 to 1, and exactly at 0 at the 368
rest modes.

Let a read move at light's speed along a line, and let `g = 1 - v`, where `v` is a pattern's speed
along that line. Three patterns are CHOSEN:

| pattern | `v` | `g` | mass `1/g^2`, as a multiple of the lightest |
|---|---|---|---|
| period 8, 16 or 32, against the read | `-1` | `2` | `1` |
| period 4, at rest | `0` | `1` | `4` |
| period 3 or 6, with the read | `3^(-1/2)` | `1 - 3^(-1/2)` | `(3 + 3^(1/2))^2 = 12 + 6 * 3^(1/2) = 22.3923` |

The rule does not say why the other period-4 speeds, the long returns that move across the read's
line, or the 3-or-6 patterns with zero component along it carry no mass. The three are chosen, not
selected by the rule.

## The predictions

- **R1 (no input at all).** In normal ordering,
  `Dm2_31 / Dm2_21 = (m3^2 - m1^2) / (m2^2 - m1^2) = ((12 + 6 * 3^(1/2))^2 - 1) / 15 = 33.3610`.
  This is the NuFIT convention `Dm2_3l` with `l = 1`. (The ratio `Dm2_32 / Dm2_21` is `32.3610`.)
  Today: `33.32 +- 0.90` (NuFIT 6.1). A result quoted only as `Dm2_ee` or `Dm2_mumu` counts only if
  its authors publish the conversion.
- **R2 (with `m1 = 2.2404` meV).** `Dm2_21 = 15 m1^2 = 7.5291e-5 eV^2` and
  `Dm2_31 = 500.415 m1^2 = 2.5118e-3 eV^2`; sum `61.370` meV. R2 is not independent of R1: its
  smaller-gap fit is the 1 : 4 fit above.
- **Ordering.** Normal. An established inverted ordering kills the rule, whatever R1 reads.

## R3: where the rule as written fails

The rule as written also assigns a mass to a period-3-or-6 pattern moving against the read:
`g = 1 + 3^(-1/2)`, mass `4 / (1 + 3^(-1/2))^2 = 1.6077 m1 = 3.602` meV. The census holds that
pattern (components are `+-3^(-1/2)`), so the rule forces it. If it is a light state that is produced
in the early universe or mixes with the three, it conflicts with the cosmological sum bound the
frame already uses (`61.370 + 3.602 = 64.972` meV against `64.2` meV, DESI DR2 with the CMB) and with
the measured number of light species (Planck, about 5 sigma). **So the rule as written is in tension
with data unless that state is never produced and never mixes, or a selection rule removes it.** No
selection rule is given or claimed. Until one is staked, R3 is an unmet requirement of the rule, and
no standing R1 or R2 may earn is carried to it. A selection rule is a new stake.

## The test, written before it is read

- **Read.** The first result, posted on arXiv or released by a collaboration with a dated version on
  or after the date of this commit, that states `Dm2_31 / Dm2_21` (or both gaps, in normal ordering)
  with a stated relative uncertainty on the ratio of **0.5 % or better**. The version posted first
  counts; later revisions do not reopen it. If two such results share a posting date, the reference
  is the one with the smaller relative uncertainty.
- **Sigma.** The side of the quoted interval facing `33.3610`, as one standard deviation. If a
  profile likelihood is given, the three-sigma interval is its `Dchi^2 = 9` interval. The two gaps'
  uncertainties are combined in quadrature unless a correlation is published with the result or its
  supplement.
- **Why three sigma and 0.5 %.** Three sigma is the convention here. Below 0.5 % precision a hit is
  nearly free. If the rule were false and the true ratio were drawn from today's measurement, the
  chance of landing within three sigma of `33.361` would be:

  | relative uncertainty of the new result | chance of a hit if the rule is false |
  |---|---|
  | 2.7 % | 0.97 |
  | 1.0 % | 0.70 |
  | 0.5 % | 0.42 |
  | 0.3 % | 0.26 |
  | 0.2 % | 0.18 |

- **Branches, exactly one fires:**
  - **K (killed).** The reference result is more than three sigma from `33.3610`, or the ordering is
    established inverted. The rule is dead and goes to the record.
  - **H (survives).** The reference result has relative uncertainty 0.5 % or better and lies within
    three sigma. The rule survives a test it could have failed; its standing is the table's chance
    above at that precision, no more. **No branch confirms the rule.**
  - **C (consistent, no standing).** A result with relative uncertainty worse than 0.5 % lies within
    three sigma. Reported; earns nothing.
  - **N (not read).** No qualifying result yet.
- **R2** is read the same way, each gap separately at `m1 = 2.2404` meV, only after R1 is H.

## What it does not claim

That the rule is derived from the walk. The walk fixes the speeds; the form `1/g^2`, the read at
light's speed along a line, its direction for each pattern, and the choice of three patterns are
assumptions. What would derive it: the mass of a neutral state from the self-energy of a returning
pattern under a read on the walk, which is not attempted here.

## What the review changed

1. The 468-form scan is stated as unrecorded, with the reviewer's reconstruction.
2. The `m1` band (`1.63` to `2.81` meV), which had no source in the record and made R2 untestable,
   is removed; R2 is read at the identity value, and the walk's own `1.61` meV is named.
3. R1 is named exactly (`Dm2_31 / Dm2_21`, normal ordering), with the `Dm2_32` value beside it.
4. H requires 0.5 % precision; a new branch C; the chance table is in the stake.
5. "Published", asymmetric errors, correlation and simultaneous results are defined.
6. R3 is restated as where the rule fails, with the sum bound and the light-species count.
7. "Exactly three ways" is corrected; the three states are stated as chosen.
8. The look-elsewhere count from the review is in "What was already seen".
