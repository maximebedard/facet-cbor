use std::usize;

use crate::constants::*;
use crate::errors::Error as DecodeError;

use facet_core::{Def, Facet, StructKind, StructType, Type, UserType};
use facet_reflect::Partial;
use log::trace;

/// Deserializes CBOR-encoded data into a type that implements `Facet`.
///
/// # Example
/// ```
/// use facet::Facet;
/// use facet_cbor::from_slice;
///
/// #[derive(Debug, Facet, PartialEq)]
/// struct User {
///     id: u64,
///     username: String,
/// }
///
/// // CBOR binary data (equivalent to {"id": 42, "username": "user123"})
/// let cbor_data = [
///     0x82, 0xa2, 0x69, 0x64, 0x2a, 0xa8, 0x75, 0x73,
///     0x65, 0x72, 0x6e, 0x61, 0x6d, 0x65, 0xa7, 0x75,
///     0x73, 0x65, 0x72, 0x31, 0x32, 0x33
/// ];
///
/// let user: User = from_slice(&cbor_data).unwrap();
/// assert_eq!(user, User { id: 42, username: "user123".to_string() });
/// ```
pub fn from_slice<'a, T: Facet<'a>>(cbor: &[u8]) -> Result<T, DecodeError> {
    trace!("from_slice: Starting deserialization for type {}", T::SHAPE);
    let mut typed_partial = Partial::alloc::<T>()?;
    trace!(
        "from_slice: Allocated TypedPartial, inner shape: {}",
        typed_partial.inner_mut().shape()
    );

    let mut decoder = Decoder::new(cbor);
    decoder.deserialize_value(typed_partial.inner_mut())?;

    trace!("from_slice: Deserialization complete, building value");
    let boxed_value = typed_partial.build()?;
    trace!("from_slice: Value built successfully");
    Ok(*boxed_value)
}

struct Decoder<'input> {
    input: &'input [u8],
    offset: usize,
}

impl<'input> Decoder<'input> {
    fn new(input: &'input [u8]) -> Self {
        Decoder { input, offset: 0 }
    }

    /// Decodes a single byte from the input.
    /// This is a low-level method used by other decoders.
    fn inner_decode_u8(&mut self) -> Result<u8, DecodeError> {
        if self.offset >= self.input.len() {
            return Err(DecodeError::InsufficientData);
        }
        let value = self.input[self.offset];
        self.offset += 1;
        Ok(value)
    }

    /// Decodes a 16-bit unsigned integer in big-endian byte order.
    /// This is a low-level method used by other decoders.
    fn inner_decode_u16(&mut self) -> Result<u16, DecodeError> {
        if self.offset + 2 > self.input.len() {
            return Err(DecodeError::InsufficientData);
        }
        let value =
            u16::from_be_bytes(self.input[self.offset..self.offset + 2].try_into().unwrap());
        self.offset += 2;
        Ok(value)
    }

    /// Decodes a 32-bit unsigned integer in big-endian byte order.
    /// This is a low-level method used by other decoders.
    fn inner_decode_u32(&mut self) -> Result<u32, DecodeError> {
        if self.offset + 4 > self.input.len() {
            return Err(DecodeError::InsufficientData);
        }
        let value =
            u32::from_be_bytes(self.input[self.offset..self.offset + 4].try_into().unwrap());
        self.offset += 4;
        Ok(value)
    }

    fn inner_decode_u64(&mut self) -> Result<u64, DecodeError> {
        if self.offset + 8 > self.input.len() {
            return Err(DecodeError::InsufficientData);
        }
        let value =
            u64::from_be_bytes(self.input[self.offset..self.offset + 8].try_into().unwrap());
        self.offset += 8;
        Ok(value)
    }

    fn decode_u64(&mut self) -> Result<u64, DecodeError> {
        match self.inner_decode_u8()? {
            prefix @ CBOR_UINT_MIN..=CBOR_UINT_MAX => Ok(u64::from(prefix)),
            CBOR_UINT8 => self.inner_decode_u8().map(u64::from),
            CBOR_UINT16 => self.inner_decode_u16().map(u64::from),
            CBOR_UINT32 => self.inner_decode_u32().map(u64::from),
            CBOR_UINT64 => self.inner_decode_u64(),
            _ => Err(DecodeError::UnexpectedType),
        }
    }

