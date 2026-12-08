//! Unix timestamps, as they appear on the wire.
//!
//! Each type holds the number that an API sent, so every value round-trips
//! unchanged. This includes sentinels outside the range of [`Timestamp`],
//! like the last day of year 9999 that some APIs use to mean "never".
//! Converting to a [`Timestamp`] is a separate, fallible step.

use std::borrow::Cow;

use jiff::Timestamp;
use ploidy_pointer::{JsonPointee, JsonPointeeError, JsonPointer, JsonPointerTypeError};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de};

/// A Unix timestamp in seconds, with a fractional part.
#[derive(Clone, Copy, Debug, Default, PartialEq, PartialOrd)]
pub struct UnixFractionalSeconds(f64);

impl From<f64> for UnixFractionalSeconds {
    #[inline]
    fn from(value: f64) -> Self {
        Self(value)
    }
}

impl From<UnixFractionalSeconds> for f64 {
    #[inline]
    fn from(value: UnixFractionalSeconds) -> Self {
        value.0
    }
}

impl From<Timestamp> for UnixFractionalSeconds {
    #[inline]
    fn from(value: Timestamp) -> Self {
        Self(value.as_duration().as_secs_f64())
    }
}

impl TryFrom<UnixFractionalSeconds> for Timestamp {
    type Error = TryFromTimestampError;

    #[inline]
    fn try_from(value: UnixFractionalSeconds) -> Result<Self, Self::Error> {
        if !value.0.is_finite() {
            return Err(TryFromTimestampError::FractionalRange(value.0));
        }
        // An `f64` near the present resolves to about 240 nanoseconds, so
        // rounding to the microsecond recovers the decimal fraction that
        // the sender wrote. The cast saturates, and `from_microsecond()`
        // rejects the saturated value.
        Self::from_microsecond((value.0 * 1_000_000.0).round() as i64)
            .map_err(|_| TryFromTimestampError::FractionalRange(value.0))
    }
}

impl Serialize for UnixFractionalSeconds {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_f64(self.0)
    }
}

impl<'de> Deserialize<'de> for UnixFractionalSeconds {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use de::Error;
        let secs = match FractionalTimestamp::deserialize(deserializer)? {
            FractionalTimestamp::F64(n) => n,
            FractionalTimestamp::Str(s) => s
                .parse()
                .map_err(|_| D::Error::custom(TryFromTimestampError::Str(s.into_owned())))?,
        };
        // A JSON number is always finite, but a string can spell `NaN`.
        if !secs.is_finite() {
            return Err(D::Error::custom(TryFromTimestampError::FractionalRange(
                secs,
            )));
        }
        Ok(Self(secs))
    }
}

/// A Unix timestamp in microseconds.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UnixMicroseconds(i64);

impl From<i64> for UnixMicroseconds {
    #[inline]
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<UnixMicroseconds> for i64 {
    #[inline]
    fn from(value: UnixMicroseconds) -> Self {
        value.0
    }
}

impl From<Timestamp> for UnixMicroseconds {
    #[inline]
    fn from(value: Timestamp) -> Self {
        // Round toward the preceding microsecond, including before the epoch.
        Self(value.as_nanosecond().div_euclid(1_000) as i64)
    }
}

impl TryFrom<UnixMicroseconds> for Timestamp {
    type Error = TryFromTimestampError;

    #[inline]
    fn try_from(value: UnixMicroseconds) -> Result<Self, Self::Error> {
        Self::from_microsecond(value.0).map_err(|_| TryFromTimestampError::Range(value.0.into()))
    }
}

impl Serialize for UnixMicroseconds {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.0)
    }
}

impl<'de> Deserialize<'de> for UnixMicroseconds {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use de::Error;
        let timestamp = NumericTimestamp::deserialize(deserializer)?;
        i64::try_from(timestamp).map(Self).map_err(D::Error::custom)
    }
}

/// A Unix timestamp in milliseconds.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UnixMilliseconds(i64);

impl From<i64> for UnixMilliseconds {
    #[inline]
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<UnixMilliseconds> for i64 {
    #[inline]
    fn from(value: UnixMilliseconds) -> Self {
        value.0
    }
}

impl From<Timestamp> for UnixMilliseconds {
    #[inline]
    fn from(value: Timestamp) -> Self {
        // Round toward the preceding millisecond, including before the epoch.
        Self(value.as_nanosecond().div_euclid(1_000_000) as i64)
    }
}

impl TryFrom<UnixMilliseconds> for Timestamp {
    type Error = TryFromTimestampError;

