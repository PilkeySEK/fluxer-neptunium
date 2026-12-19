use std::{
    collections::HashMap,
    num::NonZeroUsize,
    ops::{Deref, DerefMut},
};

use serde::{Deserialize, Serialize, de::Unexpected, ser::SerializeStruct};
use serde_json::Value;
use serde_repr::{Deserialize_repr, Serialize_repr};

use crate::{
    channel::thread::{
        ThreadAutoArchiveDuration, ThreadChannelData, ThreadFlags, ThreadMember, ThreadMetadata,
    },
    guild::permissions::Permissions,
    id::{
        Id,
        marker::{
            ChannelMarker, EmojiMarker, ForumTagMarker, GenericMarker, GuildMarker, MessageMarker,
            RoleMarker, UserMarker, WebhookMarker,
        },
    },
    misc::{ConstU16, serde_bitflags},
    time::duration::{Duration, Seconds},
    user::PartialUser,
};

pub mod message;
pub mod thread;

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum VoiceRegion {
    Automatic,
    Fixed(String),
}

impl<'de> Deserialize<'de> for VoiceRegion {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        // TODO: Make this more efficient by not deserializing into a value first
        let value = Value::deserialize(deserializer)?;

        match value {
            Value::Null => Ok(Self::Automatic),
            Value::String(s) => Ok(Self::Fixed(s)),
            // TODO: Maybe use unexpected instead but that is annoying to do
            _ => Err(serde::de::Error::custom("expected either a string or null")),
        }
    }
}

impl Serialize for VoiceRegion {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        match self {
            Self::Automatic => Value::Null.serialize(serializer),
            Self::Fixed(s) => s.serialize(serializer),
        }
    }
}

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ChannelPartialRecipient {
    pub username: String,
}

#[derive(Copy, Clone, Debug, PartialEq, Eq)]
pub enum PermissionOverwriteEntity {
    Role(Id<RoleMarker>),
    Member(Id<UserMarker>),
}

impl PermissionOverwriteEntity {
    #[must_use]
    pub fn type_as_u8(&self) -> u8 {
        match self {
            Self::Role(_) => 0,
            Self::Member(_) => 1,
        }
    }

    #[must_use]
    pub fn id(&self) -> Id<GenericMarker> {
        match self {
            Self::Role(id) => id.cast(),
            Self::Member(id) => id.cast(),
        }
    }
}

impl<'de> Deserialize<'de> for PermissionOverwriteEntity {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(serde::Deserialize)]
        struct Repr {
            id: Id<GenericMarker>,
            #[serde(rename = "type")]
            r#type: u8,
        }

        let repr = Repr::deserialize(deserializer)?;
        Ok(match repr.r#type {
            0 => Self::Role(repr.id.cast()),
            1 => Self::Member(repr.id.cast()),
            _ => {
                return Err(serde::de::Error::invalid_value(
                    Unexpected::Unsigned(repr.r#type.into()),
                    &"either 0 or 1",
                ));
            }
        })
    }
}

impl Serialize for PermissionOverwriteEntity {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let generic_id: Id<GenericMarker> = match self {
            Self::Member(id) => id.cast(),
            Self::Role(id) => id.cast(),
        };
        let mut s = serializer.serialize_struct("PermissionOverwriteEntity", 2)?;
        s.serialize_field("id", &generic_id)?;
        s.serialize_field(
            "type",
            &match self {
                Self::Role(_) => 0,
                Self::Member(_) => 1,
            },
        )?;
        s.end()
    }
}

#[derive(Serialize, Deserialize, Copy, Clone, Debug, PartialEq, Eq)]
pub struct PermissionOverwrite {
    /// The entity this overwrite applies to.
    #[serde(flatten)]
    pub entity: PermissionOverwriteEntity,
    pub allow: Permissions,
    pub deny: Permissions,
}

// https://github.com/fluxerapp/fluxer/blob/03813bbe17db008452f0f1be3090a7d2970a5447/packages/constants/src/ChannelConstants.tsx#L22
#[derive(Serialize_repr, Deserialize_repr, Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u16)]
pub enum ChannelType {
    GuildText = 0,
    Dm = 1,
    GuildVoice = 2,
    GroupDm = 3,
    GuildCategory = 4,
    GuildAnnouncement = 5,
    AnnouncementThread = 10,
    PublicThread = 11,
    PrivateThread = 12,
    GuildStageVoice = 13,
    GuildForum = 15,
    GuildMedia = 16,
    GuildLink = 998,
    DmPersonalNotes = 999,
}

