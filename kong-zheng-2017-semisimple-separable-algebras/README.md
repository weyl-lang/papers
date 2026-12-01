# Kong and Zheng (2017) — Semisimple and separable algebras

Liang Kong and Hao Zheng, *Semisimple and separable algebras in multi-fusion categories*. [arXiv:1706.06904v2](https://arxiv.org/abs/1706.06904v2)

## Model

[`separable-z2.wdiag`](separable-z2.wdiag) checks the algebra $A=1\oplus e$ in the toric-code category $D(\mathbb Z_2)$, where $e$ is the order-two electric boson. Its multiplication follows the order-two fusion rule. The coproduct coefficients are $1/2$ on the listed channels, and the counit on the vacuum summand is $2$. The bimodule equations and $\mu\circ\Delta=1_A$ exhibit a separability section as in Definition 4.1. The instance also checks commutativity and the Frobenius axioms. [Paper §4](https://arxiv.org/html/1706.06904v2#S4)

## Reproduction

```sh
weylc diagram separable-z2.wdiag
```

Weyl 0.1.0 exits 0 and reports `instance electric_algebra: a model (every rule holds exactly)`. This is a characteristic-zero finite example for the separability definition. General classification and arbitrary fields are outside the check.
