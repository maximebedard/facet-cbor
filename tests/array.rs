use facet_testhelpers::test;

#[macro_use]
mod helpers;

#[test]
fn test_array() {
    assert_stable_roundtrip!(&vec![1i32, 2, 3], Vec<i32>, b"\x83\x01\x02\x03");
}

#[test]
fn test_array_empty() {
    assert_stable_roundtrip!(&Vec::<i32>::new(), Vec<i32>, b"\xf6");
}

#[test]
fn test_array_nested() {
    assert_stable_roundtrip!(
        &vec![vec![1i32, 2, 3], vec![4, 5, 6, 7, 8]],
        Vec<Vec<i32>>,
        b"\x82\x83\x01\x02\x03\x85\x04\x05\x06\x07\x08"
    );
}

#[test]
fn test_bytes() {
    assert_stable_roundtrip!(
        &b"hello world".to_vec(),
        Vec<u8>,
        b"\x4b\x68\x65\x6c\x6c\x6f\x20\x77\x6f\x72\x6c\x64"
    );
}
