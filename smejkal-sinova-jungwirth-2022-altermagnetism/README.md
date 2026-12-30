# Altermagnetism and Non-Relativistic Spin Groups (`arXiv:2105.05820`)

## Citation

- **Preprint (`paper.pdf`)**: Libor Šmejkal, Jairo Sinova, and Tomas Jungwirth, *Altermagnetism: spin-momentum locked phase protected by non-relativistic symmetries*, `arXiv:2105.05820v2 [cond-mat.mes-hall]` (20 Oct 2021; v1 submitted 12 May 2021), <https://arxiv.org/abs/2105.05820>.
- **Published Journal Version**: Libor Šmejkal, Jairo Sinova, and Tomas Jungwirth, *Beyond Conventional Ferromagnetism and Antiferromagnetism: A Phase with Nonrelativistic Spin and Crystal Rotation Symmetry*, *Phys. Rev. X* **12**, 031042 (2022), DOI: `10.1103/PhysRevX.12.031042`.

## Directory Contents

- `paper.pdf` — Official `arXiv:2105.05820v2` full-text PDF (`7,303,976` bytes, 35 pages, `%PDF-1.5`).
- `spin_groups_altermagnetism.weyl` — Weyl model encoding **14** spin and magnetic groups (**4** non-relativistic baseline phases, **7** `R_s^III` declarations covering all **6** orthogonal/cubic altermagnetic spin Laue classes from `Tab. I` and `Suppl. Eqs. (4)–(9)`, and **3** relativistic magnetic-group contrasts), Brillouin-zone irreps, TRIM little-group subductions, nodal planes/lines, and tensor selection rules.
- `hexagonal_trigonal_altermagnetism.weyl` — Companion Weyl model in hexagonal lattice coordinates `(k_1, k_2, k_3)` encoding **6** trigonal/hexagonal spin groups (**1** trigonal `R_s^II` baseline for `G = -3` and **5** `R_s^III` declarations covering all **4** remaining trigonal/hexagonal `Tab. I` classes `P-6` and `B-4` from `Suppl. Eqs. (6), (8)`), Hamiltonian spin-group invariance, TRIM little-group subductions (`A`, `M`, `L`), nodal planes, and tensor selection rules. Together, the two files cover all **10/10** altermagnetic spin Laue groups of `Tab. I`.
- `README.md` — This documentation.

## Physical Overview & Key Assumptions

