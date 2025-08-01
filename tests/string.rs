use facet_testhelpers::test;

#[macro_use]
mod helpers;

#[test]
fn test_string() {
    assert_stable_roundtrip!(
        &String::from("foobar"),
        String,
        b"\x66\x66\x6f\x6f\x62\x61\x72"
    );
}

#[test]
fn test_char() {
    assert_stable_roundtrip!(&'✅', b"\x63\xe2\x9c\x85");
}
