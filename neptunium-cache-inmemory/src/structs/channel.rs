use std::{
    collections::HashMap,
    num::NonZeroUsize,
    ops::{Deref, DerefMut},
    sync::Arc,
};

use neptunium_model::{
    channel::{
        Channel, ChannelData, ChannelType, ContentWarningLevel, ForumChannelFlags, ForumLayout,
        ForumPostDefaultReaction, ForumPostSortOrder, ForumTag, ForumTagMatching,
        PermissionOverwrite, VoiceRegion,
        thread::{ThreadAutoArchiveDuration, ThreadFlags, ThreadMetadata},
    },
    id::{
        Id,
        marker::{ChannelMarker, ForumTagMarker, GuildMarker, MessageMarker, UserMarker},
    },
    misc::ConstU16,
    time::duration::{Duration, Seconds},
    user::PartialUser,
};

use crate::{Cache, CacheValue, Cached, CachedThreadChannelData, CachedThreadMember};

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedChannel {
    pub id: Id<ChannelMarker>,
    pub r#type: ChannelType,
    pub data: CachedChannelData,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub enum CachedChannelData {
    GuildText {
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
        content_warning_level: ContentWarningLevel,
        rate_limit_per_user: Option<Duration<Seconds>>,
        /// Stored but not applied to new threads.
        default_auto_archive_duration: Option<ThreadAutoArchiveDuration>,
        default_thread_rate_limit_per_user: Option<Duration<Seconds>>,
        moderators_see_anonymous_votes: bool,
    },
    Dm {
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
        /// The other recipients.
        recipients: Vec<Cached<PartialUser>>,
    },
    GuildVoice {
        guild_id: Id<GuildMarker>,
        name: String,
        topic: Option<String>,
        position: usize,
        parent_id: Option<Id<ChannelMarker>>,
        // TODO: Is this always present in practice?
        /// The bitrate in bits per second.
        bitrate: usize,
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
        content_warning_level: ContentWarningLevel,
        rate_limit_per_user: Option<Duration<Seconds>>,
        moderators_see_anonymous_votes: bool,
    },
    GuildStageVoice {
        guild_id: Id<GuildMarker>,
        name: String,
        topic: Option<String>,
        position: usize,
        parent_id: Option<Id<ChannelMarker>>,
        // TODO: Is this always present in practice?
        /// The bitrate in bits per second.
        bitrate: usize,
        user_limit: Option<NonZeroUsize>,
        rtc_region: VoiceRegion,
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
        permission_overwrites: Vec<PermissionOverwrite>,
        nsfw: bool,
        nsfw_override: Option<bool>,
        content_warning_level: ContentWarningLevel,
        rate_limit_per_user: Option<Duration<Seconds>>,
    },
    GroupDm {
        name: Option<String>,
        /// The icon hash.
        icon: Option<String>,
        owner_id: Id<UserMarker>,
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
        /// The other recipients.
        recipients: Vec<Cached<PartialUser>>,
        // TODO: Is this always present?
        nsfw: bool,
        /// `1`-`32` characters.
        nicks: HashMap<Id<UserMarker>, String>,
    },
    GuildCategory {
        guild_id: Id<GuildMarker>,
        name: String,
        position: usize,
        permission_overwrites: Vec<PermissionOverwrite>,
        nsfw: bool,
        nsfw_override: Option<bool>,
        content_warning_level: ContentWarningLevel,
    },
    GuildAnnouncement {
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
        content_warning_level: ContentWarningLevel,
        rate_limit_per_user: Option<Duration<Seconds>>,
        /// Stored but not applied to new threads.
        default_auto_archive_duration: Option<ThreadAutoArchiveDuration>,
        default_thread_rate_limit_per_user: Option<Duration<Seconds>>,
        moderators_see_anonymous_votes: bool,
    },
    AnnouncementThread(CachedThreadChannelData),
    PublicThread(CachedThreadChannelData),
    PrivateThread(CachedThreadChannelData),
    GuildForum {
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
        content_warning_level: ContentWarningLevel,
        rate_limit_per_user: Option<Duration<Seconds>>,
        /// Stored but not applied to new threads.
        default_auto_archive_duration: Option<ThreadAutoArchiveDuration>,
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
        content_warning_level: ContentWarningLevel,
        rate_limit_per_user: Option<Duration<Seconds>>,
        /// Stored but not applied to new threads.
        default_auto_archive_duration: Option<ThreadAutoArchiveDuration>,
        default_thread_rate_limit_per_user: Option<Duration<Seconds>>,
        available_tags: Vec<ForumTag>,
        default_reaction_emoji: Option<ForumPostDefaultReaction>,
        default_sort_order: Option<ForumPostSortOrder>,
        default_tag_setting: ForumTagMatching,
        flags: ForumChannelFlags,
        moderators_see_anonymous_votes: bool,
    },
    GuildLink {
        guild_id: Id<GuildMarker>,
        name: String,
        url: String,
        position: usize,
        parent_id: Option<Id<ChannelMarker>>,
        // TODO: This could be a HashMap.
        permission_overwrites: Vec<PermissionOverwrite>,
        nsfw: bool,
        nsfw_override: Option<bool>,
        content_warning_level: ContentWarningLevel,
    },
    DmPersonalNotes {
        last_message_id: Option<Id<MessageMarker>>,
        // ISO8601
        last_pin_timestamp: Option<jiff::Timestamp>,
    },
}

impl From<(Channel, &Arc<Cache>)> for CachedChannel {
    #[expect(clippy::too_many_lines)]
    fn from((value, cache): (Channel, &Arc<Cache>)) -> Self {
        let (cached_data, r#type) = match value.data {
            ChannelData::GuildText {
                r#type: _,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                moderators_see_anonymous_votes,
            } => (
                CachedChannelData::GuildText {
                    guild_id,
                    name,
                    topic,
                    position,
                    parent_id,
                    last_message_id,
                    last_pin_timestamp,
                    permission_overwrites,
                    nsfw,
                    nsfw_override,
                    content_warning_level,
                    rate_limit_per_user,
                    default_auto_archive_duration,
                    default_thread_rate_limit_per_user,
                    moderators_see_anonymous_votes,
                },
                ChannelType::GuildText,
            ),
            ChannelData::Dm {
                r#type: _,
                last_message_id,
                last_pin_timestamp,
                recipients,
            } => (
                CachedChannelData::Dm {
                    last_message_id,
                    last_pin_timestamp,
                    recipients: recipients
                        .into_iter()
                        .map(|recipient| recipient.insert_and_return(cache))
                        .collect(),
                },
                ChannelType::Dm,
            ),
            ChannelData::GuildVoice {
                r#type: _,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                bitrate,
                user_limit,
                voice_connection_limit,
                rtc_region,
                rtc_p2p,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                moderators_see_anonymous_votes,
            } => (
                CachedChannelData::GuildVoice {
                    guild_id,
                    name,
                    topic,
                    position,
                    parent_id,
                    bitrate,
                    user_limit,
                    voice_connection_limit,
                    rtc_region,
                    rtc_p2p,
                    last_message_id,
                    last_pin_timestamp,
                    permission_overwrites,
                    nsfw,
                    nsfw_override,
                    content_warning_level,
                    rate_limit_per_user,
                    moderators_see_anonymous_votes,
                },
                ChannelType::GuildVoice,
            ),
            ChannelData::GuildStageVoice {
                r#type: _,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                bitrate,
                user_limit,
                rtc_region,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
            } => (
                CachedChannelData::GuildStageVoice {
                    guild_id,
                    name,
                    topic,
                    position,
                    parent_id,
                    bitrate,
                    user_limit,
                    rtc_region,
                    last_message_id,
                    last_pin_timestamp,
                    permission_overwrites,
                    nsfw,
                    nsfw_override,
                    content_warning_level,
                    rate_limit_per_user,
                },
                ChannelType::GuildStageVoice,
            ),
            ChannelData::GroupDm {
                r#type: _,
                name,
                icon,
                owner_id,
                last_message_id,
                last_pin_timestamp,
                recipients,
                nsfw,
                nicks,
            } => (
                CachedChannelData::GroupDm {
                    name,
                    icon,
                    owner_id,
                    last_message_id,
                    last_pin_timestamp,
                    recipients: recipients
                        .into_iter()
                        .map(|recipient| recipient.insert_and_return(cache))
                        .collect(),
                    nsfw,
                    nicks,
                },
                ChannelType::GroupDm,
            ),
            ChannelData::GuildCategory {
                r#type: _,
                guild_id,
                name,
                position,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
            } => (
                CachedChannelData::GuildCategory {
                    guild_id,
                    name,
                    position,
                    permission_overwrites,
                    nsfw,
                    nsfw_override,
                    content_warning_level,
                },
                ChannelType::GuildCategory,
            ),
            ChannelData::GuildAnnouncement {
                r#type: _,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                moderators_see_anonymous_votes,
            } => (
                CachedChannelData::GuildAnnouncement {
                    guild_id,
                    name,
                    topic,
                    position,
                    parent_id,
                    last_message_id,
                    last_pin_timestamp,
                    permission_overwrites,
                    nsfw,
                    nsfw_override,
                    content_warning_level,
                    rate_limit_per_user,
                    default_auto_archive_duration,
                    default_thread_rate_limit_per_user,
                    moderators_see_anonymous_votes,
                },
                ChannelType::GuildAnnouncement,
            ),
            ChannelData::AnnouncementThread { r#type: _, thread } => (
                CachedChannelData::AnnouncementThread((thread, cache).into()),
                ChannelType::AnnouncementThread,
            ),
            ChannelData::PublicThread { r#type: _, thread } => (
                CachedChannelData::PublicThread((thread, cache).into()),
                ChannelType::PublicThread,
            ),
            ChannelData::PrivateThread { r#type: _, thread } => (
                CachedChannelData::PrivateThread((thread, cache).into()),
                ChannelType::PrivateThread,
            ),
            ChannelData::GuildForum {
                r#type: _,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                available_tags,
                default_reaction_emoji,
                default_sort_order,
                default_forum_layout,
                default_tag_setting,
                flags,
                moderators_see_anonymous_votes,
            } => (
                CachedChannelData::GuildForum {
                    guild_id,
                    name,
                    topic,
                    position,
                    parent_id,
                    last_message_id,
                    last_pin_timestamp,
                    permission_overwrites,
                    nsfw,
                    nsfw_override,
                    content_warning_level,
                    rate_limit_per_user,
                    default_auto_archive_duration,
                    default_thread_rate_limit_per_user,
                    available_tags,
                    default_reaction_emoji,
                    default_sort_order,
                    default_forum_layout,
                    default_tag_setting,
                    flags,
                    moderators_see_anonymous_votes,
                },
                ChannelType::GuildForum,
            ),
            ChannelData::GuildMedia {
                r#type: _,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                available_tags,
                default_reaction_emoji,
                default_sort_order,
                default_tag_setting,
                flags,
                moderators_see_anonymous_votes,
            } => (
                CachedChannelData::GuildMedia {
                    guild_id,
                    name,
                    topic,
                    position,
                    parent_id,
                    last_message_id,
                    last_pin_timestamp,
                    permission_overwrites,
                    nsfw,
                    nsfw_override,
                    content_warning_level,
                    rate_limit_per_user,
                    default_auto_archive_duration,
                    default_thread_rate_limit_per_user,
                    available_tags,
                    default_reaction_emoji,
                    default_sort_order,
                    default_tag_setting,
                    flags,
                    moderators_see_anonymous_votes,
                },
                ChannelType::GuildMedia,
            ),
            ChannelData::GuildLink {
                r#type: _,
                guild_id,
                name,
                url,
                position,
                parent_id,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
            } => (
                CachedChannelData::GuildLink {
                    guild_id,
                    name,
                    url,
                    position,
                    parent_id,
                    permission_overwrites,
                    nsfw,
                    nsfw_override,
                    content_warning_level,
                },
                ChannelType::GuildLink,
            ),
            ChannelData::DmPersonalNotes {
                r#type: _,
                last_message_id,
                last_pin_timestamp,
            } => (
                CachedChannelData::DmPersonalNotes {
                    last_message_id,
                    last_pin_timestamp,
                },
                ChannelType::DmPersonalNotes,
            ),
        };

        Self {
            id: value.id,
            r#type,
            data: cached_data,
        }
    }
}

impl From<CachedChannel> for Channel {
    #[expect(clippy::too_many_lines)]
    fn from(value: CachedChannel) -> Self {
        let data = match value.data {
            CachedChannelData::GuildText {
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                moderators_see_anonymous_votes,
            } => ChannelData::GuildText {
                r#type: ConstU16::<0>,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                moderators_see_anonymous_votes,
            },
            CachedChannelData::Dm {
                last_message_id,
                last_pin_timestamp,
                recipients,
            } => ChannelData::Dm {
                r#type: ConstU16::<1>,
                last_message_id,
                last_pin_timestamp,
                recipients: recipients
                    .into_iter()
                    .map(|recipient| recipient.clone_inner())
                    .collect(),
            },
            CachedChannelData::GuildVoice {
                guild_id,
                name,
                topic,
                position,
                parent_id,
                bitrate,
                user_limit,
                voice_connection_limit,
                rtc_region,
                rtc_p2p,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                moderators_see_anonymous_votes,
            } => ChannelData::GuildVoice {
                r#type: ConstU16::<2>,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                bitrate,
                user_limit,
                voice_connection_limit,
                rtc_region,
                rtc_p2p,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                moderators_see_anonymous_votes,
            },
            CachedChannelData::GuildStageVoice {
                guild_id,
                name,
                topic,
                position,
                parent_id,
                bitrate,
                user_limit,
                rtc_region,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
            } => ChannelData::GuildStageVoice {
                r#type: ConstU16::<13>,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                bitrate,
                user_limit,
                rtc_region,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
            },
            CachedChannelData::GroupDm {
                name,
                icon,
                owner_id,
                last_message_id,
                last_pin_timestamp,
                recipients,
                nsfw,
                nicks,
            } => ChannelData::GroupDm {
                r#type: ConstU16::<3>,
                name,
                icon,
                owner_id,
                last_message_id,
                last_pin_timestamp,
                recipients: recipients
                    .into_iter()
                    .map(|recipient| recipient.clone_inner())
                    .collect(),
                nsfw,
                nicks,
            },
            CachedChannelData::GuildCategory {
                guild_id,
                name,
                position,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
            } => ChannelData::GuildCategory {
                r#type: ConstU16::<4>,
                guild_id,
                name,
                position,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
            },
            CachedChannelData::GuildAnnouncement {
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                moderators_see_anonymous_votes,
            } => ChannelData::GuildAnnouncement {
                r#type: ConstU16::<5>,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                moderators_see_anonymous_votes,
            },
            CachedChannelData::AnnouncementThread(thread) => ChannelData::AnnouncementThread {
                r#type: ConstU16::<10>,
                thread: thread.into(),
            },
            CachedChannelData::PublicThread(thread) => ChannelData::PublicThread {
                r#type: ConstU16::<11>,
                thread: thread.into(),
            },
            CachedChannelData::PrivateThread(thread) => ChannelData::PrivateThread {
                r#type: ConstU16::<12>,
                thread: thread.into(),
            },
            CachedChannelData::GuildForum {
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                available_tags,
                default_reaction_emoji,
                default_sort_order,
                default_forum_layout,
                default_tag_setting,
                flags,
                moderators_see_anonymous_votes,
            } => ChannelData::GuildForum {
                r#type: ConstU16::<15>,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                available_tags,
                default_reaction_emoji,
                default_sort_order,
                default_forum_layout,
                default_tag_setting,
                flags,
                moderators_see_anonymous_votes,
            },
            CachedChannelData::GuildMedia {
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                available_tags,
                default_reaction_emoji,
                default_sort_order,
                default_tag_setting,
                flags,
                moderators_see_anonymous_votes,
            } => ChannelData::GuildMedia {
                r#type: ConstU16::<16>,
                guild_id,
                name,
                topic,
                position,
                parent_id,
                last_message_id,
                last_pin_timestamp,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
                rate_limit_per_user,
                default_auto_archive_duration,
                default_thread_rate_limit_per_user,
                available_tags,
                default_reaction_emoji,
                default_sort_order,
                default_tag_setting,
                flags,
                moderators_see_anonymous_votes,
            },
            CachedChannelData::GuildLink {
                guild_id,
                name,
                url,
                position,
                parent_id,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
            } => ChannelData::GuildLink {
                r#type: ConstU16::<998>,
                guild_id,
                name,
                url,
                position,
                parent_id,
                permission_overwrites,
                nsfw,
                nsfw_override,
                content_warning_level,
            },
            CachedChannelData::DmPersonalNotes {
                last_message_id,
                last_pin_timestamp,
            } => ChannelData::DmPersonalNotes {
                r#type: ConstU16::<999>,
                last_message_id,
                last_pin_timestamp,
            },
        };

        Self { id: value.id, data }
    }
}

impl Deref for CachedChannel {
    type Target = CachedChannelData;
    fn deref(&self) -> &Self::Target {
        &self.data
    }
}

impl DerefMut for CachedChannel {
    fn deref_mut(&mut self) -> &mut Self::Target {
        &mut self.data
    }
}

macro_rules! gen_getters {
    ($name:ident, $name_mut:ident; $ty:ty; $($($contains:ident),+)?; $($doesnt_contain:ident),+ $(; $($special_contains:pat),+)?) => {
        pub fn $name(&self) -> Option<&$ty> {
            match self {
                $($(
                    Self::$contains { $name, .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                $(
                    Self::$doesnt_contain { .. }
                )|+ => { None },
            }
        }

        pub fn $name_mut(&mut self) -> Option<&mut $ty> {
            match self {
                $($(
                    Self::$contains { $name, .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                $(
                    Self::$doesnt_contain { .. }
                )|+ => { None },
            }
        }
    };
    (!double_option; $name:ident, $name_mut:ident; $ty:ty; $($contains:ident),+; $($doesnt_contain:ident),+ $(; $($special_contains:pat),+ $(=> $($special_doesnt_contain:pat),+)?)?) => {
        pub fn $name(&self) -> Option<&$ty> {
            match self {
                $(
                    Self::$contains { $name: Some($name), .. }
                )|+ $(| $($special_contains)|+)? => { Some($name) },
                $(
                    Self::$doesnt_contain { .. }
                )|+ | $(
                    Self::$contains { $name: None, .. }
                )|+ $($(| $($special_doesnt_contain)|+)?)? => { None },
            }
        }

        pub fn $name_mut(&mut self) -> Option<&mut $ty> {
            match self {
                $(
                    Self::$contains { $name: Some($name), .. }
                )|+ $(| $($special_contains)|+)? => { Some($name) },
                $(
                    Self::$doesnt_contain { .. }
                )|+ | $(
                    Self::$contains { $name: None, .. }
                )|+ $($(| $($special_doesnt_contain)|+)?)? => { None },
            }
        }
    };
    (!thread; $name:ident, $name_mut:ident; $ty:ty; $($($contains:ident),+)?; $($doesnt_contain:ident),+ $(; $($special_contains:pat),+)?) => {
        pub fn $name(&self) -> Option<&$ty> {
            match self {
                Self::AnnouncementThread(CachedThreadChannelData { $name, .. }) |
                Self::PublicThread(CachedThreadChannelData { $name, .. }) |
                Self::PrivateThread(CachedThreadChannelData { $name, .. })
                $(| $(
                    Self::$contains { $name, .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                $(
                    Self::$doesnt_contain { .. }
                )|+ => { None },
            }
        }

        pub fn $name_mut(&mut self) -> Option<&mut $ty> {
            match self {
                Self::AnnouncementThread(CachedThreadChannelData { $name, .. }) |
                Self::PublicThread(CachedThreadChannelData { $name, .. }) |
                Self::PrivateThread(CachedThreadChannelData { $name, .. })
                $(| $(
                    Self::$contains { $name, .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                $(
                    Self::$doesnt_contain { .. }
                )|+ => { None },
            }
        }
    };
    (!thread; !double_option; $name:ident, $name_mut:ident; $ty:ty; $($($contains:ident),+)?; $($doesnt_contain:ident),+ $(; $($special_contains:pat),+)?) => {
        pub fn $name(&self) -> Option<&$ty> {
            match self {
                Self::AnnouncementThread(CachedThreadChannelData { $name: Some($name), .. }) |
                Self::PublicThread(CachedThreadChannelData { $name: Some($name), .. }) |
                Self::PrivateThread(CachedThreadChannelData { $name: Some($name), .. })
                $(| $(
                    Self::$contains { $name: Some($name), .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                Self::AnnouncementThread(CachedThreadChannelData { $name: None, .. }) |
                Self::PublicThread(CachedThreadChannelData { $name: None, .. }) |
                Self::PrivateThread(CachedThreadChannelData { $name: None, .. }) |
                $(
                    Self::$doesnt_contain { .. }
                )|+ $(| $(
                    Self::$contains { $name: None, .. }
                )|+)? => { None },
            }
        }

        pub fn $name_mut(&mut self) -> Option<&mut $ty> {
            match self {
                Self::AnnouncementThread(CachedThreadChannelData { $name: Some($name), .. }) |
                Self::PublicThread(CachedThreadChannelData { $name: Some($name), .. }) |
                Self::PrivateThread(CachedThreadChannelData { $name: Some($name), .. })
                $(| $(
                    Self::$contains { $name: Some($name), .. }
                )|+)? $(| $($special_contains)|+)? => { Some($name) },
                Self::AnnouncementThread(CachedThreadChannelData { $name: None, .. }) |
                Self::PublicThread(CachedThreadChannelData { $name: None, .. }) |
                Self::PrivateThread(CachedThreadChannelData { $name: None, .. }) |
                $(
                    Self::$doesnt_contain { .. }
                )|+ $(| $(
                    Self::$contains { $name: None, .. }
                )|+)? => { None },
            }
        }
    };
}

impl CachedChannelData {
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
        Self::AnnouncementThread(CachedThreadChannelData { parent_id, .. }), Self::PublicThread(CachedThreadChannelData { parent_id, .. }), Self::PrivateThread(CachedThreadChannelData { parent_id, .. })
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
        !thread;
        !double_option;
        last_message_id,
        last_message_id_mut;
        Id<MessageMarker>;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice, Dm, GroupDm, DmPersonalNotes;
        GuildLink, GuildCategory
    );
    gen_getters!(
        !thread;
        !double_option;
        last_pin_timestamp,
        last_pin_timestamp_mut;
        jiff::Timestamp;
        GuildText, GuildVoice, GuildAnnouncement, GuildForum, GuildMedia, GuildStageVoice, Dm, GroupDm, DmPersonalNotes;
        GuildLink, GuildCategory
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
        Vec<Cached<PartialUser>>;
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
        Self::AnnouncementThread(CachedThreadChannelData { flags: thread_flags, .. }), Self::PublicThread(CachedThreadChannelData { flags: thread_flags, .. }), Self::PrivateThread(CachedThreadChannelData { flags: thread_flags, .. })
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
        CachedThreadMember;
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