1. **Decoupled Spin and Real Space (`[R₁ ‖ R₂]`)**: In the non-relativistic limit (neglecting spin–orbit coupling), spin-space rotations `R₁` and crystallographic real-space operations `R₂` decouple into spin-group elements `[R₁ ‖ R₂]`, where only `R₂` is crystallographically restricted (`Main`, p. 3).
2. **Collinear Spin-Only Group & Momentum Inversion**: Every collinear spin arrangement factors into a spin-only group `C_∞ + C̄₂ C_∞` and a non-trivial spin group (`Main`, p. 5). Because spin-space inversion enters together with real-space time inversion `𝒯`, the universal symmetry `[C̄₂ ‖ 𝒯]` enforces `ε(s, k) = ε(s, −k)` across the Brillouin zone even in non-centrosymmetric crystals, allowing the classification of band-structure spin-momentum locking to restrict to the 11 centrosymmetric crystallographic Laue groups `G` (`Main`, pp. 5–6).
3. **Three Non-Relativistic Collinear Phases (`Main`, pp. 6–7; `Fig. 1`; `Suppl. Sec. I`, `Eq. (3)`)**:
   - **Ferromagnetism (`R_s^I = [E ‖ G]`, 11 groups)**: 1-coset pairing with spin-space identity `S₁ = {E}`; allows net magnetization `M` and imposes no spin degeneracy.
   - **Kramers Spin-Degenerate Antiferromagnetism (`R_s^II = [E ‖ G] + [C₂ ‖ G]`, 11 groups)**: 1-coset pairing with `S₂ = {E, C₂}`, containing `[C₂ ‖ E]` and forcing `ε(s, k) = ε(−s, k)` at all `k`. Covers both translation-connected AFMs (`[C₂ ‖ t]`, e.g., `FeRh`) and inversion-connected AFMs (`[C₂ ‖ Ē]`, e.g., `CuMnAs`, `Mn₂Au`), because `[C̄₂ ‖ 𝒯]` acts as `[E ‖ Ē]` on `ε(s, k)` and collapses any 2-coset decomposition with `Ē ∈ G − H` into `R_s^II` (`Suppl. Sec. I`, pp. 20–21).
   - **Altermagnetism (`R_s^III = [E ‖ H] + [C₂ ‖ A][E ‖ H] = [E ‖ H] + [C₂ ‖ G − H]`, 10 groups; `Eq. (1)` / `Eq. (3)`)**: 2-coset decomposition of `S₂` and `G` with `Ē ∈ H`, where `H` is the halving subgroup of real-space operations preserving each spin sublattice and `G − H = A H` interchanges opposite-spin sublattices via proper or improper rotation `A`. Exists for 8 of the 11 Laue groups (impossible for `G = -1, -3, m3`). Guarantees vanishing net magnetization (`M = 0`) via `ε(s, k) = ε(−s, H A k)` while lifting spin degeneracy away from `[C₂ ‖ M_c]` nodal planes and `[C₂ ‖ C_{n,c}]` nodal lines (`Main`, pp. 7–9).
4. **Local Electric Crystal-Field Splitting vs. Relativistic Magnetic Groups**: The anisotropic local electric crystal field on sublattices related by `A` (e.g., `C₄z` in `KRu₄O₈` and `RuO₂`) produces large `k`-dependent spin splittings (~0.3–1 eV) with a `k`-independent spin quantization axis (`Main`, pp. 9–13; `Fig. 2`). By contrast, relativistic magnetic groups omit the decoupled opposite-spin-sublattice rotations (`Suppl. Sec. III–IV`, `Figs. 4–5`): for in-plane moments, `m'm'm` (`RuO₂` `[110]`, `Fig. 4c`) and `2'/m'` (`KRu₄O₈` `[100]`, `Fig. 5c`) contain no opposite-spin-sublattice elements and therefore permit net in-plane magnetization and anomalous Hall components (failing to distinguish antiparallel from parallel order), whereas the `[001]` SOC-broken Néel group `4'/m m' m` of `2_{4/} 1_m 1_m 1_m` retains `𝒯 C₄z` and forbids `M_z` and `σ_[xy]`.

## Paper-to-Weyl Mapping Table

### Orthogonal and Cubic Classes (`spin_groups_altermagnetism.weyl`)

