# Kong and Runkel (2009) — Cardy algebras and sewing constraints, I

Liang Kong and Ingo Runkel, *Cardy algebras and sewing constraints, I*, Commun. Math. Phys. 292, 871–912 (2009). [arXiv:0807.3356v2](https://arxiv.org/abs/0807.3356v2) · [DOI](https://doi.org/10.1007/s00220-009-0901-6)

## Model

[`matrix_cardy.wdiag`](matrix_cardy.wdiag) uses the finite vector-space case of Definition 3.7 and Eqs. (3.13)–(3.14). The open sector is $O=M_2(\mathbb C)$ and the closed sector is $C=\mathbb C$. The open and closed counits are $\epsilon_O(x)=2\operatorname{Tr}(x)$ and $\epsilon_C(z)=4z$. The zipper is $\iota(z)=zI$ and its adjoint for the Frobenius pairings is $\iota^*(x)=\operatorname{Tr}(x)/2$. Weyl represents the basis $I,X,Z,XZ$ by the four one-dimensional characters of $\operatorname{Rep}(\mathbb Z_2^2)$. Forgetting these labels gives the matrix model in ordinary vector spaces. [Paper §3.2–3.3](https://arxiv.org/pdf/0807.3356v2#page=26)

The check evaluates 25 open–closed Frobenius and Cardy rules. For the Cardy rule, $\iota\circ\iota^*$ and $m\circ\tau\circ\Delta$ both project to the scalar matrices. The second instance changes the closed trace and supplies the corresponding adjoint and coproduct. Weyl rejects that normalization at the Cardy rule.

## Reproduction

```sh
weylc diagram matrix_cardy.wdiag --max-states 6000
```

Weyl 0.1.0 exits 0, accepts `matrix_two`, rejects the intentionally wrong `wrong_closed_trace` as a model, and replays the `paired_annulus` derivation. This is an exact finite algebra check. General VOA, modular-invariance, and analytic sewing results require additional structure.
