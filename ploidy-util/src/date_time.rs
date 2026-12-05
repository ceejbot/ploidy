use jiff::Timestamp;
use ploidy_pointer::{JsonPointee, JsonPointeeError, JsonPointer, JsonPointerTypeError};
use serde::{Deserialize, Deserializer, Serialize, Serializer, de, ser};

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UnixMicroseconds(Timestamp);

impl From<Timestamp> for UnixMicroseconds {
    #[inline]
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<UnixMicroseconds> for Timestamp {
    #[inline]
    fn from(value: UnixMicroseconds) -> Self {
        value.0
    }
}

impl TryFrom<i64> for UnixMicroseconds {
    type Error = TryFromTimestampError;

    #[inline]
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        Timestamp::from_microsecond(value)
            .map(Self)
            .map_err(|_| TryFromTimestampError::Range(value.into()))
    }
}

impl Serialize for UnixMicroseconds {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Round toward the preceding microsecond, including before the epoch.
        serializer.serialize_i64(self.0.as_nanosecond().div_euclid(1_000) as i64)
    }
}

impl<'de> Deserialize<'de> for UnixMicroseconds {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use de::Error;
        let timestamp = NumericTimestamp::deserialize(deserializer)?;
        let micros: i64 = timestamp.try_into().map_err(D::Error::custom)?;
        Self::try_from(micros).map_err(D::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UnixMilliseconds(Timestamp);

impl From<Timestamp> for UnixMilliseconds {
    #[inline]
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<UnixMilliseconds> for Timestamp {
    #[inline]
    fn from(value: UnixMilliseconds) -> Self {
        value.0
    }
}

impl TryFrom<i64> for UnixMilliseconds {
    type Error = TryFromTimestampError;

    #[inline]
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        Timestamp::from_millisecond(value)
            .map(Self)
            .map_err(|_| TryFromTimestampError::Range(value.into()))
    }
}

impl Serialize for UnixMilliseconds {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Round toward the preceding millisecond, including before the epoch.
        serializer.serialize_i64(self.0.as_nanosecond().div_euclid(1_000_000) as i64)
    }
}

impl<'de> Deserialize<'de> for UnixMilliseconds {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use de::Error;
        let timestamp = NumericTimestamp::deserialize(deserializer)?;
        let millis: i64 = timestamp.try_into().map_err(D::Error::custom)?;
        Self::try_from(millis).map_err(D::Error::custom)
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UnixNanoseconds(Timestamp);

impl From<Timestamp> for UnixNanoseconds {
    #[inline]
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<UnixNanoseconds> for Timestamp {
    #[inline]
    fn from(value: UnixNanoseconds) -> Self {
        value.0
    }
}

impl From<i64> for UnixNanoseconds {
    #[inline]
    fn from(value: i64) -> Self {
        // Every `i64` nanosecond count fits within `Timestamp`'s range.
        Self(Timestamp::from_nanosecond(value.into()).unwrap())
    }
}

impl Serialize for UnixNanoseconds {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        use ser::Error;
        let nanos = self.0.as_nanosecond();
        let nanos = i64::try_from(nanos)
            .map_err(|_| S::Error::custom(TryFromTimestampError::Range(nanos)))?;
        serializer.serialize_i64(nanos)
    }
}

impl<'de> Deserialize<'de> for UnixNanoseconds {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use de::Error;
        let timestamp = NumericTimestamp::deserialize(deserializer)?;
        let nanos: i64 = timestamp.try_into().map_err(D::Error::custom)?;
        Ok(Self::from(nanos))
    }
}

#[derive(Clone, Copy, Debug, Default, Eq, Hash, Ord, PartialEq, PartialOrd)]
pub struct UnixSeconds(Timestamp);

impl From<Timestamp> for UnixSeconds {
    #[inline]
    fn from(value: Timestamp) -> Self {
        Self(value)
    }
}

impl From<UnixSeconds> for Timestamp {
    #[inline]
    fn from(value: UnixSeconds) -> Self {
        value.0
    }
}

impl TryFrom<i64> for UnixSeconds {
    type Error = TryFromTimestampError;

    #[inline]
    fn try_from(value: i64) -> Result<Self, Self::Error> {
        Timestamp::from_second(value)
            .map(Self)
            .map_err(|_| TryFromTimestampError::Range(value.into()))
    }
}

impl Serialize for UnixSeconds {
    #[inline]
    fn serialize<S: Serializer>(&self, serializer: S) -> Result<S::Ok, S::Error> {
        // Round toward the preceding second, including before the epoch.
        serializer.serialize_i64(self.0.as_nanosecond().div_euclid(1_000_000_000) as i64)
    }
}

impl<'de> Deserialize<'de> for UnixSeconds {
    #[inline]
    fn deserialize<D: Deserializer<'de>>(deserializer: D) -> Result<Self, D::Error> {
        use de::Error;
        let timestamp = NumericTimestamp::deserialize(deserializer)?;
        let secs: i64 = timestamp.try_into().map_err(D::Error::custom)?;
        Self::try_from(secs).map_err(D::Error::custom)
    }
}

