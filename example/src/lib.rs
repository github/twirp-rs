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
            let timestamp = value
                .parse::<jiff::Timestamp>()
                .map_err(serde::de::Error::custom)?;
            let timestamp = Timestamp {
                seconds: timestamp.as_second(),
                nanos: timestamp.subsec_nanosecond(),
            };
            validate_timestamp(&timestamp).map_err(serde::de::Error::custom)?;
            Ok(timestamp)
        })
        .transpose()
}

fn format_timestamp(value: &Timestamp) -> Result<String, String> {
    validate_timestamp(value).map_err(str::to_owned)?;
    let nanoseconds = i128::from(value.seconds) * 1_000_000_000 + i128::from(value.nanos);
    Ok(jiff::Timestamp::from_nanosecond(nanoseconds)
        .map_err(|error| error.to_string())?
        .to_string())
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
        assert_eq!(json, r#"{"timestamp":"1970-01-01T00:00:01.25Z"}"#);
        assert_eq!(serde_json::from_str::<Message>(&json).unwrap(), message);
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
