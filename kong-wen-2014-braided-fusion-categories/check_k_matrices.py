"""Exact K-matrix checks for Kong and Wen, arXiv:1405.5858v1.

Section V.D.2, Examples 7-10, and Appendix C, equations (C2), (C3),
(C5), (C6), and (C7). Run with Python 3.10+ and no external packages.

The anyon group is Z^n / K Z^n. We use q(l) = l^T K^(-1) l / 2
and B(l,m) = l^T K^(-1) m, both modulo integers. Even integral
symmetric K makes them independent of the representative: the change
of q on adding Kz is z^T l + z^T K z / 2, and B changes by an integer.
The spin T_aa and monodromy are exp(2 pi i q) and exp(2 pi i B).
We use S = monodromy / sqrt(|det K|); the conjugate convention gives
the same S here because every monodromy phase is real.
"""

from collections import deque
from fractions import Fraction
from itertools import product
import json
from math import isqrt


LABELS = ("1", "e", "v", "epsilon")
PHASES = ((1, 0), (0, 1), (-1, 0), (0, -1))
PHASE_NAMES = {(1, 0): "1", (0, 1): "i", (-1, 0): "-1", (0, -1): "-i"}

# K, unit-vector indices for e and v, expected spin exponents, and
# expected c_R - c_L modulo 8. The four finite paper examples are
# the inputs to this check.
CASES = {
    "semion": (
        ((2,),), (0,), (0, 1), 1, "Example 7; (C5), (C7)",
    ),
    "toric_code": (
        ((0, 2), (2, 0)), (0, 1), (0, 0, 0, 2), 0,
        "Example 8; (C2), (C7)",
    ),
    "double_semion": (
        ((2, 0), (0, -2)), (0, 1), (0, 1, 3, 0), 0,
        "Example 9; (C3), (C7)",
    ),
    "three_fermion": (
        ((2, 1, 1, 1), (1, 2, 0, 0), (1, 0, 2, 0), (1, 0, 0, 2)),
        (1, 2), (0, 2, 2, 2), 4, "Example 10; (C6), (C7)",
    ),
}


def require(condition, message):
    if not condition:
        raise ValueError(message)


def dot(left, right):
    return sum(a * b for a, b in zip(left, right, strict=True))


def add(left, right):
    return tuple(a + b for a, b in zip(left, right, strict=True))


def matvec(matrix, vector):
    return tuple(dot(row, vector) for row in matrix)


def inverse_and_determinant(matrix):
    n = len(matrix)
    identity = tuple(tuple(int(i == j) for j in range(n)) for i in range(n))
    rows = [list(map(Fraction, left + right))
            for left, right in zip(matrix, identity, strict=True)]
    determinant = Fraction(1)
    for col in range(n):
        pivot = next(row for row in range(col, n) if rows[row][col])
        if pivot != col:
            rows[col], rows[pivot] = rows[pivot], rows[col]
            determinant = -determinant
        entry = rows[col][col]
        determinant *= entry
        rows[col] = [value / entry for value in rows[col]]
        for i, row in enumerate(rows):
            if i != col:
                factor = row[col]
                rows[i] = [value - factor * normalized for value, normalized
                           in zip(row, rows[col], strict=True)]
    inverse = tuple(tuple(row[n:]) for row in rows)
    for i, col in enumerate(zip(*inverse, strict=True)):
        require(matvec(matrix, col) == identity[i], "Incorrect matrix inverse")
    require(determinant.denominator == 1, "Determinant must be integral")
    return inverse, int(determinant), identity


def quotient_classes(unit_vectors, class_of, expected_size):
    zero = (0,) * len(unit_vectors)
    seen = {class_of(zero)}
    pending = deque([zero])
    while pending:
        rep = pending.popleft()
        for step in unit_vectors:
            candidate = add(rep, step)
            key = class_of(candidate)
            if key not in seen:
                seen.add(key)
                require(len(seen) <= expected_size, "Too many quotient classes")
                pending.append(candidate)
    require(len(seen) == expected_size, "Quotient size differs from |det K|")
    return seen


def phase_exponent(turns):
    scaled = (turns % 1) * 4
    require(scaled.denominator == 1, "This case requires more than fourth roots")
    return int(scaled)


