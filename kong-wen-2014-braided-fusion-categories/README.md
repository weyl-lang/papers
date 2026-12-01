# Kong and Wen (2014) — Braided fusion categories and gravitational anomalies

Liang Kong and Xiao-Gang Wen, *Braided fusion categories, gravitational anomalies, and the mathematical framework for topological orders in any dimensions*. [arXiv:1405.5858v1](https://arxiv.org/abs/1405.5858v1)

## Paper mapping

| Paper location | Input | Finite check |
| --- | --- | --- |
| [Example 7](https://arxiv.org/pdf/1405.5858v1#page=16), [Eq. (C5)](https://arxiv.org/pdf/1405.5858v1#page=63) | [ex07-semion.wdiag](ex07-semion.wdiag) | Fusion of two semions to the vacuum, exchange phase $i$, and double exchange |
| [Example 8](https://arxiv.org/pdf/1405.5858v1#page=16), [Eq. (C2)](https://arxiv.org/pdf/1405.5858v1#page=62) | [ex08-toric.wdiag](ex08-toric.wdiag) | Fusion, exchanges, and mutual monodromies in the toric code |
| [Example 8](https://arxiv.org/pdf/1405.5858v1#page=16), [Appendix C.1.a](https://arxiv.org/pdf/1405.5858v1#page=62) | [ex08-toric-fixed-point.weyl](ex08-toric-fixed-point.weyl) | A square-lattice cylinder realization of $D(\mathbb Z_2)$ with rough and smooth boundaries |
| [Examples 7–10](https://arxiv.org/pdf/1405.5858v1#page=16), [Appendix C](https://arxiv.org/pdf/1405.5858v1#page=62) | [check_k_matrices.py](check_k_matrices.py) | Independent exact arithmetic for the discriminant group, fusion, twists, modular matrices, and Gauss sums of the four $K$ matrices |

In the toric diagram, the paper's $e,v,\epsilon$ are Weyl's `e`, `m`, and `em`. In the semion diagram, the single nontrivial anyon is `s`. The cylinder is a lattice representative of the order in Example 8. It checks the equality of the gauge-combinator and explicit Pauli Hamiltonians, star–plaquette commutation, locality, Hermiticity, and the two boundary condensates. The lattice realization adapts Weyl's MIT-licensed gauge-combinator example. [Weyl example](https://github.com/weyl-lang/weyl/blob/v0.1.0/examples/toric_gauge_combinators.weyl) · [Weyl license](https://github.com/weyl-lang/weyl/blob/v0.1.0/LICENSE)

## Reproduction

Run from this directory with Weyl 0.1.0 and Python 3.10 or newer.

```sh
weylc diagram ex07-semion.wdiag
weylc diagram ex08-toric.wdiag
weylc fmt --check ex08-toric-fixed-point.weyl
weylc check ex08-toric-fixed-point.weyl
weylc explain ex08-toric-fixed-point.weyl
weylc run ex08-toric-fixed-point.weyl
python -B check_k_matrices.py
```

All commands exit 0. The first diagram accepts `semion_case` and reports that the intentionally wrong `wrong_exchange` instance violates the exchange rule. The second accepts `toric_case`. The independent Python check reports $c_R-c_L$ modulo 8 as $1,0,0,4$ for the semion, toric code, double semion, and three-fermion cases, respectively. This contribution checks finite examples. The higher-dimensional classification and general anomaly statements remain outside its scope.
