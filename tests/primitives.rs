use facet_testhelpers::test;

#[macro_use]
mod helpers;

#[test]
fn test_unit() {
    assert_stable_roundtrip!(&(), b"\xf6");
}

#[test]
fn test_boolean() {
    assert_stable_roundtrip!(&true, b"\xf5");
    assert_stable_roundtrip!(&false, b"\xf4");
}

#[test]
fn test_option() {
    assert_stable_roundtrip!(&Some(42u32), b"\x18\x2a");
    assert_stable_roundtrip!(&None::<u32>, b"\xf6");
}
