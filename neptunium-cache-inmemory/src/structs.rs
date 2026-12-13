use std::{collections::HashMap, sync::Arc};

use neptunium_http::endpoints::{
    channel::{ActiveGuildThreads, ArchivedThreads, SearchThreadsResponse},
    users::{MutualGuild, UserProfileFullResponse},
};
use neptunium_model::{
    channel::{
        Channel, ChannelData, ChannelType, ContentWarningLevel, ForumChannelFlags, ForumLayout,
        ForumPostDefaultReaction, ForumPostSortOrder, ForumTag, ForumTagMatching,
        PermissionOverwrite, VoiceRegion,
        message::{
            ChannelMention, Message, MessageCall, MessageFlags, MessageReaction, MessageReference,
            MessageSnapshot, MessageType, StickerItem, attachment::MessageAttachment, embed::Embed,
            nonce::Nonce,
        },
        thread::{
            ThreadAutoArchiveDuration, ThreadChannel, ThreadChannelData, ThreadFlags, ThreadMember,
            ThreadMemberFlags, ThreadMetadata, ThreadType,
        },
    },
    gateway::payload::incoming::{
        ThreadCreate, ThreadListSync, ThreadMemberListItem, ThreadMemberListItemPresence,
        ThreadMemberListUpdate, ThreadMemberUpdate, ThreadMembersUpdate, UserPremiumType,
    },
    guild::{
        bans::GuildBan,
        member::{GuildMember, GuildMemberProfile, GuildMemberProfileFlags},
        permissions::{GuildRole, Permissions, RoleIcon},
    },
    id::{
        Id,
        marker::{
            ChannelMarker, ForumTagMarker, GuildMarker, MessageMarker, RoleMarker, UserMarker,
            WebhookMarker,
        },
    },
    misc::{ConstU16, HexColor},
    time::duration::{Duration, Seconds},
    user::{PartialUser, UserConnection, UserProfileData, settings::GuildMuteConfiguration},
};

use crate::{
    Cache, CacheValue, Cached,
    gateway::cached_payload::{cache_option_vec, cache_vec},
};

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
        user_limit: Option<Duration<Seconds>>,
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
        user_limit: Option<Duration<Seconds>>,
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

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedThreadChannel {
    pub r#type: ThreadType,
    /// A thread started from a message has the ID of that message.
    pub id: Id<ChannelMarker>,
    pub data: CachedThreadChannelData,
}

impl From<(ThreadChannel, &Arc<Cache>)> for CachedThreadChannel {
    fn from((value, cache): (ThreadChannel, &Arc<Cache>)) -> Self {
        Self {
            r#type: value.r#type,
            id: value.id,
            data: (value.data, cache).into(),
        }
    }
}

impl From<CachedThreadChannel> for ThreadChannel {
    fn from(value: CachedThreadChannel) -> Self {
        Self {
            id: value.id,
            r#type: value.r#type,
            data: value.data.into(),
        }
    }
}

/// Does not include `type` and `id`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedThreadChannelData {
    pub guild_id: Id<GuildMarker>,
    pub name: String,
    pub owner_id: Id<UserMarker>,
    /// The parent channel.
    pub parent_id: Id<ChannelMarker>,
    pub last_message_id: Option<Id<MessageMarker>>,
    // ISO8601
    pub last_pin_timestamp: Option<jiff::Timestamp>,
    pub rate_limit_per_user: Option<Duration<Seconds>>,
    pub flags: ThreadFlags,
    pub thread_metadata: ThreadMetadata,
    /// The number of messages in the thread.
    pub message_count: usize,
    /// The number of messages ever sent in the thread.
    pub total_message_sent: usize,
    /// Counted up to `50`.
    pub member_count: usize,
    pub applied_tags: Option<Vec<Id<ForumTagMarker>>>,
    /// IDs of the latest members to join a forum post.
    pub member_ids_preview: Option<Vec<Id<UserMarker>>>,
    pub member: Option<CachedThreadMember>,
}

