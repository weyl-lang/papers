//! Finite exact instances from Kong–Wen–Zheng (2108.08835),
//! Kong–Tian–Zhang (2009.06564), and Kong–Zhang (2205.05565).
use weyl_canonical::{MajoranaWord, PauliAxis::*, PauliWord, Phase};
use weyl_topo::{StabilizerState, StabilizerTableau};

type SignedPauli = (Phase, PauliWord);

fn multiply(a: SignedPauli, b: SignedPauli) -> SignedPauli {
    let (phase, word) = a.1.mul_word(&b.1);
    (a.0 * b.0 * phase, word)
}

fn identity() -> SignedPauli {
    (Phase::One, PauliWord::identity())
}

fn verify_stabilizers(qubits: usize, generators: &[SignedPauli], expected_logicals: usize) {
    for (i, (phase, word)) in generators.iter().enumerate() {
        assert!(matches!(phase, Phase::One | Phase::MinusOne));
        assert_eq!(word.mul_word(word), identity());
        assert!(
            generators[..i]
                .iter()
                .all(|(_, earlier)| word.commutes_with(earlier))
        );
    }
    let tableau = StabilizerTableau::from_generators(qubits, generators).expect("valid tableau");
    tableau.verify_axioms().expect("tableau axioms");
    assert!(
        tableau
            .relations()
            .iter()
            .all(|relation| !relation.sign_flip)
    );
    assert_eq!(tableau.rank(), qubits - expected_logicals);
    assert_eq!(tableau.n_logical(), expected_logicals);
}

fn check_ising(n: u32) {
    // §2.3: open restriction at the symmetric and ferromagnetic fixed points.
    let field: Vec<_> = (0..n)
        .map(|j| (Phase::One, PauliWord::single(j, X)))
        .collect();
    let bonds: Vec<_> = (0..n - 1)
        .map(|j| PauliWord::from_factors([(j, Z), (j + 1, Z)]))
        .collect();
    let symmetry = field.iter().cloned().fold(identity(), multiply);
    assert_eq!(symmetry.0, Phase::One);
    assert!(
        field
            .iter()
            .chain(&bonds)
            .all(|(_, term)| symmetry.1.commutes_with(term))
    );
    for j in 0..n {
        let charge = PauliWord::single(j, Z);
        assert!(!symmetry.1.commutes_with(&charge));
        assert_eq!(charge.mul_word(&charge), identity());
        for (k, (_, term)) in field.iter().enumerate() {
            assert_eq!(!term.commutes_with(&charge), k == j as usize);
        }
    }
    // A partial X string creates a domain wall on the one bond it cuts.
    for k in 0..n - 1 {
        let string = field[..=k as usize]
            .iter()
            .cloned()
            .fold(identity(), multiply);
        for (j, (_, bond)) in bonds.iter().enumerate() {
            assert_eq!(!string.1.commutes_with(bond), j == k as usize);
        }
    }
    verify_stabilizers(n as usize, &field, 0);
    verify_stabilizers(n as usize, &bonds, 1);
}

fn jw(index: u32) -> SignedPauli {
    // A consistent JW convention for γ₁=c+c† and γ₂=i(c−c†).
    let j = index / 2;
    let even = index % 2 == 0;
    let (phase, word) = PauliWord::from_factors(
        (0..j)
            .map(|k| (k, Z))
            .chain([(j, if even { X } else { Y })]),
    );
    (if even { phase } else { Phase::MinusOne * phase }, word)
}

