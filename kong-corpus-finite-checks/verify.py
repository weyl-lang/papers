"""Run the source-located finite checks from the repository root."""

import argparse
from pathlib import Path
import subprocess
import sys


HERE = Path(__file__).resolve().parent
ROOT = HERE.parent

NATIVE = [
    ("check", "kong-wen-2014-braided-fusion-categories/ex08-toric-fixed-point.weyl",
     ("passed all static checks",), 0, ()),
    ("run", "kong-wen-2014-braided-fusion-categories/ex08-toric-fixed-point.weyl",
     ("derive node(s)",), 0, ()),
    ("diagram", "kong-wen-2014-braided-fusion-categories/ex07-semion.wdiag",
     ("instance semion_case: a model", "instance wrong_exchange: NOT a model, it violates exchange"), 0, ()),
    ("diagram", "kong-wen-2014-braided-fusion-categories/ex08-toric.wdiag",
     ("instance toric_case: a model",), 0, ()),
    ("check", "kong-wen-zheng-2022-one-dimensional-gapped-phases/2108.08835-kitaev.weyl",
     ("passed all static checks",), 0, ()),
    ("run", "kong-wen-zheng-2022-one-dimensional-gapped-phases/2108.08835-kitaev.weyl",
     ("derive node(s)",), 0, ()),
    ("diagram", "kong-zheng-2023-categorical-computation/2102.04814-tensor.wdiag",
     ("scalar_vec: a model", "preserves_composition: derived", "preserves_identity: derived"), 0, ()),
    ("diagram", "kong-zheng-2023-categorical-computation/2102.04814-sum.wdiag",
     ("holds in one_dimensional_summands", "hom_linearity_zero: REFUTED"), 1, ()),
    ("diagram", "kong-zheng-2017-semisimple-separable-algebras/separable-z2.wdiag",
     ("instance electric_algebra: a model (every rule holds exactly)",), 0, ()),
    ("diagram", "kong-zheng-2020-gapless-edges-i/fibonacci-cardy.wdiag",
     ("11 rule(s)", "instance fibonacci_cardy: a model (every rule holds exactly)"), 0, ()),
    ("diagram", "kong-runkel-2009-cardy-algebras-i/matrix_cardy.wdiag",
     ("25 rule(s)", "instance matrix_two: a model",
      "instance wrong_closed_trace: NOT a model, it violates cardy", "paired_annulus: derived"),
     0, ("--max-states", "6000")),
]

RUST = {
    "kong-wen-weyl-fusion": (
        "Example 7 semion:", "Example 8 toric code:", "Example 9 double semion:",
        "Example 10 three-fermion:", "PASS: Weyl coherent categories",
    ),
    "liang-kong-finite-instances": ("1006.5823 PASS", "2004.11904 PASS", "1607.08422 PASS"),
    "ising": ("1211.4644 PASS", "1705.01087 PASS", "1004.4725 PASS",
              "1903.12334 PASS", "math/0609570 PASS", "1912.01760 PASS"),
    "discrete": ("1802.03738 PASS", "2208.07865 PASS", "2005.14178 PASS", "2511.02624 PASS"),
    "group_cases": ("1704.04221 PASS", "1905.04644 PASS", "2003.08898 PASS",
                    "2011.02859 PASS", "1702.00673 PASS"),
    "defect_centers": ("1107.0495 PASS", "1307.5956 PASS", "erratum-2021-115607 PASS", "relative rank 8"),
    "kong-corpus-topological": (
        "PASS 1104.5047", "PASS 1307.8244", "PASS 1507.00503", "PASS 1507.04673",
        "PASS 1502.01690", "PASS 1602.05946", "PASS 1602.05936", "PASS 1911.08470",
        "PASS 1912.13168", "PASS 2005.03236", "PASS 2205.05565", "PASS 2403.07813",
    ),
    "kong-weyl-lattice": (
        "PASS 2108.08835", "PASS 2205.05565", "PASS 2009.06564v2",
        "PASS 1903.12334", "PASS 2005.03236",
    ),
    "kong-corpus-centers": (
        "2107.03858 PASS", "2104.03121 PASS", "2201.05726 PASS", "1704.01447 PASS", "1905.04924 PASS",
    ),
    "weyl-cardy-matrix": (
        "PASS M_2(C): 4 Cardy map basis checks, 16 annulus pairing/trace checks",
        "PASS M_3(C): 9 Cardy map basis checks, 81 annulus pairing/trace checks",
        "PASS M_4(C): 16 Cardy map basis checks, 256 annulus pairing/trace checks",
    ),
    "kong-corpus-vertices": (
        "PASS math/0308248", "PASS math/0511328", "PASS math/0603065",
        "PASS math/0610293", "PASS 1107.3649",
    ),
}


def check(label, args, markers, expected_exit=0):
    print(f"Running {label}", flush=True)
    try:
        result = subprocess.run(args, cwd=ROOT, capture_output=True, encoding="utf-8")
    except OSError as error:
        raise SystemExit(f"{label}: {error}") from error
    missing = [marker for marker in markers if marker not in result.stdout]
    if result.returncode != expected_exit or missing:
        sys.stderr.write(result.stdout + result.stderr)
        raise SystemExit(f"{label}: exit {result.returncode}, expected {expected_exit}; missing {missing}")
    print(f"PASS {label}", flush=True)


def main():
    parser = argparse.ArgumentParser(description=__doc__)
    parser.add_argument("--weylc", default="weylc", help="Weyl CLI executable")
    parser.add_argument("--cargo", default="cargo", help="Cargo executable")
    parser.add_argument("--native-only", action="store_true", help="Run the Weyl inputs and the independent K-matrix check")
    parser.add_argument("--offline", action="store_true", help="Build Rust checks from the local Cargo cache")
    args = parser.parse_args()

    check("Weyl release", [args.weylc, "--version"], ("weylc ",))
    for command, path, markers, code, options in NATIVE:
        check(f"{command} {path}", [args.weylc, command, path, *options], markers, code)
    check(
        "independent K-matrix calculation",
        [sys.executable, "-B", "kong-wen-2014-braided-fusion-categories/check_k_matrices.py"],
        ('"semion"', '"toric_code"', '"double_semion"', '"three_fermion"'),
    )
    if args.native_only:
        return
    if not (HERE / "weyl-src" / "Cargo.toml").is_file():
        raise SystemExit("Missing matching Weyl source. See kong-corpus-finite-checks/README.md.")
    command = [args.cargo, "run", "--release", "--quiet", "--locked",
               "--manifest-path", str(HERE / "Cargo.toml")]
    if args.offline:
        command.append("--offline")
    for binary, markers in RUST.items():
        check(binary, [*command, "--bin", binary], markers)


if __name__ == "__main__":
    main()