impl From<(ThreadChannelData, &Arc<Cache>)> for CachedThreadChannelData {
    fn from((value, cache): (ThreadChannelData, &Arc<Cache>)) -> Self {
        Self {
            guild_id: value.guild_id,
            name: value.name,
            owner_id: value.owner_id,
            parent_id: value.parent_id,
            last_message_id: value.last_message_id,
            last_pin_timestamp: value.last_pin_timestamp,
            rate_limit_per_user: value.rate_limit_per_user,
            flags: value.flags,
            thread_metadata: value.thread_metadata,
            message_count: value.message_count,
            total_message_sent: value.total_message_sent,
            member_count: value.member_count,
            applied_tags: value.applied_tags,
            member_ids_preview: value.member_ids_preview,
            member: value
                .member
                .map(|member| (member, value.guild_id, cache).into()),
        }
    }
}

impl From<CachedThreadChannelData> for ThreadChannelData {
    fn from(value: CachedThreadChannelData) -> Self {
        Self {
            guild_id: value.guild_id,
            name: value.name,
            owner_id: value.owner_id,
            parent_id: value.parent_id,
            last_message_id: value.last_message_id,
            last_pin_timestamp: value.last_pin_timestamp,
            rate_limit_per_user: value.rate_limit_per_user,
            flags: value.flags,
            thread_metadata: value.thread_metadata,
            message_count: value.message_count,
            total_message_sent: value.total_message_sent,
            member_count: value.member_count,
            applied_tags: value.applied_tags,
            member_ids_preview: value.member_ids_preview,
            member: value.member.map(Into::into),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedMessage {
    pub id: Id<MessageMarker>,
    pub channel_id: Id<ChannelMarker>,
    pub author: Cached<PartialUser>,
    pub webhook_id: Option<Id<WebhookMarker>>,
    pub r#type: MessageType,
    pub flags: MessageFlags,
    pub content: String,
    pub timestamp: jiff::Timestamp,
    pub edited_timestamp: Option<jiff::Timestamp>,
    pub pinned: bool,
    /// Whether the message mentions everyone.
    pub mention_everyone: bool,
    /// Whether the message requested text-to-speech.
    /// Echoed from the create request, so a message read through any other operation always reports false.
    pub tts: bool,
    pub mentions: Vec<Cached<PartialUser>>,
    pub mention_roles: Vec<Id<RoleMarker>>,
    // TODO: Maybe cache ChannelMention?
    pub mention_channels: Option<Vec<ChannelMention>>,
    /// Users referenced by non-notifying content, embed and snapshot text.
    pub users: Option<Vec<Cached<PartialUser>>>,
    pub embeds: Vec<Embed>,
    pub attachments: Vec<MessageAttachment>,
    pub stickers: Vec<StickerItem>,
    pub reactions: Option<Vec<MessageReaction>>,
    pub message_reference: Option<MessageReference>,
    pub message_snapshots: Option<Vec<MessageSnapshot>>,
    pub nonce: Option<Nonce>,
    pub call: Option<MessageCall>,
    pub referenced_message: Option<Cached<CachedMessage>>,
    pub thread: Option<ThreadChannel>,
}

impl CachedMessage {
    #[must_use]
    pub fn from_message(value: Message, cache: &Arc<Cache>) -> Self {
        // To make rust happy, we need to destructure
        let Message {
            attachments,
            author,
            call,
            channel_id,
            content,
            edited_timestamp,
            embeds,
            flags,
            id,
            mention_everyone,
            mention_roles,
            mentions,
            message_reference,
            message_snapshots,
            nonce,
            pinned,
            reactions,
            stickers,
            timestamp,
            tts,
            r#type,
            webhook_id,
            referenced_message,
            mention_channels,
            users,
            thread,
        } = value;
        Self {
            attachments,
            author: author.insert_and_return(cache),
            call,
            channel_id,
            content,
            edited_timestamp,
            embeds,
            flags,
            id,
            mention_everyone,
            mention_roles,
            mentions: cache_vec!(mentions, cache),
            message_reference,
            message_snapshots,
            nonce,
            pinned,
            reactions,
            stickers,
            timestamp,
            tts,
            r#type,
            webhook_id,
            referenced_message: referenced_message.map(|referenced_message| {
                CachedMessage::from_message(*referenced_message, cache).insert_and_return(cache)
            }),
            mention_channels,
            users: cache_option_vec!(users, cache),
            thread,
        }
    }
}

impl From<CachedMessage> for Message {
    fn from(value: CachedMessage) -> Self {
        let author = value.author.clone_inner();
        Message {
            attachments: value.attachments,
            author,
            call: value.call,
            channel_id: value.channel_id,
            content: value.content,
            edited_timestamp: value.edited_timestamp,
            embeds: value.embeds,
            flags: value.flags,
            id: value.id,
            mention_everyone: value.mention_everyone,
            mention_roles: value.mention_roles,
            mentions: value
                .mentions
                .into_iter()
                .map(|mention| mention.clone_inner())
                .collect(),
            message_reference: value.message_reference,
            message_snapshots: value.message_snapshots,
            nonce: value.nonce,
            pinned: value.pinned,
            reactions: value.reactions,
            stickers: value.stickers,
            timestamp: value.timestamp,
            tts: value.tts,
            r#type: value.r#type,
            webhook_id: value.webhook_id,
            referenced_message: value
                .referenced_message
                .map(|message| Box::new(message.clone_inner().into())),
            mention_channels: value.mention_channels,
            users: value
                .users
                .map(|users| users.into_iter().map(|user| user.clone_inner()).collect()),
            thread: value.thread,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedGuildMember {
    pub accent_color: Option<HexColor>,
    pub avatar: Option<String>,
    pub banner: Option<String>,
    /// Timestamp until which the member is timed out.
    pub communication_disabled_until: Option<jiff::Timestamp>,
    pub deaf: bool,
    pub joined_at: jiff::Timestamp,
    pub mute: bool,
    pub nick: Option<String>,
    pub profile_flags: Option<GuildMemberProfileFlags>,
    pub roles: Vec<Id<RoleMarker>>,
    pub user: Cached<PartialUser>,
    pub guild_id: Id<GuildMarker>,
    pub id: Id<UserMarker>,
}

impl CachedGuildMember {
    pub fn from_guild_member(
        guild_member: GuildMember,
        guild_id: Id<GuildMarker>,
        cache: &Arc<Cache>,
    ) -> Self {
        let cached_user = guild_member.user.insert_and_return(cache);
        let id = cached_user.load().id;
        Self {
            accent_color: guild_member.accent_color,
            avatar: guild_member.avatar,
            banner: guild_member.banner,
            communication_disabled_until: guild_member.communication_disabled_until,
            deaf: guild_member.deaf,
            joined_at: guild_member.joined_at,
            mute: guild_member.mute,
            nick: guild_member.nick,
            profile_flags: guild_member.profile_flags,
            roles: guild_member.roles,
            user: cached_user,
            guild_id,
            id,
        }
    }

    /// See [`PartialUser::creation_date`] for details.
    ///
    /// [`PartialUser::creation_date`]: neptunium_model::user::PartialUser::creation_date
    #[must_use]
    pub fn creation_date(&self) -> jiff::Timestamp {
        self.user.creation_date()
    }
}

impl From<CachedGuildMember> for GuildMember {
    fn from(value: CachedGuildMember) -> Self {
        let user = value.user.clone_inner();
        Self {
            accent_color: value.accent_color,
            avatar: value.avatar,
            banner: value.banner,
            communication_disabled_until: value.communication_disabled_until,
            deaf: value.deaf,
            joined_at: value.joined_at,
            mute: value.mute,
            nick: value.nick,
            profile_flags: value.profile_flags,
            roles: value.roles,
            user,
        }
    }
}

pub struct CachedUserProfileFullResponse {
    pub user: Cached<PartialUser>,
    pub user_profile: Cached<UserProfileData>,
    pub guild_member: Option<Cached<CachedGuildMember>>,
    pub guild_member_profile: Option<Cached<GuildMemberProfile>>,
    pub premium_type: Option<UserPremiumType>,
    pub premium_since: Option<jiff::Timestamp>,
    /// Visionary ID.
    pub premium_lifetime_seqence: Option<u32>,
    pub mutual_friends: Option<Vec<Cached<PartialUser>>>,
    pub mutual_guilds: Option<Vec<MutualGuild>>,
    pub connected_accounts: Option<Vec<UserConnection>>,
}

impl CachedUserProfileFullResponse {
    pub fn from_user_profile_full_response(
        value: UserProfileFullResponse,
        guild_id: Option<Id<GuildMarker>>,
        cache: &Arc<Cache>,
    ) -> Self {
        let user_id = value.user.id;
        let user = value.user.insert_and_return(cache);
        let user_profile = (user_id, value.user_profile).insert_and_return(cache);
        let guild_member = if let Some(guild_id) = guild_id {
            value.guild_member.map(|member| {
                CachedGuildMember::from_guild_member(member, guild_id, cache)
                    .insert_and_return(cache)
            })
        } else {
            None
        };
        let guild_member_profile = if let Some(guild_id) = guild_id {
            value
                .guild_member_profile
                .map(|profile| (user_id, guild_id, profile).insert_and_return(cache))
        } else {
            None
        };
        let mutual_friends = cache_option_vec!(value.mutual_friends, cache);

        Self {
            user,
            user_profile,
            guild_member,
            guild_member_profile,
            premium_type: value.premium_type,
            premium_since: value.premium_since,
            premium_lifetime_seqence: value.premium_lifetime_seqence,
            mutual_friends,
            mutual_guilds: value.mutual_guilds,
            connected_accounts: value.connected_accounts,
        }
    }
}

impl From<&CachedChannel> for Id<ChannelMarker> {
    fn from(value: &CachedChannel) -> Self {
        value.id
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedGuildRole {
    pub id: Id<RoleMarker>,
    pub name: String,
    pub permissions: Permissions,
    pub position: usize,
    pub color: HexColor,
    pub icon: Option<RoleIcon>,
    pub hoist: bool,
    pub hoist_position: Option<usize>,
    pub mentionable: bool,
    pub guild_id: Id<GuildMarker>,
}

impl CachedGuildRole {
    #[must_use]
    pub fn from_guild_role(value: GuildRole, guild_id: Id<GuildMarker>) -> Self {
        Self {
            id: value.id,
            name: value.name,
            permissions: value.permissions,
            position: value.position,
            color: value.color,
            icon: value.icon,
            hoist: value.hoist,
            hoist_position: value.hoist_position,
            mentionable: value.mentionable,
            guild_id,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedThreadMember {
    /// The ID of the thread.
    /// Omitted on the member of a thread in `Ready`, `GuildCreate`, and `GuildSync`.
    pub thread_id: Option<Id<ChannelMarker>>,
    /// Omitted on the member of a thread in `Ready`, `GuildCreate`, and `GuildSync`.
    pub user_id: Option<Id<UserMarker>>,
    /// The time the user last joined the thread.
    pub join_timestamp: jiff::Timestamp,
    pub flags: ThreadMemberFlags,
    /// Whether the user muted the thread.
    /// Present only on the caller's own membership.
    pub muted: Option<bool>,
    ///  In an HTTP response, present only when the request sets `with_member` and the user is still a guild member.
    /// `ThreadMembersUpdate` defines it on each `added_members` entry.
    pub mute_config: Option<GuildMuteConfiguration>,
    ///  In an HTTP response, present only when the request sets `with_member` and the user is still a guild member.
    /// `ThreadMembersUpdate` defines it on each `added_members` entry.
    pub guild_member: Option<Cached<CachedGuildMember>>,
}

impl From<(ThreadMember, Id<GuildMarker>, &Arc<Cache>)> for CachedThreadMember {
    fn from((member, guild_id, cache): (ThreadMember, Id<GuildMarker>, &Arc<Cache>)) -> Self {
        Self {
            thread_id: member.thread_id,
            user_id: member.user_id,
            join_timestamp: member.join_timestamp,
            flags: member.flags,
            muted: member.muted,
            mute_config: member.mute_config,
            guild_member: member.guild_member.map(|member| {
                CachedGuildMember::from_guild_member(member, guild_id, cache)
                    .insert_and_return(cache)
            }),
        }
    }
}

impl From<CachedThreadMember> for ThreadMember {
    fn from(value: CachedThreadMember) -> Self {
        Self {
            thread_id: value.thread_id,
            user_id: value.user_id,
            join_timestamp: value.join_timestamp,
            flags: value.flags,
            muted: value.muted,
            mute_config: value.mute_config,
            guild_member: value.guild_member.map(|member| member.clone_inner().into()),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedThreadCreate {
    pub thread: Cached<ThreadChannel>,
    /// `Some(true)` when the thread was just created, `None` when the session was added to an existing thread.
    pub newly_created: Option<bool>,
    /// The session's own membership.
    pub member: Option<CachedThreadMember>,
}

impl From<(ThreadCreate, &Arc<Cache>)> for CachedThreadCreate {
    fn from((event, cache): (ThreadCreate, &Arc<Cache>)) -> Self {
        Self {
            member: event
                .member
                .map(|member| (member, event.thread.data.guild_id, cache).into()),
            thread: event.thread.insert_and_return(cache),
            newly_created: event.newly_created,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedThreadListSync {
    pub guild_id: Id<GuildMarker>,
    /// `None` for the whole guild.
    pub channel_ids: Option<Vec<Id<ChannelMarker>>>,
    pub threads: Vec<Cached<ThreadChannel>>,
    pub members: Vec<CachedThreadMember>,
}

impl From<(ThreadListSync, &Arc<Cache>)> for CachedThreadListSync {
    fn from((event, cache): (ThreadListSync, &Arc<Cache>)) -> Self {
        Self {
            guild_id: event.guild_id,
            channel_ids: event.channel_ids,
            threads: event
                .threads
                .into_iter()
                .map(|thread| thread.insert_and_return(cache))
                .collect(),
            members: event
                .members
                .into_iter()
                .map(|member| (member, event.guild_id, cache).into())
                .collect(),
        }
    }
}

impl From<CachedThreadListSync> for ThreadListSync {
    fn from(value: CachedThreadListSync) -> Self {
        Self {
            guild_id: value.guild_id,
            channel_ids: value.channel_ids,
            threads: value
                .threads
                .into_iter()
                .map(|thread| thread.clone_inner())
                .collect(),
            members: value.members.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedThreadMemberUpdate {
    pub thread_member: CachedThreadMember,
    pub guild_id: Id<GuildMarker>,
}

impl From<(ThreadMemberUpdate, &Arc<Cache>)> for CachedThreadMemberUpdate {
    fn from((event, cache): (ThreadMemberUpdate, &Arc<Cache>)) -> Self {
        Self {
            thread_member: (event.thread_member, event.guild_id, cache).into(),
            guild_id: event.guild_id,
        }
    }
}

impl From<CachedThreadMemberUpdate> for ThreadMemberUpdate {
    fn from(value: CachedThreadMemberUpdate) -> Self {
        Self {
            thread_member: value.thread_member.into(),
            guild_id: value.guild_id,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedThreadMembersUpdate {
    /// The thread ID.
    pub id: Id<ChannelMarker>,
    pub guild_id: Id<GuildMarker>,
    /// The number of thread members, max. `50`.
    pub member_count: usize,
    // TODO: https://web.fluxer.app/channels/1484905952721252427/1484905952721252430/1563642795653070848
    pub added_members: Option<Vec<CachedThreadMember>>,
    pub removed_member_ids: Option<Vec<Id<UserMarker>>>,
}

impl From<(ThreadMembersUpdate, &Arc<Cache>)> for CachedThreadMembersUpdate {
    fn from((event, cache): (ThreadMembersUpdate, &Arc<Cache>)) -> Self {
        Self {
            id: event.id,
            guild_id: event.guild_id,
            member_count: event.member_count,
            added_members: event.added_members.map(|added_members| {
                added_members
                    .into_iter()
                    .map(|member| (member, event.guild_id, cache).into())
                    .collect()
            }),
            removed_member_ids: event.removed_member_ids,
        }
    }
}

impl From<CachedThreadMembersUpdate> for ThreadMembersUpdate {
    fn from(value: CachedThreadMembersUpdate) -> Self {
        Self {
            id: value.id,
            guild_id: value.guild_id,
            member_count: value.member_count,
            added_members: value
                .added_members
                .map(|added_members| added_members.into_iter().map(Into::into).collect()),
            removed_member_ids: value.removed_member_ids,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedThreadMemberListUpdate {
    pub guild_id: Id<GuildMarker>,
    pub thread_id: Id<ChannelMarker>,
    pub members: Vec<CachedThreadMemberListItem>,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedThreadMemberListItem {
    pub user_id: Id<UserMarker>,
    pub join_timestamp: Option<jiff::Timestamp>,
    /// Undocumented (?)
    pub flags: u64,
    pub member: Option<Cached<CachedGuildMember>>,
    pub presence: Option<ThreadMemberListItemPresence>,
}

impl From<(ThreadMemberListUpdate, &Arc<Cache>)> for CachedThreadMemberListUpdate {
    fn from((event, cache): (ThreadMemberListUpdate, &Arc<Cache>)) -> Self {
        Self {
            guild_id: event.guild_id,
            thread_id: event.thread_id,
            members: event
                .members
                .into_iter()
                .map(|item| (item, event.guild_id, cache).into())
                .collect(),
        }
    }
}

impl From<(ThreadMemberListItem, Id<GuildMarker>, &Arc<Cache>)> for CachedThreadMemberListItem {
    fn from((item, guild_id, cache): (ThreadMemberListItem, Id<GuildMarker>, &Arc<Cache>)) -> Self {
        Self {
            user_id: item.user_id,
            join_timestamp: item.join_timestamp,
            flags: item.flags,
            member: item.member.map(|member| {
                CachedGuildMember::from_guild_member(member, guild_id, cache)
                    .insert_and_return(cache)
            }),
            presence: item.presence,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedActiveGuildThreads {
    pub threads: Vec<Cached<ThreadChannel>>,
    /// A thread member object for each returned thread the bot joined.
    pub members: Vec<CachedThreadMember>,
}

impl From<(ActiveGuildThreads, &Arc<Cache>)> for CachedActiveGuildThreads {
    fn from((res, cache): (ActiveGuildThreads, &Arc<Cache>)) -> Self {
        let guild_id = res.threads.first().map(|thread| thread.data.guild_id);
        if let Some(guild_id) = guild_id {
            Self {
                threads: res
                    .threads
                    .into_iter()
                    .map(|thread| thread.insert_and_return(cache))
                    .collect(),
                members: res
                    .members
                    .into_iter()
                    .map(|member| (member, guild_id, cache).into())
                    .collect(),
            }
        } else {
            if !res.members.is_empty() {
                tracing::warn!("members is not empty but threads is");
            }
            Self {
                threads: Vec::new(),
                members: Vec::new(),
            }
        }
    }
}

impl From<CachedActiveGuildThreads> for ActiveGuildThreads {
    fn from(value: CachedActiveGuildThreads) -> Self {
        Self {
            threads: value
                .threads
                .into_iter()
                .map(|channel| channel.clone_inner())
                .collect(),
            members: value.members.into_iter().map(Into::into).collect(),
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedArchivedThreads {
    /// The archived threads.
    pub threads: Vec<Cached<ThreadChannel>>,
    /// A thread member object for each returned thread the caller joined.
    pub members: Vec<CachedThreadMember>,
    /// Whether more threads are available.
    pub has_more: bool,
}

impl From<(ArchivedThreads, &Arc<Cache>)> for CachedArchivedThreads {
    fn from((res, cache): (ArchivedThreads, &Arc<Cache>)) -> Self {
        let guild_id = res.threads.first().map(|thread| thread.data.guild_id);
        if let Some(guild_id) = guild_id {
            Self {
                threads: res
                    .threads
                    .into_iter()
                    .map(|thread| thread.insert_and_return(cache))
                    .collect(),
                members: res
                    .members
                    .into_iter()
                    .map(|member| (member, guild_id, cache).into())
                    .collect(),
                has_more: res.has_more,
            }
        } else {
            if !res.members.is_empty() {
                tracing::warn!("members is not empty but threads is");
            }
            Self {
                threads: Vec::new(),
                members: Vec::new(),
                has_more: res.has_more,
            }
        }
    }
}

impl From<CachedArchivedThreads> for ArchivedThreads {
    fn from(value: CachedArchivedThreads) -> Self {
        Self {
            threads: value
                .threads
                .into_iter()
                .map(|channel| channel.clone_inner())
                .collect(),
            members: value.members.into_iter().map(Into::into).collect(),
            has_more: value.has_more,
        }
    }
}

#[derive(Clone, Debug, PartialEq, Eq, bon::Builder)]
pub struct CachedSearchThreadsResponse {
    pub threads: Vec<Cached<ThreadChannel>>,
    pub members: Vec<CachedThreadMember>,
    pub has_more: bool,
    pub total_results: usize,
    pub first_messages: Option<Vec<Cached<CachedMessage>>>,
}

impl From<(SearchThreadsResponse, &Arc<Cache>)> for CachedSearchThreadsResponse {
    fn from((res, cache): (SearchThreadsResponse, &Arc<Cache>)) -> Self {
        let guild_id = res.threads.first().map(|thread| thread.data.guild_id);
        if let Some(guild_id) = guild_id {
            Self {
                threads: res
                    .threads
                    .into_iter()
                    .map(|thread| thread.insert_and_return(cache))
                    .collect(),
                members: res
                    .members
                    .into_iter()
                    .map(|member| (member, guild_id, cache).into())
                    .collect(),
                has_more: res.has_more,
                total_results: res.total_results,
                first_messages: res.first_messages.map(|messages| {
                    messages
                        .into_iter()
                        .map(|message| {
                            CachedMessage::from_message(message, cache).insert_and_return(cache)
                        })
                        .collect()
                }),
            }
        } else {
            if !res.members.is_empty() {
                tracing::warn!("members is not empty but threads is");
            }
            Self {
                threads: Vec::new(),
                members: Vec::new(),
                has_more: res.has_more,
                total_results: res.total_results,
                first_messages: res.first_messages.map(|messages| {
                    messages
                        .into_iter()
                        .map(|message| {
                            CachedMessage::from_message(message, cache).insert_and_return(cache)
                        })
                        .collect()
                }),
            }
        }
    }
}

/// An active guild ban.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct CachedGuildBan {
    pub user: Cached<PartialUser>,
    pub reason: Option<String>,
    pub moderator_id: Id<UserMarker>,
    pub banned_at: jiff::Timestamp,
    /// `None` if the ban is permanent.
    pub expires_at: Option<jiff::Timestamp>,
}

impl From<(GuildBan, &Arc<Cache>)> for CachedGuildBan {
    fn from((res, cache): (GuildBan, &Arc<Cache>)) -> Self {
        Self {
            user: res.user.insert_and_return(cache),
            reason: res.reason,
            moderator_id: res.moderator_id,
            banned_at: res.banned_at,
            expires_at: res.expires_at,
        }
    }
}

impl From<CachedGuildBan> for GuildBan {
    fn from(value: CachedGuildBan) -> Self {
        Self {
            user: value.user.clone_inner(),
            reason: value.reason,
            moderator_id: value.moderator_id,
            banned_at: value.banned_at,
            expires_at: value.expires_at,
        }
    }
}