def check_case(name, spec):
    matrix, indices, expected_spins, expected_charge, reference = spec
    require(matrix == tuple(zip(*matrix, strict=True)), "K must be symmetric")
    require(all(matrix[i][i] % 2 == 0 for i in range(len(matrix))),
            "K must have even diagonal")
    inverse, determinant, unit_vectors = inverse_and_determinant(matrix)

    def class_of(rep):
        return tuple(value % 1 for value in matvec(inverse, rep))

    def pairing(left, right):
        return dot(left, matvec(inverse, right))

    group = quotient_classes(unit_vectors, class_of, abs(determinant))
    charges = [unit_vectors[index] for index in indices]
    reps = tuple(
        tuple(sum(charge[j] for i, charge in enumerate(charges) if mask & (1 << i))
              for j in range(len(matrix)))
        for mask in range(1 << len(charges))
    )
    labels = LABELS[:len(reps)]
    class_keys = [class_of(rep) for rep in reps]
    require(len(set(class_keys)) == len(reps) and set(class_keys) == group,
            "Named representatives must cover the entire quotient with no duplicates")
    label_index = {key: i for i, key in enumerate(class_keys)}
    anyons = range(len(reps))
    fusion = [[label_index[class_of(add(a, b))] for b in reps] for a in reps]
    require(all(fusion[a][b] == a ^ b for a, b in product(anyons, repeat=2)),
            "Fusion must agree with Examples 7-10")

    spins = [phase_exponent(pairing(a, a) / 2) for a in reps]
    require(tuple(spins) == expected_spins, "Twists differ from the paper")
    mutual = [[phase_exponent(pairing(a, b)) for b in reps] for a in reps]
    for a, b in product(anyons, repeat=2):
        balanced = (spins[fusion[a][b]] - spins[a] - spins[b]) % 4
        require(mutual[a][b] == balanced, "Balancing identity failed")
    if len(reps) == 4:
        require(mutual[1][3] == mutual[2][3] == 2,
                "The paper's mutual phase with epsilon must be -1")
    if name == "three_fermion":
        require(mutual[1][2] == 2, "The remaining fermion pair must have phase -1")

    # Test the normalized matrix through its integer numerator.
    # All quantum dimensions are 1 and the common divisor is sqrt(|A|).
    dimension_squared = len(group)
    require(all(value in (0, 2) for row in mutual for value in row),
            "These cases have real monodromy")
    scaled_s = [[PHASES[k][0] for k in row] for row in mutual]
    for a, b in product(anyons, repeat=2):
        require(dot(scaled_s[a], scaled_s[b]) == dimension_squared * int(a == b),
                "S is not unitary")
    for a, b, c in product(anyons, repeat=3):
        scaled_multiplicity = sum(
            scaled_s[a][x] * scaled_s[b][x] * scaled_s[c][x] for x in anyons
        )
        require(scaled_multiplicity == dimension_squared * int(fusion[a][b] == c),
                "Verlinde check failed")

    gauss_sum = tuple(sum(PHASES[k][i] for k in spins) for i in range(2))
    require(dot(gauss_sum, gauss_sum) == dimension_squared,
            "The normalized Gauss sum must have absolute value 1")
    unit_directions = ((1, 0), (1, 1), (0, 1), (-1, 1),
                       (-1, 0), (-1, -1), (0, -1), (1, -1))
    real, imag = gauss_sum
    require(real == 0 or imag == 0 or abs(real) == abs(imag),
            "Equation (C7) requires an eighth root of unity")
    direction = tuple((part > 0) - (part < 0) for part in gauss_sum)
    charge = unit_directions.index(direction)
    require(charge == expected_charge, "Equation (C7) failed")

    root = isqrt(dimension_squared)
    if root * root == dimension_squared:
        dimension = root
        s = [[str(Fraction(value, root)) for value in row] for row in scaled_s]
        normalized_gauss = PHASE_NAMES[tuple(Fraction(part, root) for part in gauss_sum)]
    else:
        dimension = f"sqrt({dimension_squared})"
        s = [[f"{value}/{dimension}" for value in row] for row in scaled_s]
        normalized_gauss = "(1+i)/sqrt(2)"  # The sole irrational case, checked above.
    return {
        "reference": reference,
        "K": matrix,
        "determinant": determinant,
        "K_inverse": [[str(value) for value in row] for row in inverse],
        "anyon_order": labels,
        "representatives": dict(zip(labels, reps, strict=True)),
        "fusion": [[labels[index] for index in row] for row in fusion],
        "twists_T_diagonal": [PHASE_NAMES[PHASES[k]] for k in spins],
        "mutual_monodromy": [[PHASE_NAMES[PHASES[k]] for k in row] for row in mutual],
        "S": s,
        "total_quantum_dimension": dimension,
        "unnormalized_gauss_sum_real_imag": gauss_sum,
        "normalized_gauss_sum": normalized_gauss,
        "chiral_central_charge_mod_8": charge,
        "checks": ["inverse", "quotient", "fusion", "twists",
                   "mutual monodromy", "balancing", "S unitarity",
                   "Verlinde", "Gauss sum"],
    }


if __name__ == "__main__":
    print(json.dumps({
        "paper": "https://arxiv.org/abs/1405.5858v1",

        "cases": {name: check_case(name, spec) for name, spec in CASES.items()},
    }, indent=2))
