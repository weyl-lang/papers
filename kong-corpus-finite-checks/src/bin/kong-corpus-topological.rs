use std::collections::BTreeMap;

use weyl_num::Cyclotomic;
use weyl_topo::{
    AbelianDouble, AnyonId, AnyonSubgroup, AnyonTheory, Cocycle, FinGroup, FusionData,
    GaugeLattice, QuantumDouble, RootOfUnity,
};
use weyl_types::combinators::AbelianTheory;

const TORIC: [&str; 4] = ["1", "e", "m", "em"];
const N: u32 = 8;

fn index(cat: &FusionData, name: &str) -> usize {
    cat.names.iter().position(|label| label == name).unwrap()
}

fn product(cat: &FusionData, a: usize, b: usize) -> usize {
    let [c] = cat.product(a, b) else {
        panic!("expected a pointed fusion channel")
    };
    *c
}

fn root(power: i64) -> Cyclotomic {
    Cyclotomic::root(N, power)
}

fn phase(cat: &FusionData, a: usize, b: usize) -> Cyclotomic {
    cat.r(a, b, product(cat, a, b), 0, 0)
        .unwrap()
        .embed(N)
        .unwrap()
}

fn monodromy(cat: &FusionData, a: usize, b: usize) -> Cyclotomic {
    phase(cat, a, b) * phase(cat, b, a)
}

fn group_product(theory: &AbelianDouble, a: AnyonId, b: AnyonId) -> AnyonId {
    theory.fuse_abelian(a, b)
}

fn orbit(double: &AbelianDouble, a: AnyonId, condensed: &[AnyonId]) -> AnyonId {
    condensed
        .iter()
        .map(|&x| group_product(double, a, x))
        .min()
        .unwrap()
}

fn condensation_subgroups(double: &AbelianDouble) -> [AnyonSubgroup; 2] {
    ["e", "m"].map(|label| {
        AnyonSubgroup::new(vec![
            double.anyon_by_name("1").unwrap(),
            double.anyon_by_name(label).unwrap(),
        ])
    })
}

// Kitaev and Kong, Sec. 1, Eqs. (3)-(4). The full boundary fusion ring is the
// orbit quotient by the condensed subgroup; the local modules are computed separately.
fn boundary_maps() {
    let double = AbelianDouble::z2();
    let [rough, smooth] = condensation_subgroups(&double);
    let sectors = ["1", "e", "m", "f"].map(|label| double.anyon_by_name(label).unwrap());
    for (wall, expected) in [
        (&rough, ["1", "1", "m", "m"]),
        (&smooth, ["1", "e", "1", "e"]),
    ] {
        let image = |a| orbit(&double, a, &wall.elements);
        assert_eq!(sectors.map(|a| double.anyon_name(image(a))), expected);
        for a in sectors {
            for b in sectors {
                assert_eq!(
                    image(group_product(&double, a, b)),
                    image(group_product(&double, image(a), image(b))),
                );
            }
        }
    }
}

fn toric_quotients() {
    let double = AbelianDouble::z2();
    let [rough, smooth] = condensation_subgroups(&double);
    let mut actual = double.lagrangians();
    actual.sort();
    assert_eq!(actual, vec![rough, smooth]);
    let theory = AbelianTheory::from_theory("D(Z2)", &double);
    for condensed in ["e", "m"] {
        let quotient = theory.condense(&["1".into(), condensed.into()]).unwrap();
        assert_eq!(quotient.dim(), 1);
        assert_eq!(quotient.anyon_name(quotient.anyons()[0]), "1");
    }
    assert!(theory.condense(&["1".into(), "f".into()]).is_err());
}

