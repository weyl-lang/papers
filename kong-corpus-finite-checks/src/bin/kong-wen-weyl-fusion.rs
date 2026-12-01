use std::collections::BTreeMap;

use weyl_num::Cyclotomic;
use weyl_topo::FusionData;

// Work in Q(zeta_8) so the twists and the normalized Gauss sum are exact.
const FIELD: u32 = 8;
const SEMION_FUSION: &[&[usize]] = &[&[0, 1], &[1, 0]];
const FOUR_SECTOR_FUSION: &[&[usize]] =
    &[&[0, 1, 2, 3], &[1, 0, 3, 2], &[2, 3, 0, 1], &[3, 2, 1, 0]];

struct PaperExample {
    name: &'static str,
    number: u8,
    paper_names: &'static [&'static str],
    weyl_names: &'static [&'static str],
    fusion: &'static [&'static [usize]],
    twist_exponents: &'static [i64],
    mutual_signs: &'static [&'static [u8]],
    central_charge_mod_8: i64,
    lagrangian_generators: &'static [usize],
}

fn root(power: i64) -> Cyclotomic {
    Cyclotomic::root(FIELD, power)
}

fn bits(a: usize) -> (i64, i64) {
    ((a & 1) as i64, (a >> 1) as i64)
}

// The labels are the pairs of Z/2 indices, ordered (0,0), (1,0), (0,1), (1,1).
// FusionData checks the associator and braiding via the pentagon and hexagon equations.
fn four_sector_category(
    associator_is_negative: impl Fn(i64, i64, i64, i64, i64, i64) -> bool,
    braiding_exponent: impl Fn(i64, i64, i64, i64) -> i64,
) -> FusionData {
    let mut f = BTreeMap::new();
    let mut r = BTreeMap::new();
    for a in 0..4 {
        let (a1, a2) = bits(a);
        for b in 0..4 {
            let (b1, b2) = bits(b);
            r.insert([a, b, a ^ b], root(braiding_exponent(a1, a2, b1, b2)));
            for c in 0..4 {
                let (c1, c2) = bits(c);
                if associator_is_negative(a1, a2, b1, b2, c1, c2) {
                    f.insert([a, b, c, a ^ b ^ c, a ^ b, b ^ c], root(4));
                }
            }
        }
    }
    FusionData::new(
        FIELD,
        &["1", "e", "v", "epsilon"],
        |a, b| vec![a ^ b],
        f,
        Some(r),
    )
    .expect("the pointed fusion data must satisfy Weyl's coherence checks")
}

fn double_semion() -> FusionData {
    // Deligne product of the semion category with its complex conjugate.
    four_sector_category(
        |a1, a2, b1, b2, c1, c2| (a1 * b1 * c1 + a2 * b2 * c2) % 2 == 1,
        |a1, a2, b1, b2| 2 * (a1 * b1 - a2 * b2),
    )
}

fn three_fermion() -> FusionData {
    // Trivial associator and a bicharacter with twist -1 on every nontrivial simple.
    four_sector_category(
        |_, _, _, _, _, _| false,
        |a1, a2, b1, b2| 4 * (a1 * b1 + a2 * b2 + a1 * b2),
    )
}

