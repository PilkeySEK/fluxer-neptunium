use serde::de::{Expected, Unexpected};

pub mod zero_is_option_usize {
    use std::num::NonZeroUsize;

    use serde::{Deserialize, Serialize};

    #[expect(clippy::ref_option, clippy::trivially_copy_pass_by_ref)]
    pub fn serialize<S: serde::Serializer>(
        value: &Option<NonZeroUsize>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match value {
            Some(num) => num.serialize(serializer),
            None => 0.serialize(serializer),
        }
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<NonZeroUsize>, D::Error> {
        let num = usize::deserialize(deserializer)?;
        Ok(NonZeroUsize::new(num))
    }
}

pub mod zero_is_option_duration_seconds {
    use std::time::Duration;

    use serde::{Deserialize, Serialize};

    use crate::time::duration::Seconds;

    #[expect(clippy::ref_option)]
    pub fn serialize<S: serde::Serializer>(
        value: &Option<crate::time::duration::Duration<Seconds>>,
        serializer: S,
    ) -> Result<S::Ok, S::Error> {
        match value {
            Some(num) => num.serialize(serializer),
            None => 0.serialize(serializer),
        }
    }

    pub fn deserialize<'de, D: serde::Deserializer<'de>>(
        deserializer: D,
    ) -> Result<Option<crate::time::duration::Duration<Seconds>>, D::Error> {
        let duration = crate::time::duration::Duration::<Seconds>::deserialize(deserializer)?;
        Ok(
            if duration == crate::time::duration::Duration::<Seconds>::from(Duration::ZERO) {
                None
            } else {
                Some(duration)
            },
        )
    }
}

#[derive(Copy, Clone, Debug, PartialEq, Eq, Hash)]
pub struct ConstU16<const N: u16>;

impl<const N: u16> ConstU16<N> {
    #[must_use]
    pub const fn get_value(self) -> u16 {
        N
    }
}

impl<const N: u16> serde::Serialize for ConstU16<N> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        N.serialize(serializer)
    }
}

impl<'de, const N: u16> serde::Deserialize<'de> for ConstU16<N> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let deserialized_value = u16::deserialize(deserializer)?;
        if deserialized_value == N {
            Ok(Self)
        } else {
            Err(serde::de::Error::invalid_value(
                Unexpected::Unsigned(deserialized_value as u64),
                &Self,
            ))
        }
    }
}

impl<const N: u16> Expected for ConstU16<N> {
    fn fmt(&self, formatter: &mut std::fmt::Formatter) -> std::fmt::Result {
        formatter.write_fmt(format_args!("the number {N}"))
    }
}
