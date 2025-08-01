use crate::constants::*;
use facet_core::Facet;
use facet_reflect::Peek;
use facet_serialize::{Serializer, serialize_iterative};
use log::trace;
use std::io::{self, Write};

/// Serializes any Facet type to CBOR bytes
pub fn to_vec<'facet, T>(value: &T) -> Vec<u8>
where
    T: Facet<'facet> + ?Sized,
{
    let mut buffer = Vec::new();
    let peek = Peek::new(value);
    let mut serializer = CborSerializer {
        writer: &mut buffer,
        needs_eof: false,
    };
    serialize_iterative(peek, &mut serializer).unwrap(); // Use the iterative serializer
    buffer
}

// Define the CBORSerializer struct
struct CborSerializer<'w, W: Write> {
    writer: &'w mut W,
    needs_eof: bool,
}

// Implement the Serializer trait for CBORSerializer
impl<W: Write> Serializer for CborSerializer<'_, W> {
    type Error = io::Error;

    fn serialize_u8(&mut self, value: u8) -> Result<(), Self::Error> {
        trace!("Serializing u8: {value}");
        write_u8(self.writer, 0, value)
    }

    fn serialize_u16(&mut self, value: u16) -> Result<(), Self::Error> {
        trace!("Serializing u16: {value}");
        write_u16(self.writer, 0, value)
    }

    fn serialize_u32(&mut self, value: u32) -> Result<(), Self::Error> {
        trace!("Serializing u32: {value}");
        write_u32(self.writer, 0, value)
    }

    fn serialize_u64(&mut self, value: u64) -> Result<(), Self::Error> {
        trace!("Serializing u64: {value}");
        write_u64(self.writer, CBOR_MAJOR_UNSIGNED_INTEGER, value)
    }

    fn serialize_u128(&mut self, value: u128) -> Result<(), Self::Error> {
        trace!("Serializing u128: {value}");
        write_u128(self.writer, CBOR_MAJOR_UNSIGNED_INTEGER, value)
    }

    fn serialize_usize(&mut self, value: usize) -> Result<(), Self::Error> {
        trace!("Serializing usize: {value}");
        write_u64(
            self.writer,
            CBOR_MAJOR_UNSIGNED_INTEGER,
            value.try_into().unwrap(),
        ) // Assuming usize fits in u64
    }

    fn serialize_i8(&mut self, value: i8) -> Result<(), Self::Error> {
        trace!("Serializing i8: {value}");
        write_i8(self.writer, value)
    }

    fn serialize_i16(&mut self, value: i16) -> Result<(), Self::Error> {
        trace!("Serializing i16: {value}");
        write_i16(self.writer, value)
    }

    fn serialize_i32(&mut self, value: i32) -> Result<(), Self::Error> {
        trace!("Serializing i32: {value}");
        write_i32(self.writer, value)
    }

    fn serialize_i64(&mut self, value: i64) -> Result<(), Self::Error> {
        trace!("Serializing i64: {value}");
        write_i64(self.writer, value)
    }

    fn serialize_i128(&mut self, value: i128) -> Result<(), Self::Error> {
        trace!("Serializing i128: {value}");
        write_i128(self.writer, value)
    }

    fn serialize_isize(&mut self, value: isize) -> Result<(), Self::Error> {
        trace!("Serializing isize: {value}");
        write_i64(self.writer, value.try_into().unwrap()) // Assuming isize fits in i64
    }

    fn serialize_f32(&mut self, value: f32) -> Result<(), Self::Error> {
        trace!("Serializing f32: {value}");
        write_f32(self.writer, value)
    }

    fn serialize_f64(&mut self, value: f64) -> Result<(), Self::Error> {
        trace!("Serializing f64: {value}");
        write_f64(self.writer, value)
    }

    fn serialize_bool(&mut self, value: bool) -> Result<(), Self::Error> {
        trace!("Serializing bool: {value}");
        if value {
            self.writer.write_all(&[CBOR_TRUE])
        } else {
            self.writer.write_all(&[CBOR_FALSE])
        }
    }

    // Characters are often serialized as strings in CBOR
    fn serialize_char(&mut self, value: char) -> Result<(), Self::Error> {
        trace!("Serializing char: {value}");
        let mut buf = [0; 4];
        write_str(self.writer, value.encode_utf8(&mut buf))
    }

    fn serialize_str(&mut self, value: &str) -> Result<(), Self::Error> {
        trace!("Serializing str: {value}");
        write_str(self.writer, value)
    }

    fn serialize_bytes(&mut self, value: &[u8]) -> Result<(), Self::Error> {
        trace!("Serializing bytes, len: {}", value.len());
        write_u64(
            self.writer,
            CBOR_MAJOR_BYTES,
            value.len().try_into().unwrap(),
        )?;
        self.writer.write_all(value)
    }

    fn serialize_none(&mut self) -> Result<(), Self::Error> {
        trace!("Serializing none");
        write_nil(self.writer)
    }

    fn serialize_unit(&mut self) -> Result<(), Self::Error> {
        trace!("Serializing unit");
        write_nil(self.writer) // Represent unit as nil
    }

    fn serialize_unit_variant(
        &mut self,
        _variant_index: usize,
        variant_name: &'static str,
    ) -> Result<(), Self::Error> {
        trace!("Serializing unit variant: {variant_name}");
        write_str(self.writer, variant_name)
    }

    fn start_object(&mut self, len: Option<usize>) -> Result<(), Self::Error> {
        trace!("Starting object, len: {len:?}");
        if let Some(l) = len {
            write_u64(self.writer, CBOR_MAJOR_MAP, l.try_into().unwrap())
        } else {
            Err(io::Error::other("CBOR requires map length upfront"))
        }
    }

    fn end_object(&mut self) -> Result<(), Self::Error> {
        trace!("Ending object");
        // No explicit end marker needed for fixed-length maps in CBOR
        Ok(())
    }

    fn start_array(&mut self, len: Option<usize>) -> Result<(), Self::Error> {
        trace!("Starting array, len: {len:?}");
        self.needs_eof = false;
        if let Some(l) = len {
            if l == 0 {
                // In facet's reflection system, unit types `()` are represented as tuples with 0 elements,
                // which results in empty arrays being serialized. For CBOR compatibility with
                // serde_cbor, we serialize empty arrays as nil to match how serde treats unit types.
                // This ensures consistent behavior between facet-cbor and rmp_serde.
                write_nil(self.writer)
            } else {
                write_u64(self.writer, CBOR_MAJOR_ARRAY, l.try_into().unwrap())
            }
        } else {
            self.needs_eof = true;
            self.writer.write_all(&[CBOR_MAJOR_ARRAY << 5 | 31])
        }
    }

    fn end_array(&mut self) -> Result<(), Self::Error> {
        trace!("Ending array");
        if self.needs_eof {
            self.writer.write_all(&[CBOR_EOF])
        } else {
            Ok(())
        }
    }

    // Maps in facet-serialize correspond to CBOR maps
    fn start_map(&mut self, len: Option<usize>) -> Result<(), Self::Error> {
        trace!("Starting map, len: {len:?}");
        self.needs_eof = false;
        if let Some(l) = len {
            write_u64(self.writer, CBOR_MAJOR_MAP, l.try_into().unwrap())
        } else {
            self.needs_eof = true;
            self.writer.write_all(&[CBOR_MAJOR_MAP << 5 | 31])
        }
    }

    fn end_map(&mut self) -> Result<(), Self::Error> {
        trace!("Ending map");
        if self.needs_eof {
            self.writer.write_all(&[CBOR_EOF])
        } else {
            Ok(())
        }
    }

    // Field names are serialized as strings (keys) in CBOR maps
    fn serialize_field_name(&mut self, name: &'static str) -> Result<(), Self::Error> {
        trace!("Serializing field name: {name}");
        write_str(self.writer, name)
    }
}

