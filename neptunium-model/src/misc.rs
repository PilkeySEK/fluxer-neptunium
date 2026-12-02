use serde::{Deserialize, Serialize};

/// A hexadecimal color represented as a `u32`. Colors in the API are usually represented by numbers.
#[derive(Serialize, Deserialize, Copy, Clone, Debug, PartialEq, Eq)]
#[serde(transparent)]
pub struct HexColor(u32);

impl HexColor {
    #[must_use]
    pub fn new(value: u32) -> Self {
        Self(value)
    }

    #[must_use]
    pub fn into_inner(self) -> u32 {
        self.0
    }

    /// Get the red part of this color, `0-255`.
    #[expect(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn red(&self) -> u8 {
        (self.into_inner() >> 16) as u8
    }

    /// Get the green part of this color, `0-255`.
    #[expect(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn green(&self) -> u8 {
        (self.into_inner() >> 8) as u8
    }

    /// Get the blue part of this color, `0-255`.
    #[expect(clippy::cast_possible_truncation)]
    #[must_use]
    pub fn blue(&self) -> u8 {
        self.into_inner() as u8
    }
}

impl From<u32> for HexColor {
    fn from(value: u32) -> Self {
        Self(value)
    }
}

macro_rules! serde_bitflags {
    ($name:ty, String($ty:ty)) => {
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                let s = String::deserialize(deserializer)?;
                Ok(Self::from_bits_truncate(
                    s.parse::<$ty>().map_err(serde::de::Error::custom)?,
                ))
            }
        }
        impl serde::Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                serializer.serialize_str(&self.bits().to_string())
            }
        }
    };
    ($name:ty, $ty:ty) => {
        impl<'de> serde::Deserialize<'de> for $name {
            fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
            where
                D: serde::Deserializer<'de>,
            {
                Ok(Self::from_bits_truncate(<$ty>::deserialize(deserializer)?))
            }
        }
        impl serde::Serialize for $name {
            fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
            where
                S: serde::Serializer,
            {
                <$ty as serde::Serialize>::serialize(&self.bits(), serializer)
            }
        }
    };
}

pub(crate) use serde_bitflags;

#[derive(Copy, Clone, Debug, PartialEq, Eq, Default)]
pub enum MissingOrNull<T> {
    #[default]
    Missing,
    Null,
    Some(T),
}

impl<T> MissingOrNull<T> {
    pub fn is_missing(&self) -> bool {
        matches!(self, Self::Missing)
    }
}

impl<T> From<MissingOrNull<T>> for Option<T> {
    fn from(value: MissingOrNull<T>) -> Self {
        match value {
            MissingOrNull::Missing | MissingOrNull::Null => None,
            MissingOrNull::Some(value) => Some(value),
        }
    }
}

impl<'a, T> From<&'a MissingOrNull<T>> for Option<&'a T> {
    fn from(value: &'a MissingOrNull<T>) -> Self {
        match value {
            MissingOrNull::Missing | MissingOrNull::Null => None,
            MissingOrNull::Some(value) => Some(value),
        }
    }
}

impl<T: Serialize> Serialize for MissingOrNull<T> {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        Option::<&T>::from(self).serialize(serializer)
    }
}

impl<'de, T: Deserialize<'de>> Deserialize<'de> for MissingOrNull<T> {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        let option = Option::<T>::deserialize(deserializer)?;
        Ok(match option {
            Some(value) => Self::Some(value),
            None => Self::Null,
        })
    }
}

pub(crate) mod either_missingornull {
    use either::Either;
    use serde::{Deserialize, Deserializer, Serialize, Serializer};

    use crate::misc::MissingOrNull;

    pub fn serialize<S: Serializer, L: Clone + Serialize, R: Clone + Serialize>(
        this: &MissingOrNull<Either<L, R>>,
        s: S,
    ) -> Result<S::Ok, S::Error> {
        let option = Option::<Either<L, R>>::from(this.clone());
        either::serde_untagged_optional::serialize(&option, s)
    }

    pub fn deserialize<'de, D: Deserializer<'de>, L: Deserialize<'de>, R: Deserialize<'de>>(
        d: D,
    ) -> Result<MissingOrNull<Either<L, R>>, D::Error> {
        let option = either::serde_untagged_optional::deserialize(d)?;
        Ok(if let Some(value) = option {
            MissingOrNull::Some(value)
        } else {
            MissingOrNull::Null
        })
    }
}