fn check_kitaev(n: u32) {
    for a in 0..2 * n {
        let gamma = MajoranaWord::single(a);
        assert_eq!(
            gamma.mul_word(&gamma),
            (Phase::One, MajoranaWord::identity())
        );
        for b in a + 1..2 * n {
            assert!(!gamma.commutes_with(&MajoranaWord::single(b)));
            assert!(!jw(a).1.commutes_with(&jw(b).1));
        }
    }

    // H is constant − positive coupling × these S_j. At t=−Δ=−1 the
    // coefficient of i γ_{j,1} γ_{j+1,2} is −1; its +1 sector minimizes H.
    let onsite: Vec<_> = (0..n).map(|j| [2 * j, 2 * j + 1]).collect();
    let shifted: Vec<_> = (0..n - 1).map(|j| [2 * j, 2 * j + 3]).collect();
    let parity = MajoranaWord::from_factors(0..2 * n).1;
    for (pairs, logicals) in [(&onsite, 0), (&shifted, 1)] {
        let generators: Vec<_> = pairs
            .iter()
            .map(|&[a, b]| {
                let (phase, word) = multiply(jw(a), jw(b));
                (Phase::I * phase, word)
            })
            .collect();
        let monomials: Vec<_> = pairs
            .iter()
            .map(|&indices| MajoranaWord::from_factors(indices).1)
            .collect();
        for (i, term) in monomials.iter().enumerate() {
            assert!(term.commutes_with(&parity));
            assert!(
                monomials[..i]
                    .iter()
                    .all(|earlier| term.commutes_with(earlier))
            );
        }
        verify_stabilizers(n as usize, &generators, logicals);
    }
    let shifted_words: Vec<_> = shifted
        .iter()
        .map(|&pair| MajoranaWord::from_factors(pair).1)
        .collect();
    for zero_mode in [1, 2 * n - 2] {
        let gamma = MajoranaWord::single(zero_mode);
        assert!(shifted_words.iter().all(|term| gamma.commutes_with(term)));
        assert!(!gamma.commutes_with(&parity));
    }
}

struct CubicalTorus {
    dim: u32,
    side: u32,
}

impl CubicalTorus {
    fn vertices(&self) -> u32 {
        self.side.pow(self.dim)
    }

    fn coord(&self, vertex: u32, axis: u32) -> u32 {
        vertex / self.side.pow(axis) % self.side
    }

    fn shift(&self, vertex: u32, axis: u32, steps: u32) -> u32 {
        let unit = self.side.pow(axis);
        let old = self.coord(vertex, axis);
        vertex - old * unit + (old + steps) % self.side * unit
    }

    fn edge(&self, vertex: u32, direction: u32) -> u32 {
        vertex * self.dim + direction
    }

    fn star(&self, vertex: u32) -> SignedPauli {
        PauliWord::from_factors((0..self.dim).flat_map(|axis| {
            [
                (self.edge(vertex, axis), X),
                (self.edge(self.shift(vertex, axis, self.side - 1), axis), X),
            ]
        }))
    }

    fn face(&self, vertex: u32, a: u32, b: u32) -> SignedPauli {
        PauliWord::from_factors([
            (self.edge(vertex, a), Z),
            (self.edge(vertex, b), Z),
            (self.edge(self.shift(vertex, a, 1), b), Z),
            (self.edge(self.shift(vertex, b, 1), a), Z),
        ])
    }
}