fn boundary_strip() {
    let group = FinGroup::cyclic(2);
    let double = QuantumDouble::new(group.clone()).unwrap();
    let left = vec![0];
    let right = vec![0, 1];
    let multiplicity = |k: &[u32]| {
        double
            .multiplicities(k, &Cocycle::trivial(k.len() as u32))
            .unwrap()
    };
    let a = multiplicity(&left);
    let b = multiplicity(&right);
    assert_eq!(double.cylinder_degeneracy(&a, &a), 2);
    assert_eq!(double.cylinder_degeneracy(&b, &b), 2);
    assert_eq!(double.cylinder_degeneracy(&a, &b), 1);
    for (length, width) in [(2, 1), (3, 1), (2, 2)] {
        let lattice = GaugeLattice::cylinder(length, width);
        for (bottom, top, expected) in [
            (&left, &left, 2),
            (&left, &right, 1),
            (&right, &left, 1),
            (&right, &right, 2),
        ] {
            let count = lattice.ground_state_degeneracy(&group, &[bottom.clone(), top.clone()]);
            assert_eq!(count, expected);
        }
    }
}

fn invitation() {
    let cat = FusionData::abelian_double(2);
    let sectors = TORIC.map(|name| index(&cat, name));
    // Order 1,e,m,f. S below is given by an integer numerator over 2, Sec. 3.6.2.
    let signs = [[1, 1, 1, 1], [1, 1, -1, -1], [1, -1, 1, -1], [1, -1, -1, 1]];
    let twists = [1, 1, 1, -1];
    for (i, a) in sectors.into_iter().enumerate() {
        assert_eq!(phase(&cat, a, a), Cyclotomic::from_i64(N, twists[i]));
        for (j, b) in sectors.into_iter().enumerate() {
            assert_eq!(monodromy(&cat, a, b), Cyclotomic::from_i64(N, signs[i][j]));
        }
    }

    // The e↔m exchange wall induces an order-two braided equivalence. Weyl's
    // R-gauge is asymmetric, so check the exchange with its tensorator.
    let exchange = |a| {
        let i = sectors.iter().position(|&b| a == b).unwrap();
        sectors[[0, 2, 1, 3][i]]
    };
    let tensorator = |a, b| phase(&cat, a, b);
    for a in sectors {
        assert_eq!(exchange(exchange(a)), a);
        for b in sectors {
            assert_eq!(
                product(&cat, exchange(a), exchange(b)),
                exchange(product(&cat, a, b))
            );
            assert_eq!(
                tensorator(a, b) * phase(&cat, exchange(a), exchange(b)),
                tensorator(b, a) * phase(&cat, a, b),
            );
            // The square functor's tensorator is the coboundary of
            // the twist, so it is monoidally isomorphic to the identity.
            assert_eq!(
                phase(&cat, product(&cat, a, b), product(&cat, a, b))
                    * tensorator(exchange(a), exchange(b))
                    * tensorator(a, b),
                phase(&cat, a, a) * phase(&cat, b, b),
            );
            for c in sectors {
                assert_eq!(
                    tensorator(a, b) * tensorator(product(&cat, a, b), c),
                    tensorator(b, c) * tensorator(a, product(&cat, b, c)),
                );
            }
        }
    }
}

// Hai et al., published Fig. 2(b)-(d). The white boundary is the magnetic condensate.
// Our first index is the anyon transported around the second, whereas the gauge chosen
// by FusionData::abelian_double uses the transpose for crossings with that convention.
fn half_braiding() {
    let cat = FusionData::abelian_double(2);
    let sectors = TORIC.map(|name| index(&cat, name));
    let white = [[1, 1, 1, 1], [1, 1, 1, 1], [1, -1, 1, -1], [1, -1, 1, -1]];
    let boundary = [0, 1, 0, 1];
    let expected_monodromy = [[1, 1, 1, 1], [1, 1, -1, -1], [1, -1, 1, -1], [1, -1, -1, 1]];
    for (i, a) in sectors.into_iter().enumerate() {
        for (j, b) in sectors.into_iter().enumerate() {
            assert_eq!(phase(&cat, b, a), Cyclotomic::from_i64(N, white[i][j]));
            assert_eq!(
                monodromy(&cat, a, b),
                Cyclotomic::from_i64(N, expected_monodromy[i][j]),
            );
            assert_eq!(white[i][j], white[i][boundary[j]]);
        }
    }
    // The boundary sectors and the characters together reconstruct four distinct labels.
    let labels: std::collections::BTreeSet<_> =
        (0..4).map(|i| (boundary[i], white[i][1])).collect();
    assert_eq!(labels.len(), 4);
}

