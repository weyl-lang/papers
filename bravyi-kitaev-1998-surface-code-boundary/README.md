# Bravyi–Kitaev (1998): Quantum Codes on a Lattice with Boundary

## Citation

- **Title:** *Quantum codes on a lattice with boundary*
- **Authors:** Sergey B. Bravyi and Alexei Yu. Kitaev
- **Year / Venue:** 1998 (unpublished LANL/arXiv preprint; LaTeX, 6 pages, 4 EPS figures)
- **arXiv ID:** `arXiv:quant-ph/9811052` (`arXiv:quant-ph/9811052v1`)
- **URLs:**
  - Abstract: <https://arxiv.org/abs/quant-ph/9811052>
  - Full-text PDF (saved locally as `paper.pdf`): <https://arxiv.org/pdf/quant-ph/9811052>
  - DOI: <https://doi.org/10.48550/arXiv.quant-ph/9811052>
- **Structural note:** The original paper (`paper.pdf`, pp. 1–6) has **no numbered sections**; it is organized as continuous prose with **Eqs. (1)–(5)** and **Figs. 1–4**.

---

## Model Overview & Terminology Equivalence

Bravyi and Kitaev (1998) generalize Kitaev's toric code on a closed torus $T^2$ to planar and general 2D lattices $Q$ with boundary, placing physical qubits on the edges of a primal lattice $L$ (equivalently on the edges of the dual lattice $L^*$). Boundaries are created by leaving free ends of edges without stabilizer operators:

| Bravyi–Kitaev (1998) Terminology | Lattice Realization | Standard / Weyl Terminology | Condensed Anyons |
|---|---|---|---|
| **$x$-boundary** ($V$, Fig. 1b, Fig. 2 $V_1, V_2$) | Free ends of primal edges $L$ (dangling edges $d_i$); incomplete 3-edge face stabilizers $B_p$ ($P_i$) | **Rough boundary** (`∂Λ` at `y = 0` with dangling edges `d_i`) | $\{1, e\}$ (electric charge condenses) |
| **$z$-boundary** ($V^*$, Fig. 1a, Fig. 2 $V^*_1, V^*_2$) | Free ends of dual edges $L^*$ (clean horizontal primal edge); truncated 3-leg vertex stabilizers $A_s$ | **Smooth boundary** (`∂top` at `y = W`, or `S = Σ_i σˣ_{d_i}` on `∂Λ`) | $\{1, m\}$ (magnetic flux condenses) |

In the bulk, the code space is the $+1$ eigenspace of all star operators $A_s = \prod_{j \in \mathrm{star}(s)} \sigma^x_j$ and plaquette operators $B_p = \prod_{j \in \partial p} \sigma^z_j$ (Eq. (1)), which commute pairwise because every star and plaquette share $0$ or $2$ edges. Interpreting the stabilizers as terms in a gapped local Hamiltonian whose bulk topological quantum order (TQO) is the quantum double $D(\mathbb{Z}_2)$ (with electric charges $e$ at $A_v = -1$, magnetic charges $m$ at $B_p = -1$ or $P_i = -1$, and fermions $f = e \times m$), Bravyi and Kitaev show (pp. 5–6) that $\{1, e\}$ and $\{1, m\}$ are the two rigid (gapped) boundary types: an $e$ charge can disappear at an $x$-boundary and an $m$ charge can disappear at a $z$-boundary, whereas a fermion $e \times m$ cannot disappear at any rigid boundary.

---

## Mapping Between `paper.pdf` and `boundary_surface_code.weyl`

### 1. Direct Bravyi–Kitaev (1998) Content

