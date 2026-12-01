//! Exact matrix-unit check of the ordinary Vect specialization of the Cardy identity.
use std::collections::BTreeMap;
use weyl_num::Rational;

type Unit = (usize, usize);
type Matrix = BTreeMap<Unit, Rational>;

fn matrix_unit_product(a: Unit, b: Unit) -> Option<Unit> {
    (a.1 == b.0).then_some((a.0, b.1))
}

fn counit(unit: Unit, n: usize) -> Rational {
    Rational::from_i64(if unit.0 == unit.1 { n as i64 } else { 0 })
}

fn fraction(num: i64, den: usize) -> Rational {
    Rational::new_i64(num, den as i64).expect("nonzero matrix dimension")
}

fn scalar_matrix(coefficient: &Rational, n: usize) -> Matrix {
    if coefficient.is_zero() {
        return Matrix::new();
    }
    (0..n).map(|k| ((k, k), coefficient.clone())).collect()
}

fn open_annulus(unit: Unit, n: usize) -> Matrix {
    // Delta(E_ij) = (1/n) sum_k E_ik ⊗ E_kj, then flip the factors and multiply.
    (0..n)
        .filter_map(|k| matrix_unit_product((k, unit.1), (unit.0, k)))
        .map(|output| (output, fraction(1, n)))
        .collect()
}

fn cap_pair(operator: &Matrix, insertion: Unit, n: usize) -> Rational {
    operator
        .iter()
        .fold(Rational::zero(), |total, (&unit, coefficient)| {
            let summand = matrix_unit_product(unit, insertion)
                .map_or_else(Rational::zero, |output| coefficient * &counit(output, n));
            total + summand
        })
}

fn left_right_trace(a: Unit, b: Unit, n: usize) -> Rational {
    // Independently sum the diagonal entries of x ↦ a x b in the matrix-unit basis.
    let mut count = 0;
    for i in 0..n {
        for j in 0..n {
            let probe = (i, j);
            let image = matrix_unit_product(a, probe).and_then(|left| matrix_unit_product(left, b));
            if image == Some(probe) {
                count += 1;
            }
        }
    }
    Rational::from_i64(count)
}

fn check(n: usize) {
    let basis: Vec<_> = (0..n).flat_map(|i| (0..n).map(move |j| (i, j))).collect();
    let closed_counit = Rational::from_i64((n * n) as i64);
    let normalization = closed_counit.inv().expect("nonzero closed counit");

    for &input in &basis {
        // Derive the cozip from the two Frobenius pairings with the closed unit.
        let cozip = &counit(input, n) * &normalization;
        let closed = scalar_matrix(&cozip, n);
        let open = open_annulus(input, n);
        assert_eq!(open, closed, "Cardy map at E_{{{},{}}}", input.0, input.1);

        // The map fixes the center and is its projection.
        let second_cozip = &cap_pair(&open, (0, 0), n) * &fraction(1, n);
        assert_eq!(second_cozip, cozip);
        for &insertion in &basis {
            let open_trace = left_right_trace(input, insertion, n);
            assert_eq!(cap_pair(&open, insertion, n), open_trace);
            assert_eq!(cap_pair(&closed, insertion, n), open_trace);
        }
    }
    println!(
        "PASS M_{n}(C): {} Cardy map basis checks, {} annulus pairing/trace checks, center projection",
        basis.len(),
        basis.len() * basis.len(),
    );
}

fn main() {
    for n in 2..=4 {
        check(n);
    }
}
