use std::collections::BTreeMap;

use weyl_canonical::{PauliAxis, PauliWord, Phase};
use weyl_num::Cyclotomic;
use weyl_topo::{AbelianDouble, AnyonId, AnyonTheory, FinGroup, FusionData};

fn pointed_product(cat: &FusionData, a: usize, b: usize) -> usize {
    let [c] = cat.product(a, b) else {
        panic!("expected one fusion channel")
    };
    *c
}

fn crossing(cat: &FusionData, a: usize, b: usize) -> Cyclotomic {
    cat.r(a, b, pointed_product(cat, a, b), 0, 0).unwrap()
}

fn monodromy(cat: &FusionData, a: usize, b: usize) -> Cyclotomic {
    crossing(cat, a, b) * crossing(cat, b, a)
}

/// 2107.03858, Example 4.6 and Corollary 4.16.
/// A is the diagonal semion in B = Semion^3, rather than a coordinate factor.
fn diagonal_semion_centralizer() {
    let mut f = BTreeMap::new();
    let mut r = BTreeMap::new();
    for a in 0usize..8 {
        for b in 0..8 {
            r.insert(
                [a, b, a ^ b],
                Cyclotomic::root(4, i64::from((a & b).count_ones())),
            );
            for c in 0..8 {
                if (a & b & c).count_ones() % 2 == 1 {
                    f.insert(
                        [a, b, c, a ^ b ^ c, a ^ b, b ^ c],
                        Cyclotomic::from_i64(4, -1),
                    );
                }
            }
        }
    }
    let cat = FusionData::new(
        4,
        &["000", "001", "010", "011", "100", "101", "110", "111"],
        |a, b| vec![a ^ b],
        f,
        Some(r),
    )
    .unwrap();
    let perpendicular = |objects: &[usize]| {
        (0..cat.simples())
            .filter(|&a| objects.iter().all(|&b| monodromy(&cat, a, b).is_one()))
            .collect::<Vec<_>>()
    };
    let diagonal = [0, 7];
    let even = perpendicular(&diagonal);
    assert_eq!(even, [0, 3, 5, 6]);
    assert_eq!(perpendicular(&even), diagonal);
    assert_eq!(
        perpendicular(&even)
            .iter()
            .filter(|a| even.contains(a))
            .count(),
        1
    );
    // The diagonal is anti-semion, and the rank-four complementary category is
    // three-fermion. Verify the metric data under the multiplication map.
    assert_eq!(crossing(&cat, 7, 7), Cyclotomic::root(4, -1));
    let mut seen = Vec::new();
    for &a in &even {
        assert_eq!(
            crossing(&cat, a, a),
            Cyclotomic::from_i64(4, if a == 0 { 1 } else { -1 })
        );
        for x in diagonal {
            let ax = pointed_product(&cat, a, x);
            seen.push(ax);
            assert_eq!(
                crossing(&cat, ax, ax),
                crossing(&cat, a, a) * crossing(&cat, x, x)
            );
            for &b in &even {
                for y in diagonal {
                    let by = pointed_product(&cat, b, y);
                    assert_eq!(
                        pointed_product(&cat, ax, by),
                        pointed_product(
                            &cat,
                            pointed_product(&cat, a, b),
                            pointed_product(&cat, x, y)
                        ),
                    );
                    assert_eq!(
                        monodromy(&cat, ax, by),
                        monodromy(&cat, a, b) * monodromy(&cat, x, y),
                    );
                }
            }
        }
    }
    seen.sort();
    assert_eq!(seen, (0..8).collect::<Vec<_>>());
}

fn electric(double: &AbelianDouble, charge: u32) -> AnyonId {
    AnyonId(
        double
            .characters()
            .iter()
            .position(|row| row[1] == charge)
            .unwrap() as u32,
    )
}

fn charge(double: &AbelianDouble, a: AnyonId) -> u32 {
    let order = double.group().order;
    double.characters()[(a.0 % order) as usize][1]
}