    #[inline]
    fn try_from(value: UnixMilliseconds) -> Result<Self, Self::Error> {
        Self::from_millisecond(value.0).map_err(|_| TryFromTimestampError::Range(value.0.into()))
    }
}

impl Serialize for UnixMilliseconds {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.0)
    }
}

impl<'de> Deserialize<'de> for UnixMilliseconds {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use de::Error;
        let timestamp = NumericTimestamp::deserialize(deserializer)?;
        i64::try_from(timestamp).map(Self).map_err(D::Error::custom)
    }
}

/// A Unix timestamp in nanoseconds.
///
/// The conversions run the other way from the coarser units: every
/// `i64` nanosecond count is a valid [`Timestamp`], but a [`Timestamp`]
/// far from the epoch has no `i64` nanosecond count.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UnixNanoseconds(i64);

impl From<i64> for UnixNanoseconds {
    #[inline]
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<UnixNanoseconds> for i64 {
    #[inline]
    fn from(value: UnixNanoseconds) -> Self {
        value.0
    }
}

impl TryFrom<Timestamp> for UnixNanoseconds {
    type Error = TryFromTimestampError;

    #[inline]
    fn try_from(value: Timestamp) -> Result<Self, Self::Error> {
        let nanos = value.as_nanosecond();
        i64::try_from(nanos)
            .map(Self)
            .map_err(|_| TryFromTimestampError::Range(nanos))
    }
}

impl From<UnixNanoseconds> for Timestamp {
    #[inline]
    fn from(value: UnixNanoseconds) -> Self {
        // Every `i64` nanosecond count fits within `Timestamp`'s range.
        Self::from_nanosecond(value.0.into()).unwrap()
    }
}

impl Serialize for UnixNanoseconds {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.0)
    }
}

impl<'de> Deserialize<'de> for UnixNanoseconds {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use de::Error;
        let timestamp = NumericTimestamp::deserialize(deserializer)?;
        i64::try_from(timestamp).map(Self).map_err(D::Error::custom)
    }
}

/// A Unix timestamp in whole seconds.
#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UnixSeconds(i64);

impl From<i64> for UnixSeconds {
    #[inline]
    fn from(value: i64) -> Self {
        Self(value)
    }
}

impl From<UnixSeconds> for i64 {
    #[inline]
    fn from(value: UnixSeconds) -> Self {
        value.0
    }
}

impl From<Timestamp> for UnixSeconds {
    #[inline]
    fn from(value: Timestamp) -> Self {
        // Round toward the preceding second, including before the epoch.
        Self(value.as_nanosecond().div_euclid(1_000_000_000) as i64)
    }
}

impl TryFrom<UnixSeconds> for Timestamp {
    type Error = TryFromTimestampError;

    #[inline]
    fn try_from(value: UnixSeconds) -> Result<Self, Self::Error> {
        Self::from_second(value.0).map_err(|_| TryFromTimestampError::Range(value.0.into()))
    }
}

impl Serialize for UnixSeconds {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        serializer.serialize_i64(self.0)
    }
}

impl<'de> Deserialize<'de> for UnixSeconds {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use de::Error;
        let timestamp = NumericTimestamp::deserialize(deserializer)?;
        i64::try_from(timestamp).map(Self).map_err(D::Error::custom)
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum NumericTimestamp<'a> {
    I64(i64),
    U64(u64),
    // A `&str` deserializes only from input that can lend it, which
    // rules out a `serde_json::Value` or a reader.
    #[serde(borrow)]
    Str(Cow<'a, str>),
}

impl TryFrom<NumericTimestamp<'_>> for i64 {
    type Error = TryFromTimestampError;