| Paper Reference (`arXiv:2105.05820v2`) | Physics Content | Declarations & Claims in `spin_groups_altermagnetism.weyl` |
|---|---|---|
| `Main` pp. 5–7, `Fig. 1`, `Suppl. Sec. I` | Nonmagnetic baseline & spin-only `C_∞ + C̄₂ C_∞` (`[𝒯_s ‖ 𝒯_r]` + SU(2) spin rotations) | `𝒢nm`, `ρnm`, `Mnm_z = 0`, `σnm_[xy] = 0`, `σnmˢ_xx − σnmˢ_yy = 0`, `σnmˢ_(xy) = 0`, `σnmˢ_[xy] = 0` |
| `Main` p. 6, `Fig. 1`, `Suppl. Sec. I` | Phase I (`R_s^I = [E ‖ G]`): collinear ferromagnet | `𝒢fm`, `ρfm`, `Mfm_x = 0`, `Mfm_z : allowed`, `σfm_[xy] = 0`, `σfmˢ_xx + σfmˢ_yy : allowed`, `σfmˢ_xx − σfmˢ_yy = 0` |
| `Main` pp. 6–7, `Fig. 1`, `Suppl. Sec. I` | Phase II (`R_s^II = [E ‖ G] + [C₂ ‖ G]`): translation (`[C₂ ‖ t]`) and inversion (`[C₂ ‖ Ē]`) Kramers AFMs | `𝒢afm` (`[C₂⊥ ‖ E]`) and `𝒢pt` (`[C₂⊥ ‖ 𝒫]`), proving `M = 0`, `Ppt_z = 0`, `σ_[xy] = 0`, and vanishing rank-2 spin conductivity |
| `Tab. I`, `Suppl. Eq. (4)`, `Main` p. 14, `Fig. 8` | `P-2` ($W=2$): `G = mmm`, `R_s^III = 2_m 2_m 1_m` (`Tab. I`: `H = 2/m`, `A = C₂x`; `La₂CuO₄`, `FeSb₂`) | `𝒢o`, `Δdxy(k) ≔ 2 t_d sin(k_x a) sin(k_y a)`, `Δdxy : B₁g of mmm`, nodal `k_x = 0`, `k_y = 0`, `Mo_z = 0`, `σoˢ_xx = σoˢ_yy = 0`, `σoˢ_(xy) : allowed` |
| `Tab. I`, `Main Eq. (2)` (p. 10), `Fig. 2`, `Suppl. Eq. (4)` | `P-2` ($W=2$): `G = 4/m`, `R_s^III = 2_{4/} 1_m` (`H = 2/m`, `A = C₄z`; `KRu₄O₈`), spin-degenerate `Γ`/`M`, split `X` | `𝒢kru`, `Δd` & `Δdxy` as `Bg of 4/m`, `Bg at M of 4/m`, `Ag at X of 4/m`, `Mkru_z = 0`, `σkruˢ_xx − σkruˢ_yy : allowed`, `σkruˢ_(xy) : allowed` |
| `Tab. I`, `Suppl. Eq. (4)` | `P-2` ($W=2$): `G = 4/mmm`, `R_s^III = 2_{4/} 1_m 1_m 1_m` (`H = mmm`, `A = C₄z`; `MnF₂`, `MnO₂`, standard axes) | `𝒢d`, `Δd(k) ≔ 2 t_d (cos(k_x a) − cos(k_y a))`, `B₁g of 4/mmm`, `B₁g at M`, `Ag at X`, nodal `k_x = ± k_y`, `Md_z = 0`, `σdˢ_xx − σdˢ_yy : allowed` |
| `Tab. I`, `Suppl. Sec. III`, `Suppl. Eq. (4)` | `P-2` ($W=2$): `G = 4/mmm`, `R_s^III = 2_{4/} 1_m 1_m 1_m` (45°-rotated `RuO₂` setting, diagonal `H = {E, C₂z, C₂xy, 𝒫}`) | `𝒢dxy`, `Δdxy : B₂g of 4/mmm`, `B₂g at M`, `B₁g at X`, nodal `k_x = 0` & `k_y = 0`, `Mdxy_z = 0`, `σdxyˢ_xx − σdxyˢ_yy = 0`, `σdxyˢ_(xy) : allowed` |
| `Tab. I`, `Suppl. Eq. (5)` | `P-4` ($W=4$, $g$-wave): `G = 4/mmm`, `R_s^III = 1_{4/} 1_m 2_m 2_m` (`H = 4/m`, `A = C₂x`; `KMnF₃`) | `𝒢g`, `Δg(k) ≔ 2 t_g sin(k_x a) sin(k_y a) (cos(k_x a) − cos(k_y a))`, `A₂g of 4/mmm`, `A₂g at M`, `B₁g at X`, nodal `k_x = 0`, `k_y = 0`, `k_x = ± k_y`, `Mg_z = 0`, vanishing rank-2 `σgˢ` |
| `Tab. I`, `Suppl. Eq. (7)`, `Suppl. Sec. V` (`Fig. 6`) | `B-2` ($W=2$, bulk $d$-wave): `G = 2/m`, `R_s^III = 2_{2/} 2_m` (`H = -1`, `A = C₂z`; `CuF₂`), symmetry-protected `k_z = 0` nodal plane (`[C₂⊥ ‖ m_z]`) + `k_x = 0` node of `Suppl. Eq. (7)` | `𝒢b`, `Δb2(k) ≔ 2 t_b sin(k_z a) sin(k_x a)`, `Bg of 2/m`, nodal `k_z = 0` & `k_x = 0`, `Mb_z = 0`, `σbˢ_xx − σbˢ_yy = 0`, `σbˢ_(xy) = 0`, `σbˢ_xz : allowed`, `σbˢ_yz : allowed` |
| `Tab. I`, `Suppl. Eq. (9)` | `B-6` ($W=6$, bulk $i$-wave): `G = m3m` (`Oh`), `R_s^III = 1_m 1_3 2_m` (`H = Th`, `A = C₄z`) | `𝒢i`, `Δi(k) ≔ 2 t_i (cos(k_x a) − cos(k_y a)) (cos(k_y a) − cos(k_z a)) (cos(k_z a) − cos(k_x a))`, `A₂g of Oh`, `B₁g at M`, `B₁g at X`, `A₂g at R`, nodal `k_x = ± k_y`, `Mi_z = 0`, vanishing rank-2 `σiˢ` |
| `Suppl. Sec. III`, `Fig. 4c` | Relativistic magnetic group `m'm'm` of `RuO₂` (`[110]` moments) | `𝒢ru` (`Mru_z = 0`, `Mru_x − Mru_y = 0`, `Mru_x + Mru_y : allowed`, `σru_[xy] = 0`, `σru_[xz] + σru_[yz] = 0`, `σru_[xz] − σru_[yz] : allowed`) |
| `Suppl. Sec. IV`, `Fig. 5c` | Relativistic magnetic group `2'/m'` of `KRu₄O₈` (`[100]` moments) | `𝒢krusoc` (`Mkrusoc_z = 0`, `Mkrusoc_x : allowed`, `Mkrusoc_y : allowed`, `σkrusoc_[xy] = 0`, `σkrusoc_[xz] : allowed`, `σkrusoc_[yz] : allowed`) |
| SOC-broken `2_{4/} 1_m 1_m 1_m` (`[001]` Néel contrast) | Relativistic `[001]` Néel magnetic group `4'/m m' m` (`RuO₂`-setting `4'/m m m'`) | `𝒢neel` (`Mneel_x = Mneel_y = Mneel_z = 0`, `σneel_[xy] = σneel_[xz] = σneel_[yz] = 0`) |

