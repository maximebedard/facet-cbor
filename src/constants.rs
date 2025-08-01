#![allow(missing_docs)]
/// CBOR type tags
/// As defined in the CBOR specification: <https://www.rfc-editor.org/rfc/rfc8949.html>

pub const CBOR_UINT_MIN: u8 = 0x00;
pub const CBOR_UINT_MAX: u8 = 0x17;
pub const CBOR_UINT8: u8 = 0x18;
pub const CBOR_UINT16: u8 = 0x19;
pub const CBOR_UINT32: u8 = 0x1a;
pub const CBOR_UINT64: u8 = 0x1b;

pub const CBOR_NINT_MIN: u8 = 0x20;
pub const CBOR_NINT_MAX: u8 = 0x37;
pub const CBOR_NINT8: u8 = 0x38;
pub const CBOR_NINT16: u8 = 0x39;
pub const CBOR_NINT32: u8 = 0x3a;
pub const CBOR_NINT64: u8 = 0x3b;

pub const CBOR_FALSE: u8 = 0xf4;
pub const CBOR_TRUE: u8 = 0xf5;

pub const CBOR_NIL: u8 = 0xf6;
pub const CBOR_UNDEFINED: u8 = 0xf7;

pub const CBOR_ARRAY_MIN: u8 = 0x80;
pub const CBOR_ARRAY_MAX: u8 = 0x97;
pub const CBOR_ARRAY8: u8 = 0x98;
pub const CBOR_ARRAY16: u8 = 0x99;
pub const CBOR_ARRAY32: u8 = 0x9a;
pub const CBOR_ARRAY64: u8 = 0x9b;

pub const CBOR_MAP_MIN: u8 = 0xa0;
pub const CBOR_MAP_MAX: u8 = 0xb7;
pub const CBOR_MAP8: u8 = 0xb8;
pub const CBOR_MAP16: u8 = 0xb9;
pub const CBOR_MAP32: u8 = 0xba;
pub const CBOR_MAP64: u8 = 0xbb;

pub const CBOR_STRING_MIN: u8 = 0x60;
pub const CBOR_STRING_MAX: u8 = 0x77;
pub const CBOR_STRING8: u8 = 0x78;
pub const CBOR_STRING16: u8 = 0x79;
pub const CBOR_STRING32: u8 = 0x7a;
pub const CBOR_STRING64: u8 = 0x7b;

pub const CBOR_BYTES_MIN: u8 = 0x40;
pub const CBOR_BYTES_MAX: u8 = 0x57;
pub const CBOR_BYTES8: u8 = 0x58;
pub const CBOR_BYTES16: u8 = 0x59;
pub const CBOR_BYTES32: u8 = 0x5a;
pub const CBOR_BYTES64: u8 = 0x5b;

pub const CBOR_FLOAT16: u8 = 0xf9;
pub const CBOR_FLOAT32: u8 = 0xfa;
pub const CBOR_FLOAT64: u8 = 0xfb;

pub const CBOR_MAJOR_UNSIGNED_INTEGER: u8 = 0x00;
pub const CBOR_MAJOR_NEGATIVE_INTEGER: u8 = 0x01;
pub const CBOR_MAJOR_BYTES: u8 = 0x02;
pub const CBOR_MAJOR_STRING: u8 = 0x03;
pub const CBOR_MAJOR_ARRAY: u8 = 0x04;
pub const CBOR_MAJOR_MAP: u8 = 0x05;
pub const CBOR_MAJOR_TAG: u8 = 0x06;
pub const CBOR_MAJOR_FLOAT: u8 = 0x07;

pub const CBOR_EOF: u8 = 0xff;