    fn try_from(value: NumericTimestamp<'_>) -> Result<Self, Self::Error> {
        Ok(match value {
            NumericTimestamp::I64(n) => n,
            NumericTimestamp::U64(n) => {
                Self::try_from(n).map_err(|_| TryFromTimestampError::Range(n.into()))?
            }
            NumericTimestamp::Str(s) => s
                .parse()
                .map_err(|_| TryFromTimestampError::Str(s.into_owned()))?,
        })
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum FractionalTimestamp<'a> {
    F64(f64),
    #[serde(borrow)]
    Str(Cow<'a, str>),
}

/// The reason a Unix timestamp couldn't be read from the wire, or
/// converted to or from a [`Timestamp`].
#[derive(Debug, thiserror::Error)]
pub enum TryFromTimestampError {
    /// A whole number outside the range of the type it converts to.
    #[error("timestamp `{0}` out of range")]
    Range(i128),
    /// A number of seconds that isn't finite, or that falls outside
    /// the range of a [`Timestamp`].
    #[error("timestamp `{0}` out of range")]
    FractionalRange(f64),
    /// A string that doesn't spell a number.
    #[error("can't convert `{0}` to timestamp")]
    Str(String),
}

macro_rules! impl_pointee_for {
    ($($ty:ty),*) => {$(
        impl JsonPointee for $ty {
            fn resolve(&self, pointer: &JsonPointer) -> Result<&dyn JsonPointee, JsonPointeeError> {
                if pointer.is_empty() {
                    Ok(self as &dyn JsonPointee)
                } else {
                    Err(JsonPointerTypeError::new(pointer).into())
                }
            }
        }
    )*};
}

impl_pointee_for!(
    UnixFractionalSeconds,
    UnixMicroseconds,
    UnixMilliseconds,
    UnixNanoseconds,
    UnixSeconds
);

#[cfg(test)]
mod tests {
    use super::*;

    // MARK: Wire round trips

    #[test]
    fn test_unix_seconds_round_trip() {
        for value in [i64::MIN, -1, 0, 1609459200, i64::MAX] {
            let ts = UnixSeconds::from(value);
            assert_eq!(serde_json::to_string(&ts).unwrap(), value.to_string());
            for json in [value.to_string(), format!(r#""{value}""#)] {
                let result: UnixSeconds = serde_json::from_str(&json).unwrap();
                assert_eq!(i64::from(result), value);
            }
        }
    }

    #[test]
    fn test_unix_milliseconds_round_trip() {
        for value in [i64::MIN, -1, 0, 1609459200123, i64::MAX] {
            let ts = UnixMilliseconds::from(value);
            assert_eq!(serde_json::to_string(&ts).unwrap(), value.to_string());
            for json in [value.to_string(), format!(r#""{value}""#)] {
                let result: UnixMilliseconds = serde_json::from_str(&json).unwrap();
                assert_eq!(i64::from(result), value);
            }
        }
    }

    #[test]
    fn test_unix_microseconds_round_trip() {
        for value in [i64::MIN, -1, 0, 1609459200123456, i64::MAX] {
            let ts = UnixMicroseconds::from(value);
            assert_eq!(serde_json::to_string(&ts).unwrap(), value.to_string());
            for json in [value.to_string(), format!(r#""{value}""#)] {
                let result: UnixMicroseconds = serde_json::from_str(&json).unwrap();
                assert_eq!(i64::from(result), value);
            }
        }
    }

    #[test]
    fn test_unix_nanoseconds_round_trip() {
        for value in [i64::MIN, -1, 0, 1609459200123456789, i64::MAX] {
            let ts = UnixNanoseconds::from(value);
            assert_eq!(serde_json::to_string(&ts).unwrap(), value.to_string());
            for json in [value.to_string(), format!(r#""{value}""#)] {
                let result: UnixNanoseconds = serde_json::from_str(&json).unwrap();
                assert_eq!(i64::from(result), value);
            }
        }
    }

    #[test]
    fn test_unix_fractional_seconds_round_trip() {
        for (json, value) in [
            ("1609459200.123", 1609459200.123),
            ("-0.5", -0.5),
            // A whole number of seconds arrives without a fraction.
            ("1609459200", 1609459200.0),
            (r#""1609459200.123""#, 1609459200.123),
        ] {
            let result: UnixFractionalSeconds = serde_json::from_str(json).unwrap();
            assert_eq!(f64::from(result), value);
            let json = serde_json::to_string(&result).unwrap();
            assert_eq!(json.parse::<f64>().unwrap(), value);
        }
    }

    #[test]
    fn test_unix_timestamps_read_strings_from_owned_input() {
        // A `serde_json::Value` can't lend its strings to a deserializer.
        let value = serde_json::json!("1609459200");
        let result: UnixSeconds = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(i64::from(result), 1609459200);
        let result: UnixMilliseconds = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(i64::from(result), 1609459200);
        let result: UnixMicroseconds = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(i64::from(result), 1609459200);
        let result: UnixNanoseconds = serde_json::from_value(value.clone()).unwrap();
        assert_eq!(i64::from(result), 1609459200);
        let result: UnixFractionalSeconds =
            serde_json::from_value(serde_json::json!("1609459200.5")).unwrap();
        assert_eq!(f64::from(result), 1609459200.5);
    }

    #[test]
    fn test_unix_timestamps_reject_invalid_input() {
        for json in [r#""not-a-number""#, "18446744073709551615", "1.5"] {
            assert!(serde_json::from_str::<UnixSeconds>(json).is_err());
            assert!(serde_json::from_str::<UnixMilliseconds>(json).is_err());
            assert!(serde_json::from_str::<UnixMicroseconds>(json).is_err());
            assert!(serde_json::from_str::<UnixNanoseconds>(json).is_err());
        }
        for json in [r#""not-a-number""#, r#""NaN""#, r#""inf""#, "null"] {
            assert!(serde_json::from_str::<UnixFractionalSeconds>(json).is_err());
        }
    }

    // MARK: Conversions to timestamps

    #[test]
    fn test_unix_timestamps_convert_to_timestamp_in_range() {
        assert_eq!(
            Timestamp::try_from(UnixSeconds::from(1609459200)).unwrap(),
            Timestamp::from_second(1609459200).unwrap(),
        );
        assert_eq!(
            Timestamp::try_from(UnixMilliseconds::from(1609459200123)).unwrap(),
            Timestamp::from_millisecond(1609459200123).unwrap(),
        );
        assert_eq!(
            Timestamp::try_from(UnixMicroseconds::from(1609459200123456)).unwrap(),
            Timestamp::from_microsecond(1609459200123456).unwrap(),
        );
        // Every `i64` nanosecond count converts, the extremes included.
        for value in [i64::MIN, 1609459200123456789, i64::MAX] {
            assert_eq!(
                Timestamp::from(UnixNanoseconds::from(value)),
                Timestamp::from_nanosecond(value.into()).unwrap(),
            );
        }
    }

    #[test]
    fn test_unix_timestamps_keep_sentinel_beyond_timestamp_range() {
        // `9999-12-31T23:59:59Z` is one day past `Timestamp::MAX`. It
        // survives a round trip, and only the conversion reports it.
        let result: UnixSeconds = serde_json::from_str("253402300799").unwrap();
        assert_eq!(serde_json::to_string(&result).unwrap(), "253402300799");
        assert!(Timestamp::try_from(result).is_err());

        let result: UnixMilliseconds = serde_json::from_str("253402300799000").unwrap();
        assert_eq!(serde_json::to_string(&result).unwrap(), "253402300799000");
        assert!(Timestamp::try_from(result).is_err());

        let result: UnixMicroseconds = serde_json::from_str("253402300799000000").unwrap();
        assert_eq!(
            serde_json::to_string(&result).unwrap(),
            "253402300799000000"
        );
        assert!(Timestamp::try_from(result).is_err());

        let result: UnixFractionalSeconds = serde_json::from_str("253402300799.5").unwrap();
        assert_eq!(serde_json::to_string(&result).unwrap(), "253402300799.5");
        assert!(Timestamp::try_from(result).is_err());
    }

    #[test]
    fn test_unix_fractional_seconds_converts_to_nearest_microsecond() {
        // `1609459200.123` has no exact `f64`, and the nearest one falls
        // just short of the millisecond.
        assert_eq!(
            Timestamp::try_from(UnixFractionalSeconds::from(1609459200.123)).unwrap(),
            Timestamp::from_millisecond(1609459200123).unwrap(),
        );
        assert_eq!(
            Timestamp::try_from(UnixFractionalSeconds::from(-0.5)).unwrap(),
            Timestamp::from_millisecond(-500).unwrap(),
        );
        for value in [f64::NAN, f64::INFINITY, f64::NEG_INFINITY, f64::MAX] {
            assert!(Timestamp::try_from(UnixFractionalSeconds::from(value)).is_err());
        }
    }

    // MARK: Conversions from timestamps

    #[test]
    fn test_unix_timestamps_round_down_before_epoch() {
        let dt = Timestamp::from_nanosecond(-1).unwrap();
        assert_eq!(i64::from(UnixSeconds::from(dt)), -1);
        assert_eq!(i64::from(UnixMilliseconds::from(dt)), -1);
        assert_eq!(i64::from(UnixMicroseconds::from(dt)), -1);
    }

    #[test]
    fn test_unix_nanoseconds_rejects_timestamp_out_of_range() {
        for dt in [Timestamp::MIN, Timestamp::MAX] {
            assert!(UnixNanoseconds::try_from(dt).is_err());
        }
        let dt = Timestamp::from_nanosecond(1609459200123456789).unwrap();
        assert_eq!(
            i64::from(UnixNanoseconds::try_from(dt).unwrap()),
            1609459200123456789
        );
    }

    #[test]
    fn test_unix_fractional_seconds_from_timestamp() {
        let dt = Timestamp::from_millisecond(1609459200500).unwrap();
        assert_eq!(f64::from(UnixFractionalSeconds::from(dt)), 1609459200.5);
    }
}
