use std::error::Error;
use std::fmt::{Display, Formatter};
use std::str::FromStr;

pub(crate) fn parse_coordinate<T: FromStr>(input: &str) -> Result<T, ConversionError> {
    dbg!("parse_coordinate", input);
    input
        .trim()
        .parse()
        .map_err(|_| ConversionError::InvalidCoordinate {
            input: input.to_owned(),
        })
}

pub(crate) fn parse_coordinates<T: FromStr>(x: &str, y: &str) -> Result<(T, T), ConversionError> {
    Ok((parse_coordinate(x)?, parse_coordinate(y)?))
}

pub(crate) fn parse_coordinates_sep<T: FromStr>(
    input: &str,
    sep: &str,
) -> Result<(T, T), ConversionError> {
    let invalid_format = || ConversionError::InvalidFormat {
        input: input.to_owned(),
    };

    let value = input.trim();

    let value = match (value.strip_prefix('('), value.strip_suffix(')')) {
        (Some(inner), Some(_)) => inner.strip_suffix(')').ok_or_else(invalid_format)?,
        (None, None) => value,
        _ => return Err(invalid_format()),
    };

    if sep.is_empty() {
        return Err(invalid_format());
    }

    let mut parts = value.split(sep);

    match (parts.next(), parts.next(), parts.next()) {
        (Some(x), Some(y), None) => parse_coordinates(x, y),
        _ => Err(invalid_format()),
    }
}

#[derive(Debug, PartialEq, Eq)]
pub enum ConversionError {
    OutOfRange { value: i64, target: &'static str },
    InvalidFormat { input: String },
    InvalidCoordinate { input: String },
}

impl Error for ConversionError {}
impl Display for ConversionError {
    fn fmt(&self, f: &mut Formatter<'_>) -> Result<(), std::fmt::Error> {
        match self {
            Self::OutOfRange { value, target } => {
                write!(f, "cannot convert `{value}` to `{target}`")
            }
            Self::InvalidFormat { input } => {
                write!(f, "invalid point format: `{input}`")
            }
            Self::InvalidCoordinate { input } => {
                write!(f, "invalid coordinate: `{input}`")
            }
        }
    }
}

pub trait Coordinate<T: FromStr> {
    fn from_str_sep(input: &str, sep: &str) -> Result<Self, ConversionError>
    where
        Self: Sized;
    fn from_str_pair(x: &str, y: &str) -> Result<Self, ConversionError>
    where
        Self: Sized;
    fn from_str_pairs(input: (&str, &str)) -> Result<Self, ConversionError>
    where
        Self: Sized;
}
