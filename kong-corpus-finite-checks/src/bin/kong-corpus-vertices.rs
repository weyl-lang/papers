use weyl_num::Rational as Q;

type Vector = Vec<Q>;

fn integer(value: i64) -> Q {
    Q::from_i64(value)
}

fn basis(dimension: usize, index: usize) -> Vector {
    let mut vector = vec![Q::zero(); dimension];
    vector[index] = Q::one();
    vector
}

fn add_scaled(target: &mut [Q], source: &[Q], scalar: &Q) {
    for (dst, src) in target.iter_mut().zip(source) {
        *dst = dst.clone() + src.clone() * scalar.clone();
    }
}

fn tensor(left: &[Q], right: &[Q]) -> Vector {
    left.iter()
        .flat_map(|a| right.iter().map(move |b| a.clone() * b.clone()))
        .collect()
}

fn rank(mut rows: Vec<Vector>, columns: usize) -> usize {
    let mut pivot_row = 0;
    for column in 0..columns {
        let Some(next) = (pivot_row..rows.len()).find(|&i| !rows[i][column].is_zero()) else {
            continue;
        };
        rows.swap(pivot_row, next);
        let pivot = rows[pivot_row].clone();
        let denominator = pivot[column].clone();
        for row in &mut rows[pivot_row + 1..] {
            let factor = -(row[column].clone() / denominator.clone());
            add_scaled(row, &pivot, &factor);
        }
        pivot_row += 1;
    }
    pivot_row
}

struct Algebra {
    product: Vec<Vec<Option<usize>>>,
    unit: Vector,
}

impl Algebra {
    fn new(
        dimension: usize,
        unit_support: &[usize],
        product: impl Fn(usize, usize) -> Option<usize>,
    ) -> Self {
        let table = (0..dimension)
            .map(|i| (0..dimension).map(|j| product(i, j)).collect())
            .collect();
        let mut unit = vec![Q::zero(); dimension];
        for &i in unit_support {
            unit[i] = Q::one();
        }
        Self {
            product: table,
            unit,
        }
    }

    fn dimension(&self) -> usize {
        self.unit.len()
    }

    fn basis(&self, i: usize) -> Vector {
        basis(self.dimension(), i)
    }

    fn multiply(&self, left: &[Q], right: &[Q]) -> Vector {
        assert_eq!(left.len(), self.dimension());
        assert_eq!(right.len(), self.dimension());
        let mut result = vec![Q::zero(); self.dimension()];
        for (i, a) in left.iter().enumerate().filter(|(_, a)| !a.is_zero()) {
            for (j, b) in right.iter().enumerate().filter(|(_, b)| !b.is_zero()) {
                if let Some(k) = self.product[i][j] {
                    result[k] = result[k].clone() + a.clone() * b.clone();
                }
            }
        }
        result
    }

    fn commutator(&self, a: &[Q], b: &[Q]) -> Vector {
        let mut result = self.multiply(a, b);
        add_scaled(&mut result, &self.multiply(b, a), &integer(-1));
        result
    }

    fn center_dimension(&self) -> usize {
        let n = self.dimension();
        let rows: Vec<Vector> = (0..n)
            .flat_map(|b| {
                let by_input: Vec<_> = (0..n)
                    .map(|a| self.commutator(&self.basis(a), &self.basis(b)))
                    .collect();
                (0..n).map(move |j| by_input.iter().map(|column| column[j].clone()).collect())
            })
            .collect();
        n - rank(rows, n)
    }
}

fn matrices(size: usize, extra_scalar: bool) -> Algebra {
    let square = size * size;
    let mut unit_support: Vec<_> = (0..size).map(|i| i * size + i).collect();
    if extra_scalar {
        unit_support.push(square);
    }
    Algebra::new(square + usize::from(extra_scalar), &unit_support, |a, b| {
        if a == square || b == square {
            return (a == b).then_some(square);
        }
        let (i, j) = (a / size, a % size);
        let (k, l) = (b / size, b % size);
        (j == k).then_some(i * size + l)
    })
}