fn write_nil<W: Write>(writer: &mut W) -> io::Result<()> {
    writer.write_all(&[CBOR_NIL])
}

fn write_f32<W: Write>(writer: &mut W, n: f32) -> io::Result<()> {
    if n.is_infinite() {
        if n.is_sign_positive() {
            writer.write_all(&[0xf9, 0x7c, 0x00])
        } else {
            writer.write_all(&[0xf9, 0xfc, 0x00])
        }
    } else if n.is_nan() {
        writer.write_all(&[0xf9, 0x7e, 0x00])
    } else if f32::from(half::f16::from_f32(n)) == n {
        writer.write_all(&[0xf9])?;
        writer.write_all(&half::f16::from_f32(n).to_be_bytes())
    } else {
        writer.write_all(&[0xfa])?;
        writer.write_all(&n.to_bits().to_be_bytes())
    }
}

fn write_f64<W: Write>(writer: &mut W, n: f64) -> io::Result<()> {
    if !n.is_finite() || f64::from(n as f32) == n {
        write_f32(writer, n as f32)
    } else {
        writer.write_all(&[0xfb])?;
        writer.write_all(&n.to_bits().to_be_bytes())
    }
}

fn write_str<W: Write>(writer: &mut W, s: &str) -> io::Result<()> {
    write_u64(writer, CBOR_MAJOR_STRING, s.len().try_into().unwrap())?;
    writer.write_all(s.as_bytes())
}

