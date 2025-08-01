use facet::Facet;
use facet_testhelpers::test;

#[macro_use]
mod helpers;

#[test]
fn test_empty_struct() {
    #[derive(Facet, PartialEq, Debug)]
    struct TestStruct {}
    assert_stable_roundtrip!(&TestStruct {}, b"\xa0");
}

#[test]
fn test_struct() {
    #[derive(Facet, PartialEq, Debug)]
    struct TestStruct {
        a: u32,
        b: String,
        c: bool,
    }

    let value = TestStruct {
        a: 42,
        b: "hello".to_string(),
        c: true,
    };
    assert_stable_roundtrip!(
        &value,
        b"\xa3\x61\x61\x18\x2a\x61\x62\x65\x68\x65\x6c\x6c\x6f\x61\x63\xf5"
    );
}

#[test]
fn test_nested_struct() {
    #[derive(Facet, PartialEq, Debug)]
    struct TestNestedStruct {
        inner: TestStruct,
        d: Option<i32>,
        e: Vec<u8>,
    }

    #[derive(Facet, PartialEq, Debug)]
    struct TestStruct {
        a: u32,
        b: String,
        c: bool,
    }

    let value = TestStruct {
        a: 42,
        b: "hello".to_string(),
        c: true,
    };
    assert_stable_roundtrip!(
        &value,
        b"\xa3\x61\x61\x18\x2a\x61\x62\x65\x68\x65\x6c\x6c\x6f\x61\x63\xf5"
    );
}
