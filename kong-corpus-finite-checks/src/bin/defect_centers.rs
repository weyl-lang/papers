//! Finite algebra and condensation checks from the published works and the 2021 correction.
use std::collections::{BTreeMap, BTreeSet};
use weyl_canonical::{CRational, OperatorAlgebra, PauliAxis, PauliPoly, PauliWord};
use weyl_num::Cyclotomic;
use weyl_topo::FusionData;

fn pauli(site: u32, axis: PauliAxis) -> PauliPoly {
    PauliPoly::monomial(PauliWord::single(site, axis), CRational::one())
}

fn matrix_units(site: u32) -> [[PauliPoly; 2]; 2] {
    let identity = PauliPoly::identity();
    let x = pauli(site, PauliAxis::X);
    let y = pauli(site, PauliAxis::Y).scale(&CRational::i());
    let z = pauli(site, PauliAxis::Z);
    let half = CRational::ratio(1, 2);
    [
        [identity.add(&z).scale(&half), x.add(&y).scale(&half)],
        [x.sub(&y).scale(&half), identity.sub(&z).scale(&half)],
    ]
}

fn verify_matrix_units(units: &[[PauliPoly; 2]; 2]) {
    for i in 0..2 {
        for j in 0..2 {
            for k in 0..2 {
                for l in 0..2 {
                    let product = units[i][j].mul(&units[k][l]);
                    if j == k {
                        assert_eq!(product, units[i][l]);
                    } else {
                        assert!(product.is_zero());
                    }
                }
            }
        }
    }
}

fn check_defect_tft() {
    let first = matrix_units(0);
    let second = matrix_units(1);
    verify_matrix_units(&first);
    verify_matrix_units(&second);

    // Lemma 3.3: this is the cocenter projection for the regular trace
    // pairing ε(a) = Tr(L_a) = 2 Tr(a) on M_2.
    let half = CRational::ratio(1, 2);
    let center_projection = |a: &PauliPoly| {
        let mut sum = PauliPoly::zero();
        for i in 0..2 {
            for j in 0..2 {
                sum = sum.add(&first[i][j].mul(a).mul(&first[j][i]));
            }
        }
        sum.scale(&half)
    };
    // Lemma 3.2, formula (3.11), for the two regular M_2 modules.
    let balanced_projection = |ab: &PauliPoly| {
        let mut sum = PauliPoly::zero();
        for i in 0..2 {
            for j in 0..2 {
                sum = sum.add(&second[i][j].mul(ab).mul(&first[j][i]));
            }
        }
        sum.scale(&half)
    };
    let section = |i: usize, l: usize| {
        first[i][0]
            .mul(&second[0][l])
            .add(&first[i][1].mul(&second[1][l]))
            .scale(&half)
    };

    let expected_half_identity = PauliPoly::identity().scale(&half);
    for i in 0..2 {
        for j in 0..2 {
            let center = center_projection(&first[i][j]);
            if i == j {
                assert_eq!(center, expected_half_identity);
            } else {
                assert!(center.is_zero());
            }
            assert_eq!(center_projection(&center), center);
            for k in 0..2 {
                for l in 0..2 {
                    let on_basis = first[i][j].mul(&second[k][l]);
                    let image = balanced_projection(&on_basis);
                    if j == k {
                        assert_eq!(image, section(i, l));
                    } else {
                        assert!(image.is_zero());
                    }
                    assert_eq!(balanced_projection(&image), image);
                    for a in 0..2 {
                        for b in 0..2 {
                            let ma_n = first[i][j].mul(&first[a][b]).mul(&second[k][l]);
                            let m_an = first[i][j].mul(&second[a][b]).mul(&second[k][l]);
                            assert_eq!(balanced_projection(&ma_n), balanced_projection(&m_an));
                        }
                    }
                }
            }
        }
    }
    // §4 counterexample to a map from center to center by restriction.
    assert!(!first[0][0].commutes_with(&first[0][1]));
    assert!(first[0][0].commutes_with(&first[1][1]));
    println!(
        "1107.0495 PASS: M2 trace-pairing center and balanced projectors, and diagonal-inclusion counterexample"
    );
}

fn canonical_basis(site: u32) -> [PauliPoly; 4] {
    [
        PauliPoly::identity(),
        pauli(site, PauliAxis::X),
        pauli(site, PauliAxis::Y),
        pauli(site, PauliAxis::Z),
    ]
}

fn commutant_dimension(algebra: &[PauliPoly], constraints: &[PauliPoly]) -> usize {
    // All inputs here are distinct Pauli monomials and the constraints are
    // invertible Pauli generators. Each conjugation is diagonal on this basis.
    algebra
        .iter()
        .filter(|word| constraints.iter().all(|g| word.commutes_with(g)))
        .count()
}