### Trigonal and Hexagonal Classes (`hexagonal_trigonal_altermagnetism.weyl`)

| Paper Reference (`arXiv:2105.05820v2`) | Physics Content | Declarations & Claims in `hexagonal_trigonal_altermagnetism.weyl` |
|---|---|---|
| `Main` p. 7, `Suppl. Sec. I` (pp. 20–21) | Trigonal `R_s^II` obstruction for `G = -3` (unique order-3 halving subgroup `H = 3` excludes `𝒫`) | `𝒢m3` (`[E ‖ 3]`, `[C₂⊥ ‖ 𝒫]`), `Mm3_z = 0`, `σm3_[xy] = 0`, vanishing rank-2 `σm3ˢ` |
| `Tab. I`, `Suppl. Eq. (6)` | `P-6` ($W=6$, planar $i$-wave): `G = 6/mmm`, `R_s^III = 1_{6/} 1_m 2_m 2_m` (`H = 6/m`, `A = C₂x`) | `𝒢p6`, `Hp6 : Hermitian, invariant under 𝒢p6, conserves N and Sᶻ`, `Δp6 : A₂g of 6/mmm`, `A₂g at A`, `B₁g at M, L`, nodal `k_1 = 0`, `k_2 = 0`, `k_1 = ± k_2`, `Mp6_z = 0`, isotropic `σp6_xx`, `σp6_zz : allowed`, vanishing rank-2 `σp6ˢ` |
| `Tab. I`, `Suppl. Eq. (8)` | `B-4` ($W=4$, trigonal bulk $g$-wave): `G = -3m` (`-3m1`), `R_s^III = 1_{-3} 2_m` (`H = -3`, `A = C₂x`; `CoF₃`, `FeF₃`, `Fe₂O₃`) | `𝒢t3`, `Ht3 : Hermitian, invariant under 𝒢t3, conserves N and Sᶻ`, `Δb4 : A₂g of −3m1`, `A₂g at A`, `Bg at M, L`, nodal `k_1 = 0`, `k_2 = 0`, `k_1 = −k_2`, `k_3 = 0, π/a`, `Mt3_z = 0`, vanishing rank-2 `σt3ˢ` |
| `Tab. I`, `Suppl. Eq. (8)` | `B-4` ($W=4$, hexagonal bulk $g$-wave): `G = 6/m`, `R_s^III = 2_{6/} 2_m` (`H = -3`, `A = C₆z`) | `𝒢h6m`, `Hh6m` & `Hh6mr : invariant under 𝒢h6m`, `Δb4` & `Δb4r : Bg of 6/m`, `Bg at A, M, L`, nodal `k_3 = 0, π/a`, `Mh6m_z = 0`, vanishing rank-2 `σh6mˢ` |
| `Tab. I`, `Suppl. Eq. (8)` | `B-4` ($W=4$, hexagonal bulk $g$-wave): `G = 6/mmm`, `R_s^III = 2_{6/} 2_m 2_m 1_m` (`H = -3m`, `A = C₆z`; `CrSb`, `MnTe`, `VNb₃S₆`), in both `H = -31m` and `H = -3m1` settings | `𝒢h6` (`H = -31m`, `Hh6`, `Δb4 : B₂g of 6/mmm`, `B₂g at A, M, L`) and `𝒢h6r` (`H = -3m1`, `Hh6r`, `Δb4r : B₁g of 6/mmm`, `B₁g at A`, `B₃g at M, L`), `M_z = 0`, basal-isotropic charge conductivity, vanishing rank-2 `σˢ` |