/*
// TODO: flags
// TODO: Make this an enum instead maybe.
// Maybe find out why twilight does it in this way too (and not an enum)
#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Channel {
    /// The bitrate of the voice channel in bits per second.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub bitrate: Option<i32>,
    /// `None` if this is a DM channel.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub guild_id: Option<Id<GuildMarker>>,
    /// The icon hash of the channel (for group DMs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub icon: Option<String>,
    pub id: Id<ChannelMarker>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_message_id: Option<Id<MessageMarker>>,
    // ISO8601
    #[serde(skip_serializing_if = "Option::is_none")]
    pub last_pin_timestamp: Option<jiff::Timestamp>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    /// Custom nicknames for users in this channel (for group DMs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nicks: Option<HashMap<Id<UserMarker>, String>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub nsfw: Option<bool>,
    /// The ID of the owner of the channel (for group DMs).
    #[serde(skip_serializing_if = "Option::is_none")]
    pub owner_id: Option<Id<UserMarker>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub parent_id: Option<Id<ChannelMarker>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub permission_overwrites: Option<Vec<PermissionOverwrite>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub position: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rate_limit_per_user: Option<i32>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipients: Option<Vec<PartialUser>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub rtc_region: Option<VoiceRegion>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub topic: Option<String>,
    #[serde(rename = "type")]
    pub r#type: ChannelType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub url: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub user_limit: Option<i32>,
}
*/

#[derive(Serialize, Deserialize, Clone, Debug)]
pub struct ChannelPartial {
    pub id: Id<ChannelMarker>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub recipients: Option<Vec<ChannelPartialRecipient>>,
    // TODO: figure out what this number means (its the type of the channel)
    #[serde(rename = "type")]
    pub r#type: i32,
}

impl From<&Channel> for Id<ChannelMarker> {
    fn from(value: &Channel) -> Self {
        value.id
    }
}

impl From<&ChannelPartial> for Id<ChannelMarker> {
    fn from(value: &ChannelPartial) -> Self {
        value.id
    }
}

#[derive(Serialize, Deserialize, Copy, Clone, Debug, PartialEq, Eq)]
pub struct FollowedChannel {
    pub channel_id: Id<ChannelMarker>,
    pub webhook_id: Id<WebhookMarker>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum ContentWarningLevel {
    Inherit,
    ContentWarning(String),
}

impl<'de> Deserialize<'de> for ContentWarningLevel {
    fn deserialize<D>(deserializer: D) -> Result<Self, D::Error>
    where
        D: serde::Deserializer<'de>,
    {
        #[derive(Deserialize)]
        struct Repr {
            content_warning_level: u8,
            content_warning_text: Option<String>,
        }

        let repr = Repr::deserialize(deserializer)?;
        Ok(match repr.content_warning_level {
            0 => Self::Inherit,
            1 => Self::ContentWarning(repr.content_warning_text.ok_or(
                serde::de::Error::invalid_value(
                    Unexpected::Option,
                    &"expected content_warning_text to be set",
                ),
            )?),
            _ => {
                return Err(serde::de::Error::invalid_value(
                    Unexpected::Unsigned(repr.content_warning_level.into()),
                    &"either 0 or 1",
                ));
            }
        })
    }
}

impl Serialize for ContentWarningLevel {
    fn serialize<S>(&self, serializer: S) -> Result<S::Ok, S::Error>
    where
        S: serde::Serializer,
    {
        let mut s = serializer.serialize_struct("ContentWarningLevel", 2)?;
        s.serialize_field(
            "content_warning_level",
            &match self {
                Self::Inherit => 0,
                Self::ContentWarning(_) => 1,
            },
        )?;
        s.serialize_field(
            "content_warning_text",
            &match self {
                Self::Inherit => None,
                Self::ContentWarning(text) => Some(text),
            },
        )?;
        s.end()
    }
}

bitflags::bitflags! {
    #[derive(Copy, Clone, Debug, PartialEq, Eq)]
    pub struct ForumChannelFlags: u32 {
        const REQUIRE_TAG = 1 << 4;
        const HIDE_MEDIA_DOWNLOAD_OPTIONS = 1 << 15;
    }
}

serde_bitflags!(ForumChannelFlags, u32);

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ForumTag {
    pub id: Id<ForumTagMarker>,
    pub name: String,
    /// Whether only thread moderators can apply or remove the tag.
    pub moderated: bool,
    /// The ID of a custom emoji of the guild.
    pub emoji_id: Option<Id<EmojiMarker>>,
    /// A single unicode emoji.
    pub emoji_name: Option<String>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct ForumPostDefaultReaction {
    /// The ID of a custom emoji of the guild.
    pub emoji_id: Option<Id<EmojiMarker>>,
    /// A single unicode emoji.
    pub emoji_name: Option<String>,
}

#[derive(Serialize_repr, Deserialize_repr, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ForumPostSortOrder {
    LatestActivity = 0,
    CreationTime = 1,
}

#[derive(Serialize_repr, Deserialize_repr, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum ForumLayout {
    Default = 0,
    List = 1,
    Grid = 2,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(rename_all = "snake_case")]