fn transpose(value: &[Q], size: usize) -> Vector {
    (0..size * size)
        .map(|index| value[(index % size) * size + index / size].clone())
        .collect()
}

fn open_string() {
    let a = matrices(2, false);
    let y = |u: &[Q], v: &[Q]| a.multiply(u, v);
    for i in 0..4 {
        let u = a.basis(i);
        assert_eq!(y(&a.unit, &u), u);
        assert_eq!(y(&u, &a.unit), u);
        for j in 0..4 {
            let v = a.basis(j);
            let opposite = transpose(&y(&transpose(&u, 2), &transpose(&v, 2)), 2);
            assert_eq!(opposite, y(&v, &u));
            for k in 0..4 {
                let w = a.basis(k);
                assert_eq!(y(&u, &y(&v, &w)), y(&y(&u, &v), &w));
            }
        }
    }
    assert_eq!(y(&a.basis(1), &a.basis(2)), a.basis(0));
    assert_eq!(y(&a.basis(2), &a.basis(1)), a.basis(3));
    println!(
        "PASS math/0308248 open-string: 8 units, 64 associativity triples, 16 opposite products; E01 E10 = E00 and E10 E01 = E11"
    );
}

fn full_field() {
    let a = Algebra::new(3, &[0], |x, y| Some((x + y) % 3));
    let correlation = |indices: &[usize]| {
        indices
            .iter()
            .fold(a.unit.clone(), |value, &i| a.multiply(&value, &a.basis(i)))
    };
    let (mut sewings, mut swaps, mut insertions) = (0, 0, 0);
    for arity in 1..=5 {
        for word in 0..3_usize.pow(arity) {
            let indices: Vec<_> = (0..arity).map(|i| (word / 3_usize.pow(i)) % 3).collect();
            let value = correlation(&indices);
            assert_eq!(value, a.basis(indices.iter().sum::<usize>() % 3));
            assert_eq!(correlation(&[indices.as_slice(), &[0]].concat()), value);
            insertions += 1;
            for i in 0..indices.len() - 1 {
                let mut switched = indices.clone();
                switched.swap(i, i + 1);
                assert_eq!(correlation(&switched), value);
                swaps += 1;
            }
            for cuts in 0..(1 << (indices.len() - 1)) {
                let mut start = 0;
                let mut combined = a.unit.clone();
                for end in 1..=indices.len() {
                    if end == indices.len() || (cuts & (1 << (end - 1))) != 0 {
                        combined = a.multiply(&combined, &correlation(&indices[start..end]));
                        start = end;
                    }
                }
                assert_eq!(combined, value);
                sewings += 1;
            }
        }
    }
    assert_eq!((sewings, swaps, insertions), (4665, 1278, 363));
    println!(
        "PASS math/0511328 full-field: {sewings} finite sewings, {swaps} adjacent transpositions, {insertions} vacuum insertions over Q[C3]"
    );
}

fn pairing_value(functional: &[Q], value: &[Q]) -> Q {
    functional
        .iter()
        .zip(value)
        .fold(Q::zero(), |sum, (x, y)| sum + x.clone() * y.clone())
}