## Scope & Modeling Notes

1. **Complete `10/10` `Tab. I` Coverage (`20` Groups Total Across Both Files)**: `spin_groups_altermagnetism.weyl` instantiates **14** orthogonal/cubic spin and magnetic groups (**4** non-relativistic baselines, **7** `R_s^III` declarations covering all **6** orthogonal/cubic `Tab. I` classes, and **3** relativistic magnetic-group contrasts). `hexagonal_trigonal_altermagnetism.weyl` instantiates **6** trigonal/hexagonal spin groups (**1** trigonal `R_s^II` baseline and **5** `R_s^III` declarations covering all **4** trigonal/hexagonal `Tab. I` classes: `P-6` in `6/mmm`, `B-4` in `-3m`, `6/m`, and `6/mmm` in both 30°-rotated settings). All **10** altermagnetic spin Laue groups of `Tab. I` are thus verified directly in `weylc`.
2. **Axis Conventions (`La₂CuO₄`, `CuF₂`, `[001]` `4'/m m' m`, and Hexagonal Lattice Coordinates)**:
   - In `spin_groups_altermagnetism.weyl` Section 2a (`𝒢o`, `2_m 2_m 1_m`), `H = 2/m` (standard `z`-principal axis in `weylc`) and `A = C₂x` follow `Tab. I` (p. 17) literally; `Main` p. 14 writes `[C₂ ‖ C₂y]` and `Suppl. Sec. V / Fig. 8` (p. 30) writes `[C₂ ‖ C₂z t]` with a `k_z = 0` nodal plane, which are equivalent orthorhombic axis permutations.
   - In `spin_groups_altermagnetism.weyl` Section 4 (`𝒢b`, `2_{2/} 2_m`), `k_z = 0` is the symmetry-protected nodal plane enforced by `[C₂⊥ ‖ m_z]` (alongside the `[C₂⊥ ‖ C₂z]` nodal line `k_x = k_y = 0`), whereas `k_x = 0` is an additional nodal plane of the specific `Suppl. Eq. (7)` `k_z k_x` harmonic `Δb2(k)`; both `σbˢ_xz` and `σbˢ_yz` are symmetry-allowed.
   - In `spin_groups_altermagnetism.weyl` Section 6c (`𝒢neel`), `[𝒯_s C₄z ‖ 𝒯_r C₄z], [E ‖ 𝒫], [C₂x ‖ C₂x]` models the `[001]` Néel SOC-broken phase of `RuO₂` (`𝒢dxy`, `4'/m m m'`, equivalent up to a 45° in-plane rotation to `4'/m m' m` for `𝒢d` where `[C₂xy ‖ C₂xy]` replaces `[C₂x ‖ C₂x]`); in both settings `𝒯 C₄z` forbids `M_z` and `σ_[xy]`.
   - In `hexagonal_trigonal_altermagnetism.weyl`, harmonics are written in hexagonal lattice coordinates `k_i = k · a_i` (`|a₁| = |a₂| = a`, `∠(a₁, a₂) = 120°`, `a₁ ∥ x`, `a₃ = c ⊥ (a₁, a₂)`). At small `k`, `Δb4(k) = t_b4 sin(k_3 a)(sin(k_1 a) + sin(k_2 a) − sin(k_1 a + k_2 a))` reduces to `−(t_b4 a⁴ / 8) k_z k_x (k_x² − 3 k_y²)` (`Suppl. Eq. (8)`), and `Δp6(k)` reduces to `−(3√3 t_p6 a⁶ / 32) k_x k_y (3 k_x² − k_y²)(3 k_y² − k_x²)` (`Suppl. Eq. (6)`).