/// 1704.01447, Construction 5.1 and Theorem 5.3, with
/// B=Rep(Z3) embedded as electric charges in Z(C)=D(Z3).
fn relative_enriched_center() {
    let double = AbelianDouble::from_group(FinGroup::cyclic(3));
    let image: Vec<_> = (0..3).map(|q| electric(&double, q)).collect();
    let center: Vec<_> = double
        .anyons()
        .iter()
        .copied()
        .filter(|&a| image.iter().all(|&b| double.mutual(a, b).is_one()))
        .collect();
    assert_eq!(center.len(), 3);
    assert!(image.iter().all(|x| center.contains(x)));
    let hom = |x: AnyonId, y: AnyonId| {
        let summands: Vec<_> = image
            .iter()
            .copied()
            .filter(|&w| double.fuse_abelian(w, x) == y)
            .collect();
        let [w] = summands[..] else {
            panic!("expected one representing simple")
        };
        assert_eq!(
            charge(&double, w),
            (3 + charge(&double, y) - charge(&double, x)) % 3
        );
        w
    };
    for &x in &center {
        for &y in &center {
            let xy = hom(x, y);
            assert_eq!(xy == electric(&double, 0), x == y);
            // Exact Hom dimensions against every simple of Rep(Z3).
            for &w in &image {
                assert_eq!(w == xy, double.fuse_abelian(w, x) == y);
            }
            for &z in &center {
                assert_eq!(double.fuse_abelian(xy, hom(y, z)), hom(x, z));
            }
        }
    }
}

/// 2104.03121, Corollary 4.41 and the Ising example in Remark 4.42.
/// The two elementary boundary module categories produce two equivalent
/// composition tables. Recover the charge enrichment by its Hom formula.
fn ising_symmetry_boundaries() {
    let group = FinGroup::cyclic(2);
    let double = AbelianDouble::from_group(group.clone());

    // Regular module: an equivariant functor's simple-object permutation is
    // determined by its value at the unit. One-simple boundary: module
    // constraints are the normalized +/-1 characters of Z2.
    let mut translations = Vec::new();
    for p0 in 0..2u32 {
        for p1 in 0..2u32 {
            let p = [p0, p1];
            if (0..2).all(|g| {
                (0..2).all(|x| p[group.multiply(g, x) as usize] == group.multiply(g, p[x as usize]))
            }) {
                translations.push(p);
            }
        }
    }
    assert_eq!(translations, [[0, 1], [1, 0]]);
    let mut module_characters = Vec::new();
    for sign in [1i32, -1] {
        let character = [1, sign];
        if (0..2).all(|g| {
            (0..2).all(|h| {
                character[group.multiply(g, h) as usize]
                    == character[g as usize] * character[h as usize]
            })
        }) {
            module_characters.push(character);
        }
    }
    assert_eq!(module_characters, [[1, 1], [1, -1]]);

    for x in 0..2usize {
        for y in 0..2usize {
            let xy = group.multiply(x as u32, y as u32) as usize;
            for q in 0..2usize {
                assert_eq!(
                    translations[x][translations[y][q] as usize],
                    translations[xy][q]
                );
                assert_eq!(
                    module_characters[x][q] * module_characters[y][q],
                    module_characters[xy][q]
                );
            }
        }
    }
    let hom = |x, y| {
        double
            .anyons()
            .iter()
            .copied()
            .filter(|&a| group.multiply(charge(&double, a), x) == y)
            .collect::<Vec<_>>()
    };
    assert_eq!(
        hom(0, 0)
            .iter()
            .map(|&a| double.anyon_name(a))
            .collect::<Vec<_>>(),
        ["1", "m"],
    );
    assert_eq!(
        hom(0, 1)
            .iter()
            .map(|&a| double.anyon_name(a))
            .collect::<Vec<_>>(),
        ["e", "f"],
    );
    for x in 0..2 {
        for y in 0..2 {
            assert_eq!(hom(x, y).contains(&electric(&double, 0)), x == y);
            for z in 0..2 {
                for a in hom(y, z) {
                    for b in hom(x, y) {
                        assert!(hom(x, z).contains(&double.fuse_abelian(a, b)));
                    }
                }
            }
        }
    }
}

