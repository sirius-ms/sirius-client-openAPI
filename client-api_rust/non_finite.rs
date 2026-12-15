// THIS FILE IS NOT AUTO GENERATED
//! Serde helpers for float fields that SIRIUS may send as `"NaN"`, `"Infinity"` or `"-Infinity"`.
//!
//! JSON has no representation for non-finite numbers, so the SIRIUS REST service (Jackson) writes them
//! as strings, e.g. the ZODIAC `thresholdFilter` of a stored job configuration. The generated models
//! only accept numbers there. `generate.sh` points every float field of the models to these modules,
//! which accept both and write non-finite values back the way SIRIUS reads them.

use serde::de::{Deserialize, Deserializer, Error};
use serde::ser::Serializer;

/// `f32` and `f64`.
pub trait Float: Copy {
    fn from_f64(value: f64) -> Self;
    fn to_f64(self) -> f64;
    fn serialize_finite<S: Serializer>(self, serializer: S) -> Result<S::Ok, S::Error>;
}

impl Float for f64 {
    fn from_f64(value: f64) -> Self {
        value
    }
    fn to_f64(self) -> f64 {
        self
    }
    fn serialize_finite<S: Serializer>(self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f64(self)
    }
}

impl Float for f32 {
    #[allow(clippy::cast_possible_truncation)]
    fn from_f64(value: f64) -> Self {
        value as f32
    }
    fn to_f64(self) -> f64 {
        f64::from(self)
    }
    fn serialize_finite<S: Serializer>(self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f32(self)
    }
}

/// A float as SIRIUS sends it: a number or the name of a non-finite value.
#[derive(serde::Deserialize)]
#[serde(untagged)]
enum Repr {
    Number(f64),
    Name(String),
}

impl Repr {
    fn into_float<T: Float, E: Error>(self) -> Result<T, E> {
        let value = match self {
            Repr::Number(value) => value,
            Repr::Name(name) => match name.as_str() {
                "NaN" => f64::NAN,
                "Infinity" | "+Infinity" => f64::INFINITY,
                "-Infinity" => f64::NEG_INFINITY,
                other => return Err(E::custom(format!("expected a number, NaN or Infinity, got \"{other}\""))),
            },
        };
        Ok(T::from_f64(value))
    }
}

fn serialize_float<T: Float, S: Serializer>(value: T, serializer: S) -> Result<S::Ok, S::Error> {
    let value64 = value.to_f64();
    if value64.is_nan() {
        serializer.serialize_str("NaN")
    } else if value64 == f64::INFINITY {
        serializer.serialize_str("Infinity")
    } else if value64 == f64::NEG_INFINITY {
        serializer.serialize_str("-Infinity")
    } else {
        value.serialize_finite(serializer)
    }
}

/// For required `f32`/`f64` fields.
pub mod plain {
    use super::*;

    pub fn serialize<T: Float, S: Serializer>(value: &T, serializer: S) -> Result<S::Ok, S::Error> {
        serialize_float(*value, serializer)
    }

    pub fn deserialize<'de, T: Float, D: Deserializer<'de>>(deserializer: D) -> Result<T, D::Error> {
        Repr::deserialize(deserializer)?.into_float()
    }
}

/// For `Option<f32>`/`Option<f64>` fields; needs `#[serde(default)]`.
pub mod option {
    use super::*;

    pub fn serialize<T: Float, S: Serializer>(value: &Option<T>, serializer: S) -> Result<S::Ok, S::Error> {
        match value {
            Some(value) => serialize_float(*value, serializer),
            None => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, T: Float, D: Deserializer<'de>>(deserializer: D) -> Result<Option<T>, D::Error> {
        Option::<Repr>::deserialize(deserializer)?.map(Repr::into_float).transpose()
    }
}

/// For `Option<Option<f32>>`/`Option<Option<f64>>` fields, replacing `serde_with::rust::double_option`:
/// `None` is an absent field, `Some(None)` an explicit `null`. Needs `#[serde(default)]`.
pub mod double_option {
    use super::*;

    pub fn serialize<T: Float, S: Serializer>(value: &Option<Option<T>>, serializer: S) -> Result<S::Ok, S::Error> {
        match value {
            Some(Some(value)) => serialize_float(*value, serializer),
            _ => serializer.serialize_none(),
        }
    }

    pub fn deserialize<'de, T: Float, D: Deserializer<'de>>(deserializer: D) -> Result<Option<Option<T>>, D::Error> {
        Ok(Some(super::option::deserialize(deserializer)?))
    }
}