fn bits(a: usize) -> (i64, i64) {
    ((a & 1) as i64, (a >> 1) as i64)
}

fn klein(names: &[&str], twisted: bool, r_power: impl Fn(i64, i64, i64, i64) -> i64) -> FusionData {
    let mut associators = BTreeMap::new();
    let mut braids = BTreeMap::new();
    for a in 0..4 {
        let (x, y) = bits(a);
        for b in 0..4 {
            let (p, q) = bits(b);
            braids.insert([a, b, a ^ b], root(r_power(x, y, p, q)));
            if twisted {
                for c in 0..4 {
                    let (h, j) = bits(c);
                    if (x * p * h + y * q * j) % 2 != 0 {
                        associators.insert([a, b, c, a ^ b ^ c, a ^ b, b ^ c], root(4));
                    }
                }
            }
        }
    }
    FusionData::new(N, names, |a, b| vec![a ^ b], associators, Some(braids)).unwrap()
}

fn double_semion() -> FusionData {
    klein(&["1", "s", "sbar", "b"], true, |x, y, p, q| {
        2 * (x * p - y * q)
    })
}

fn cyclic_four(k: i64) -> FusionData {
    let add = |a, b| (a + b) % 4;
    let mut associators = BTreeMap::new();
    let mut braids = BTreeMap::new();
    for a in 0..4 {
        for b in 0..4 {
            braids.insert([a, b, add(a, b)], root(k * (a * b) as i64));
            for c in 0..4 {
                if b + c >= 4 && a % 2 != 0 {
                    associators.insert([a, b, c, add(add(a, b), c), add(a, b), add(b, c)], root(4));
                }
            }
        }
    }
    FusionData::new(
        N,
        &["1", "v", "u", "uv"],
        |a, b| vec![add(a, b)],
        associators,
        Some(braids),
    )
    .unwrap()
}

fn centralizer(cat: &FusionData, a: usize) -> Vec<usize> {
    (0..cat.simples())
        .filter(|&b| monodromy(cat, a, b) == root(0))
        .collect()
}

fn verify_pointed_modularity(cat: &FusionData, gauss: Cyclotomic) {
    let rank = cat.simples();
    assert_eq!(rank, 4);
    let mut sum = Cyclotomic::zero(N);
    for a in 0..rank {
        sum = sum + phase(cat, a, a);
        if a != 0 {
            assert!(centralizer(cat, a).len() < rank);
        }
        for b in 0..rank {
            assert_eq!(
                phase(cat, product(cat, a, b), product(cat, a, b)),
                monodromy(cat, a, b) * phase(cat, a, a) * phase(cat, b, b),
            );
        }
    }
    assert_eq!(sum, Cyclotomic::from_i64(N, 2) * gauss);
}

// Lan, Kong, Wen 1602.05946v2, Sec. VIII.A and Table I. Exhibit both candidates and
// check centralizer, bosonic symmetry subcategory, twists, dimensions, and Gauss phase.
fn bosonic_extensions() {
    let toric = FusionData::abelian_double(2);
    let ds = double_semion();
    for (cat, boson, labels, exponents) in [
        (&toric, "e", TORIC, [0, 0, 0, 4]),
        (&ds, "b", ["1", "b", "s", "sbar"], [0, 0, 2, 6]),
    ] {
        verify_pointed_modularity(cat, root(0));
        let b = index(cat, boson);
        assert_eq!(product(cat, b, b), 0);
        assert_eq!(centralizer(cat, b), vec![0, b]);
        for (name, power) in labels.into_iter().zip(exponents) {
            let a = index(cat, name);
            assert_eq!(phase(cat, a, a), root(power));
        }
    }
}