| Paper Location | Paper Content | Declaration / Claim in `boundary_surface_code.weyl` |
|---|---|---|
| pp. 1–2, Eq. (1) | Bulk star & plaquette stabilizers $A_s = \prod_{j\in\mathrm{star}(s)} \sigma^x_j$, $B_p = \prod_{j\in\partial p} \sigma^z_j$ on edge qubits $\sigma$ | `given σ : qubit on edges(Λ)` (l. 20), `define A_v` (l. 26), `define B_p` (l. 27) |
| pp. 2–3, Figs. 1–2 | $x$-boundary $V$ with free primal ends and 3-edge incomplete face stabilizers (e.g. $p_1, p_4, p_5, p_8$ in Fig. 2) | `given ∂Λ : boundary of Λ at y = 0 with dangling edges d_i` (l. 18), `define P_i ≔ σᶻ_{d_i} σᶻ_{h_i} σᶻ_{d_{i+1}} for i ∈ cells(∂Λ)` (l. 28) |
| pp. 2–3, Figs. 1–2 | $z$-boundary $V^*$ with free dual ends and 3-leg truncated vertex stabilizers (e.g. $s_1\dots s_3, s_7\dots s_9$ in Fig. 2) | `given ∂top : smooth termination of Λ at y = W` (l. 19), 3-leg `A_v` automatically synthesized on `y = W` (l. 26) |
| p. 2, Eq. (2); pp. 5–6 | Stabilizer subspace $A_s|\xi\rangle = B_p|\xi\rangle = |\xi\rangle$ and corresponding gapped Hamiltonian | `define H₀ ≔ − J Σ_v A_v − J Σ_p B_p − Σ_i P_i` (l. 36), `claim H₀ : Hermitian, local` (l. 39) |
| pp. 2–4 | Pairwise commutativity of all bulk and incomplete boundary stabilizers | `claim [A_v, B_p] = 0 and [A_v, P_i] = 0 and [B_p, P_i] = 0` (l. 40), `claim H₀ conserves A_v, B_p, P_i` (l. 43) |
| pp. 3–4, Eq. (3), Fig. 3 | Single-qubit errors anticommute with adjacent vertex, bulk-face, or incomplete boundary-face stabilizers (syndrome detection) | `claim [A_v, σᶻ_{h_v}]₊ = 0 and [B_p, σˣ_{h_p}]₊ = 0` (l. 41), `claim [P_i, σˣ_{d_i}]₊ = 0 and [P_i, σˣ_{h_i}]₊ = 0 and [P_i, σˣ_{d_{i+1}}]₊ = 0` (l. 42) |
| pp. 5–6 | Bulk $D(\mathbb{Z}_2)$ anyon sectors ($e$ on vertices, $m$ on faces) and rigid-boundary condensation: $e$ condenses on $x$-boundary $V$, $m$ condenses on $z$-boundary $V^*$ | `given 𝒞 : topological order D(ℤ₂) with e ↔ A_v = −1, m ↔ B_p = −1 or P_i = −1` (ll. 30–31), `claim ∂Λ condenses {1, e} at fixed point of H₀` (l. 46), `claim ∂top condenses {1, m} at fixed point of H₀` (l. 47) |
| pp. 3–5, Eqs. (4)–(5), Figs. 3–4 | Relative homology $E = H_1(Q, V, \mathbf{Z}_2) \oplus H_1(Q, V^*, \mathbf{Z}_2)$, planar $n \times m$ code ($\mathrm{GSD} = 2$, $d = \min\{n+1,m+1\}$), $k+k$-disk ($\mathrm{GSD} = 2^{k-1}$) | Documented in top comments (ll. 7–11) and Scope Notes below; not instantiated directly in `weylc` due to cylinder lattice rules |

### 2. Weyl Extensions (Clearly Separated from the 1998 Paper Text)

Bravyi and Kitaev (1998) describe boundary charge condensation qualitatively on pp. 5–6 without explicitly writing a gauged-paramagnet combinator, a boundary Kramers–Wannier duality `KW(∂Λ)`, or a Deligne tensor product condensation formula. In `boundary_surface_code.weyl`, lines 49–69 provide Weyl-level extensions anchored to the paper's $D(\mathbb{Z}_2)$ boundary classification:

