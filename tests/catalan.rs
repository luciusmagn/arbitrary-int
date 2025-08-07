use arbitrary_int::BigInt;

#[test]
fn catalan_100() {
    let mut catalan = BigInt::from(1); // C_0 = 1

    for n in 1..=100 {
        catalan = catalan * (4 * n - 2) / (n + 1);
    }

    let expected = "896519947090131496687170070074100632420837521538745909320";
    assert_eq!(catalan.to_string(), expected);
}
