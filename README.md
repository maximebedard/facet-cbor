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

let my_instance = MyStruct {
    field1: 42,
    field2: "hello".to_string(),
};

// Serialize to CBOR bytes
let bytes = to_vec(&my_instance);

println!("Serialized CBOR: {:?}", bytes);
// Output: Serialized CBOR: [130, 166, 102, 105, 101, 108, 100, 49, 42, 166, 102, 105, 101, 108, 100, 50, 165, 104, 101, 108, 108, 111]

// Deserialization would use from_bytes (not shown here)
```