fn check_toric_code(dim: u32, side: u32) {
    let lattice = CubicalTorus { dim, side };
    let vertices = lattice.vertices();
    let stars: Vec<_> = (0..vertices).map(|vertex| lattice.star(vertex)).collect();
    let faces: Vec<_> = (0..vertices)
        .flat_map(|vertex| {
            let lattice = &lattice;
            (0..dim).flat_map(move |a| (a + 1..dim).map(move |b| lattice.face(vertex, a, b)))
        })
        .collect();
    assert_eq!(stars.iter().cloned().fold(identity(), multiply), identity());
    if dim == 2 {
        assert_eq!(faces.iter().cloned().fold(identity(), multiply), identity());
    } else {
        for vertex in 0..vertices {
            let cube_faces = [
                lattice.face(vertex, 0, 1),
                lattice.face(vertex, 1, 2),
                lattice.face(vertex, 0, 2),
                lattice.face(lattice.shift(vertex, 2, 1), 0, 1),
                lattice.face(lattice.shift(vertex, 0, 1), 1, 2),
                lattice.face(lattice.shift(vertex, 1, 1), 0, 2),
            ];
            assert_eq!(
                cube_faces.into_iter().fold(identity(), multiply),
                identity()
            );
        }
        for normal in 0..dim {
            let [a, b]: [u32; 2] = (0..dim)
                .filter(|&axis| axis != normal)
                .collect::<Vec<_>>()
                .try_into()
                .expect("two tangent directions");
            for coordinate in 0..side {
                let plane = (0..vertices)
                    .filter(|&v| lattice.coord(v, normal) == coordinate)
                    .map(|v| lattice.face(v, a, b));
                assert_eq!(plane.fold(identity(), multiply), identity());
            }
        }
    }

    // A Z-string on one edge flips the stars precisely at its endpoints.
    let charge_pair = PauliWord::single(lattice.edge(0, 0), Z);
    let endpoint = lattice.shift(0, 0, 1) as usize;
    for (vertex, (_, star)) in stars.iter().enumerate() {
        assert_eq!(
            !charge_pair.commutes_with(star),
            vertex == 0 || vertex == endpoint
        );
    }
    let qubits = (dim * vertices) as usize;
    let generators: Vec<_> = stars.into_iter().chain(faces).collect();
    verify_stabilizers(qubits, &generators, dim as usize);
    let paper = if dim == 2 {
        "2205.05565 §§3.1.1–3.1.2"
    } else {
        "2009.06564v2 §§3.1–3.2"
    };
    println!(
        "PASS {paper}: {side}^{dim} periodic lattice, {qubits} qubits, stabilizer rank {}, GSD {}",
        qubits - dim as usize,
        1usize << dim
    );
}

fn check_wen_plaquette(side: u32) {
    // 1903.12334 §4.1, Eqs. (4.1)–(4.4): Z/X alternating around each plaquette.
    assert_eq!(side % 2, 0);
    let lattice = CubicalTorus { dim: 2, side };
    let vertices = lattice.vertices();
    let is_odd = |v| (lattice.coord(v, 0) + lattice.coord(v, 1)) % 2 == 1;
    let corners = |v| {
        let east = lattice.shift(v, 0, 1);
        [v, east, lattice.shift(east, 1, 1), lattice.shift(v, 1, 1)]
    };
    let stabilizers: Vec<_> = (0..vertices)
        .map(|v| {
            let [i, j, k, l] = corners(v);
            PauliWord::from_factors([(i, Z), (j, X), (k, Z), (l, X)])
        })
        .collect();
    verify_stabilizers(vertices as usize, &stabilizers, 2);

    // Fig. 5: Hadamard on one checkerboard sublattice makes each operator
    // uniformly X or uniformly Z, alternating by the plaquette color.
    for (v, (_, word)) in stabilizers.iter().enumerate() {
        let expected_axis = if is_odd(v as u32) { X } else { Z };
        for (site, axis) in word.entries() {
            let transformed = if is_odd(site) {
                if axis == X { Z } else { X }
            } else {
                axis
            };
            assert_eq!(transformed, expected_axis);
        }
    }

    // §4.2, Eqs. (4.10)–(4.11): ordered Majorana words retain the exact CAR sign.
    let gamma = |v, a| 4 * v + a;
    let mut links = Vec::new();
    for v in 0..vertices {
        let [i, j, k, l] = corners(v);
        let onsite = MajoranaWord::from_factors([
            gamma(i, 2),
            gamma(i, 1),
            gamma(j, 3),
            gamma(j, 2),
            gamma(k, 0),
            gamma(k, 3),
            gamma(l, 0),
            gamma(l, 1),
        ]);
        let across = MajoranaWord::from_factors([
            gamma(i, 1),
            gamma(j, 3),
            gamma(j, 2),
            gamma(k, 0),
            gamma(l, 1),
            gamma(k, 3),
            gamma(i, 2),
            gamma(l, 0),
        ]);
        assert_eq!(onsite, across);
        links.push(MajoranaWord::from_factors([gamma(i, 1), gamma(j, 3)]).1);
        links.push(MajoranaWord::from_factors([gamma(i, 2), gamma(l, 0)]).1);
    }
    for (i, link) in links.iter().enumerate() {
        // Each physical link is i times a signed two-Majorana word.
        assert_eq!(
            link.mul_word(link),
            (Phase::MinusOne, MajoranaWord::identity())
        );
        assert_eq!(link.adjoint_word(), (Phase::MinusOne, link.clone()));
        assert!(links[..i].iter().all(|earlier| link.commutes_with(earlier)));
    }
    println!(
        "PASS 1903.12334 §§4.1–4.2: {side}x{side} Wen plaquette torus, GSD 4; checkerboard transform and Majorana identities"
    );
}

