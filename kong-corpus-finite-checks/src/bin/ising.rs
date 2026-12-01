//! Finite modular and fusion data for the Ising examples in the corpus.
use weyl_num::{Cyclotomic, Rational};
use weyl_topo::FusionData;

type Matrix = [[Cyclotomic; 3]; 3];

fn root(power: i64) -> Cyclotomic {
    Cyclotomic::root(16, power)
}

fn integer(value: i64) -> Cyclotomic {
    Cyclotomic::from_i64(16, value)
}

fn multiply(left: &Matrix, right: &Matrix) -> Matrix {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| (0..3).fold(integer(0), |sum, k| sum + &left[i][k] * &right[k][j]))
    })
}

fn diagonal(values: &[Cyclotomic; 3]) -> Matrix {
    std::array::from_fn(|i| {
        std::array::from_fn(|j| {
            if i == j {
                values[i].clone()
            } else {
                integer(0)
            }
        })
    })
}

fn main() {
    // Weyl order is vacuum, sigma, psi. The papers often reverse sigma and psi.
    let ising = FusionData::ising();
    assert_eq!(ising.names, vec!["1", "σ", "ψ"]);
    let half = Cyclotomic::from_rational(16, Rational::new_i64(1, 2).unwrap());
    let sqrt_two = root(2) + root(-2);
    let dimension = [integer(1), sqrt_two.clone(), integer(1)];

    assert_eq!(ising.product(1, 1), &[0, 2]);
    assert_eq!(ising.product(1, 2), &[1]);
    assert_eq!(ising.product(2, 2), &[0]);
    assert!((0..3).all(|a| ising.dual(a) == a));
    for a in 0..3 {
        for b in 0..3 {
            let product_dimension = ising
                .product(a, b)
                .iter()
                .fold(integer(0), |sum, &c| sum + &dimension[c]);
            assert_eq!(product_dimension, &dimension[a] * &dimension[b]);
        }
    }
    println!("1211.4644 PASS: Remark 4, sigma x sigma = 1 + epsilon");

    let r = |a, b, c| ising.r(a, b, c, 0, 0).expect("valid fusion channel");
    let sigma_twist = ((r(1, 1, 0) + r(1, 1, 2)) * &sqrt_two) * &half;
    let twists = [integer(1), sigma_twist, r(2, 2, 0)];
    assert_eq!(twists, [root(0), root(1), root(8)]);
    println!(
        "1705.01087 PASS: Section 2, Ising fusion, self-duals and twist phases of h=0,1/16,1/2"
    );

    let invertible: Vec<_> = (0..3)
        .filter(|&a| ising.product(a, ising.dual(a)) == [0])
        .collect();
    assert_eq!(invertible, [0, 2]);
    assert_eq!(ising.product(invertible[1], invertible[1]), &[0]);
    println!("1004.4725 PASS: Pic(1) for Ising has two elements with psi of order 2");

    // Positive spherical trace of the monodromy on every fusion channel.
    let s: Matrix = std::array::from_fn(|a| {
        std::array::from_fn(|b| {
            ising.product(a, b).iter().fold(integer(0), |sum, &c| {
                sum + (&r(a, b, c) * &r(b, a, c)) * &dimension[c]
            }) * &half
        })
    });
    let expected = [
        [integer(1), sqrt_two.clone(), integer(1)],
        [sqrt_two.clone(), integer(0), -&sqrt_two],
        [integer(1), -&sqrt_two, integer(1)],
    ]
    .map(|row| row.map(|entry| entry * &half));
    assert_eq!(s, expected);
    assert_eq!(r(1, 1, 0), root(-1));
    assert_eq!(r(1, 1, 2), root(3));
    assert_eq!(r(1, 2, 1), root(-4));
    assert_eq!(r(2, 1, 1), root(-4));
    let inverse_sqrt_two = &sqrt_two * &half;
    for (e, f, expected) in [
        (0, 0, inverse_sqrt_two.clone()),
        (0, 2, inverse_sqrt_two.clone()),
        (2, 0, inverse_sqrt_two.clone()),
        (2, 2, -&inverse_sqrt_two),
    ] {
        assert_eq!(ising.f(1, 1, 1, 1, (e, 0, 0), (f, 0, 0)), expected);
    }
    println!(
        "1903.12334 PASS: Example 2.4, Ising F^{}, R, twists and S",
        "σσσ_σ"
    );

    let full = diagonal(&[integer(1), integer(1), integer(1)]);
    let truncated = diagonal(&[integer(1), integer(0), integer(1)]);
    let t = diagonal(&twists);
    let t_adjoint = diagonal(&[root(0), root(-1), root(-8)]);
    // For equal left and right chiral models, the common framing factor cancels.
    assert_eq!(multiply(&multiply(&s, &full), &s), full);
    assert_eq!(multiply(&multiply(&t, &full), &t_adjoint), full);
    println!(
        "math/0609570 PASS: diagonal Ising vacuum partition function is invariant under S and T"
    );

    let image = multiply(&multiply(&s, &truncated), &s);
    assert_ne!(image, truncated);
    assert_eq!(image[1][1], integer(1));
    assert_eq!(multiply(&multiply(&t, &truncated), &t_adjoint), truncated);
    println!(
        "1912.01760 PASS: Examples 5.5 and 5.7, truncated Ising partition fails S, full diagonal is invariant"
    );
}