fn write_u8<W: Write>(writer: &mut W, major: u8, n: u8) -> io::Result<()> {
    match n {
        CBOR_UINT_MIN..=CBOR_UINT_MAX => writer.write_all(&[major << 5 | n]),
        _ => writer.write_all(&[major << 5 | 24, n]),
    }
}

fn write_u16<W: Write>(writer: &mut W, major: u8, n: u16) -> io::Result<()> {
    match n {
        0..=0xFF => write_u8(writer, major, n.try_into().unwrap()),
        _ => {
            writer.write_all(&[major << 5 | 25])?;
            writer.write_all(&n.to_be_bytes())
        }
    }
}

fn write_u32<W: Write>(writer: &mut W, major: u8, n: u32) -> io::Result<()> {
    match n {
        0..=0xFFFF => write_u16(writer, major, n.try_into().unwrap()),
        _ => {
            writer.write_all(&[major << 5 | 26])?;
            writer.write_all(&n.to_be_bytes())
        }
    }
}

fn write_u64<W: Write>(writer: &mut W, major: u8, n: u64) -> io::Result<()> {
    match n {
        0..=0xFFFF_FFFF => write_u32(writer, major, n.try_into().unwrap()),
        _ => {
            writer.write_all(&[major << 5 | 27])?;
            writer.write_all(&n.to_be_bytes())
        }
    }
}

fn write_u128<W: Write>(writer: &mut W, major: u8, n: u128) -> io::Result<()> {
    if n > 0xFFFF_FFFF {
        todo!()
    }
    write_u64(writer, major, n.try_into().unwrap())
}

fn write_i8<W: Write>(writer: &mut W, n: i8) -> io::Result<()> {
    if n.is_negative() {
        write_u8(
            writer,
            CBOR_MAJOR_NEGATIVE_INTEGER,
            (-(n + 1)).try_into().unwrap(),
        )
    } else {
        write_u8(writer, CBOR_MAJOR_UNSIGNED_INTEGER, n.try_into().unwrap())
    }
}

fn write_i16<W: Write>(writer: &mut W, n: i16) -> io::Result<()> {
    if n.is_negative() {
        write_u16(
            writer,
            CBOR_MAJOR_NEGATIVE_INTEGER,
            (-(n + 1)).try_into().unwrap(),
        )
    } else {
        write_u16(writer, CBOR_MAJOR_UNSIGNED_INTEGER, n.try_into().unwrap())
    }
}

fn write_i32<W: Write>(writer: &mut W, n: i32) -> io::Result<()> {
    if n.is_negative() {
        write_u32(
            writer,
            CBOR_MAJOR_NEGATIVE_INTEGER,
            (-(n + 1)).try_into().unwrap(),
        )
    } else {
        write_u32(writer, CBOR_MAJOR_UNSIGNED_INTEGER, n.try_into().unwrap())
    }
}

fn write_i64<W: Write>(writer: &mut W, n: i64) -> io::Result<()> {
    if n.is_negative() {
        write_u64(
            writer,
            CBOR_MAJOR_NEGATIVE_INTEGER,
            (-(n + 1)).try_into().unwrap(),
        )
    } else {
        write_u64(writer, CBOR_MAJOR_UNSIGNED_INTEGER, n.try_into().unwrap())
    }
}

fn write_i128<W: Write>(writer: &mut W, n: i128) -> io::Result<()> {
    if n.is_negative() {
        write_u128(
            writer,
            CBOR_MAJOR_NEGATIVE_INTEGER,
            (-(n + 1)).try_into().unwrap(),
        )
    } else {
        write_u128(writer, CBOR_MAJOR_UNSIGNED_INTEGER, n.try_into().unwrap())
    }
}