fn check_lax_center() {
    // A=M2 acts on the second factor. B=M2⊕M2 is block diagonal on
    // the first factor. C=M4 is the full algebra on the two factors.
    let block_axis = canonical_basis(0);
    let matrix_axis = canonical_basis(1);
    let ambient: Vec<_> = block_axis
        .iter()
        .flat_map(|x| matrix_axis.iter().map(move |y| x.mul(y)))
        .collect();
    let block_diagonal: Vec<_> = [0, 3]
        .into_iter()
        .flat_map(|k| {
            let block = &block_axis[k];
            matrix_axis.iter().map(move |y| block.mul(y))
        })
        .collect();
    let first_embedding = [matrix_axis[1].clone(), matrix_axis[3].clone()];
    let second_embedding = [
        block_axis[3].clone(),
        matrix_axis[1].clone(),
        matrix_axis[3].clone(),
    ];
    let z_f = commutant_dimension(&block_diagonal, &first_embedding);
    let z_g = commutant_dimension(&ambient, &second_embedding);
    let z_gf = commutant_dimension(&ambient, &first_embedding);
    assert_eq!((z_f, z_g, z_gf), (2, 2, 4));

    // Eq. (5.40): the balanced basis over Z(B)=C² is P_0⊗P_0,P_1⊗P_1.
    // Orthogonality verifies the vanishing of mixed blocks and multiplication
    // gives P_0,P_1. An off-diagonal corner commutes with gf(A) and misses the image.
    let units = matrix_units(0);
    let p = [&units[0][0], &units[1][1]];
    for i in 0..2 {
        for j in 0..2 {
            if i == j {
                assert_eq!(p[i].mul(p[j]), *p[i]);
            } else {
                assert!(p[i].mul(p[j]).is_zero());
            }
        }
    }
    let off_diagonal = &units[0][1];
    assert!(
        first_embedding
            .iter()
            .all(|a| off_diagonal.commutes_with(a))
    );
    assert!(!off_diagonal.commutes_with(&block_axis[3]));
    assert!(!off_diagonal.is_zero());
    println!("1307.5956 PASS: Eq. (5.37)-(5.40), center-composition map rank 2 into dimension 4");
}

fn xor_cosets(rank: u8, subgroup: &[u8]) -> Vec<u8> {
    (0..rank)
        .filter(|&a| subgroup.iter().all(|&b| a <= a ^ b))
        .collect()
}

fn phase_sign(value: &Cyclotomic, field: u32) -> u8 {
    if value == &Cyclotomic::one(field) {
        0
    } else {
        assert_eq!(value, &Cyclotomic::from_i64(field, -1));
        1
    }
}

fn check_condensation_correction() {
    // C = D(Z2) ⊠ D(Z2). Bit labels in each factor are 1,e,m,em.
    let toric = FusionData::abelian_double(2);
    let idx: Vec<_> = ["1", "e", "m", "em"]
        .iter()
        .map(|name| toric.names.iter().position(|label| label == *name).unwrap())
        .collect();
    let field = toric.n;
    // The signs below are ordinary characters because the pointed associator is trivial.
    for a in 0usize..4 {
        for b in 0usize..4 {
            for c in 0usize..4 {
                let f = toric.f(
                    idx[a],
                    idx[b],
                    idx[c],
                    idx[a ^ b ^ c],
                    (idx[a ^ b], 0, 0),
                    (idx[b ^ c], 0, 0),
                );
                assert_eq!(f, Cyclotomic::one(field));
            }
        }
    }
    let exchange_in_layer = |x: u8, y: u8| {
        let a = idx[usize::from(x)];
        let b = idx[usize::from(y)];
        let c = idx[usize::from(x ^ y)];
        assert_eq!(toric.product(a, b), &[c]);
        phase_sign(&toric.r(a, b, c, 0, 0).unwrap(), field)
    };
    let exchange =
        |x: u8, y: u8| exchange_in_layer(x & 3, y & 3) ^ exchange_in_layer(x >> 2, y >> 2);
    // A is 1⊕e_1. The algebra B adds the e_2 condensate on the wall.
    let a = [0, 1];
    let b = [0, 1, 4, 5];
    assert!(b.iter().all(|&i| b.iter().all(|&j| exchange(i, j) == 0)));
    let b_cosets = xor_cosets(16, &b);
    let a_cosets = xor_cosets(16, &a);
    let local = a_cosets
        .iter()
        .filter(|&&x| exchange(x, 1) ^ exchange(1, x) == 0)
        .count();
    assert_eq!((a_cosets.len(), local, b_cosets.len()), (8, 4, 4));

    let characters: Vec<BTreeMap<u8, u8>> = (0u8..4)
        .map(|p| {
            b.iter()
                .map(|&h| (h, (p & 1) * (h & 1) ^ (p >> 1) * (h >> 2)))
                .collect()
        })
        .collect();
    let mut compatible = BTreeSet::new();
    let mut incompatible = BTreeSet::new();
    // Each graded support orbit has a right-regular module. Relative left
    // actions on that orbit are phase characters of B. Diagram (1) fixes
    // their restriction to A by c_{X,A}^{-1}. In these signs inversion is trivial.
    for &support in &b_cosets {
        for (label, character) in characters.iter().enumerate() {
            for &u in &b {
                for &v in &b {
                    assert_eq!(character[&(u ^ v)], character[&u] ^ character[&v]);
                }
            }
            let follows_diagram = b.iter().all(|&translate| {
                a.iter()
                    .all(|&h| character[&h] == exchange(support ^ translate, h))
            });
            if follows_diagram {
                compatible.insert((support, label));
            } else {
                incompatible.insert((support, label));
            }
        }
    }
    assert_eq!(
        (compatible.len() + incompatible.len(), compatible.len()),
        (16, 8)
    );
    assert_eq!(compatible.len(), (a_cosets.len() / 2) * 2); // rank after replacing B by B/A.
    println!(
        "erratum-2021-115607 PASS: Eq. (1), unrestricted rank 16, compatible relative rank 8, local-phase rank 4"
    );
}

fn main() {
    check_defect_tft();
    check_lax_center();
    check_condensation_correction();
}
