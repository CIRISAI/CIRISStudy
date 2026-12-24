# NU-FOURTH: the fourth state is a light weak-charged state at the neutrino's corner, not the charge-free word

witness: `NuFourth.mirror_fixes_corner`, `NuFourth.neutrino_word`, `NuFourth.free_word`, `NuFourth.fourth_weak_charged`,
`NuFourth.fourth_not_free` (`lean/CIRISHolon/NuFourth.lean`: 6 theorems, zero errors, no `sorry`, no `axiom`; the planted
"the neutrino's word has `4 T3 = 0`" refused by `decide`). Campaign 118. A derivation: no stake, no review.

## The answer

**What the fourth is.** The record reads a word at a corner of the zone: the corner bits are the three step bits, the beat
bit the first weak bit, and the second weak bit is forced by the corner's parity (`Forced.forced_iff`). The neutrino holds at
the origin corner (`Forced`, header); its word is `(F,F,F,T,F)`, `4 T3 = 2`, `12 Y = -6`, charge `0` (`neutrino_word`). The
walk's CPT is the mirror of the middle momentum, and the mirror carries each corner momentum, `0` or `pi`, to itself
(`mirror_fixes_corner`): it keeps a word's three corner bits. At the origin corner both allowed words carry weak isospin,
`4 T3 = 2` (beat on: the neutrino) or `-2` (beat off: the charged lepton, charge `-1`) (`fourth_weak_charged`). The word with
no charge under any force is `(T,T,T,F,F)`, at the all-`pi` corner (`free_word`), and no word at the neutrino's corner is it
(`fourth_not_free`). So the fourth, the mirror of the third neutrino, is a light state read by the weak force: a fourth light
neutrino at `12 - 6 sqrt 3 = 1.608` times the lightest, `3.60` meV (or, with the beat bit turned, a light charged lepton).

**The first orbit.** The same mirror takes the lightest to the heavy state (`NuOrbits.image_lightest_heavy`). By the same
theorems the heavy state keeps the lightest's corner and is not the charge-free word.

## Beside what is measured

A light state with the neutrino's weak charge is subject to all three.

| measurement | value | a fourth light weak-charged neutrino | source |
|---|---|---|---|
| light neutrinos from the Z's invisible width | `N_nu = 2.9840 +- 0.0082`; with the corrected luminosity `2.9963 +- 0.0074` | `4`, excluded by more than 100 standard deviations | LEP and SLD, "Precision Electroweak Measurements on the Z Resonance", Phys. Rept. 427, 257 (2006), hep-ex/0509008; the correction: arXiv:1912.02067 |
| light species in the early universe | `N_eff = 2.99 +- 0.17` (Planck with BAO) | about `4`, excluded by about 6 standard deviations when it is thermalised | Planck Collaboration, "Planck 2018 results. VI. Cosmological parameters", A&A 641, A6 (2020), arXiv:1807.06209 |
| the sum of the masses | `sum m_nu < 0.064` eV (95 %, DESI DR2 with the CMB, LCDM) | the four sum to `29 m1 = 64.97` meV, over the bound | DESI Collaboration, arXiv:2503.14738; the neutrino paper, `< 0.0642` eV, arXiv:2503.14744 |

Each value was read from the web search's summary of the paper, not from the paper opened. Search terms: "Z resonance
invisible width number of light neutrino species LEP precision electroweak measurements"; "Planck 2018 cosmological parameters
N_eff effective number of relativistic species constraint"; "DESI DR2 baryon acoustic oscillations neutrino mass sum upper
limit".

So the fourth light state the rows give is excluded by the Z's width: there is not a fourth in reality because a fourth
light state with the neutrino's weak charge would be counted at the Z, and the Z counts three.

## Ledger

| premise | kind | where |
|---|---|---|
| the forced reading of a word at a corner | theorem | `Forced.forced_iff`, `forced_charge` |
| the charges of a word | definitions | `StraightLine.isospin4`, `hyper12`, `charge6` |
| the neutrino holds at the origin corner | the record's statement | `Forced.lean`, header |
| the walk's CPT is the mirror of the middle momentum | theorem | `TravelCPT.travel_transpose` |
| the fourth is the third's mirror | theorem | `NuCount.image_same_turn`, `NuOrbits.cpt_v` |
| the measured values | measured | the table's sources |

The rule's rows read their patterns as returning modes; the record reads words at corners. Which corner word a returning
mode carries is the record's assignment of the neutrino to the origin corner, used here as stated.

Owed (campaign 118): a selection that removes the fourth, now pinned: whatever removes it removes a light weak-charged state.

## Prior art

The invisible width of the Z and the count of light neutrinos: the LEP collaborations, as cited. The light-species count and
the mass-sum bound: Planck and DESI, as cited. The sixteen's charges: the record's (`Forced.lean`, with the Harari-Shupe
table credited in `PRIOR_ART.md` row C7).
