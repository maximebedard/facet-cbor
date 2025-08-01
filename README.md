# facet-cbor

Unofficial [facet](https://github.com/facet-rs/facet) implementation for the [CBOR](https://www.rfc-editor.org/rfc/rfc8949.html) data format.

```rs
use facet::Facet;
use facet_cbor::to_vec;

#[derive(Facet)]
struct MyStruct {
    field1: u32,
    field2: String,
}

let value = MyStruct {
    field1: 42,
    field2: "hello".to_string(),
};

let bytes = to_vec(&value).unwrap();

println!("Serialized CBOR: {:?}", bytes);

let value = from_slice::<MyStruct>(bytes).unwrap();
```

## License

Licensed under either of:

- Apache License, Version 2.0 ([LICENSE-APACHE](https://github.com/facet-rs/facet/blob/main/LICENSE-APACHE) or <http://www.apache.org/licenses/LICENSE-2.0>)
- MIT license ([LICENSE-MIT](https://github.com/facet-rs/facet/blob/main/LICENSE-MIT) or <http://opensource.org/licenses/MIT>)

at your option.