3. **Conductivity & Hall Selection Rules**: `arXiv:2105.05820v2` discusses anomalous/crystal Hall effects and electrical spin-splitter currents qualitatively via literature citations (`Main` p. 4, `Discussion` pp. 14–15) without writing explicit Kubo/Boltzmann tensor formulas in the text. Here `weylc` derives the exact symmetry-allowed and symmetry-forbidden magnetization and charge/spin conductivity tensor components directly from the paper's spin and magnetic groups, confirming in particular that all rank-2 linear spin conductivities vanish in higher-harmonic `g`-wave (`P-4`, `B-4`) and `i`-wave (`P-6`, `B-6`) classes.
4. **Numbering Quirk in `arXiv:2105.05820v2`**: In the downloaded PDF, `Altermagnetism.tex` reuses a LaTeX label across Main `Eq. (1)` (p. 7) and Supplementary `Eq. (3)` (p. 20), so the prose on pp. 7 and 10 prints `"Eq. (3)"` when referencing `Eq. (1)`. Similarly, Supplementary figures `Fig. S1–S5` render with captions `Fig. 4–8` (pp. 24, 26, 28, 29, 30) while the prose refers to `"Supplementary Fig. S4–S8"`.

## Verification

```sh
weylc fmt --check spin_groups_altermagnetism.weyl
weylc check spin_groups_altermagnetism.weyl
weylc run spin_groups_altermagnetism.weyl

weylc fmt --check hexagonal_trigonal_altermagnetism.weyl
weylc check hexagonal_trigonal_altermagnetism.weyl
weylc run hexagonal_trigonal_altermagnetism.weyl
```