fn pauli_basis(first: u32, sites: u32) -> Vec<PauliWord> {
    (0..(1u32 << (2 * sites)))
        .map(|mask| {
            PauliWord::from_factors((0..sites).filter_map(|j| {
                PauliAxis::from_code(((mask >> (2 * j)) & 3) as u8).map(|axis| (first + j, axis))
            }))
            .1
        })
        .collect()
}

fn parity(first: u32, sites: u32) -> PauliWord {
    PauliWord::from_factors((first..first + sites).map(|j| (j, PauliAxis::Z))).1
}

fn invariant_basis(first: u32, sites: u32) -> Vec<PauliWord> {
    let action = parity(first, sites);
    pauli_basis(first, sites)
        .into_iter()
        .filter(|word| word.commutes_with(&action))
        .collect()
}

/// 2201.05726, §2.3/Proposition 2.20, for finite sets of frames and
/// G=Z2, V=1+sign. V and its conjugate carry the same diagonal action.
fn invariant_local_operators() {
    for sites in 1..=4 {
        let action = parity(0, sites);
        let invariant = invariant_basis(0, sites);
        let d = 1usize << (sites - 1);
        assert_eq!(invariant.len(), 2 * d * d);
        let (coeff, squared) = action.mul_word(&action);
        assert_eq!(coeff, Phase::One);
        assert!(squared.is_identity());
        let plus_count = (0usize..1usize << sites)
            .filter(|x| x.count_ones() % 2 == 0)
            .count();
        assert_eq!(plus_count, d);

        // On the even block, P and PZ_total are proportional. Pick one
        // word per coset, and check orthogonality using the exact Pauli
        // product: tr_+(W)=tr((I+Z_total)W/2).
        let reps: Vec<_> = invariant
            .iter()
            .filter(|w| {
                !w.entries()
                    .any(|(j, a)| j == sites - 1 && matches!(a, PauliAxis::Y | PauliAxis::Z))
            })
            .collect();
        assert_eq!(reps.len(), d * d);
        for (i, a) in reps.iter().enumerate() {
            for (j, b) in reps.iter().enumerate() {
                let (phase, word) = a.mul_word(b);
                if i == j {
                    assert!(word.is_identity());
                    assert_eq!(phase, Phase::One);
                } else {
                    assert!(!word.is_identity());
                    assert_ne!(word, action);
                }
            }
        }
        for split in 1..sites {
            let left = invariant_basis(0, split);
            let right = invariant_basis(split, sites - split);
            for a in &left {
                assert!(invariant.contains(a));
                for b in &right {
                    assert!(a.commutes_with(b));
                    assert!(invariant.contains(b));
                    assert!(invariant.contains(&a.mul_word(b).1));
                }
            }
        }
    }
}

/// 1905.04924, Examples 4.15 and 4.18. Compute the simple multiplicities
/// on both sides of the internal-Hom adjunction before the diagram runner.
fn fibonacci_internal_hom() {
    let cat = FusionData::fibonacci();
    assert_eq!(cat.product(1, 1), [0, 1]);
    for x in 0..2 {
        for y in 0..2 {
            for w in 0..2 {
                assert_eq!(
                    cat.multiplicity(w, x, y),
                    cat.multiplicity(y, cat.dual(x), w)
                );
            }
        }
    }
}

fn main() {
    diagonal_semion_centralizer();
    println!(
        "2107.03858 PASS: diagonal anti-semion and three-fermion centralizers in Semion cubed"
    );
    ising_symmetry_boundaries();
    println!("2104.03121 PASS: symmetric Ising boundary functors and charge-enriched Hom supports");
    invariant_local_operators();
    println!("2201.05726 PASS: finite Z2 net operator blocks, inclusions and disjoint locality");
    relative_enriched_center();
    println!("1704.01447 PASS: relative Rep(Z3) enriched center and simple Hom adjunction");
    fibonacci_internal_hom();
    println!("1905.04924 PASS: Fibonacci internal-Hom dimensions");
}