- **Bulk gauging & boundary-term combinators (ll. 51–63):**
  - `bulk ≔ gauge ℤ₂ in (J · paramagnet on vertices(Λ)) with flux energy J`
  - `R ≔ boundary terms of bulk at ∂Λ condensing {1, e}` (verified equal to `R_exp ≔ Σ_i P_i`)
  - `S ≔ boundary terms of bulk at ∂Λ condensing {1, m}` (verified equal to `S_exp ≔ Σ_i σˣ_{d_i}`)
  - `T_top ≔ boundary terms of bulk at ∂top condensing {1, m}` (expands to `0 Σ_v A_v`, since truncated stars at `∂top` already condense `{1, m}`)
  - `claim H_comb = H₀` verifies normal-form equivalence of the combinator Hamiltonian `bulk − R + T_top` and the explicit stabilizer Hamiltonian `H₀`.
  - `H_m ≔ bulk − S` models the alternative $z$-type ($m$-condensing) termination on `∂Λ`, verified via `claim H_m conserves A_v, B_p`, `claim ∂Λ condenses {1, m} at fixed point of H_m`, and `claim ∂top condenses {1, m} at fixed point of H_m`.
- **Boundary Kramers–Wannier duality (l. 66):**
  - `claim dual of (R + x S) under KW(∂Λ) = S + x R` verifies the exact boundary operator duality exchanging the $x$-boundary (`R`, `{1, e}`) and $z$-boundary (`S`, `{1, m}`) fixed points along `∂Λ`.
- **Anyon-condensation fusion algebra (ll. 68–69):**
  - `define 𝒟 ≔ condense {1, e₁e₂} in D(ℤ₂) ⊠ D(ℤ₂)` and `claim 𝒟 = D(ℤ₂)` verify the categorical quotient corresponding to folding/gapping a $D(\mathbb{Z}_2)$ domain wall.

---

## Scope & Geometry Notes

1. **Cylinder vs. 4-Segment Planar Rectangle and $k+k$-Disk:**
   - In Bravyi–Kitaev (1998), the concrete planar code (pp. 2–4, Figs. 2–3) is an $n \times m$ rectangle bounded by two alternating $x$-boundaries ($V_1, V_2$) and two alternating $z$-boundaries ($V^*_1, V^*_2$), giving $2nm + n + m + 1$ qubits, $2nm + n + m$ independent stabilizers, $1$ logical qubit ($\mathrm{GSD} = 2$), and distance $d = \min\{n+1, m+1\}$; on a disk with $k$ alternating $x$- and $z$-segments (pp. 4–5, Fig. 4, Eq. (5)), $m_{\mathrm{log}} = k - 1$ ($\mathrm{GSD} = 2^{k-1}$).
   - In `weylc`'s Pauli/abelian lattice module, `square lattice` only supports open terminations along $y \in [0, W]$ (`∂Λ` rough at $y=0$ with dangling edges `d_i`, and `∂top` smooth at $y=W$), while the $x$-direction is periodic (`circumference L`). On this cylinder with one $x$-boundary $V$ and one $z$-boundary $V^*$, relative homology gives $H_1(\mathrm{cyl}, V, \mathbf{Z}_2) = 0$, so $\mathrm{GSD} = 1$ rather than $2$. This geometry faithfully captures both Bravyi–Kitaev boundary stabilizer types, their commutation/syndrome algebra, and their `{1, e}` vs. `{1, m}` condensation within `weylc`.
2. **Exact Stabilizer Model vs. Perturbative Benchmarks:**
   - Because Bravyi–Kitaev (1998) studies exact stabilizer codes and rigid gapped boundaries rather than boundary phase transitions, `boundary_surface_code.weyl` intentionally omits transverse-field `pCUT` / `dlog-Padé` expansions (`O(x¹⁵)`), keeping static checking and execution fast (`< 0.05 s`).

---

## Verification

```sh
weylc fmt --check boundary_surface_code.weyl
weylc check boundary_surface_code.weyl
weylc run boundary_surface_code.weyl
```
