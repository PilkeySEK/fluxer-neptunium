pub mod zero_is_option_duration_seconds {
    use std::time::Duration;

    use serde::{Deserialize, Serialize};

    use neptunium_model::time::duration::Seconds;

    #[expect(clippy::ref_option)]
    pub fn serialize<S: serde::Serializer>(
        value: &Option<neptunium_model::time::duration::Duration<Seconds>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match value {
            Some(num) => num.serialize(serializer),
            None => 0.serialize(serializer),
        }
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<neptunium_model::time::duration::Duration<Seconds>>, D::Error> {
        let duration =
            neptunium_model::time::duration::Duration::<Seconds>::deserialize(deserializer)?;
        Ok(
            if duration
                == neptunium_model::time::duration::Duration::<Seconds>::from(Duration::ZERO)
            {
                None
            } else {
                Some(duration)
            },
        )
    }
}
