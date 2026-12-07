use std::error::Error;
use std::fmt::{Display, Formatter};

pub(crate) fn parse_coordinate(input: &str) -> Result<i64, ConversionError> {
    input
        .trim()
        .parse()
        .map_err(|_| ConversionError::InvalidCoordinate {
            input: input.to_owned(),
        })
}

pub(crate) fn parse_coordinates(x: &str, y: &str) -> Result<(i64, i64), ConversionError> {
    Ok((parse_coordinate(x)?, parse_coordinate(y)?))
}

pub(crate) fn parse_coordinates_sep(input: &str, sep: &str) -> Result<(i64, i64), ConversionError> {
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
