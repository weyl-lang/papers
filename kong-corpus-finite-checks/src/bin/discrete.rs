//! Exact finite checks with Weyl operator words and cyclotomic scalars.
use weyl_canonical::{PauliAxis, PauliWord, Phase};
use weyl_num::Cyclotomic;
use weyl_topo::FusionData;

fn pauli(sites: impl IntoIterator<Item = u32>, axis: PauliAxis) -> PauliWord {
    let (phase, word) = PauliWord::from_factors(sites.into_iter().map(|site| (site, axis)));
    assert_eq!(phase, Phase::One);
    word
}

fn root8(power: i64) -> Cyclotomic {
    Cyclotomic::root(8, power)
}

fn verify_network() {
    // A 2x2 periodic square lattice, with distinct oriented edge qubits.
    let edge = |x: u32, y: u32, axis: u32| 2 * (2 * y + x) + axis;
    let mut stars = Vec::new();
    let mut faces = Vec::new();
    for x in 0..2 {
        for y in 0..2 {
            stars.push(pauli(
                [
                    edge(x, y, 0),
                    edge(1 - x, y, 0),
                    edge(x, y, 1),
                    edge(x, 1 - y, 1),
                ],
                PauliAxis::X,
            ));
            faces.push(pauli(
                [
                    edge(x, y, 0),
                    edge(x, 1 - y, 0),
                    edge(x, y, 1),
                    edge(1 - x, y, 1),
                ],
                PauliAxis::Z,
            ));
        }
    }
    assert!(
        stars
            .iter()
            .all(|s| faces.iter().all(|p| s.commutes_with(p)))
    );
    let mask = |word: &PauliWord| {
        word.entries()
            .fold(0u32, |bits, (site, _)| bits | (1 << site))
    };
    let face_masks: Vec<_> = faces.iter().map(mask).collect();
    let weights: Vec<_> = (0..=4)
        .map(|ones| {
            // Eq. (8) with the paper's local a=iπ/4, b=-iπ, W=iπ/4.
            // A vertex hidden variable with zero parameters contributes constant 2.
            let spin_sum = 4 - 2 * ones;
            let weight = root8(spin_sum) * (root8(spin_sum - 4) + root8(4 - spin_sum));
            assert_eq!(
                weight,
                Cyclotomic::from_i64(8, if ones % 2 == 0 { -2 } else { 0 })
            );
            weight
        })
        .collect();
    let wavefunction: Vec<_> = (0u32..256)
        .map(|state| {
            face_masks.iter().fold(Cyclotomic::one(8), |amp, &m| {
                amp * &weights[(state & m).count_ones() as usize]
            })
        })
        .collect();

    assert!(wavefunction.iter().any(|amp| *amp != Cyclotomic::zero(8)));
    let mut support = 0;
    for state in 0u32..256 {
        let amplitude = &wavefunction[state as usize];
        if *amplitude != Cyclotomic::zero(8) {
            support += 1;
            assert!(
                face_masks
                    .iter()
                    .all(|&face| (state & face).count_ones() % 2 == 0)
            );
        }
        assert!(
            stars
                .iter()
                .all(|star| &wavefunction[(state ^ mask(star)) as usize] == amplitude)
        );
    }
    assert_eq!(support, 32);
    println!(
        "1802.03738 PASS: 256 basis states, 32 supported; exact RBM amplitudes satisfy all X/Z stabilizers"
    );
}

fn verify_tetrahedron() {
    // Label tetrahedron edges 01, 02, 03, 12, 13, 23.
    let stars =
        [[0, 1, 2], [0, 3, 4], [1, 3, 5], [2, 4, 5]].map(|edges| pauli(edges, PauliAxis::X));
    let faces =
        [[0, 1, 3], [0, 2, 4], [1, 2, 5], [3, 4, 5]].map(|edges| pauli(edges, PauliAxis::Z));
    let face_product = faces.iter().fold(PauliWord::identity(), |word, face| {
        let (phase, product) = word.mul_word(face);
        assert_eq!(phase, Phase::One);
        product
    });
    assert!(face_product.is_identity());
    assert!(
        stars
            .iter()
            .all(|s| faces.iter().all(|p| s.commutes_with(p)))
    );

    // The dual membrane crossing edge 01 changes its two adjacent plaquettes.
    let membrane = pauli([0], PauliAxis::X);
    assert_eq!(
        faces.each_ref().map(|face| membrane.commutes_with(face)),
        [false, false, true, true]
    );
    // The electric path 0-1-2 changes charges only at vertices 0 and 2.
    let electric = pauli([0, 3], PauliAxis::Z);
    assert_eq!(
        stars.each_ref().map(|star| electric.commutes_with(star)),
        [false, true, false, true]
    );
    assert!(!membrane.commutes_with(&electric));
    assert_eq!(
        membrane.mul_word(&membrane),
        (Phase::One, PauliWord::identity())
    );
    assert_eq!(
        electric.mul_word(&electric),
        (Phase::One, PauliWord::identity())
    );
    println!(
        "2208.07865 PASS: Appendix D.1 local tetrahedral flux parity, electric endpoints, single crossing, and square-to-identity"
    );
}

fn verify_double_layer() {
    let toric = FusionData::abelian_double(2);
    let r_twist = |charge, flux| {
        let name = ["1", "e", "m", "em"][charge + 2 * flux];
        let a = toric
            .names
            .iter()
            .position(|s| s == name)
            .expect("toric sector");
        toric
            .r(a, a, 0, 0, 0)
            .expect("twist of self-dual pointed sector")
    };
    let spin: Vec<_> = (0usize..16)
        .map(|x| r_twist(x & 1, (x >> 2) & 1) * r_twist((x >> 1) & 1, (x >> 3) & 1))
        .collect();

    // Eq. (174) and (182): preserve twists and both charge and flux constraints.
    // A linear map satisfying them is determined by the two flux basis images.
    let mut permitted = Vec::new();
    for x in 0..4 {
        for y in 0..4 {
            let images = [1, 2, 4 | x, 8 | y];
            let action: Vec<_> = (0usize..16)
                .map(|a| {
                    (0..4)
                        .filter(|k| a & (1 << k) != 0)
                        .fold(0, |value, k| value ^ images[k])
                })
                .collect();
            if (0..16).all(|a| spin[a] == spin[action[a]]) {
                permitted.push((x, y));
            }
        }
    }
    assert_eq!(permitted, [(0, 0), (2, 1)]);
    println!(
        "2005.14178 PASS: Eq. (170)-(186), listed two spin-preserving label automorphisms and no third"
    );
}

fn verify_witt_obstruction() {
    for prime in [3, 7, 11] {
        let charge_phases: Vec<_> = (0..prime)
            .map(|a| Cyclotomic::root(prime, -i64::from(a * a)))
            .collect();
        let reverse_phases: Vec<_> = (0..prime)
            .map(|a| Cyclotomic::root(prime, i64::from(a * a)))
            .collect();
        // Q on Z/p x Z/2 is independent of the second coordinate in Ex. 4.12.
        // An isometry preserves the multiset of phases with multiplicity.
        assert_eq!(
            charge_phases
                .iter()
                .filter(|&x| *x == Cyclotomic::root(prime, -1))
                .count(),
            2
        );
        assert!(!reverse_phases.contains(&Cyclotomic::root(prime, -1)));
        println!(
            "2511.02624 PASS: Example 4.12, p={prime}, quadratic phase multisets differ from the reverse"
        );
    }
}

fn main() {
    verify_network();
    verify_tetrahedron();
    verify_double_layer();
    verify_witt_obstruction();
}