    fn decode_i64(&mut self) -> Result<i64, DecodeError> {
        match self.inner_decode_u8()? {
            prefix @ CBOR_UINT_MIN..=CBOR_UINT_MAX => Ok(prefix.into()),
            prefix @ CBOR_NINT_MIN..=CBOR_NINT_MAX => {
                let n = i64::from(prefix - CBOR_NINT_MIN);
                Ok(-1 - n)
            }
            CBOR_UINT8 => self.inner_decode_u8().map(i64::from),
            CBOR_NINT8 => self.inner_decode_u8().map(i64::from).map(|n| -1 - n),
            CBOR_UINT16 => self.inner_decode_u16().map(i64::from),
            CBOR_NINT16 => self.inner_decode_u16().map(i64::from).map(|n| -1 - n),
            CBOR_UINT32 => self.inner_decode_u32().map(i64::from),
            CBOR_NINT32 => self.inner_decode_u32().map(i64::from).map(|n| -1 - n),
            CBOR_UINT64 => {
                let n = self.inner_decode_u64()?;
                let n = i64::try_from(n)?;
                Ok(n)
            }
            CBOR_NINT64 => {
                let n = self.inner_decode_u64()?;
                let n = i64::try_from(n)?;
                Ok(-1 - n)
            }
            _ => Err(DecodeError::UnexpectedType),
        }
    }

    fn inner_decode_f16(&mut self) -> Result<f32, DecodeError> {
        self.inner_decode_u16()
            .map(half::f16::from_bits)
            .map(f32::from)
    }

    fn inner_decode_f32(&mut self) -> Result<f32, DecodeError> {
        self.inner_decode_u32().map(f32::from_bits)
    }

    fn decode_f32(&mut self) -> Result<f32, DecodeError> {
        match self.inner_decode_u8()? {
            CBOR_FLOAT16 => self.inner_decode_f16().map(f32::from),
            CBOR_FLOAT32 => self.inner_decode_f32(),
            _ => Err(DecodeError::UnexpectedType),
        }
    }

    fn inner_decode_f64(&mut self) -> Result<f64, DecodeError> {
        self.inner_decode_u64().map(f64::from_bits)
    }

    fn decode_f64(&mut self) -> Result<f64, DecodeError> {
        match self.inner_decode_u8()? {
            CBOR_FLOAT16 => self.inner_decode_f16().map(f64::from),
            CBOR_FLOAT32 => self.inner_decode_f32().map(f64::from),
            CBOR_FLOAT64 => self.inner_decode_f64(),
            _ => Err(DecodeError::UnexpectedType),
        }
    }

    fn decode_bytes(&mut self) -> Result<&[u8], DecodeError> {
        let len = match self.inner_decode_u8()? {
            prefix @ CBOR_BYTES_MIN..=CBOR_BYTES_MAX => (prefix & 0x1f) as usize,
            CBOR_BYTES8 => self.inner_decode_u8()?.into(),
            CBOR_BYTES16 => self.inner_decode_u16()?.into(),
            CBOR_BYTES32 => self
                .inner_decode_u32()?
                .try_into()
                .expect("assumes usize > 32bit"),
            CBOR_BYTES64 => self
                .inner_decode_u64()?
                .try_into()
                .expect("assumes usize > 64bit"),
            _ => return Err(DecodeError::UnexpectedType),
        };

        if self.offset + len > self.input.len() {
            return Err(DecodeError::InsufficientData);
        }

        let value = &self.input[self.offset..self.offset + len];

        self.offset += len;
        Ok(value)
    }

