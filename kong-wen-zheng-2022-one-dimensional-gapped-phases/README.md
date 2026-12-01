# Kong, Wen, and Zheng (2022) — One-dimensional gapped quantum phases

Liang Kong, Xiao-Gang Wen, and Hao Zheng, *One dimensional gapped quantum phases and enriched fusion categories*, JHEP 03 (2022) 022. [arXiv:2108.08835v3](https://arxiv.org/abs/2108.08835v3) · [DOI](https://doi.org/10.1007/JHEP03%282022%29022)

## Model

[`2108.08835-kitaev.weyl`](2108.08835-kitaev.weyl) represents the on-site and shifted Majorana terms of the two Kitaev chain fixed points on a four-site open chain. Here $\gamma_i$ and $\eta_i$ are $\gamma_{i,1}$ and $\gamma_{i,2}$. The on-site coefficient is the real parameter $u=\mu/2$. The model drops the additive constant $\mu N/2$. Weyl checks Hermiticity, the displayed on-site anticommutation relations, and commutation of the on-site bilinears. [Paper §2.4](https://arxiv.org/html/2108.08835v3#S2.SS4)

## Reproduction

```sh
weylc fmt --check 2108.08835-kitaev.weyl
weylc check 2108.08835-kitaev.weyl
weylc explain 2108.08835-kitaev.weyl
weylc run 2108.08835-kitaev.weyl
```

All commands exit 0 with Weyl 0.1.0. These inputs cover the stated finite operator identities. The identification of boundary observables, enriched categories, and general phases requires additional arguments.