// Lan, Kong, Wen 1602.05936v3, Sec. 4.4, pointed part of Theorem 4.25.
// Verify all eight representatives by their metric data and sVec centralizers.
fn fermionic_extensions() {
    for k in 0..8 {
        let (cat, u, v) = match k {
            0 => (FusionData::abelian_double(2), 3, 1),
            2 | 6 => (
                klein(&["1", "v", "uv", "u"], true, |x, y, p, q| {
                    k * (x * p + y * q)
                }),
                3,
                1,
            ),
            4 => (
                klein(&["1", "v", "uv", "u"], false, |x, y, p, q| {
                    4 * (x * p + y * q + x * q)
                }),
                3,
                1,
            ),
            _ => (cyclic_four(k), 2, 1),
        };
        let uv = product(&cat, u, v);
        assert_eq!(product(&cat, u, u), 0);
        assert_eq!(product(&cat, v, v), if k % 2 == 0 { 0 } else { u });
        assert_eq!(phase(&cat, u, u), root(4));
        assert_eq!(phase(&cat, v, v), root(k));
        assert_eq!(phase(&cat, uv, uv), root(k));
        assert_eq!(centralizer(&cat, u), vec![0, u]);
        verify_pointed_modularity(&cat, root(k));
    }
    verify_ising_extensions();
    let ising = FusionData::ising();
    let sigma = index(&ising, "σ");
    let psi = index(&ising, "ψ");
    assert_eq!(ising.product(sigma, sigma), &[0, psi]);
    assert_eq!(ising.product(psi, sigma), &[sigma]);
    assert_eq!(ising.product(psi, psi), &[0]);
    let minus = Cyclotomic::from_i64(16, -1);
    let r = |a, b, c| ising.r(a, b, c, 0, 0).unwrap();
    assert_eq!(r(psi, psi, 0), minus);
    assert_eq!(r(psi, sigma, sigma) * r(sigma, psi, sigma), minus);
}

// Bridge an exact pointed Weyl FusionData table into the compiler's condensation engine.
// This adapter uses fusion and self-braiding, with the positive pivotal structure.
struct PointedModel {
    category: FusionData,
    ids: Vec<AnyonId>,
    twists: Vec<RootOfUnity>,
}
impl AnyonTheory for PointedModel {
    fn anyons(&self) -> &[AnyonId] {
        &self.ids
    }
    fn anyon_name(&self, a: AnyonId) -> &str {
        &self.category.names[a.0 as usize]
    }
    fn fuse(&self, a: AnyonId, b: AnyonId) -> weyl_topo::FusionResult {
        weyl_topo::FusionResult::abelian(AnyonId(
            product(&self.category, a.0 as usize, b.0 as usize) as u32,
        ))
    }
    fn spin(&self, a: AnyonId) -> RootOfUnity {
        self.twists[a.0 as usize]
    }
    fn mutual(&self, a: AnyonId, b: AnyonId) -> RootOfUnity {
        self.spin(self.fuse(a, b).unique().unwrap())
            .mul_phase(self.spin(a).conj())
            .mul_phase(self.spin(b).conj())
    }
    fn lagrangians(&self) -> Vec<AnyonSubgroup> {
        self.ids
            .iter()
            .copied()
            .skip(1)
            .filter(|&a| self.spin(a).is_one() && self.fuse(a, a).unique() == Some(AnyonId(0)))
            .map(|a| AnyonSubgroup::new(vec![AnyonId(0), a]))
            .collect()
    }
}

