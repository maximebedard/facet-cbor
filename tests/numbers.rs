use facet_testhelpers::test;

#[macro_use]
mod helpers;

#[test]
fn test_floats() {
    assert_stable_roundtrip!(&42.42f32, b"\xfa\x42\x29\xae\x14");
    assert_stable_roundtrip!(&4242.42f32, b"\xfa\x45\x84\x93\x5c");
    assert_stable_roundtrip!(&f32::INFINITY, b"\xf9\x7c\x00");
    assert_stable_roundtrip!(&f32::NEG_INFINITY, b"\xf9\xfc\x00");
    // assert_stable_roundtrip!(&f32::NAN, b"\xf9\x7e\x00");

    assert_stable_roundtrip!(&42.42f64, b"\xfb\x40\x45\x35\xc2\x8f\x5c\x28\xf6");
    assert_stable_roundtrip!(&4242.42f64, b"\xfb\x40\xb0\x92\x6b\x85\x1e\xb8\x52");
    assert_stable_roundtrip!(&f64::INFINITY, b"\xf9\x7c\x00");
    assert_stable_roundtrip!(&f64::NEG_INFINITY, b"\xf9\xfc\x00");
    // assert_stable_roundtrip!(&f64::NAN, b"\xf9\x7e\x00");
}

#[test]
fn test_unsigned_integers() {
    assert_stable_roundtrip!(&u8::MIN, b"\x00");
    assert_stable_roundtrip!(&u8::MAX, b"\x18\xff");
    assert_stable_roundtrip!(&0xaau8, b"\x18\xAA");

    assert_stable_roundtrip!(&u16::MIN, b"\x00");
    assert_stable_roundtrip!(&u16::MAX, b"\x19\xff\xff");
    assert_stable_roundtrip!(&0xaabbu16, b"\x19\xaa\xbb");

    assert_stable_roundtrip!(&u32::MIN, b"\x00");
    assert_stable_roundtrip!(&u32::MAX, b"\x1a\xff\xff\xff\xff");
    assert_stable_roundtrip!(&0xaabbccddu32, b"\x1a\xaa\xbb\xcc\xdd");

    assert_stable_roundtrip!(&u64::MIN, b"\x00");
    assert_stable_roundtrip!(&u64::MAX, b"\x1b\xff\xff\xff\xff\xff\xff\xff\xff");
    assert_stable_roundtrip!(
        &0xaabbccdd_aabbccddu64,
        b"\x1b\xaa\xbb\xcc\xdd\xaa\xbb\xcc\xdd"
    );
}

#[test]
fn test_signed_integers() {
    assert_stable_roundtrip!(&i8::MIN, b"\x38\x7f");
    assert_eq!(0, facet_cbor::from_slice::<i8>(b"\x00").unwrap());

    assert_stable_roundtrip!(&i16::MIN, b"\x39\x7f\xff");
    assert_eq!(0, facet_cbor::from_slice::<i16>(b"\x00").unwrap());

    assert_stable_roundtrip!(&i32::MIN, b"\x3a\x7f\xff\xff\xff");
    assert_eq!(0, facet_cbor::from_slice::<i32>(b"\x00").unwrap());

    assert_stable_roundtrip!(&i64::MIN, b"\x3b\x7f\xff\xff\xff\xff\xff\xff\xff");
    assert_eq!(0, facet_cbor::from_slice::<i64>(b"\x00").unwrap());
}
