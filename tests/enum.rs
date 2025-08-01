use facet::Facet;
use facet_testhelpers::test;

#[macro_use]
mod helpers;

#[test]
fn test_enum_unit() {
    #[derive(Facet, PartialEq, Debug)]
    #[repr(u8)]
    enum TestEnum {
        Unit,
    }

    assert_stable_roundtrip!(&TestEnum::Unit, b"\x64\x55\x6e\x69\x74");
}

#[test]
fn test_enum_tuple() {
    #[derive(Facet, PartialEq, Debug)]
    #[repr(u8)]
    enum TestEnum {
        Tuple(u32),
    }

    assert_stable_roundtrip!(
        &TestEnum::Tuple(42),
        b"\xa1\x65\x54\x75\x70\x6c\x65\x18\x2a"
    );
}

#[test]
fn test_enum_tuple_struct() {
    #[derive(Facet, PartialEq, Debug)]
    struct TestStruct {
        value: u32,
    }

    #[derive(Facet, PartialEq, Debug)]
    #[repr(u8)]
    enum TestEnum {
        Tuple(TestStruct),
    }

    assert_stable_roundtrip!(
        &TestEnum::Tuple(TestStruct { value: 42 }),
        b"\xa1\x65\x54\x75\x70\x6c\x65\xa1\x65\x76\x61\x6c\x75\x65\x18\x2a"
    );
}

#[test]
fn test_enum_struct() {
    #[derive(Facet, PartialEq, Debug)]
    #[repr(u8)]
    enum TestEnum {
        Struct { value: u32 },
    }

    assert_stable_roundtrip!(
        &TestEnum::Struct { value: 42 },
        b"\xa1\x66\x53\x74\x72\x75\x63\x74\xa1\x65\x76\x61\x6c\x75\x65\x18\x2a"
    );
}