pub enum ForumTagMatching {
    /// A post matches when it applies any of the searched tags.
    MatchSome,
    /// A post matches when it applies every searched tag.
    MatchAll,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Channel {
    pub id: Id<ChannelMarker>,
    // #[serde(rename = "type")]
    // pub r#type: ChannelType,
    #[serde(flatten)]
    pub data: ChannelData,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq)]
#[serde(untagged)]
pub enum ChannelData {
    GuildText {
        #[serde(rename = "type")]
        r#type: ConstU16<0>,
        guild_id: Id<GuildMarker>,
        name: String,
        topic: Option<String>,
        position: usize,
        /// The ID of the parent category.
        parent_id: Option<Id<ChannelMarker>>,
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
        // TODO: This could be a HashMap.
        permission_overwrites: Vec<PermissionOverwrite>,
        nsfw: bool,
        nsfw_override: Option<bool>,
        #[serde(flatten)]
        content_warning_level: ContentWarningLevel,
        #[serde(with = "crate::serde_utils::zero_is_option_duration_seconds")]
        rate_limit_per_user: Option<Duration<Seconds>>,
        /// Stored but not applied to new threads.
        #[serde(skip_serializing_if = "Option::is_none")]
        default_auto_archive_duration: Option<ThreadAutoArchiveDuration>,
        #[serde(skip_serializing_if = "Option::is_none")]
        default_thread_rate_limit_per_user: Option<Duration<Seconds>>,
        moderators_see_anonymous_votes: bool,
    },
    Dm {
        #[serde(rename = "type")]
        r#type: ConstU16<1>,
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
        /// The other recipients.
        recipients: Vec<PartialUser>,
    },
    GuildVoice {
        #[serde(rename = "type")]
        r#type: ConstU16<2>,
        guild_id: Id<GuildMarker>,
        name: String,
        topic: Option<String>,
        position: usize,
        parent_id: Option<Id<ChannelMarker>>,
        // TODO: Is this always present in practice?
        /// The bitrate in bits per second.
        bitrate: usize,
        #[serde(with = "crate::serde_utils::zero_is_option_usize")]
        user_limit: Option<NonZeroUsize>,
        voice_connection_limit: Option<usize>,
        rtc_region: VoiceRegion,
        rtc_p2p: bool,
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
        permission_overwrites: Vec<PermissionOverwrite>,
        nsfw: bool,
        nsfw_override: Option<bool>,
        #[serde(flatten)]
        content_warning_level: ContentWarningLevel,
        #[serde(with = "crate::serde_utils::zero_is_option_duration_seconds")]
        rate_limit_per_user: Option<Duration<Seconds>>,
        moderators_see_anonymous_votes: bool,
    },
    GuildStageVoice {
        #[serde(rename = "type")]
        r#type: ConstU16<13>,
        guild_id: Id<GuildMarker>,
        name: String,
        topic: Option<String>,
        position: usize,
        parent_id: Option<Id<ChannelMarker>>,
        // TODO: Is this always present in practice?
        /// The bitrate in bits per second.
        bitrate: usize,
        #[serde(with = "crate::serde_utils::zero_is_option_usize")]
        user_limit: Option<NonZeroUsize>,
        rtc_region: VoiceRegion,
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
        permission_overwrites: Vec<PermissionOverwrite>,
        nsfw: bool,
        nsfw_override: Option<bool>,
        #[serde(flatten)]
        content_warning_level: ContentWarningLevel,
        #[serde(with = "crate::serde_utils::zero_is_option_duration_seconds")]
        rate_limit_per_user: Option<Duration<Seconds>>,
    },
    GroupDm {
        #[serde(rename = "type")]
        r#type: ConstU16<3>,
        #[serde(skip_serializing_if = "Option::is_none")]
        name: Option<String>,
        /// The icon hash.
        icon: Option<String>,
        owner_id: Id<UserMarker>,
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
        /// The other recipients.
        recipients: Vec<PartialUser>,
        // TODO: Is this always present?
        #[serde(default)]
        nsfw: bool,
        /// `1`-`32` characters.
        nicks: HashMap<Id<UserMarker>, String>,
    },
    GuildCategory {
        #[serde(rename = "type")]
        r#type: ConstU16<4>,
        guild_id: Id<GuildMarker>,
        name: String,
        position: usize,
        permission_overwrites: Vec<PermissionOverwrite>,
        nsfw: bool,
        nsfw_override: Option<bool>,
        #[serde(flatten)]
        content_warning_level: ContentWarningLevel,
    },
    GuildAnnouncement {
        #[serde(rename = "type")]
        r#type: ConstU16<5>,
        guild_id: Id<GuildMarker>,
        name: String,
        topic: Option<String>,
        position: usize,
        /// The ID of the parent category.
        parent_id: Option<Id<ChannelMarker>>,
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
        // TODO: This could be a HashMap.
        permission_overwrites: Vec<PermissionOverwrite>,
        nsfw: bool,
        nsfw_override: Option<bool>,
        #[serde(flatten)]
        content_warning_level: ContentWarningLevel,
        #[serde(with = "crate::serde_utils::zero_is_option_duration_seconds")]
        rate_limit_per_user: Option<Duration<Seconds>>,
        /// Stored but not applied to new threads.
        #[serde(skip_serializing_if = "Option::is_none")]
        default_auto_archive_duration: Option<ThreadAutoArchiveDuration>,
        #[serde(skip_serializing_if = "Option::is_none")]
        default_thread_rate_limit_per_user: Option<Duration<Seconds>>,
        moderators_see_anonymous_votes: bool,
    },
    AnnouncementThread {
        #[serde(rename = "type")]
        r#type: ConstU16<10>,
        #[serde(flatten)]
        thread: ThreadChannelData,
    },
    PublicThread {
        #[serde(rename = "type")]
        r#type: ConstU16<11>,
        #[serde(flatten)]
        thread: ThreadChannelData,
    },
    PrivateThread {
        #[serde(rename = "type")]
        r#type: ConstU16<12>,
        #[serde(flatten)]
        thread: ThreadChannelData,
    },
    GuildForum {
        #[serde(rename = "type")]
        r#type: ConstU16<15>,
        guild_id: Id<GuildMarker>,
        name: String,
        topic: Option<String>,
        position: usize,
        /// The ID of the parent category.
        parent_id: Option<Id<ChannelMarker>>,
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
        // TODO: This could be a HashMap.
        permission_overwrites: Vec<PermissionOverwrite>,
        nsfw: bool,
        nsfw_override: Option<bool>,
        #[serde(flatten)]
        content_warning_level: ContentWarningLevel,
        #[serde(with = "crate::serde_utils::zero_is_option_duration_seconds")]
        rate_limit_per_user: Option<Duration<Seconds>>,
        /// Stored but not applied to new threads.
        #[serde(skip_serializing_if = "Option::is_none")]
        default_auto_archive_duration: Option<ThreadAutoArchiveDuration>,
        #[serde(skip_serializing_if = "Option::is_none")]
        default_thread_rate_limit_per_user: Option<Duration<Seconds>>,
        available_tags: Vec<ForumTag>,
        default_reaction_emoji: Option<ForumPostDefaultReaction>,
        default_sort_order: Option<ForumPostSortOrder>,
        default_forum_layout: ForumLayout,
        default_tag_setting: ForumTagMatching,
        flags: ForumChannelFlags,
        moderators_see_anonymous_votes: bool,
    },
    GuildMedia {
        #[serde(rename = "type")]
        r#type: ConstU16<16>,
        guild_id: Id<GuildMarker>,
        name: String,
        topic: Option<String>,
        position: usize,
        /// The ID of the parent category.
        parent_id: Option<Id<ChannelMarker>>,
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
        // TODO: This could be a HashMap.
        permission_overwrites: Vec<PermissionOverwrite>,
        nsfw: bool,
        nsfw_override: Option<bool>,
        #[serde(flatten)]
        content_warning_level: ContentWarningLevel,
        #[serde(with = "crate::serde_utils::zero_is_option_duration_seconds")]
        rate_limit_per_user: Option<Duration<Seconds>>,
        /// Stored but not applied to new threads.
        #[serde(skip_serializing_if = "Option::is_none")]
        default_auto_archive_duration: Option<ThreadAutoArchiveDuration>,
        #[serde(skip_serializing_if = "Option::is_none")]
        default_thread_rate_limit_per_user: Option<Duration<Seconds>>,
        available_tags: Vec<ForumTag>,
        default_reaction_emoji: Option<ForumPostDefaultReaction>,
        default_sort_order: Option<ForumPostSortOrder>,
        default_tag_setting: ForumTagMatching,
        flags: ForumChannelFlags,
        moderators_see_anonymous_votes: bool,
    },
    GuildLink {
        #[serde(rename = "type")]
        r#type: ConstU16<998>,
        guild_id: Id<GuildMarker>,
        name: String,
        url: String,
        position: usize,
        parent_id: Option<Id<ChannelMarker>>,
        // TODO: This could be a HashMap.
        permission_overwrites: Vec<PermissionOverwrite>,
        nsfw: bool,
        nsfw_override: Option<bool>,
        #[serde(flatten)]
        content_warning_level: ContentWarningLevel,
    },
    DmPersonalNotes {
        #[serde(rename = "type")]
        r#type: ConstU16<999>,
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
    },
}

