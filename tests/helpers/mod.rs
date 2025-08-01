#[macro_export]
macro_rules! assert_stable_roundtrip {
    ($v: expr, $t: ty, $expected: expr) => {
        let bytes = facet_cbor::to_vec($v);
        assert_eq!(bytes, $expected, "{:02x?}", bytes);
        assert_eq!($v, &facet_cbor::from_slice::<$t>(&bytes).unwrap());
    };

    ($v: expr, $expected: expr) => {
        let bytes = facet_cbor::to_vec($v);
        assert_eq!(bytes, $expected, "{:02x?}", bytes);
        assert_eq!($v, &facet_cbor::from_slice(&bytes).unwrap());
    };
}