fn check_half_braiding(n: u32, charge_site: u32, paths: [[u32; 2]; 2]) {
    // 2005.03236 Fig. 4e: positive stabilizers for the three/four-qubit model.
    let stabilizers: Vec<_> =
        std::iter::once(PauliWord::from_factors((0..n).map(|site| (site, Z))))
            .chain((0..n).map(|site| PauliWord::from_factors([(site, X), ((site + 1) % n, X)])))
            .collect();
    verify_stabilizers(n as usize, &stabilizers, 0);
    let charge = PauliWord::single(charge_site, Z);
    assert!(
        stabilizers
            .iter()
            .any(|(_, term)| !charge.commutes_with(term))
    );
    let ground =
        StabilizerTableau::from_generators(n as usize, &stabilizers).expect("Figure 4e tableau");
    let vacuum = StabilizerState::zero(ground.rank(), ground.n_logical());
    let (excited, _) = ground.decompose(&charge).apply(&vacuum);
    assert_ne!(excited, vacuum);
    for (index, path) in paths.into_iter().enumerate() {
        let (phase, word) = PauliWord::from_factors(path.map(|site| (site, X)));
        assert_eq!(phase, Phase::One);
        let (out, ground_phase) = ground.decompose(&word).apply(&vacuum);
        assert_eq!(out, vacuum);
        assert_eq!(ground_phase, Phase::One);
        let (out, charged_phase) = ground.decompose(&word).apply(&excited);
        assert_eq!(out, excited);
        assert_eq!(
            charged_phase,
            if index == 0 {
                Phase::MinusOne
            } else {
                Phase::One
            }
        );
    }
}

fn check_toric_half_braid_experiment() {
    // Indices are zero based. Use the explicit operator convention of Fig. 4e.
    check_half_braiding(3, 0, [[0, 2], [1, 2]]);
    check_half_braiding(4, 2, [[2, 3], [1, 3]]);

    // Fig. 6c: A₁†A₂ = Z₃X₃ (Z₂X₃Z₁) = Z₁Z₂Z₃.
    let a1_adjoint = PauliWord::from_factors([(2, Z), (2, X)]);
    let a2 = PauliWord::from_factors([(1, Z), (2, X), (0, Z)]);
    assert_eq!(
        multiply(a1_adjoint, a2),
        PauliWord::from_factors([(0, Z), (1, Z), (2, Z)]),
    );
    println!(
        "PASS 2005.03236 Figs. 4e and 6c: half-braiding phases (-1,+1) in both ideal circuits, fusion overlap +1"
    );
}

fn main() {
    check_toric_half_braid_experiment();
    for n in 2..=12 {
        check_ising(n);
        check_kitaev(n);
    }
    println!(
        "PASS 2108.08835 §§2.3,2.4: Ising GSD 1,2; Kitaev GSD 1,2; local symmetry/charge/string/edge relations, open n=2..12"
    );
    for side in [2, 4, 6] {
        check_wen_plaquette(side);
    }
    for side in 2..=4 {
        check_toric_code(2, side);
        check_toric_code(3, side);
    }
}