impl Deref for Channel {
    type Target = ChannelData;
    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl DerefMut for Channel {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

macro_rules! gen_getters {
    ($name:ident, $name_mut:ident; $ty:ty; $($($contains:ident),+)?; $($doesnt_contain:ident),+ $(; $($special_contains:pat),+)?) => {
        pub fn $name(&self) -> Option<&$ty> {
            match self {
                $($(
                    ChannelData::$contains { $name, .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                $(
                    ChannelData::$doesnt_contain { .. }
                )|+ => { None },
            }
        }

        pub fn $name_mut(&mut self) -> Option<&mut $ty> {
            match self {
                $($(
                    ChannelData::$contains { $name, .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                $(
                    ChannelData::$doesnt_contain { .. }
                )|+ => { None },
            }
        }
    };
    (!double_option; $name:ident, $name_mut:ident; $ty:ty; $($contains:ident),+; $($doesnt_contain:ident),+ $(; $($special_contains:pat),+ $(=> $($special_doesnt_contain:pat),+)?)?) => {
        pub fn $name(&self) -> Option<&$ty> {
            match self {
                $(
                    ChannelData::$contains { $name: Some($name), .. }
                )|+ $(| $($special_contains)|+)? => { Some($name) },
                $(
                    ChannelData::$doesnt_contain { .. }
                )|+ | $(
                    ChannelData::$contains { $name: None, .. }
                )|+ $($(| $($special_doesnt_contain)|+)?)? => { None },
            }
        }

        pub fn $name_mut(&mut self) -> Option<&mut $ty> {
            match self {
                $(
                    ChannelData::$contains { $name: Some($name), .. }
                )|+ $(| $($special_contains)|+)? => { Some($name) },
                $(
                    ChannelData::$doesnt_contain { .. }
                )|+ | $(
                    ChannelData::$contains { $name: None, .. }
                )|+ $($(| $($special_doesnt_contain)|+)?)? => { None },
            }
        }
    };
    (!thread; $name:ident, $name_mut:ident; $ty:ty; $($($contains:ident),+)?; $($doesnt_contain:ident),+ $(; $($special_contains:pat),+)?) => {
        pub fn $name(&self) -> Option<&$ty> {
            match self {
                ChannelData::AnnouncementThread { thread: ThreadChannelData { $name, .. }, .. } |
                ChannelData::PublicThread { thread: ThreadChannelData { $name, .. }, .. } |
                ChannelData::PrivateThread { thread: ThreadChannelData { $name, .. }, .. }
                $(| $(
                    ChannelData::$contains { $name, .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                $(
                    ChannelData::$doesnt_contain { .. }
                )|+ => { None },
            }
        }

        pub fn $name_mut(&mut self) -> Option<&mut $ty> {
            match self {
                ChannelData::AnnouncementThread { thread: ThreadChannelData { $name, .. }, .. } |
                ChannelData::PublicThread { thread: ThreadChannelData { $name, .. }, .. } |
                ChannelData::PrivateThread { thread: ThreadChannelData { $name, .. }, .. }
                $(| $(
                    ChannelData::$contains { $name, .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                $(
                    ChannelData::$doesnt_contain { .. }
                )|+ => { None },
            }
        }
    };
    (!thread; !double_option; $name:ident, $name_mut:ident; $ty:ty; $($($contains:ident),+)?; $($doesnt_contain:ident),+ $(; $($special_contains:pat),+)?) => {
        pub fn $name(&self) -> Option<&$ty> {
            match self {
                ChannelData::AnnouncementThread { thread: ThreadChannelData { $name: Some($name), .. }, .. } |
                ChannelData::PublicThread { thread: ThreadChannelData { $name: Some($name), .. }, .. } |
                ChannelData::PrivateThread { thread: ThreadChannelData { $name: Some($name), .. }, .. }
                $(| $(
                    ChannelData::$contains { $name: Some($name), .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                ChannelData::AnnouncementThread { thread: ThreadChannelData { $name: None, .. }, .. } |
                ChannelData::PublicThread { thread: ThreadChannelData { $name: None, .. }, .. } |
                ChannelData::PrivateThread { thread: ThreadChannelData { $name: None, .. }, .. } |
                $(
                    ChannelData::$doesnt_contain { .. }
                )|+ => { None },
            }
        }

        pub fn $name_mut(&mut self) -> Option<&mut $ty> {
            match self {
                ChannelData::AnnouncementThread { thread: ThreadChannelData { $name: Some($name), .. }, .. } |
                ChannelData::PublicThread { thread: ThreadChannelData { $name: Some($name), .. }, .. } |
                ChannelData::PrivateThread { thread: ThreadChannelData { $name: Some($name), .. }, .. }
                $(| $(
                    ChannelData::$contains { $name: Some($name), .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                ChannelData::AnnouncementThread { thread: ThreadChannelData { $name: None, .. }, .. } |
                ChannelData::PublicThread { thread: ThreadChannelData { $name: None, .. }, .. } |
                ChannelData::PrivateThread { thread: ThreadChannelData { $name: None, .. }, .. } |
                $(
                    ChannelData::$doesnt_contain { .. }
                )|+ => { None },
            }
        }
    };
}

impl ChannelData {
    gen_getters!(
        !thread;
        guild_id,
        guild_id_mut;
        Id<GuildMarker>;
        GuildText, GuildVoice, GuildStageVoice, GuildCategory, GuildAnnouncement, GuildForum, GuildMedia, GuildLink;
        Dm, GroupDm, DmPersonalNotes
    );
    gen_getters!(
        !thread;
        name,
        name_mut;
        String;
        GuildText, GuildVoice, GuildStageVoice, GuildCategory, GuildAnnouncement, GuildForum, GuildMedia, GuildLink;
        Dm, GroupDm, DmPersonalNotes
    );
    gen_getters!(
        !double_option;
        topic,
        topic_mut;
        String;
        GuildText, GuildVoice, GuildStageVoice, GuildAnnouncement, GuildForum, GuildMedia;
        Dm, GroupDm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread, GuildCategory, GuildLink
    );
    gen_getters!(
        url,
        url_mut;
        String;
        GuildLink;
        GuildText, GuildVoice, GuildStageVoice, GuildAnnouncement, GuildForum, GuildMedia, Dm, GroupDm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread, GuildCategory
    );
    gen_getters!(
        !double_option;
        icon,
        icon_mut;
        String;
        GroupDm;
        GuildText, GuildVoice, GuildStageVoice, GuildAnnouncement, GuildForum, GuildMedia, Dm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread, GuildCategory, GuildLink
    );
    gen_getters!(
        !thread;
        owner_id,
        owner_id_mut;
        Id<UserMarker>;
        GroupDm;
        GuildText, GuildVoice, GuildStageVoice, GuildAnnouncement, GuildForum, GuildMedia, Dm, DmPersonalNotes, GuildCategory, GuildLink
    );
    gen_getters!(
        position,
        position_mut;
        usize;
        GuildText, GuildVoice, GuildStageVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildCategory, GuildLink;
        GroupDm, Dm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread
    );
    gen_getters!(
        !double_option;
        parent_id,
        parent_id_mut;
        Id<ChannelMarker>;
        GuildText, GuildVoice, GuildStageVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildLink;
        Dm, GroupDm, DmPersonalNotes, GuildCategory;
        Self::AnnouncementThread { thread: ThreadChannelData { parent_id, .. }, .. }, Self::PublicThread { thread: ThreadChannelData { parent_id, .. }, .. }, Self::PrivateThread { thread: ThreadChannelData { parent_id, .. }, .. }
    );
    gen_getters!(
        bitrate,
        bitrate_mut;
        usize;
        GuildVoice, GuildStageVoice;
        GuildText, GuildAnnouncement, GuildForum, GuildMedia, GuildLink, Dm, GroupDm, DmPersonalNotes, GuildCategory, AnnouncementThread, PublicThread, PrivateThread
    );
    gen_getters!(
        !double_option;
        user_limit,
        user_limit_mut;
        NonZeroUsize;
        GuildVoice, GuildStageVoice;
        GuildText, GuildAnnouncement, GuildForum, GuildMedia, GuildLink, Dm, GroupDm, DmPersonalNotes, GuildCategory, AnnouncementThread, PublicThread, PrivateThread
    );
    gen_getters!(
        !double_option;
        voice_connection_limit,
        voice_connection_limit_mut;
        usize;
        GuildVoice;
        GuildStageVoice, GuildText, GuildAnnouncement, GuildForum, GuildMedia, GuildLink, Dm, GroupDm, DmPersonalNotes, GuildCategory, AnnouncementThread, PublicThread, PrivateThread
    );
    gen_getters!(
        rtc_region,
        rtc_region_mut;
        VoiceRegion;
        GuildVoice, GuildStageVoice;
        GuildText, GuildAnnouncement, GuildForum, GuildMedia, GuildLink, Dm, GroupDm, DmPersonalNotes, GuildCategory, AnnouncementThread, PublicThread, PrivateThread
    );
    gen_getters!(
        rtc_p2p,
        rtc_p2p_mut;
        bool;
        GuildVoice;
        GuildStageVoice, GuildText, GuildAnnouncement, GuildForum, GuildMedia, GuildLink, Dm, GroupDm, DmPersonalNotes, GuildCategory, AnnouncementThread, PublicThread, PrivateThread
    );
    gen_getters!(
        moderators_see_anonymous_votes,
        moderators_see_anonymous_votes_mut;
        bool;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia;
        GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread
    );
    gen_getters!(
        !double_option;
        last_message_id,
        last_message_id_mut;
        Id<MessageMarker>;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice, Dm, GroupDm, DmPersonalNotes;
        GuildLink, GuildCategory;
        Self::AnnouncementThread { thread: ThreadChannelData { last_message_id: Some(last_message_id), .. }, .. }, Self::PublicThread { thread: ThreadChannelData { last_message_id: Some(last_message_id), .. }, .. }, Self::PrivateThread { thread: ThreadChannelData { last_message_id: Some(last_message_id), .. }, .. }
        => Self::AnnouncementThread { thread: ThreadChannelData { last_message_id: None, .. }, .. }, Self::PublicThread { thread: ThreadChannelData { last_message_id: None, .. }, .. }, Self::PrivateThread { thread: ThreadChannelData { last_message_id: None, .. }, .. }
    );
    gen_getters!(
        !double_option;
        last_pin_timestamp,
        last_pin_timestamp_mut;
        jiff::Timestamp;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice, Dm, GroupDm, DmPersonalNotes;
        GuildLink, GuildCategory;
        Self::AnnouncementThread { thread: ThreadChannelData { last_pin_timestamp: Some(last_pin_timestamp), .. }, .. }, Self::PublicThread { thread: ThreadChannelData { last_pin_timestamp: Some(last_pin_timestamp), .. }, .. }, Self::PrivateThread { thread: ThreadChannelData { last_pin_timestamp: Some(last_pin_timestamp), .. }, .. }
        => Self::AnnouncementThread { thread: ThreadChannelData { last_pin_timestamp: None, .. }, .. }, Self::PublicThread { thread: ThreadChannelData { last_pin_timestamp: None, .. }, .. }, Self::PrivateThread { thread: ThreadChannelData { last_pin_timestamp: None, .. }, .. }
    );
    gen_getters!(
        permission_overwrites,
        permission_overwrites_mut;
        Vec<PermissionOverwrite>;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice, GuildLink, GuildCategory;
        AnnouncementThread, PublicThread, PrivateThread, Dm, GroupDm, DmPersonalNotes
    );
    gen_getters!(
        recipients,
        recipients_mut;
        Vec<PartialUser>;
        Dm, GroupDm;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice, GuildLink, GuildCategory, AnnouncementThread, PublicThread, PrivateThread, DmPersonalNotes
    );
    gen_getters!(
        nsfw,
        nsfw_mut;
        bool;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice, GuildLink, GuildCategory;
        AnnouncementThread, PublicThread, PrivateThread, Dm, GroupDm, DmPersonalNotes
    );
    gen_getters!(
        !double_option;
        nsfw_override,
        nsfw_override_mut;
        bool;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice, GuildLink, GuildCategory;
        AnnouncementThread, PublicThread, PrivateThread, Dm, GroupDm, DmPersonalNotes
    );
    gen_getters!(
        content_warning_level,
        content_warning_level_mut;
        ContentWarningLevel;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice, GuildLink, GuildCategory;
        AnnouncementThread, PublicThread, PrivateThread, Dm, GroupDm, DmPersonalNotes
    );
    gen_getters!(
        !thread;
        rate_limit_per_user,
        rate_limit_per_user_mut;
        Option<Duration<Seconds>>;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice;
        GuildLink, GuildCategory, Dm, GroupDm, DmPersonalNotes
    );
    gen_getters!(
        nicks,
        nicks_mut;
        HashMap<Id<UserMarker>, String>;
        GroupDm;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice, GuildLink, GuildCategory, AnnouncementThread, PublicThread, PrivateThread, Dm, DmPersonalNotes
    );
    gen_getters!(
        thread_flags,
        thread_flags_mut;
        ThreadFlags;
        ;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes;
        Self::AnnouncementThread { thread: ThreadChannelData { flags: thread_flags, .. }, .. }, Self::PublicThread { thread: ThreadChannelData { flags: thread_flags, .. }, .. }, Self::PrivateThread { thread: ThreadChannelData { flags: thread_flags, .. }, .. }
    );
    gen_getters!(
        forum_channel_flags,
        forum_channel_flags_mut;
        ForumChannelFlags;
        ;
        GuildText, GuildVoice, GuildAnnouncement, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread;
        Self::GuildForum { flags: forum_channel_flags, .. }, Self::GuildMedia { flags: forum_channel_flags, .. }
    );
    gen_getters!(
        !thread;
        thread_metadata,
        thread_metadata_mut;
        ThreadMetadata;
        ;
        GuildText, GuildVoice, GuildAnnouncement, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, GuildForum, GuildMedia
    );
    gen_getters!(
        !thread;
        message_count,
        message_count_mut;
        usize;
        ;
        GuildText, GuildVoice, GuildAnnouncement, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, GuildForum, GuildMedia
    );
    gen_getters!(
        !thread;
        total_message_sent,
        total_message_sent_mut;
        usize;
        ;
        GuildText, GuildVoice, GuildAnnouncement, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, GuildForum, GuildMedia
    );
    gen_getters!(
        !thread;
        !double_option;
        applied_tags,
        applied_tags_mut;
        Vec<Id<ForumTagMarker>>;
        ;
        GuildText, GuildVoice, GuildAnnouncement, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, GuildForum, GuildMedia
    );
    gen_getters!(
        !thread;
        !double_option;
        member_ids_preview,
        member_ids_preview_mut;
        Vec<Id<UserMarker>>;
        ;
        GuildText, GuildVoice, GuildAnnouncement, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, GuildForum, GuildMedia
    );
    gen_getters!(
        !thread;
        !double_option;
        member,
        member_mut;
        ThreadMember;
        ;
        GuildText, GuildVoice, GuildAnnouncement, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, GuildForum, GuildMedia
    );
    gen_getters!(
        !double_option;
        default_thread_rate_limit_per_user,
        default_thread_rate_limit_per_user_mut;
        Duration<Seconds>;
        GuildText, GuildForum, GuildMedia, GuildAnnouncement;
        GuildVoice, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread
    );
    gen_getters!(
        available_tags,
        available_tags_mut;
        Vec<ForumTag>;
        GuildForum, GuildMedia;
        GuildVoice, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread, GuildText, GuildAnnouncement
    );
    gen_getters!(
        !double_option;
        default_reaction_emoji,
        default_reaction_emoji_mut;
        ForumPostDefaultReaction;
        GuildForum, GuildMedia;
        GuildVoice, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread, GuildText, GuildAnnouncement
    );
    gen_getters!(
        !double_option;
        default_sort_order,
        default_sort_order_mut;
        ForumPostSortOrder;
        GuildForum, GuildMedia;
        GuildVoice, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread, GuildText, GuildAnnouncement
    );
    gen_getters!(
        default_forum_layout,
        default_forum_layout_mut;
        ForumLayout;
        GuildForum;
        GuildMedia, GuildVoice, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread, GuildText, GuildAnnouncement
    );
    gen_getters!(
        default_tag_setting,
        default_tag_setting_mut;
        ForumTagMatching;
        GuildForum, GuildMedia;
        GuildVoice, GuildStageVoice, GuildCategory, GuildLink, Dm, GroupDm, DmPersonalNotes, AnnouncementThread, PublicThread, PrivateThread, GuildText, GuildAnnouncement
    );
}
