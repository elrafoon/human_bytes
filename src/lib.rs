//! ## A Rust crate & cli to convert bytes into human-readable values.

//! It can return either KiB/MiB/GiB/TiB or KB/MB/GB/TB by disabling the `si-units` feature.
//!
//! > 1 KiB = 1024 B, 1 KB = 1000 B
//!
//! It supports from 0 bytes to several yottabytes (I cannot tell how many because I have to use `u128`s
//! to fit a single YB)
//!
//! For more info, check out the [README.md](https://sr.ht/~f9/human_bytes)

use std::{num::ParseFloatError, str::FromStr};

#[cfg(test)]
mod tests;

#[cfg(not(feature = "si-units"))]
// Just be future-proof
const SUFFIX: [&str; 9] = ["B", "KB", "MB", "GB", "TB", "PB", "EB", "ZB", "YB"];

#[cfg(feature = "si-units")]
// Just be future-proof
const SUFFIX: [&str; 9] = ["B", "KiB", "MiB", "GiB", "TiB", "PiB", "EiB", "ZiB", "YiB"];

#[cfg(not(feature = "si-units"))]
const UNIT: f64 = 1000.0;

#[cfg(feature = "si-units")]
const UNIT: f64 = 1024.0;

/// Converts bytes to human-readable values
#[deprecated(since = "0.5.0", note = "please use `to_human_bytes` instead")]
pub fn human_bytes<T: Into<f64>>(bytes: T) -> String {
    to_human_bytes(bytes)
}

/// Converts bytes to human-readable values
pub fn to_human_bytes<T: Into<f64>>(bytes: T) -> String {
    let size = bytes.into();

    if size <= 0.0 {
        return "0 B".to_string();
    }

    let base = size.log10() / UNIT.log10();

    #[cfg(feature = "fast")]
    {
        let mut buffer = ryu::Buffer::new();
        let result = buffer
            // Source for this hack: https://stackoverflow.com/a/28656825
            .format((UNIT.powf(base - base.floor()) * 10.0).round() / 10.0)
            .trim_end_matches(".0");

        // Add suffix
        [result, SUFFIX[base.floor() as usize]].join(" ")
    }

    #[cfg(not(feature = "fast"))]
    {
        let result = format!("{:.1}", UNIT.powf(base - base.floor()),)
            .trim_end_matches(".0")
            .to_owned();

        // Add suffix
        [&result, SUFFIX[base.floor() as usize]].join(" ")
    }
}

#[derive(Clone, Debug, PartialEq, Eq, thiserror::Error)]
pub enum ParseError {
    #[error("Invalid format")]
    InvalidFormat,
    #[error("Exactly two whitespace-separated tokens required")]
    TwoTokensRequired,
    #[error("Invalid quantity: {0}")]
    InvalidQuantity(ParseFloatError),
    #[error("Invalid unit: {0}")]
    InvalidUnit(String),
}

/// converts from human readable representation to number
/// human readable representation is quantity followed by optional whitespace and optional unit
pub fn from_human_bytes(s: impl AsRef<str>) -> Result<f64, ParseError> {
    let s = s.as_ref();

    // first try just "<quantity>"
    if let Ok(quantity) = <f64 as FromStr>::from_str(s) {
        return Ok(quantity);
    }

    // then try "<quantity> <unit>"
    let (quantity, unit_pos) = if s.find(|c: char| c.is_whitespace()).is_some() {
        let mut tokens = s.split_whitespace();
        let quantity: f64 = tokens
            .next()
            .ok_or(ParseError::TwoTokensRequired)?
            .parse()
            .map_err(|e| ParseError::InvalidQuantity(e))?;

        let unit = tokens.next().ok_or(ParseError::TwoTokensRequired)?;
        if tokens.next().is_some() {
            return Err(ParseError::TwoTokensRequired);
        }

        let unit_pos = SUFFIX
            .iter()
            .position(|e| *e == unit)
            .ok_or(ParseError::InvalidUnit(unit.to_string()))?;

        (quantity, unit_pos)
    } else {
        // then try "<quantity><unit>"
        let (quantity, unit_pos) = SUFFIX
            .iter()
            .enumerate()
            // find LONGEST matching suffix
            .find_map(|(pos, suffix)| {
                s.strip_suffix(suffix).and_then(|q| {
                    q.chars()
                        .last()
                        // this eliminates partially matching unit suffixes
                        .is_some_and(|c| !c.is_ascii_alphabetic())
                        .then_some((q, pos))
                })
            })
            .ok_or(ParseError::InvalidFormat)?;

        eprintln!("quantity = {quantity}");
        (
            quantity
                .parse()
                .map_err(|e| ParseError::InvalidQuantity(e))?,
            unit_pos,
        )
    };

    let mult = UNIT.powf(unit_pos as _);

    Ok(quantity * mult)
}