// Higher Condensation Theory, Exs. 4.1.8-4.1.9. Use only the 2+1D statements.
fn high_condensation() {
    toric_quotients();
    let category = double_semion();
    verify_pointed_modularity(&category, root(0));
    assert_eq!(product(&category, 1, 2), 3);
    assert_eq!(monodromy(&category, 1, 2), root(0));
    // Verify the signs determined by the stated twists, and check confinement.
    assert_eq!(monodromy(&category, 1, 3), root(4));
    let model = PointedModel {
        twists: (0..4)
            .map(|i| {
                let twist = phase(&category, i, i);
                let exponent = (0..8).find(|&e| root(e) == twist).unwrap();
                RootOfUnity::new(exponent, 8)
            })
            .collect(),
        ids: (0..4).map(AnyonId).collect(),
        category,
    };
    assert_eq!(
        model.lagrangians(),
        vec![AnyonSubgroup::new(vec![AnyonId(0), AnyonId(3)])]
    );
    let theory = AbelianTheory::from_theory("double semion", &model);
    assert_eq!(theory.condense(&["1".into(), "b".into()]).unwrap().dim(), 1);
    for semion in ["s", "sbar"] {
        assert!(theory.condense(&["1".into(), semion.into()]).is_err());
    }
}

fn verify_ising_extensions() {
    // Sec. 4.4 labels the eight unitary categories by zeta^8=-1. In this
    // gauge the Tambara-Yamagami coefficient is 1/(zeta^2 + zeta^-2).
    let z = |k| Cyclotomic::root(16, k);
    let half = weyl_num::Rational::new_i64(1, 2).unwrap();
    let sqrt_two = z(2) + z(-2);
    let minus = z(8);
    let mut twist_exponents = Vec::new();
    for k in (1..16).step_by(2) {
        let s = (z(2 * k) + z(-2 * k)).scale(&half);
        let f = BTreeMap::from([
            ([1, 1, 1, 1, 0, 0], s.clone()),
            ([1, 1, 1, 1, 0, 2], s.clone()),
            ([1, 1, 1, 1, 2, 0], s.clone()),
            ([1, 1, 1, 1, 2, 2], -&s),
            ([1, 2, 1, 2, 1, 1], minus.clone()),
            ([2, 1, 2, 1, 1, 1], minus.clone()),
        ]);
        let r = BTreeMap::from([
            ([1, 1, 0], z(k)),
            ([1, 1, 2], z(-3 * k)),
            ([1, 2, 1], z(4 * k)),
            ([2, 1, 1], z(4 * k)),
            ([2, 2, 0], minus.clone()),
        ]);
        let ising = FusionData::new(
            16,
            &["1", "Sigma", "Psi"],
            |a, b| match (a, b) {
                (0, x) | (x, 0) => vec![x],
                (1, 1) => vec![0, 2],
                (1, 2) | (2, 1) => vec![1],
                _ => vec![0],
            },
            f,
            Some(r),
        )
        .unwrap_or_else(|error| panic!("Ising zeta16^{k}: {error}"));
        assert_eq!(ising.product(1, 1), &[0, 2]);
        assert_eq!(ising.product(2, 1), &[1]);
        assert_eq!(ising.product(2, 2), &[0]);
        let braiding = |a, b, c| ising.r(a, b, c, 0, 0).unwrap();
        let signed_sqrt_two = z(2 * k) + z(-2 * k);
        let epsilon = if signed_sqrt_two == sqrt_two {
            1
        } else {
            assert_eq!(signed_sqrt_two, -&sqrt_two);
            -1
        };
        let expected_twist = z(-k).scale(&weyl_num::Rational::from_i64(epsilon));
        let trace = braiding(1, 1, 0) + braiding(1, 1, 2);
        assert_eq!(trace, &sqrt_two * &expected_twist);
        assert_eq!(braiding(2, 2, 0), minus);
        let zero = Cyclotomic::zero(16);
        let dims = [z(0), sqrt_two.clone(), z(0)];
        let s = [
            [z(0), sqrt_two.clone(), z(0)],
            [sqrt_two.clone(), zero, -&sqrt_two],
            [z(0), -&sqrt_two, z(0)],
        ];
        for a in 0..3 {
            for b in 0..3 {
                let mut sum = Cyclotomic::zero(16);
                for &c in ising.product(a, b) {
                    sum = sum + braiding(a, b, c) * braiding(b, a, c) * &dims[c];
                }
                assert_eq!(sum, s[a][b]);
            }
        }
        let exponent = (0..16).find(|&n| z(n) == expected_twist).unwrap();
        twist_exponents.push(exponent);
    }
    twist_exponents.sort();
    assert_eq!(twist_exponents, (1..16).step_by(2).collect::<Vec<_>>());
}