fn verify(example: &PaperExample, category: FusionData) {
    let rank = example.paper_names.len();
    assert_eq!(category.simples(), rank, "{} rank", example.name);
    let indices: Vec<usize> = example
        .weyl_names
        .iter()
        .map(|label| {
            category
                .names
                .iter()
                .position(|name| name.as_str() == *label)
                .unwrap_or_else(|| panic!("{} is missing Weyl label {label}", example.name))
        })
        .collect();

    let r = |a: usize, b: usize| {
        let input = category.product(indices[a], indices[b]);
        category
            .r(indices[a], indices[b], input[0], 0, 0)
            .expect("a pointed braiding coefficient")
            .embed(FIELD)
            .expect("braiding phase must lie in Q(zeta_8)")
    };
    for a in 0..rank {
        assert_eq!(
            category.dual(indices[a]),
            indices[a],
            "{} dual",
            example.name
        );
        for b in 0..rank {
            let c = example.fusion[a][b];
            assert_eq!(
                category.product(indices[a], indices[b]),
                &[indices[c]],
                "{} fusion {} × {}",
                example.name,
                example.paper_names[a],
                example.paper_names[b],
            );
            assert_eq!(category.multiplicity(indices[a], indices[b], indices[c]), 1);
        }
    }

    // For these pointed unitary categories with the positive pivotal structure, the twist
    // is the self-braiding scalar. The double braid gives the mutual statistics.
    let twists: Vec<_> = (0..rank).map(|a| r(a, a)).collect();
    let one = root(0);
    for a in 0..rank {
        assert_eq!(
            twists[a],
            root(example.twist_exponents[a]),
            "{} twist",
            example.name
        );
        let mut transparent = true;
        for b in 0..rank {
            let mutual = r(a, b) * r(b, a);
            let expected = match example.mutual_signs[a][b] {
                b'+' => root(0),
                b'-' => root(4),
                _ => unreachable!("paper signs are written as + and -"),
            };
            assert_eq!(
                mutual, expected,
                "{} monodromy for ({a}, {b})",
                example.name
            );
            let ab = example.fusion[a][b];
            assert_eq!(
                mutual * &twists[a] * &twists[b],
                twists[ab],
                "{} balancing",
                example.name
            );
            transparent &= expected == one;
        }
        assert_eq!(transparent, a == 0, "{} transparent sectors", example.name);
    }

    // Invertibility of every simple gives d_a = 1. D = sqrt(rank), so Eq. (C7)
    // compares the sum of twists with D * exp(2 pi i c_- / 8).
    let total_dimension = if rank == 2 {
        root(1) + root(-1)
    } else {
        Cyclotomic::from_i64(FIELD, 2)
    };
    assert_eq!(
        total_dimension.pow(2),
        Cyclotomic::from_i64(FIELD, rank as i64)
    );
    let gauss_sum = twists
        .iter()
        .fold(Cyclotomic::zero(FIELD), |sum, twist| sum + twist);
    assert_eq!(
        gauss_sum,
        &total_dimension * &root(example.central_charge_mod_8),
        "{} normalized Gauss sum",
        example.name,
    );

    // All groups here have order 2 or 4 and exponent 2. In rank 4 every candidate
    // Lagrangian subgroup has order 2 and is generated by one nonvacuum boson.
    let lagrangian_generators: Vec<_> = (1..rank)
        .filter(|&a| rank == 4 && twists[a] == one)
        .collect();
    assert_eq!(lagrangian_generators, example.lagrangian_generators);
    let boundaries: Vec<_> = lagrangian_generators
        .iter()
        .map(|&a| format!("{{1,{}}}", example.paper_names[a]))
        .collect();
    let phase_table = example
        .twist_exponents
        .iter()
        .map(i64::to_string)
        .collect::<Vec<_>>()
        .join(",");
    let fusion_labels = example.paper_names.join(",");
    let boundaries = if boundaries.is_empty() {
        "none".to_owned()
    } else {
        boundaries.join(", ")
    };
    println!(
        "Example {} {}: rank={rank}; labels=({fusion_labels}); twists=zeta_8^[{phase_table}]; c_- mod 8={}; Lagrangian subgroups={boundaries}",
        example.number, example.name, example.central_charge_mod_8,
    );
}

fn main() {
    let common_names = &["1", "e", "v", "epsilon"];
    let off_diagonal_signs: &[&[u8]] = &[b"++++", b"++--", b"+-+-", b"+--+"];
    let examples = [
        (
            PaperExample {
                name: "semion",
                number: 7,
                paper_names: &["1", "e"],
                weyl_names: &["1", "s"],
                fusion: SEMION_FUSION,
                twist_exponents: &[0, 2],
                mutual_signs: &[b"++", b"+-"],
                central_charge_mod_8: 1,
                lagrangian_generators: &[],
            },
            FusionData::semion(),
        ),
        (
            PaperExample {
                name: "toric code",
                number: 8,
                paper_names: common_names,
                weyl_names: &["1", "e", "m", "em"],
                fusion: FOUR_SECTOR_FUSION,
                twist_exponents: &[0, 0, 0, 4],
                mutual_signs: off_diagonal_signs,
                central_charge_mod_8: 0,
                lagrangian_generators: &[1, 2],
            },
            FusionData::abelian_double(2),
        ),
        (
            PaperExample {
                name: "double semion",
                number: 9,
                paper_names: common_names,
                weyl_names: common_names,
                fusion: FOUR_SECTOR_FUSION,
                twist_exponents: &[0, 2, 6, 0],
                mutual_signs: &[b"++++", b"+-+-", b"++--", b"+--+"],
                central_charge_mod_8: 0,
                lagrangian_generators: &[3],
            },
            double_semion(),
        ),
        (
            PaperExample {
                name: "three-fermion",
                number: 10,
                paper_names: common_names,
                weyl_names: common_names,
                fusion: FOUR_SECTOR_FUSION,
                twist_exponents: &[0, 4, 4, 4],
                mutual_signs: off_diagonal_signs,
                central_charge_mod_8: 4,
                lagrangian_generators: &[],
            },
            three_fermion(),
        ),
    ];
    for (example, category) in examples {
        verify(&example, category);
    }
    println!(
        "PASS: Weyl coherent categories, all fusion/twist/monodromy checks, and Eq. (C7) in four cases."
    );
}
