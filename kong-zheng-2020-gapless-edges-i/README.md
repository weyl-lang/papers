# Kong and Zheng (2020) — Gapless edges of 2d topological orders, Part I

Liang Kong and Hao Zheng, *A mathematical theory of gapless edges of 2d topological orders. Part I*. [arXiv:1905.04924v4](https://arxiv.org/abs/1905.04924v4)

## Model

[`fibonacci-cardy.wdiag`](fibonacci-cardy.wdiag) gives a finite specialization of the internal-end construction in the Cardy examples. The self-dual Fibonacci simple $X=\tau$ has internal end object $X\otimes X^\vee=1\oplus\tau$. Evaluation is in the vacuum channel. The chosen coevaluation makes the loop scalar $\varphi$ in Weyl's cyclotomic basis. The instance checks the two snake equations, algebra and coalgebra axioms, both Frobenius equations, and the specified scalar loop. [Paper Examples 4.11 and 4.18](https://arxiv.org/pdf/1905.04924v4#page=24)

## Reproduction

```sh
weylc diagram fibonacci-cardy.wdiag
```

Weyl 0.1.0 exits 0 and reports `fibonacci_cardy` as a model of all 11 rules. The check concerns the listed internal-end Frobenius structure. The enriched bulk–edge correspondence and general classification are outside its scope.