fn domain_wall_genus_one() {
    let half = weyl_num::Rational::new_i64(1, 2).unwrap();
    let inv_sqrt_two = (root(1) + root(-1)).scale(&half);
    let plus_state_amplitude = inv_sqrt_two.scale(&half);
    let states = [(0, 5, 1), (6, 3, 1), (0, 5, -1), (6, 3, -1)];
    let e_overlap = states.map(|(_, _, sign)| {
        let total = inv_sqrt_two.scale(&weyl_num::Rational::from_i64(1 + sign));
        &plus_state_amplitude * &total
    });
    let m_overlap = states.map(|(left, right, sign)| {
        inv_sqrt_two.scale(&weyl_num::Rational::from_i64(
            i64::from(left == 0) + i64::from(right == 0) * sign,
        ))
    });
    let zero = || Cyclotomic::zero(N);
    let one_half = Cyclotomic::from_rational(N, half);
    assert_eq!(e_overlap, [one_half.clone(), one_half, zero(), zero()]);
    assert_eq!(
        m_overlap,
        [inv_sqrt_two.clone(), zero(), inv_sqrt_two, zero()]
    );

    let double = QuantumDouble::new(FinGroup::symmetric(3)).unwrap();
    // Match the article's 1,a1,a2,b,b1,b2,c,c1 by flux-class size, quantum
    // dimension and twist. The two one-dimensional identity-flux labels
    // are distinguished by the vacuum index.
    let find = |class_size, dim, twist| {
        (0..double.n_anyons())
            .find(|&i| {
                let a = &double.anyons[i];
                i != double.vacuum()
                    && double.classes[a.class].len() == class_size
                    && a.dim == dim
                    && double.t[i] == Cyclotomic::root(double.n, twist)
            })
            .unwrap()
    };
    let labels = [
        double.vacuum(),
        find(1, 1, 0),
        find(1, 2, 0),
        find(2, 2, 0),
        find(2, 2, 2),
        find(2, 2, 4),
        find(3, 3, 0),
        find(3, 3, 3),
    ];
    let expected = [
        [1, 0, 0, 1, 0, 0, 1, 0],
        [1, 0, 1, 0, 0, 0, 1, 0],
        [1, 1, 0, 2, 0, 0, 0, 0],
        [1, 1, 2, 0, 0, 0, 0, 0],
        [1, 1, 1, 1, 0, 0, 0, 0],
    ];
    let to_weyl = |from: [u32; 8]| {
        let mut to = [0; 8];
        for (i, value) in from.into_iter().enumerate() {
            to[labels[i]] = value;
        }
        to
    };
    let mut found = Vec::new();
    // Nonnegative coefficients with n_1=1 and twist 1 only. The S-vacuum
    // row forces sum_i d_i n_i=6. Bound each coefficient by that budget.
    for a1 in 0..=5 {
        for a2 in 0..=2 {
            for b in 0..=2 {
                for c in 0..=1 {
                    let candidate = [1, a1, a2, b, 0, 0, c, 0];
                    if double.check_modular_invariant(&to_weyl(candidate)).is_ok() {
                        found.push(candidate);
                    }
                }
            }
        }
    }
    found.sort();
    let mut expected_sorted = expected;
    expected_sorted.sort();
    assert_eq!(found, expected_sorted);
    let mut valid: Vec<_> = double
        .lagrangian_algebras()
        .unwrap()
        .into_iter()
        .map(|a| labels.map(|i| a.multiplicities[i]))
        .collect();
    valid.sort();
    let mut first_four = expected[..4].to_vec();
    first_four.sort();
    assert_eq!(valid, first_four);
    let fake = to_weyl(expected[4]);
    let fusion_right: u32 = (0..8)
        .map(|i| double.fusion(labels[2], labels[3], i).unwrap() * fake[i])
        .sum();
    assert_eq!(fake[labels[2]] * fake[labels[3]], 1);
    assert_eq!(fusion_right, 0);
}