    fn decode_string(&mut self) -> Result<String, DecodeError> {
        let len = match self.inner_decode_u8()? {
            prefix @ CBOR_STRING_MIN..=CBOR_STRING_MAX => (prefix & 0x1f) as usize,
            CBOR_STRING8 => self.inner_decode_u8()?.into(),
            CBOR_STRING16 => self.inner_decode_u16()?.into(),
            CBOR_STRING32 => self
                .inner_decode_u32()?
                .try_into()
                .expect("assumes usize > 32bit"),
            CBOR_STRING64 => self
                .inner_decode_u64()?
                .try_into()
                .expect("assumes usize > 64bit"),
            _ => return Err(DecodeError::UnexpectedType),
        };

        if self.offset + len > self.input.len() {
            return Err(DecodeError::InsufficientData);
        }

        let value = String::from_utf8(self.input[self.offset..self.offset + len].to_vec())
            .map_err(|_| DecodeError::InvalidData)?;

        self.offset += len;
        Ok(value)
    }

    fn decode_map_len(&mut self) -> Result<usize, DecodeError> {
        match self.inner_decode_u8()? {
            CBOR_NIL | CBOR_UNDEFINED => Ok(0),
            prefix @ CBOR_MAP_MIN..=CBOR_MAP_MAX => Ok((prefix & 0x0f) as usize),
            CBOR_MAP8 => Ok(self.inner_decode_u8()?.into()),
            CBOR_MAP16 => Ok(self.inner_decode_u16()?.into()),
            CBOR_MAP32 => Ok(self
                .inner_decode_u32()?
                .try_into()
                .expect("assumes usize > 32bit")),
            CBOR_MAP64 => Ok(self
                .inner_decode_u64()?
                .try_into()
                .expect("assumes usize > 64bit")),
            _ => Err(DecodeError::UnexpectedType),
        }
    }

    fn decode_array_len(&mut self) -> Result<usize, DecodeError> {
        match self.inner_decode_u8()? {
            CBOR_NIL | CBOR_UNDEFINED => Ok(0),
            prefix @ CBOR_ARRAY_MIN..=CBOR_ARRAY_MAX => Ok((prefix & 0x0f) as usize),
            CBOR_ARRAY8 => Ok(self.inner_decode_u8()?.into()),
            CBOR_ARRAY16 => Ok(self.inner_decode_u16()?.into()),
            CBOR_ARRAY32 => Ok(self
                .inner_decode_u32()?
                .try_into()
                .expect("assumes usize > 32bit")),
            CBOR_ARRAY64 => Ok(self
                .inner_decode_u64()?
                .try_into()
                .expect("assumes usize > 64bit")),
            _ => Err(DecodeError::UnexpectedType),
        }
    }

    fn decode_bool(&mut self) -> Result<bool, DecodeError> {
        match self.inner_decode_u8()? {
            CBOR_TRUE => Ok(true),
            CBOR_FALSE => Ok(false),
            _ => Err(DecodeError::UnexpectedType),
        }
    }

    fn decode_nil(&mut self) -> Result<(), DecodeError> {
        match self.inner_decode_u8()? {
            CBOR_NIL | CBOR_UNDEFINED => Ok(()),
            _ => Err(DecodeError::UnexpectedType),
        }
    }

    fn peek_bytes(&mut self) -> Result<bool, DecodeError> {
        if self.offset >= self.input.len() {
            return Err(DecodeError::InsufficientData);
        }

        match self.input[self.offset] {
            CBOR_BYTES_MIN..=CBOR_BYTES_MAX
            | CBOR_BYTES8
            | CBOR_BYTES16
            | CBOR_BYTES32
            | CBOR_BYTES64 => Ok(true),
            _ => Ok(false),
        }
    }

    fn peek_nil(&mut self) -> Result<bool, DecodeError> {
        if self.offset >= self.input.len() {
            return Err(DecodeError::InsufficientData);
        }

        match self.input[self.offset] {
            CBOR_NIL | CBOR_UNDEFINED => Ok(true),
            _ => Ok(false),
        }
    }

    /// Peeks at the next byte to check if it's a string value without advancing the offset.
    /// Returns true if the next value is a string, false otherwise.
    fn peek_string(&mut self) -> Result<bool, DecodeError> {
        if self.offset >= self.input.len() {
            return Err(DecodeError::InsufficientData);
        }

        match self.input[self.offset] {
            CBOR_STRING_MIN..=CBOR_STRING_MAX
            | CBOR_STRING8
            | CBOR_STRING16
            | CBOR_STRING32
            | CBOR_STRING64 => Ok(true),
            _ => Ok(false),
        }
    }

