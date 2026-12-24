# PARTNER-READ-1, amendment 3 (committed alone, before the gates are run again; no line has been read)

Stake `c1b25b6a`, amendments 1 (`24e3552b`) and 2 (`6211f38e`); tier PL `d610ef81`.

**What was seen.** The first gate run (`partner_read1_runs/first_gate_run/GATES.txt`): G-BIT green (10,688 of 10,688 raw
f64 equal), G-NODE green, G-CARRIER green (`0.758873`, `0.734556`); G-CONV red on its first clause only: the accepted
boxes at the four tolerances are `8, 120, 120, 288` (equal at `2e-5` and `5e-6`), none at the cap, the last step of
`Re` of the loop part `1.046e-9`. Each plant convicted its gate (P-CONV through `8` boxes accepted at the cap).

**The fault.** "Increases strictly" is not derived: the acceptance test is a threshold, and two tolerances can accept
the same boxes. The gate's purpose is that the finest tolerance refines and that nothing is cut by the cap.

**Item.** G-CONV reads: the accepted boxes do not decrease with the tolerance and the finest exceeds the coarsest; no
box is accepted at the depth cap at any tolerance; the last step of `Re` of the loop part is under `1e-6`. P-CONV
(depth cap `4`) stays nonzero in it (boxes accepted at the cap).
