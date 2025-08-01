use facet_testhelpers::test;

#[macro_use]
mod helpers;

#[test]
fn test_tuple_string() {
    assert_stable_roundtrip!(&("un"), (&str), b"");
    assert_stable_roundtrip!(&("un", "deux", "trois"), b"");
}

#[test]
fn test_tuple_u32() {
    assert_stable_roundtrip!(&(1u32), b"");
    assert_stable_roundtrip!(&(1u32, 2u32, 3u32), b"");
}

#[test]
fn test_tuple_mixed() {
    assert_stable_roundtrip!(&("un", 2u32, 3u32), b"");
}