fn cardy_semion() {
    // Specialize Lemma 3.21 to A=1 in the semion category. Under the usual
    // center identification C x C^rev, the forgetful functor is tensor
    // product on simples. Recover multiplicities of its right adjoint
    // by the Hom-dimension identity for all four centered simples.
    let semion = FusionData::semion();
    let mut support = Vec::new();
    for a in 0..2 {
        for b in 0..2 {
            let center_idx = a + 2 * b;
            if product(&semion, a, b) == 0 {
                support.push(center_idx);
            }
        }
    }
    assert_eq!(support, vec![0, 3]);
    let center = double_semion();
    for &a in &support {
        assert_eq!(phase(&center, a, a), root(0));
        for &b in &support {
            assert!(support.contains(&product(&center, a, b)));
            assert_eq!(phase(&center, a, b), root(0));
        }
    }
    assert_eq!(support.len().pow(2), center.simples());
}

// The object-level Deligne-product part of 1507.00503, Theorem 3.1.8,
// specialized to C=D=Vec_{Z/2}. Compute both sides and pull back charges.
fn center_product() {
    let z2 = FinGroup::cyclic(2);
    let factor = AbelianDouble::from_group(z2.clone());
    let direct = AbelianDouble::from_group(FinGroup::direct_product(&z2, &z2));
    let base = AbelianTheory::from_theory("D(Z2)", &factor);
    let deligne = base.deligne(&base);
    let order = factor.group().order;
    let prod_order = direct.group().order;
    let restrict = |character: usize, generator: usize| {
        let value = direct.characters()[character][generator];
        factor
            .characters()
            .iter()
            .position(|c| c[1] == value)
            .unwrap() as u32
    };
    let compare = |a: AnyonId| {
        let (flux, character) = (a.0 / prod_order, a.0 as usize % prod_order as usize);
        let left = (flux / order) * order + restrict(character, 2);
        let right = (flux % order) * order + restrict(character, 1);
        AnyonId(left * prod_order + right)
    };
    let image: std::collections::BTreeSet<_> =
        direct.anyons().iter().copied().map(compare).collect();
    assert_eq!(image.len(), deligne.dim());
    assert_eq!(image.len(), 16);
    for &a in direct.anyons() {
        assert_eq!(direct.spin(a), deligne.spin(compare(a)));
        for &b in direct.anyons() {
            assert_eq!(direct.mutual(a, b), deligne.mutual(compare(a), compare(b)));
            assert_eq!(
                compare(direct.fuse_abelian(a, b)),
                deligne.fuse(compare(a), compare(b)).unique().unwrap(),
            );
        }
    }
}

