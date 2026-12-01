# Liang Kong corpus finite checks

This supplement accompanies the paper directories that contain native Weyl input. It records 56 finite checks across 52 public research papers and one separate check of the anyon-condensation erratum. The historical survey is a reading entry. See [CASE_INDEX.md](CASE_INDEX.md) for the inputs, paper locations, statements, and expected outcomes, or [cases.json](cases.json) for the same records in machine-readable form.

The checks use selected exact fusion data, finite lattice models, operator identities, or finite algebra specializations. For example, the Cardy checks use finite matrix algebras over the trivial chiral theory, and the transgression examples use explicitly enumerated finite groups. The evidence applies to the specified instances. A diagram replay is not a Lean-kernel proof, and this supplement does not claim paper-wide formalization.

## Reproduction

Run the commands from the root of this repository. Install the [Weyl CLI](https://github.com/weyl-lang/weyl) and Python 3.10 or later. This entry runs the native inputs and independent K-matrix calculation.

    python kong-corpus-finite-checks/verify.py --native-only

For all checks, make the matching Weyl source available at the path used by the Cargo manifest:

    git clone --depth 1 https://github.com/weyl-lang/weyl.git kong-corpus-finite-checks/weyl-src
    python kong-corpus-finite-checks/verify.py

The Rust targets use Rust edition 2024 (Rust 1.85+). Use --weylc and --cargo to select alternate executable paths, or --offline for an already populated Cargo cache. The pinned Cargo lock is used for the Rust targets. The expected negative cases are a direct-sum map that fails complex linearity, a wrong semion exchange sign, and an incorrectly normalized Cardy trace. The runner checks the intended diagnostics.

## Example scopes

- The Kong–Wen examples use the same paper labels for fusion, twists, and mutual braiding. The separately written K-matrix program also checks modular data and the Gauss sums.
- The condensation erratum check distinguishes 16 unrestricted B–B bimodule sectors from the 8 sectors satisfying the compatibility diagram in a two-layer toric-code instance.
- The Pfaffian and Fibonacci ground-state degeneracies are computed for genera 1 through 12. The divisibility test uses the paper's chiral central charges and reproduces the Pfaffian genus-two counterexample.