fn full_field_frobenius() {
    let a = Algebra::new(2, &[0], |i, j| (i + j < 2).then_some(i + j));
    let counit = vec![integer(2), integer(3)];
    let pairing = |u: &[Q], v: &[Q]| pairing_value(&counit, &a.multiply(u, v));
    let gram: Vec<Vector> = (0..2)
        .map(|i| (0..2).map(|j| pairing(&a.basis(i), &a.basis(j))).collect())
        .collect();
    let det = gram[0][0].clone() * gram[1][1].clone() - gram[0][1].clone() * gram[1][0].clone();
    assert_eq!(det, integer(-9));
    let inverse = [
        gram[1][1].clone() / det.clone(),
        -gram[0][1].clone() / det.clone(),
        -gram[1][0].clone() / det.clone(),
        gram[0][0].clone() / det,
    ];
    for i in 0..2 {
        for j in 0..2 {
            let dot = (0..2).fold(Q::zero(), |sum, k| {
                sum + gram[i][k].clone() * inverse[k * 2 + j].clone()
            });
            assert_eq!(dot, integer(i64::from(i == j)));
        }
    }
    let delta = |u: &[Q]| {
        let mut result = vec![Q::zero(); 4];
        for i in 0..2 {
            for j in 0..2 {
                let term = tensor(&a.multiply(u, &a.basis(i)), &a.basis(j));
                add_scaled(&mut result, &term, &inverse[2 * i + j]);
            }
        }
        result
    };
    for i in 0..2 {
        let u = a.basis(i);
        let du = delta(&u);
        let mut counit_left = vec![Q::zero(); 2];
        let mut counit_right = counit_left.clone();
        let mut coassociate_left = vec![Q::zero(); 8];
        let mut coassociate_right = coassociate_left.clone();
        for p in 0..2 {
            for q in 0..2 {
                let coefficient = &du[2 * p + q];
                let bp = a.basis(p);
                let bq = a.basis(q);
                assert_eq!(coefficient, &du[2 * q + p]);
                add_scaled(
                    &mut counit_left,
                    &bq,
                    &(coefficient.clone() * counit[p].clone()),
                );
                add_scaled(
                    &mut counit_right,
                    &bp,
                    &(coefficient.clone() * counit[q].clone()),
                );
                add_scaled(
                    &mut coassociate_left,
                    &tensor(&delta(&bp), &bq),
                    coefficient,
                );
                add_scaled(
                    &mut coassociate_right,
                    &tensor(&bp, &delta(&bq)),
                    coefficient,
                );
            }
        }
        assert_eq!(counit_left, u);
        assert_eq!(counit_right, u);
        assert_eq!(coassociate_left, coassociate_right);
        for j in 0..2 {
            let v = a.basis(j);
            let dv = delta(&v);
            let product = a.multiply(&u, &v);
            assert_eq!(product, a.multiply(&v, &u));
            let mut frobenius_left = vec![Q::zero(); 4];
            let mut frobenius_right = frobenius_left.clone();
            for (p, q) in (0..2).flat_map(|p| (0..2).map(move |q| (p, q))) {
                let bp = a.basis(p);
                let bq = a.basis(q);
                let left = tensor(&a.multiply(&u, &bp), &bq);
                let right = tensor(&bp, &a.multiply(&bq, &v));
                add_scaled(&mut frobenius_left, &left, &dv[2 * p + q]);
                add_scaled(&mut frobenius_right, &right, &du[2 * p + q]);
            }
            for k in 0..2 {
                let w = a.basis(k);
                assert_eq!(pairing(&product, &w), pairing(&u, &a.multiply(&v, &w)));
            }
            let dproduct = delta(&product);
            assert_eq!(frobenius_left, dproduct);
            assert_eq!(frobenius_right, dproduct);
        }
    }
    assert_eq!(inverse[3], Q::new_i64(-2, 9).unwrap());
    println!(
        "PASS math/0603065 Frobenius: Gram det=-9, inverse[1,1]=-2/9; pairing invariance, coassociativity, both counits, both Frobenius equalities"
    );
}

