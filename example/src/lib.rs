use jiff::civil::{date, Time};
use jiff::fmt::temporal::Pieces;
use prost_types::Timestamp;
use serde::{Deserialize, Deserializer, Serialize, Serializer};

const MIN_TIMESTAMP_SECONDS: i64 = -62_135_596_800;
const MAX_TIMESTAMP_SECONDS: i64 = 253_402_300_799;

pub fn serialize_timestamp<S>(value: &Option<Timestamp>, serializer: S) -> Result<S::Ok, S::Error>
where
    S: Serializer,
{
    let value = value
        .as_ref()
        .map(format_timestamp)
        .transpose()
        .map_err(serde::ser::Error::custom)?;
    value.serialize(serializer)
}

pub fn deserialize_timestamp<'de, D>(deserializer: D) -> Result<Option<Timestamp>, D::Error>
where
    D: Deserializer<'de>,
{
    let value = Option::<String>::deserialize(deserializer)?;
    value
        .map(|value| {
            let pieces = Pieces::parse(&value).map_err(serde::de::Error::custom)?;
            let time = pieces
                .time()
                .ok_or_else(|| serde::de::Error::custom("timestamp is missing a time"))?;
            let offset = pieces
                .to_numeric_offset()
                .ok_or_else(|| serde::de::Error::custom("timestamp is missing a UTC offset"))?;
            // Civil dates cover the last day of year 9999, unlike jiff::Timestamp.
            let midnight = date(1970, 1, 1).duration_until(pieces.date());
            let timestamp = Timestamp {
                seconds: midnight.as_secs() + Time::MIN.duration_until(time).as_secs()
                    - i64::from(offset.seconds()),
                nanos: time.subsec_nanosecond(),
            };
            validate_timestamp(&timestamp).map_err(serde::de::Error::custom)?;
            Ok(timestamp)
        })
        .transpose()
}

fn format_timestamp(value: &Timestamp) -> Result<String, &'static str> {
    validate_timestamp(value)?;
    Ok(value.to_string())
}

fn validate_timestamp(value: &Timestamp) -> Result<(), &'static str> {
    if !(MIN_TIMESTAMP_SECONDS..=MAX_TIMESTAMP_SECONDS).contains(&value.seconds) {
        return Err("timestamp seconds are outside the protobuf range");
    }
    if !(0..1_000_000_000).contains(&value.nanos) {
        return Err("timestamp nanos are outside the protobuf range");
    }
    Ok(())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[derive(Debug, Deserialize, PartialEq, Serialize)]
    struct Message {
        #[serde(
            serialize_with = "crate::serialize_timestamp",
            deserialize_with = "crate::deserialize_timestamp"
        )]
        timestamp: Option<Timestamp>,
    }

    #[test]
    fn timestamp_uses_rfc3339_json_and_round_trips() {
        let message = Message {
            timestamp: Some(Timestamp {
                seconds: 1,
                nanos: 250_000_000,
            }),
        };

        let json = serde_json::to_string(&message).unwrap();
        assert_eq!(json, r#"{"timestamp":"1970-01-01T00:00:01.250Z"}"#);
        assert_eq!(serde_json::from_str::<Message>(&json).unwrap(), message);
    }

    #[test]
    fn pre_epoch_fraction_uses_nonnegative_nanos() {
        let message: Message =
            serde_json::from_str(r#"{"timestamp":"1970-01-01T00:59:59.000001+01:00"}"#).unwrap();
        assert_eq!(
            message.timestamp,
            Some(Timestamp {
                seconds: -1,
                nanos: 1_000
            })
        );
        assert_eq!(
            serde_json::to_string(&message).unwrap(),
            r#"{"timestamp":"1969-12-31T23:59:59.000001Z"}"#
        );
    }

    #[test]
    fn timestamp_endpoints_round_trip() {
        for (seconds, nanos, text) in [
            (MIN_TIMESTAMP_SECONDS, 0, "0001-01-01T00:00:00Z"),
            (
                MAX_TIMESTAMP_SECONDS,
                999_999_999,
                "9999-12-31T23:59:59.999999999Z",
            ),
        ] {
            let message = Message {
                timestamp: Some(Timestamp { seconds, nanos }),
            };
            let json = format!(r#"{{"timestamp":"{text}"}}"#);
            assert_eq!(serde_json::to_string(&message).unwrap(), json);
            assert_eq!(serde_json::from_str::<Message>(&json).unwrap(), message);
        }
    }

    #[test]
    fn timestamp_rejects_values_outside_the_protobuf_range() {
        let invalid = Message {
            timestamp: Some(Timestamp {
                seconds: 0,
                nanos: -1,
            }),
        };
        assert!(serde_json::to_string(&invalid).is_err());
        assert!(
            serde_json::from_str::<Message>(r#"{"timestamp":"0000-01-01T00:00:00Z"}"#).is_err()
        );
    }
}