// Table I of 1507.04673. For the F0 stacks take exact braiding traces in the
// native factors, then multiply on pairs according to the Deligne product.
fn fermionic_table() {
    let z = |k| Cyclotomic::root(20, k);
    let fermion = FusionData::new(
        20,
        &["1", "f"],
        |a, b| vec![a ^ b],
        BTreeMap::new(),
        Some(BTreeMap::from([([1, 1, 0], z(10))])),
    )
    .unwrap();
    let f_phase = |a, b| fermion.r(a, b, a ^ b, 0, 0).unwrap();
    assert_eq!(f_phase(1, 1), z(10));
    let phi = z(0) + z(4) + z(-4);
    assert_eq!(phi.pow(2), &phi + &z(0));
    for (category, dim, spin, charge_squared, is_reverse) in [
        (FusionData::semion(), z(0), 5, 5, false),
        (FusionData::fibonacci(), phi.clone(), 8, 14, false),
        (FusionData::fibonacci(), phi.clone(), -8, -14, true),
    ] {
        let dims = [z(0), dim];
        for a in 0..2 {
            for b in 0..2 {
                let sum = category
                    .product(a, b)
                    .iter()
                    .fold(Cyclotomic::zero(20), |s, &c| s + &dims[c]);
                assert_eq!(sum, &dims[a] * &dims[b]);
            }
        }
        let phase = |a, b, c| {
            let r = category.r(a, b, c, 0, 0).unwrap().embed(20).unwrap();
            if is_reverse { r.conj() } else { r }
        };
        let summed = category
            .product(1, 1)
            .iter()
            .fold(Cyclotomic::zero(20), |sum, &c| {
                sum + &dims[c] * &phase(1, 1, c)
            });
        assert_eq!(summed, &dims[1] * &z(spin));
        let qdims_squared = z(0) + dims[1].pow(2);
        let raw_gauss = z(0) + &dims[1].pow(2) * &z(spin);
        // Squaring fixes c mod 4, enough for the table's c mod 1/2.
        assert_eq!(raw_gauss.pow(2), qdims_squared * z(charge_squared));
        let stack_twists = [
            f_phase(0, 0),
            f_phase(1, 1),
            z(spin) * f_phase(0, 0),
            z(spin) * f_phase(1, 1),
        ];
        assert_eq!(stack_twists, [z(0), z(10), z(spin), z(spin + 10)]);
        // The transparent simples come from F0. The nontrivial factor
        // simple has a nontrivial double braid in at least one channel.
        for x in 0..2 {
            assert_eq!(f_phase(1, x) * f_phase(x, 1), z(0));
        }
        assert!(
            category
                .product(1, 1)
                .iter()
                .any(|&c| phase(1, 1, c).pow(2) != z(0))
        );
    }
}

fn main() {
    boundary_maps();
    println!("PASS 1104.5047: Eq. (3)-(4), both boundary quotient maps preserve fusion");
    toric_quotients();
    println!("PASS 1307.8244: two toric condensates and one local-module sector each");
    center_product();
    println!(
        "PASS 1507.00503: sixteen-object specialization of the center/Deligne product identity"
    );
    fermionic_table();
    println!("PASS 1507.04673: first four fermionic Table I entries, dimensions and spins");
    boundary_strip();
    println!("PASS 1502.01690: distinct-boundary strip has one vacuum; equal boundaries two");
    bosonic_extensions();
    println!("PASS 1602.05946: two explicit Rep(Z2) extensions; center and twist data verified");
    fermionic_extensions();
    println!("PASS 1602.05936: eight pointed and eight Ising sVec representatives");
    domain_wall_genus_one();
    println!(
        "PASS 1911.08470: Eq. (30) overlaps; five genus-one S3 vectors, four subgroup-cocycle algebras; Eq. (51) excludes fifth"
    );
    cardy_semion();
    println!(
        "PASS 1912.13168: semion Cardy specialization, full-center support by adjunction and Lagrangian check"
    );
    half_braiding();
    println!("PASS 2005.03236: four charges reconstructed from white-boundary half braidings");
    invitation();
    println!("PASS 2205.05565: toric S/T and e-m order-two braided wall");
    high_condensation();
    println!("PASS 2403.07813: toric and double-semion pointed local-sector quotients");
}