fn open_closed() {
    let a = matrices(2, true);
    let c = Algebra::new(2, &[0, 1], |i, j| (i == j).then_some(i));
    let central = [
        vec![Q::one(), Q::zero(), Q::zero(), Q::one(), Q::zero()],
        a.basis(4),
    ];
    let inclusion = |value: &[Q]| {
        let mut result = vec![Q::zero(); 5];
        for (i, scalar) in value.iter().enumerate() {
            add_scaled(&mut result, &central[i], scalar);
        }
        result
    };
    let action = |closed: &[Q], open: &[Q]| a.multiply(&inclusion(closed), open);
    assert_eq!(inclusion(&c.unit), a.unit);
    assert_eq!(a.center_dimension(), 2);
    assert_eq!(rank(central.to_vec(), 5), 2);
    assert_ne!(a.commutator(&a.basis(1), &a.basis(2)), vec![Q::zero(); 5]);
    for i in 0..2 {
        let u = c.basis(i);
        for j in 0..2 {
            let v = c.basis(j);
            let uv = c.multiply(&u, &v);
            assert_eq!(inclusion(&uv), a.multiply(&central[i], &central[j]));
            for k in 0..5 {
                let x = a.basis(k);
                assert_eq!(action(&uv, &x), action(&u, &action(&v, &x)));
            }
        }
        for j in 0..5 {
            let x = a.basis(j);
            assert_eq!(action(&c.unit, &x), x);
            assert_eq!(action(&u, &x), a.multiply(&x, &central[i]));
            for k in 0..5 {
                let y = a.basis(k);
                assert_eq!(
                    action(&u, &a.multiply(&x, &y)),
                    a.multiply(&action(&u, &x), &y)
                );
            }
        }
    }
    println!(
        "PASS math/0610293 open-closed: center dimension 2 of A=M2(Q) x Q; unital central embedding, 4 product pairs, 10 centrality pairs and 70 mixed associativity checks"
    );
}

fn cardy_geometry() {
    for n in [2, 3] {
        let a = matrices(n, false);
        let dimension = n * n;
        let trace = |value: &[Q]| (0..n).fold(Q::zero(), |sum, i| sum + value[i * n + i].clone());
        assert_eq!(a.center_dimension(), 1);
        assert_eq!(trace(&a.unit), integer(n as i64));
        let mut balanced_relations = Vec::new();
        for i in 0..n {
            for j in 0..n {
                let e_ij = a.basis(i * n + j);
                let mut cardy = vec![Q::zero(); dimension];
                let mut multiply_delta = vec![Q::zero(); dimension];
                for k in 0..n {
                    let left = a.basis(i * n + k);
                    let right = a.basis(k * n + j);
                    add_scaled(&mut multiply_delta, &a.multiply(&left, &right), &Q::one());
                    add_scaled(&mut cardy, &a.multiply(&right, &left), &Q::one());
                    for l in 0..n {
                        let e_kl = a.basis(k * n + l);
                        let trace_product = trace(&a.multiply(&e_ij, &e_kl));
                        assert_eq!(trace_product, integer(i64::from(j == k && i == l)));

                        // e_i^T E_jk tensor e_l minus e_i^T tensor E_jk e_l.
                        let mut relation = vec![Q::zero(); dimension];
                        if i == j {
                            relation[k * n + l] = Q::one();
                        }
                        if k == l {
                            relation[i * n + j] = relation[i * n + j].clone() - Q::one();
                        }
                        assert!(trace(&relation).is_zero());
                        balanced_relations.push(relation);
                    }
                }
                assert_eq!(cardy, tensor(&[trace(&e_ij)], &a.unit));
                assert_eq!(multiply_delta, tensor(&[integer(n as i64)], &e_ij));
            }
        }
        let relation_rank = rank(balanced_relations, dimension);
        assert_eq!(relation_rank, dimension - 1);
        // x tensor y^T maps to the outer product xy^T in M_n.
        let outer_products: Vec<_> = (0..n)
            .flat_map(|i| (0..n).map(move |j| tensor(&basis(n, i), &basis(n, j))))
            .collect();
        assert_eq!(rank(outer_products, dimension), dimension);
        println!(
            "PASS 1107.3649 Cardy geometry: n={n}; center and balanced quotient each dimension 1; full outer-product rank {dimension}; trace pairing, Cardy and separability on {dimension} matrix units"
        );
    }
}

fn main() {
    open_string();
    full_field();
    full_field_frobenius();
    open_closed();
    cardy_geometry();
}
