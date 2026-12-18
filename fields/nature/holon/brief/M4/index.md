# M4, question by question

Written by `harness/brief.py` from `CIRISAI/CIRISHolon` at `fd430a564803`. Code only.

One file for each question, in the order the plan needs them. Each holds everything on record for it.

| Question | Words | Needs first | Experiments | Tied to it | Rules met, missed, unclear, not scored | Waiting for a person |
|---|---|---|---:|---|---|---:|
| [F8](F8.md) | Prove implementation equivalence | nothing | 3 | 10 test, 5 limit | 10, 0, 0, 0 | 5 |
| [F9](F9.md) | certify numerical and limit errors with replay | nothing | 9 | 16 test, 11 limit, 1 lesson | 23, 3, 4, 2 | 19 |
| [F10](F10.md) | audit each [master-chain hypothesis](conformance/unify/END_TO_END.md) against i… | nothing | 18 | 6 premise, 4 test, 11 limit, 3 background | 66, 5, 0, 1 | 29 |
| [A9](A9.md) | Derive multiple occupancy and collisions | nothing | 5 | 1 premise, 2 test, 3 background | 13, 2, 2, 2 | 6 |
| [A10](A10.md) | construct word, copy, charge and interaction sectors. | nothing | 4 | 3 premise, 1 test, 3 limit, 2 background | 11, 1, 0, 0 | 4 |
| [A11](A11.md) | Select a stationary reference state | A9, A10 | 3 | 4 limit, 2 lesson | 9, 7, 1, 1 | 5 |
| [A12](A12.md) | prove the retained observables represent physical measurements. | A9, A10 | 3 | 2 premise, 5 test, 13 limit, 3 background | 17, 5, 0, 0 | 6 |
| [A14](A14.md) | Prove the common microscopic rule induces the sector operators. | A9, A10, A11, A12 | 3 | 3 premise, 2 test, 4 limit | 13, 2, 0, 1 | 4 |
| [A1](A1.md) | Factor spin rotations | nothing | 2 | 2 premise, 2 background | 4, 1, 0, 0 | 2 |
| [A2](A2.md) | stream occupation tiles | nothing | 4 | 2 background | 3, 0, 0, 0 | 5 |
| [A3](A3.md) | reuse contact factors | nothing | 4 | 2 premise, 1 test, 1 limit | 12, 6, 0, 0 | 3 |
| [A4](A4.md) | Contract deeper opposite-pair returns including re-scattering. | A1, A2, A3 | 9 | 2 test, 5 limit, 2 lesson, 5 background | 19, 4, 0, 10 | 10 |
| [A5](A5.md) | bound the omitted graph without storing it. | nothing | 7 | 2 test, 1 limit | 18, 5, 0, 1 | 9 |
| [A6](A6.md) | Certify the tagged response and both derivatives within `1e-6` across the four … | A4, A5 | 7 | 3 premise, 10 test, 6 limit, 1 lesson, 3 background | 4, 4, 0, 2 | 8 |
| [A7](A7.md) | Derive separate controlled reductions for charged insertion and transverse link… | A4, A5, A12 | 3 | 6 limit, 1 lesson, 9 background | 10, 1, 0, 1 | 4 |
| [A8](A8.md) | Replay exact references, planted faults and independent kernel checks. | A6, A7 | 7 | 6 test, 3 limit, 6 lesson | 28, 1, 0, 0 | 20 |
| [A13](A13.md) | Control volume, momentum, long-time and continuum limits and their order. | A11, A12 | 10 | 2 test, 8 limit, 1 lesson, 1 background | 40, 3, 1, 3 | 16 |
| [B5](B5.md) | Identify the massive charged pole, spin, statistics and residue | A8, A13, A14, B6, B17 | 3 | 5 premise, 9 limit, 2 background | 14, 3, 0, 0 | 8 |
| [B6](B6.md) | Resolve the shifted node and winding obstruction | A9, A10 | 2 | 6 premise, 2 test, 4 limit, 2 lesson, 3 background | 5, 3, 0, 0 | 5 |
| [B17](B17.md) | normalize generators and charges. | A9, A10 | 7 | 3 premise, 1 test, 2 limit, 1 background | 31, 3, 0, 0 | 9 |
| [B1](B1.md) | HAND-8 compounded carrier | nothing | 3 | 1 premise, 2 background | 8, 1, 0, 1 | 0 |
| [B2](B2.md) | HAND-9 kept reader | nothing | 3 | 4 test, 1 lesson, 1 background | 9, 2, 1, 1 | 2 |
| [B3](B3.md) | PARTNER-SPEED-1 line D. | nothing | 3 | 1 premise, 2 test, 5 limit, 3 background | 10, 1, 0, 1 | 1 |
| [B4](B4.md) | Derive how the walk selects and holds the one-price strength. | B1, B2, B3, F3 | 8 | 5 premise, 5 limit, 5 background | 19, 1, 0, 1 | 10 |
| [F3](F3.md) | derive the local speed-turning contact. | nothing | 3 | 1 premise, 1 limit, 3 background | 5, 0, 0, 0 | 1 |
| [B7](B7.md) | derive gauge constraints and dynamics | A9, A10 | 5 | 2 premise, 4 test, 13 limit, 5 background | 15, 2, 0, 2 | 5 |
| [B8](B8.md) | Track an independent gapless transverse pole and damping | A8, A13, A14, B7, B17 | 7 | 1 premise, 5 limit, 1 lesson, 1 background | 25, 3, 0, 0 | 9 |
| [B9](B9.md) | extract temporal and spatial coefficients. | A8, A13, A14, B6, B17, B5 | 4 | 1 test, 1 limit, 1 background | 21, 3, 0, 0 | 7 |
| [B10](B10.md) | extract electric and magnetic stiffnesses | A8, A13, A14, B7, B17 | 4 | 1 premise, 2 test, 3 limit | 9, 2, 0, 6 | 7 |
| [B11](B11.md) | verify Ward identities including contact terms. | A8, A13, A14, B7, B17 | 4 | 5 test | 10, 5, 0, 1 | 7 |
| [B12](B12.md) | Test axes, diagonals and reflections | B5, B8 | 6 | 3 premise, 2 test, 2 limit, 1 lesson, 2 background | 22, 2, 0, 1 | 8 |
| [B13](B13.md) | Evaluate `Zx ZE − ZB Zt` across volumes | B4, B9, B10, B11, B12, B15 | 6 | 2 limit, 1 background | 19, 6, 0, 2 | 6 |
| [B15](B15.md) | relate the physical cone to the microscopic signal bound in common units. | B5, B8 | 1 | 1 premise, 6 limit, 1 background | 4, 1, 0, 0 | 3 |
| [B14](B14.md) | establish equality for all relevant species in the limit | B4, B9, B10, B11, B12, B15, B13 | 3 | 2 limit | 12, 2, 1, 1 | 8 |
| [B16](B16.md) | discharge [the cone theorem](lean/CIRISHolon/ContactEndToEnd.lean). | B4, B9, B10, B11, B12, B15, B14 | 0 | 2 premise, 1 test, 1 limit, 1 background | 0, 0, 0, 0 | 0 |