    fn skip_pairs(&mut self, len: usize) -> Result<(), DecodeError> {
        for _ in 0..len {
            self.skip_value()?; // Skip key
            self.skip_value()?; // Skip value
        }
        Ok(())
    }

    fn skip_values(&mut self, len: usize) -> Result<(), DecodeError> {
        for _ in 0..len {
            self.skip_value()?;
        }
        Ok(())
    }

    fn skip(&mut self, len: usize) -> Result<(), DecodeError> {
        if self.offset + len > self.input.len() {
            return Err(DecodeError::InsufficientData);
        }
        self.offset += len;
        Ok(())
    }

    /// Skips a CBOR value of any type.
    /// This is used when encountering unknown field names in a struct.
    fn skip_value(&mut self) -> Result<(), DecodeError> {
        match self.inner_decode_u8()? {
            // Major type 0: an unsigned integer
            CBOR_UINT_MIN..=CBOR_UINT_MAX => Ok(()),
            CBOR_UINT8 => self.skip(1),
            CBOR_UINT16 => self.skip(2),
            CBOR_UINT32 => self.skip(4),
            CBOR_UINT64 => self.skip(8),

            // Major type 1: a negative integer
            CBOR_NINT_MIN..=CBOR_NINT_MAX => Ok(()),
            CBOR_NINT8 => self.skip(1),
            CBOR_NINT16 => self.skip(2),
            CBOR_NINT32 => self.skip(4),
            CBOR_NINT64 => self.skip(8),

            // Major type 2: a byte string
            prefix @ CBOR_BYTES_MIN..=CBOR_BYTES_MAX => self.skip(prefix as usize - 0x40),
            CBOR_BYTES8 => {
                let len = self.inner_decode_u8()?.into();
                self.skip(len)
            }
            CBOR_BYTES16 => {
                let len = self.inner_decode_u16()?.into();
                self.skip(len)
            }
            CBOR_BYTES32 => {
                let len = self
                    .inner_decode_u32()?
                    .try_into()
                    .expect("assumes usize > 32bits");
                self.skip(len)
            }
            CBOR_BYTES64 => {
                let len = self.inner_decode_u64()?;
                if len > usize::MAX as u64 {
                    todo!()
                }
                self.skip(len as usize)
            }
            // 0x5f => self.parse_indefinite_bytes(visitor),

            // Major type 3: a text string
            prefix @ CBOR_STRING_MIN..=CBOR_STRING_MAX => self.skip(prefix as usize - 0x60),
            CBOR_STRING8 => {
                let len = self.inner_decode_u8()?.into();
                self.skip(len)
            }
            CBOR_STRING16 => {
                let len = self.inner_decode_u16()?.into();
                self.skip(len)
            }
            CBOR_STRING32 => {
                let len = self
                    .inner_decode_u32()?
                    .try_into()
                    .expect("assumes usize > 32bits");
                self.skip(len)
            }
            CBOR_STRING64 => {
                let len = self.inner_decode_u64()?;
                if len > usize::MAX as u64 {
                    todo!()
                }
                self.skip(len as usize)
            }
            // 0x7f => self.parse_indefinite_bytes(visitor),

            // Major type 4: an array of data items
            prefix @ CBOR_ARRAY_MIN..=CBOR_ARRAY_MAX => {
                let len = (prefix & 0x0f) as usize;
                self.skip_values(len)
            }
            CBOR_ARRAY16 => {
                let len = self.inner_decode_u16()?.into();
                self.skip_values(len)
            }
            CBOR_ARRAY32 => {
                let len = self
                    .inner_decode_u32()?
                    .try_into()
                    .expect("assumes usize > 32bits");
                self.skip_values(len)
            }
            CBOR_ARRAY64 => {
                let len = self.inner_decode_u64()?;
                if len > usize::MAX as u64 {
                    todo!()
                }
                self.skip_values(len as usize)
            }

            // Major type 5: a map of pairs of data items
            prefix @ CBOR_MAP_MIN..=CBOR_MAP_MAX => {
                let len = (prefix & 0x0f) as usize;
                self.skip_pairs(len)
            }
            CBOR_MAP16 => {
                let len = self.inner_decode_u16()?.into();
                self.skip_pairs(len)
            }
            CBOR_MAP32 => {
                let len = self
                    .inner_decode_u32()?
                    .try_into()
                    .expect("assumes usize > 32bits");
                self.skip_pairs(len)
            }
            CBOR_MAP64 => {
                let len = self.inner_decode_u64()?;
                if len > usize::MAX as u64 {
                    todo!()
                }
                self.skip_pairs(len as usize)
            }

            // Major type 7: floating-point numbers and other simple data types that need no content
            CBOR_FALSE => Ok(()),
            CBOR_TRUE => Ok(()),
            CBOR_NIL => Ok(()),
            CBOR_UNDEFINED => Ok(()),
            // Floats
            CBOR_FLOAT16 => self.skip(2),
            CBOR_FLOAT32 => self.skip(4),
            CBOR_FLOAT64 => self.skip(8),
            _ => Err(DecodeError::UnexpectedType),
        }
    }

