use std::{fmt, num::TryFromIntError};

use facet_reflect::ReflectError;

///
#[derive(Debug)]
pub enum Error {
    /// Encountered a CBOR type that doesn't match the expected type
    UnexpectedType,
    /// Not enough data available to decode a complete CBOR value
    InsufficientData,
    /// The CBOR data is malformed or corrupted
    InvalidData,
    /// Encountered a field name that isn't recognized
    UnknownField(String),
    /// Required field is missing from the input
    MissingField(String),
    /// Integer value is too large for the target type
    IntegerOverflow,
    /// Shape is not supported for deserialization
    UnsupportedShape(String),
    /// Type is not supported for deserialization
    UnsupportedType(String),
    /// Feature not yet implemented
    NotImplemented(String),
    /// Reflection error
    ReflectError(ReflectError),
    /// Invalid enum variant
    InvalidEnum(String),
}

impl From<ReflectError> for Error {
    fn from(value: ReflectError) -> Self {
        Self::ReflectError(value)
    }
}

impl From<TryFromIntError> for Error {
    fn from(_value: TryFromIntError) -> Self {
        Self::IntegerOverflow
    }
}

impl fmt::Display for Error {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Error::UnexpectedType => write!(f, "Unexpected CBOR type"),
            Error::InsufficientData => write!(f, "Insufficient data to decode"),
            Error::InvalidData => write!(f, "Invalid CBOR data"),
            Error::UnknownField(field) => write!(f, "Unknown field: {field}"),
            Error::MissingField(field) => write!(f, "Missing required field: {field}"),
            Error::IntegerOverflow => write!(f, "Integer value too large for target type"),
            Error::UnsupportedShape(shape) => {
                write!(f, "Unsupported shape for deserialization: {shape}")
            }
            Error::UnsupportedType(typ) => {
                write!(f, "Unsupported type for deserialization: {typ}")
            }
            Error::NotImplemented(feature) => {
                write!(f, "Feature not yet implemented: {feature}")
            }
            Error::ReflectError(err) => {
                write!(f, "Reflection error: {err}")
            }
            Error::InvalidEnum(message) => {
                write!(f, "Invalid enum variant: {message}")
            }
        }
    }
}

impl std::error::Error for Error {}
