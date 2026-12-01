use weyl_canonical::{CRational, OperatorAlgebra, PauliAxis, PauliPoly, PauliWord, Phase};
use weyl_num::Rational;
use weyl_topo::FusionData;

fn fraction(denominator: i64) -> CRational {
    CRational::real(Rational::new_i64(1, denominator).expect("positive denominator"))
}

fn word(sites: &[u32], axis: PauliAxis) -> PauliPoly {
    let (phase, operator) = PauliWord::from_factors(sites.iter().map(|&site| (site, axis)));
    assert_eq!(phase, Phase::One);
    PauliPoly::monomial(operator, CRational::one())
}

/// Eq. (3): store the unnormalized product of four (X+Z) terms.
/// Eq. (4): the conjugation has a rational normalization, 2^-4.
fn conjugate_four_edges(input: &PauliPoly, sites: &[u32; 4]) -> PauliPoly {
    let mut u = PauliPoly::identity();
    for &site in sites {
        u = u.mul(&word(&[site], PauliAxis::X).add(&word(&[site], PauliAxis::Z)));
    }
    let normalization = fraction(16);
    assert_eq!(
        u.mul(&u.adjoint()).scale(&normalization),
        PauliPoly::identity()
    );
    u.mul(input).mul(&u.adjoint()).scale(&normalization)
}

fn verify_duality() {
    let star = [0, 1, 2, 3];
    let plaquette = [0, 1, 4, 5];
    let projector = |sites: &[u32], axis| {
        PauliPoly::identity()
            .add(&word(sites, axis))
            .scale(&fraction(2))
    };
    let a = projector(&star, PauliAxis::X);
    let b = projector(&plaquette, PauliAxis::Z);
    let dual_b = projector(&star, PauliAxis::Z);
    let dual_a = projector(&plaquette, PauliAxis::X);
    assert!(a.is_projector() && b.is_projector() && a.commutes_with(&b));
    assert_eq!(conjugate_four_edges(&a, &star), dual_b);
    assert_eq!(conjugate_four_edges(&b, &plaquette), dual_a);
    println!("1006.5823 PASS: Z2 star/dual-plaquette and plaquette/dual-star, Eq. (2)-(4)");
}

type Matrix = Vec<Vec<u128>>;

fn product(left: &Matrix, right: &Matrix) -> Matrix {
    let rank = left.len();
    (0..rank)
        .map(|i| {
            (0..rank)
                .map(|j| (0..rank).map(|k| left[i][k] * right[k][j]).sum())
                .collect()
        })
        .collect()
}

fn degrees(category: &FusionData, max_genus: usize) -> Vec<u128> {
    let rank = category.simples();
    let matrices: Vec<Matrix> = (0..rank)
        .map(|a| {
            (0..rank)
                .map(|target| {
                    (0..rank)
                        .map(|b| category.multiplicity(a, b, target) as u128)
                        .collect()
                })
                .collect()
        })
        .collect();

    let mut handle = vec![vec![0; rank]; rank];
    for a in 0..rank {
        let term = product(&matrices[a], &matrices[category.dual(a)]);
        for (row, addends) in handle.iter_mut().zip(term) {
            for (entry, addend) in row.iter_mut().zip(addends) {
                *entry += addend;
            }
        }
    }
    let mut power: Matrix = (0..rank)
        .map(|i| (0..rank).map(|j| (i == j) as u128).collect())
        .collect();
    (1..=max_genus)
        .map(|_| {
            let trace = (0..rank).map(|i| power[i][i]).sum();
            power = product(&power, &handle);
            trace
        })
        .collect()
}

fn verify_degeneracies() {
    // Apply only the Ising fusion rule to Pfaffian; use the paper's c=3/2.
    // This does not identify the built-in Ising braiding with Pfaffian braiding.
    let pfaffian = degrees(&FusionData::ising(), 12);
    let fibonacci = degrees(&FusionData::fibonacci(), 12);
    assert_eq!(&pfaffian[..5], &[3, 10, 36, 136, 528]);
    assert_eq!(&fibonacci[..5], &[2, 5, 15, 50, 175]);
    assert_ne!((3 * pfaffian[1]) % 4, 0); // Genus 2 counterexample in the text.
    assert!(pfaffian[2..].iter().all(|&d| (3 * d) % 4 == 0));
    assert!(fibonacci[2..].iter().all(|&d| (7 * d) % 5 == 0));
    println!("2004.11904 PASS: Eq. (15), Pfaffian D_1..D_12 = {pfaffian:?}");
    println!("2004.11904 PASS: Eq. (15), Fibonacci D_1..D_12 = {fibonacci:?}");
    println!(
        "2004.11904 PASS: c D_g/2 is integral for both at genera 3..12; Pfaffian fails at g=2"
    );
}

// Corollary 5.18 reduces the GSD to the vacuum multiplicity of a tensor product.
// Evaluate the right-hand side over Weyl's D(Z2) fusion table.
fn verify_boundary_dimensions() {
    let toric = FusionData::abelian_double(2);
    let simple = |label| toric.names.iter().position(|name| name == label).unwrap();
    let e = simple("e");
    let m = simple("m");
    let tensor = |left: &[u128; 4], right: &[u128; 4]| {
        std::array::from_fn(|target| {
            (0..4)
                .flat_map(|a| (0..4).map(move |b| (a, b)))
                .map(|(a, b)| left[a] * right[b] * toric.multiplicity(a, b, target) as u128)
                .sum::<u128>()
        })
    };
    let unit = [1, 0, 0, 0];
    let mut handle = [0u128; 4];
    for a in 0..4 {
        for (target, entry) in handle.iter_mut().enumerate() {
            *entry += toric.multiplicity(a, toric.dual(a), target) as u128;
        }
    }
    let mut electric = unit;
    electric[e] = 1;
    let mut magnetic = unit;
    magnetic[m] = 1;
    let same = tensor(&electric, &electric);
    let mixed = tensor(&electric, &magnetic);
    let mut genus = unit;
    for g in 0..=8 {
        let base = 4u128.pow(g);
        assert_eq!(genus[0], base);
        assert_eq!(tensor(&same, &genus)[0], 2 * base);
        assert_eq!(tensor(&mixed, &genus)[0], base);
        genus = tensor(&genus, &handle);
    }
    println!(
        "1607.08422 PASS: Cor. 5.18 fusion-side GSD, genera 0..8, closed/same/mixed boundaries"
    );
}

fn main() {
    verify_duality();
    verify_degeneracies();
    verify_boundary_dimensions();
}