    fn deserialize_struct_value<'facet>(
        &mut self,
        struct_type: &StructType,
        wip: &mut Partial<'facet>,
    ) -> Result<(), DecodeError> {
        match struct_type.kind {
            StructKind::Struct => {
                trace!("Deserializing struct");
                let map_len = self.decode_map_len()?;

                for _ in 0..map_len {
                    let key = self.decode_string()?;
                    match wip.field_index(&key) {
                        Some(index) => {
                            // seen_fields[index] = true;
                            wip.begin_nth_field(index)?;
                            self.deserialize_value(wip)?;
                            wip.end()?;
                        }
                        None => {
                            // Skip unknown field value
                            self.skip_value()?;
                            trace!("Skipping unknown field: {key}");
                        }
                    }
                }

                wip.fill_unset_fields_from_default()?;
                Ok(())
            }
            StructKind::Tuple => {
                trace!("Deserializing tuple");
                let array_len = self.decode_array_len()?;

                if array_len != struct_type.fields.len() {
                    return Err(DecodeError::InvalidData);
                }

                // For tuples, deserialize fields in order
                for idx in 0..array_len {
                    trace!("Deserializing tuple field {idx}");
                    wip.begin_nth_field(idx)?;
                    self.deserialize_value(wip)?;
                    wip.end()?;
                }

                Ok(())
            }
            StructKind::Unit => {
                // Need to skip any value that might be present
                self.skip_value()
            }

            kind => Err(DecodeError::UnsupportedType(format!(
                "Unsupported enum variant kind: {:?}",
                kind
            ))),
        }
    }

    fn deserialize_value<'facet>(&mut self, wip: &mut Partial<'facet>) -> Result<(), DecodeError> {
        let shape = wip.shape();
        trace!("Deserializing {shape:?}");

        // First check the type system (Type)
        match &shape.ty {
            Type::User(UserType::Struct(struct_type)) => {
                self.deserialize_struct_value(struct_type, wip)?;
                return Ok(());
            }
            Type::User(UserType::Enum(enum_type)) => {
                trace!("Deserializing enum");

                // Check if it's a unit variant which is represented as a string
                if self.peek_string()? {
                    let variant_name = self.decode_string()?;
                    trace!("Deserializing enum unit variant: {variant_name}");
                    let variant = enum_type
                        .variants
                        .iter()
                        .enumerate()
                        .find(|(_, variant)| variant.name == variant_name);

                    let Some((idx, _)) = variant else {
                        return Err(DecodeError::InvalidEnum(format!(
                            "Unknown variant: {variant_name}"
                        )));
                    };

                    wip.select_nth_variant(idx)?;
                    return Ok(());
                }

                // Otherwise it's represented as a map with single entry where key is the variant name
                let map_len = self.decode_map_len()?;
                if map_len != 1 {
                    return Err(DecodeError::InvalidData);
                }

                let variant_name = self.decode_string()?;
                trace!("Deserializing enum variant: {variant_name}");

                let variant = enum_type
                    .variants
                    .iter()
                    .enumerate()
                    .find(|(_, variant)| variant.name == variant_name);

                let Some((idx, variant)) = variant else {
                    return Err(DecodeError::InvalidEnum(format!(
                        "Unknown variant: {variant_name}"
                    )));
                };

                wip.select_nth_variant(idx)?;

                self.deserialize_struct_value(&variant.data, wip)?;
                return Ok(());
            }
            _ => {}
        }

        // Then check the def system (Def)
        if let Def::Scalar = shape.def {
            trace!("Deserializing scalar");
            if shape.is_type::<String>() {
                let s = self.decode_string()?;
                wip.set(s)?;
            } else if shape.is_type::<char>() {
                let s = self.decode_string()?;
                wip.set(s.chars().next().expect("todo"))?;
            } else if shape.is_type::<u64>() {
                let n = self.decode_u64()?;
                wip.set(n)?;
            } else if shape.is_type::<u32>() {
                let n = self.decode_u64()?;
                let n = u32::try_from(n)?;
                wip.set(n)?;
            } else if shape.is_type::<u16>() {
                let n = self.decode_u64()?;
                let n = u16::try_from(n)?;
                wip.set(n)?;
            } else if shape.is_type::<u8>() {
                let n = self.decode_u64()?;
                let n = u8::try_from(n)?;
                wip.set(n)?;
            } else if shape.is_type::<i64>() {
                let n = self.decode_i64()?;
                wip.set(n)?;
            } else if shape.is_type::<i32>() {
                let n = self.decode_i64()?;
                let n = i32::try_from(n)?;
                wip.set(n)?;
            } else if shape.is_type::<i16>() {
                let n = self.decode_i64()?;
                let n = i16::try_from(n)?;
                wip.set(n)?;
            } else if shape.is_type::<i8>() {
                let n = self.decode_i64()?;
                let n = i8::try_from(n)?;
                wip.set(n)?;
            } else if shape.is_type::<f64>() {
                let n = self.decode_f64()?;
                wip.set(n)?;
            } else if shape.is_type::<f32>() {
                let n = self.decode_f32()?;
                wip.set(n)?;
            } else if shape.is_type::<bool>() {
                let b = self.decode_bool()?;
                wip.set(b)?;
            } else {
                return Err(DecodeError::UnsupportedType(format!("{shape}")));
            }
        } else if let Def::Map(_map_def) = shape.def {
            trace!("Deserializing map");
            let map_len = self.decode_map_len()?;
            wip.begin_map()?;

            for _ in 0..map_len {
                // Each map entry has a key and value
                wip.begin_key()?;
                self.deserialize_value(wip)?;
                wip.end()?;

                wip.begin_value()?;
                self.deserialize_value(wip)?;
                wip.end()?;
            }
        } else if let Def::List(_) | Def::Slice(_) = shape.def {
            if self.peek_bytes()? {
                trace!("Deserializing bytes");

                let bytes = self.decode_bytes()?;
                wip.begin_list()?;

                for b in bytes {
                    wip.push(*b)?;
                }
            } else {
                trace!("Deserializing list");

                let array_len = self.decode_array_len()?;
                wip.begin_list()?;

                for _ in 0..array_len {
                    wip.begin_list_item()?;
                    self.deserialize_value(wip)?;
                    wip.end()?;
                }
            }
        } else if let Def::Option(_option_def) = shape.def {
            trace!("Deserializing option with shape: {shape}");
            if self.peek_nil()? {
                trace!("Option value is nil, setting to None");
                // Consume the nil value
                self.decode_nil()?;
                // Initialize None option
                wip.set_default()?;
            } else {
                trace!("Option value is present, setting to Some");
                // Value is present - initialize a Some option
                wip.begin_some()?;
                trace!("After begin_some, wip shape: {}", wip.shape());
                self.deserialize_value(wip)?;
                trace!("After deserialize_value, calling end");
                wip.end()?;
                trace!("After end, wip shape: {}", wip.shape());
            }
        } else {
            return Err(DecodeError::UnsupportedShape(format!("{shape:?}")));
        }

        Ok(())
    }
}