#[derive(Deserialize)]
#[serde(untagged)]
enum NumericTimestamp<'a> {
    I64(i64),
    U64(u64),
    Str(&'a str),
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
                .map_err(|_| TryFromTimestampError::Str(s.to_owned()))?,
        })
    }
}

#[derive(Debug, thiserror::Error)]
pub enum TryFromTimestampError {
    #[error("timestamp `{0}` out of range")]
    Range(i128),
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
    UnixMicroseconds,
    UnixMilliseconds,
    UnixNanoseconds,
    UnixSeconds
);

#[cfg(test)]
mod tests {
    use super::*;

    // MARK: Unix timestamp round trips

    #[test]
    fn test_unix_seconds_round_trip() {
        for value in [0, -1, 1609459200] {
            let dt = Timestamp::from_second(value).unwrap();
            let ts = UnixSeconds::from(dt);
            assert_eq!(serde_json::to_string(&ts).unwrap(), value.to_string());
            for json in [value.to_string(), format!(r#""{value}""#)] {
                let result: UnixSeconds = serde_json::from_str(&json).unwrap();
                assert_eq!(Timestamp::from(result), dt);
            }
        }
    }

    #[test]
    fn test_unix_milliseconds_round_trip() {
        for value in [0, -1, 1609459200123] {
            let dt = Timestamp::from_millisecond(value).unwrap();
            let ts = UnixMilliseconds::from(dt);
            assert_eq!(serde_json::to_string(&ts).unwrap(), value.to_string());
            for json in [value.to_string(), format!(r#""{value}""#)] {
                let result: UnixMilliseconds = serde_json::from_str(&json).unwrap();
                assert_eq!(Timestamp::from(result), dt);
            }
        }
    }

    #[test]
    fn test_unix_microseconds_round_trip() {
        for value in [0, -1, 1609459200123456] {
            let dt = Timestamp::from_microsecond(value).unwrap();
            let ts = UnixMicroseconds::from(dt);
            assert_eq!(serde_json::to_string(&ts).unwrap(), value.to_string());
            for json in [value.to_string(), format!(r#""{value}""#)] {
                let result: UnixMicroseconds = serde_json::from_str(&json).unwrap();
                assert_eq!(Timestamp::from(result), dt);
            }
        }
    }

    #[test]
    fn test_unix_nanoseconds_round_trip() {
        for value in [i64::MIN, -1, 0, 1609459200123456789, i64::MAX] {
            let dt = Timestamp::from_nanosecond(value.into()).unwrap();
            let ts = UnixNanoseconds::from(dt);
            assert_eq!(serde_json::to_string(&ts).unwrap(), value.to_string());
            for json in [value.to_string(), format!(r#""{value}""#)] {
                let result: UnixNanoseconds = serde_json::from_str(&json).unwrap();
                assert_eq!(Timestamp::from(result), dt);
            }
        }
    }

    // MARK: Range and precision

    #[test]
    fn test_unix_timestamps_reject_invalid_input() {
        for json in [r#""not-a-number""#, "18446744073709551615", "1.5"] {
            assert!(serde_json::from_str::<UnixSeconds>(json).is_err());
            assert!(serde_json::from_str::<UnixMilliseconds>(json).is_err());
            assert!(serde_json::from_str::<UnixMicroseconds>(json).is_err());
            assert!(serde_json::from_str::<UnixNanoseconds>(json).is_err());
        }
        for value in [i64::MIN, i64::MAX] {
            assert!(UnixSeconds::try_from(value).is_err());
            assert!(UnixMilliseconds::try_from(value).is_err());
            assert!(UnixMicroseconds::try_from(value).is_err());
            let json = value.to_string();
            assert!(serde_json::from_str::<UnixSeconds>(&json).is_err());
            assert!(serde_json::from_str::<UnixMilliseconds>(&json).is_err());
            assert!(serde_json::from_str::<UnixMicroseconds>(&json).is_err());
        }
    }

    #[test]
    fn test_unix_nanoseconds_serialize_out_of_range() {
        for dt in [Timestamp::MIN, Timestamp::MAX] {
            assert!(serde_json::to_string(&UnixNanoseconds::from(dt)).is_err());
        }
    }

    #[test]
    fn test_unix_timestamps_round_down_before_epoch() {
        let dt = Timestamp::from_nanosecond(-1).unwrap();
        assert_eq!(serde_json::to_string(&UnixSeconds::from(dt)).unwrap(), "-1");
        assert_eq!(
            serde_json::to_string(&UnixMilliseconds::from(dt)).unwrap(),
            "-1"
        );
        assert_eq!(
            serde_json::to_string(&UnixMicroseconds::from(dt)).unwrap(),
            "-1"
        );
    }
}
