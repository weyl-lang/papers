# Weyl Papers Corpus

Executable [Weyl](https://github.com/weyl-lang/weyl) models and diagram checks corresponding to published condensed-matter and mathematical-physics papers.

## Repository Convention

- **One self-contained directory per paper**: each top-level `<author>-<year>-<short-title>/` directory corresponds to a single paper and is completely independent (no cross-directory references or shared runners).
- **Weyl-native inputs**: each paper directory contains `.weyl` and/or `.wdiag` files runnable directly with `weylc`:
  - `weylc check <file>.weyl` / `weylc run <file>.weyl`
  - `weylc diagram <file>.wdiag`

## Papers

- [`beigi-shor-whalen-2011-quantum-double-boundary/`](beigi-shor-whalen-2011-quantum-double-boundary/)
- [`bravyi-kitaev-1998-surface-code-boundary/`](bravyi-kitaev-1998-surface-code-boundary/)
- [`chen-gu-wen-2011-1d-spt/`](chen-gu-wen-2011-1d-spt/)
- [`chen-liu-wen-2011-czx-model/`](chen-liu-wen-2011-czx-model/)
- [`fendley-2016-strong-zero-modes/`](fendley-2016-strong-zero-modes/)
- [`ji-wen-2020-categorical-symmetry/`](ji-wen-2020-categorical-symmetry/)
- [`kakashvili-japaridze-2004-alternating-hubbard/`](kakashvili-japaridze-2004-alternating-hubbard/)
- [`kitaev-2001-majorana-wire/`](kitaev-2001-majorana-wire/)
- [`kitaev-2006-honeycomb/`](kitaev-2006-honeycomb/)
- [`kong-runkel-2009-cardy-algebras-i/`](kong-runkel-2009-cardy-algebras-i/)
- [`kong-wen-2014-braided-fusion-categories/`](kong-wen-2014-braided-fusion-categories/)
- [`kong-wen-zheng-2022-one-dimensional-gapped-phases/`](kong-wen-zheng-2022-one-dimensional-gapped-phases/)
- [`kong-zheng-2017-semisimple-separable-algebras/`](kong-zheng-2017-semisimple-separable-algebras/)
- [`kong-zheng-2020-gapless-edges-i/`](kong-zheng-2020-gapless-edges-i/)
- [`kong-zheng-2023-categorical-computation/`](kong-zheng-2023-categorical-computation/)
- [`lan-wang-wen-2015-gapped-domain-walls/`](lan-wang-wen-2015-gapped-domain-walls/)
- [`levin-wen-2005-string-net/`](levin-wen-2005-string-net/)
- [`macdonald-girvin-yoshioka-1988-hubbard/`](macdonald-girvin-yoshioka-1988-hubbard/)
- [`smejkal-sinova-jungwirth-2022-altermagnetism/`](smejkal-sinova-jungwirth-2022-altermagnetism/)
- [`tang-wen-2012-fermionic-spt/`](tang-wen-2012-fermionic-spt/)
- [`wen-2002-psg-spin-liquids/`](wen-2002-psg-spin-liquids/)
- [`wen-2003-plaquette-spin-liquid/`](wen-2003-plaquette-spin-liquid/)
