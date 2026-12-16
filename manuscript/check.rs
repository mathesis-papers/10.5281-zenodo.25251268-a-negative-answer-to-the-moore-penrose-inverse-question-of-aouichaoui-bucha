// Exact finite checks for the scalar identities in Sections 1 and 3.
// All operations are integers; the stated grid fits in i128.
type Mat = [[i128; 2]; 2];
fn mul(a: Mat, b: Mat) -> Mat {
    let mut c = [[0; 2]; 2];
    for i in 0..2 { for j in 0..2 { for k in 0..2 { c[i][j] += a[i][k] * b[k][j]; } } }
    c
}
fn scale(a: Mat, s: i128) -> Mat { a.map(|row| row.map(|x| s * x)) }
fn choose(n: u32, k: u32) -> i128 { (1..=k).fold(1, |a, j| a * (n + 1 - j) as i128 / j as i128) }
fn main() {
    let mut grid = 0;
    let mut admissible = 0;
    for m in 1..=12u32 { for q in 1..=30i128 { for p in 0..=3*q {
        // t=p/q, H=q^(m-1) h_m(t).
        let h: i128 = (1..=m).map(|k| {
            let sign = if k % 2 == 1 { 1 } else { -1 };
            sign * choose(m, k) * p.pow(k - 1) * q.pow(m - k)
        }).sum();
        let pow = (q - p).pow(m);
        assert_eq!(p * h, q.pow(m) - pow);
        let feasible = h > 0 && pow >= 0;
        assert_eq!(feasible, if m % 2 == 1 { p <= q } else { p < 2*q });
        if feasible {
            admissible += 1;
            // b^2=pow/(qH); 1-m b^2 has numerator d.
            let d = q*h - (m as i128)*pow;
            assert_eq!(p*d, q.pow(m+1) - (q + (m as i128)*p)*pow);
            let metric = d > 0 || p == 0;
            if m % 2 == 1 { assert!(metric); }
            if p > 0 { assert_eq!(metric, (q + (m as i128)*p)*pow < q.pow(m+1)); }
            if m == 2 { assert_eq!(metric, 2*p < 3*q); assert_eq!(metric, q < 2*h); }
        }
        grid += 1;
    } } }
    let u = [[7, 0], [24, 0]];
    let ut = [[7, 24], [0, 0]];
    let term = mul(mul(ut, ut), u);
    let v: Mat = std::array::from_fn(|i| std::array::from_fn(|j| 50*ut[i][j]-term[i][j]));
    assert_eq!(v, [[-4025,1200],[0,0]]);
    assert_eq!(mul(v,u), [[625,0],[0,0]]);
    assert_eq!(mul(u,v), [[-28175,8400],[-96600,28800]]);
    assert_eq!(mul(mul(u,v),u), scale(u,625));
    assert_eq!(mul(mul(v,u),v), scale(v,625));
    let t1 = mul(ut,u);
    let t2 = mul(mul(ut,ut),mul(u,u));
    let beta: Mat = std::array::from_fn(|i| std::array::from_fn(|j| (if i==j {625} else {0})-50*t1[i][j]+t2[i][j]));
    assert_eq!(beta, [[0,0],[0,625]]);
    assert_eq!(mul(u,beta), [[0,0],[0,0]]);
    println!("Exact integer arithmetic: m=1..12, q=1..30, p=0..3q, t=p/q.");
    println!("{grid} parameter triples checked; {admissible} satisfy the rank-one m-partial-isometry conditions.");
    println!("Binomial identity, allowable trace ranges, cutoff identity, odd-m positivity, and m=2 endpoints: PASS.");
    println!("The rational witness a=7/5, b=24/5 satisfies the defining and generalized-inverse equations: PASS.");
    println!("For this witness symmetry requires 336p=-3864q for positive squared axis lengths, which is impossible.");
    println!("These finite checks support the scalar calculations; the all-parameter statements have written proofs in the note.");
}
