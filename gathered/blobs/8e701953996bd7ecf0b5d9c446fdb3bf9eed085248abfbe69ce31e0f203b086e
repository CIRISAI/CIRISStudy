# LINKS-1 stake: the same one-dimensional chain with SU(2) and SU(3) links

Frozen before any run of `engine/crates/holon-unify/src/links.rs`. Question: replace the U(1) link of the chain `q8-mps` already runs by an SU(2) and an SU(3) link; does the walk confine the non-abelian way (Casimir scaling of the string, colour-singlet spectrum, the continuum meson mass)?

## 1. The Hamiltonian, exactly

Open chain of `L` (even) sites `n = 0..L-1`, `N` colours per site, fermion modes `ψ_{n,c}`, links `n = 0..L-2`. Kogut–Susskind, gauge fields eliminated on the open chain (Gauss's law with no external flux at either end), written in the units of Bañuls, Cichy, Cirac, Jansen and Kühn (PRX 7, 041046, their Eqs. 1–4):

```
H = (1/2a) Σ_{n,c} (ψ†_{n,c} ψ_{n+1,c} + h.c.) + m Σ_n (−1)^n ψ†_n ψ_n + (g²a/2) Σ_{n=0}^{L-2} L_n^a L_n^a
L_n^a = Σ_{m≤n} Q_m^a,   Q_m^a = ψ†_m T^a ψ_m,   tr(T^a T^b) = δ^{ab}/2   (T = Pauli/2, Gell-Mann/2)
```

Dimensionless `W = (2/(g²a)) H`, `x = 1/(g a)²`, `μ = 2 (m/g) √x`:

```
W = x Σ (ψ†_n ψ_{n+1} + h.c.) + μ Σ_n (−1)^n N_n + Σ_{n=0}^{L-2} L_n^a L_n^a ,   M/g = ΔW / (2√x)
```

The sector is the neutral one: `L N / 2` fermions, every colour number `N_c = L/2` (colour Cartan weight zero), vacuum at strong coupling = even sites empty, odd sites full. Fermion signs: colour-major Jordan–Wigner (each colour its own mask). The colour algebra uses the Fierz identity `Σ_a T^a_{ij} T^a_{kl} = ½(δ_il δ_jk − δ_ij δ_kl / N)`, so `Q_p·Q_q = ½[Σ_{ij} ψ†_{pi} ψ_{pj} ψ†_{qj} ψ_{qi} − N_p N_q / N]`, on-site `Q_p² = (N+1) n_p (N−n_p) / (2N)` (`= C_F` for one fermion). The electric term is `Σ_{p,q} c_{pq} Q_p·Q_q` with `c_{pq} = L−1−max(site p, site q)`.

Physical states are the total-colour singlets. With the link beyond the last site not counted, the open chain leaves total colour free, so the physical sector is selected by adding `λ C_tot` (`C_tot = (Σ_n Q_n^a)²`, coefficient 1 on every pair) with `λ = 10` and `20`.

U(1) (`N = 1`, generator the identity): `q_n = n_n − (1−(−1)^n)/2`, `L_n = Σ_{m≤n} q_m`, the same `W`. Reference for S1, written from the formula and not from `q8-mps`: `W = x Σ (σ⁺_n σ⁻_{n+1} + h.c.) + (μ/2) Σ (−1)^n σᶻ_n + Σ_{n<L-1} (Σ_{k≤n} ½(σᶻ_k + (−1)^k))²`, dense Jacobi diagonalisation of the `Q = 0` block.

Static fundamental charges (S3): a quark at site `s₁` (one extra orbital holding one fermion of free colour), an antiquark at `s₂` (one extra orbital holding `N−1` fermions, a hole of free colour), both frozen (no hopping), their colour included in every `L_n` and in `C_tot`.

Sizes (exact Lanczos on the constrained space, bit masks per colour, `Π_c C(L, N_c)` states; 3 vectors of `f64`, `≤ 1 GB`): SU(2) up to `L = 14` (`11.8 M` states, `0.1 GB` per vector); SU(3) up to `L = 10` (`16 M`, `0.13 GB`; `L = 8` for everything with statics).

## 2. Referee values recorded (primary sources read)

- SU(2) one staggered flavour, Bañuls, Cichy, Cirac, Jansen, Kühn, arXiv:1707.06434, Table III (`jmax = 3/2`, continuum-extrapolated vector mass gap `Δvec/g`): `m/g = 0.40: 1.1180(56)`, `0.80: 1.9329(28)`, `1.60: 3.5196(11)`. Their Hamiltonian is the one above. No `m/g = 0` row: the massless one-flavour theory is gapless (`Δ ∝ (m/g)^0.700(29)`, Table I). No scalar or baryon table.
- Large-N, 't Hooft equation (Fateev–Lukyanov–Zamolodchikov, arXiv:0905.2280 Eqs. 1.1–1.4): `M_n² → π g_F² n`, `g_F² = g² N/2` in this normalisation, string tension `g² N/4`; lightest `M₀² ≈ (2π/√3) m √(g_F²/π)`. Large-N only; used as a direction, not staked.
- SU(3): no primary-source continuum masses, string tension or Casimir-scaling statement in the lattice papers read (Silvi et al. arXiv:1901.04403 is a Casimir-truncated model with baryon binding energies; Sala et al. arXiv:1805.05190 is U(1) and SU(2) only). So SU(3) has no lattice referee: its meson mass is a staked PREDICTION from Casimir scaling (S5), its string tension a staked exact consequence of the generators (S3).
- Mass shift: Dempsey–Klebanov–Pufu–Zan (arXiv:2206.05308) give the abelian shift `m − e²a/8`; no fundamental SU(N) shift is published. The `a → 0` extrapolation absorbs the SU(N) analogue; it is not subtracted.
- Casimirs: `C_F = 3/4` (SU(2)), `4/3` (SU(3)); the static fundamental string tension is `σ = (g²/2) C_F`, i.e. `C_F` per link in `W`.

## 3. Stakes (one verdict each, cell edges)

**S1 (U(1) cross-check).** The `N = 1` colour chain with the U(1) generator, `L = 8`, `x = 4`, at `μ ∈ {0, 0.5}`, and `L = 6`, `x = 4`, `μ = 0`: the lowest three `Q = 0` eigenvalues of `W` agree with the dense spin-form reference to `≤ 1e−9` (absolute, in `W`). Also reported: `ΔW/(2√x)` at `L = 8`, `x = 4`, `μ = 0`. MET iff all nine agree; else MISS.

**S2 (singlets, exactly).** SU(2) `L ∈ {6, 8, 10}`, SU(3) `L ∈ {6, 8}`, `x ∈ {1, 4}`, `μ ∈ {0, 1}`: the lowest 4 eigenstates of `W + λ C_tot` (`λ = 10, 20`) have `⟨C_tot⟩ ≤ 1e−9` and their eigenvalues are the same at `λ = 10` and `20` to `≤ 1e−8`; and `‖[W, C_tot] ψ‖ / ‖ψ‖ ≤ 1e−9` for a fixed pseudo-random `ψ` of the neutral sector. MET iff every cell passes; MISS otherwise.

**S3 (Casimir scaling of the string).** Heavy dynamical quarks (`x = 1`, `μ = 40`, i.e. `m/g = 20`) so that the string cannot break; static fundamental pair, singlet, `s₁ = 1`, `s₂ = 1 + r`. SU(2) `L = 12`, `r = 1..6`; SU(3) `L = 8`, `r = 1..5`. Reading: the step `E(r+1) − E(r)` and the least-squares slope of `E(r)` against `r`, divided by `C_F`. Budget: second-order pair creation in the hopping changes the per-link energy by at most `~ N x² ΔE_field/(2μ)² ≲ 3×10⁻⁴` of a link (`≲ 0.1 %` of `C_F`); stakes: every step within `1 %` of `C_F`, the slope within `0.5 %`. Branches: (a) both groups within bar: MET, Casimir scaling; (b) one outside: MISS for that group. The ratio of the two slopes is read against `16/9 = 1.7778` (same `0.5 %`). Unstaked context (not a verdict): the same at `μ = 2`, where the string is expected to screen.

**S4 (the SU(2) meson against the referee).** Lightest singlet excitation above the vacuum in the neutral sector (the paper's vector gap), `M/g = ΔW/(2√x)`, `m/g ∈ {1.6, 0.8}`, `x ∈ {4, 9, 16}`, SU(2), `L = 12`; extrapolate by the exact quadratic through the three points in `a g = 1/√x`. Finite-size budget: the same at `x = 4` for `L = 10, 12, 14`; an arm is VALID iff `|Δ(L=14) − Δ(L=12)| ≤ 2 %` of `Δ(L=12)`. Bars (budget: the finite-size difference above, a quadratic extrapolation from `x ≤ 16` against the paper's `x ≥ 50`, and the abelian `1/(8√x)`-type lattice shift left in): `m/g = 1.6`: `3.5196 ± 5 %` (`3.3436 – 3.6956`), `m/g = 0.8`: `1.9329 ± 8 %` (`1.7783 – 2.0875`). MET iff the VALID arm's extrapolation is inside; MISS if outside; UNRESOLVED (no verdict, reported) if not VALID. The same protocol at `m/g = 0.4` (`1.1180`) is reported and not staked (finite size larger).

**S5 (SU(3) meson, a prediction).** Nonrelativistic string-potential estimate with Casimir scaling, `M = 2m + 1.0188 (σ²/m)^{1/3}`, `σ = (g²/2) C_F`: SU(2) `m/g = 1.6` gives `3.65` against the paper's `3.5196` (relativistic correction `−3.6 %`); SU(3): `3.8596`, corrected by the SU(2) ratio `0.9643` to `3.722`. Stake: the SU(3) lightest singlet excitation at `m/g = 1.6`, the S4 protocol with `x ∈ {4, 9, 16}`, `L = 8` (`10` for the finite-size check at `x = 4`), within `7 %` of `3.722` (`3.462 – 3.982`). VALID iff `|Δ(L=10) − Δ(L=8)| ≤ 3 %`.

## 4. Plants

- **P1 abelianised colour-electric term** (only the Cartan generators `T³` (SU(2)), `T³, T⁸` (SU(3)) in `L_n`): must break S2 (`‖[W, C_tot] ψ‖/‖ψ‖ ≥ 1e−2` at the S2 cells) and S3 (slope/`C_F ≤ 0.40` for SU(2), `≤ 0.30` for SU(3): the abelian value is `1/3` and `1/4`).
- **P2 exchange sign flipped** (the off-diagonal Fierz term of `Q_p·Q_q` with the wrong sign): must break S2 (`‖[W, C_tot] ψ‖/‖ψ‖ ≥ 1e−2`) and S3 (slope/`C_F` further than `5 %` from 1).
- **P3 colour number one** (`N = 1` with the SU(N) Fierz machinery): `Q = 0` identically, the electric term vanishes; S1's U(1) generator is what the `N = 1` row uses; P3 must differ from S1's reference by `≥ 0.1` at `L = 8, x = 4` (the machinery does not smuggle a U(1) charge).

Each plant must fire for the instrument to be trusted; a silent plant voids the stake it guards.

## 5. Expectations typed before the data (not stakes)

SU(2) at `m/g = 1.6` close to `3.5 ± 0.2` and below the nonrelativistic `3.65`; the SU(3) string slope `/C_F` and SU(2) slope `/C_F` both `1.000` to four digits at `μ = 40`; the lightest SU(2) singlet at `m/g = 0.8` the hardest arm (largest finite-size term).

Voice: the lattice literature's results are convergent findings where the value is theirs (Bañuls et al. for the SU(2) meson masses; Kogut–Susskind for the Hamiltonian; 't Hooft for the large-N spectrum; Casimir scaling of the 1+1D string is the textbook statement the runs are tested against).

## CORRECTION 2026-11-30 (before any campaign run)

S5 typed the SU(3) nonrelativistic number as `3.8596`; the formula `M = 2m + 1.0188 (σ²/m)^{1/3}` at `m/g = 1.6`, `σ = 2/3` gives `3.2 + 1.0188 × 0.65250 = 3.8648` (an arithmetic slip in the stake; the SU(2) value `3.6529` and its ratio to the paper's `3.5196`, `0.96351`, stand). The corrected centre is `3.8648 × 0.96351 = 3.7238`. The staked edges `3.462 – 3.982` are NOT moved (they were frozen; the centre shifts by `0.0018`, `0.05 %` of the centre, inside the `7 %` bar). The code's unit test pins the formula, not the typed number.
