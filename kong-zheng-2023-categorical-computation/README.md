# Kong and Zheng (2023) — Categorical computation

Liang Kong and Hao Zheng, *Categorical computation*, Front. Phys. 18(2), 21302 (2023). [arXiv:2102.04814v2](https://arxiv.org/abs/2102.04814v2) · [DOI](https://doi.org/10.1007/s11467-022-1251-5)

## Models

- [`2102.04814-tensor.wdiag`](2102.04814-tensor.wdiag) encodes tensoring morphisms with $1_V$ in Example 2.0.6(1). It evaluates the labelled rules in a scalar model and replays preservation of composition and the identity.
- [`2102.04814-sum.wdiag`](2102.04814-sum.wdiag) encodes the operation $f\mapsto f\oplus 1_V$ in Example 2.0.6(2) on two one-dimensional summands. Forgetting the $\mathbb Z_2$ grading gives the two ordinary vector-space summands. The composition instance holds, while the zero map goes to $0\oplus 1_V\ne 0$ for nonzero $V$. This is a counterexample to the $\mathbb C$-linearity condition in Definition 2.0.5 for this operation. [Paper Definition 2.0.5 and Example 2.0.6](https://arxiv.org/pdf/2102.04814v2#page=4)

## Reproduction

```sh
weylc diagram 2102.04814-tensor.wdiag
weylc diagram 2102.04814-sum.wdiag
```

With Weyl 0.1.0 the tensor check exits 0 and reports the two derived equations. The direct-sum check intentionally exits 1 with `hom_linearity_zero: REFUTED`. The reported composition statement holds in the supplied model and remains open as a diagram derivation. These checks use the Weyl diagram evaluator and replayer.
