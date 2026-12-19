use std::sync::Arc;

#[cfg(feature = "user_api")]
use neptunium_model::user::auth::WebAuthnCredential;
use neptunium_model::{
    channel::thread::ThreadChannel,
    gateway::{
        event::dispatch::DispatchEvent,
        payload::incoming::{
            AuthSessionChange, CallCreate, CallDelete, CallUpdate, ChannelMemberCountsUpdate,
            ChannelPinsAck, ChannelPinsUpdate, ChannelRecipientAdd, ChannelRecipientRemove,
            ChannelUpdateBulk, EntranceSoundPlay, ForumUnreads, GuildAuditLogEntryCreate,
            GuildBanAdd, GuildBanRemove, GuildCountsUpdate, GuildDelete, GuildEmojisUpdate,
            GuildMemberRemove, GuildRoleCreate, GuildRoleDelete, GuildStickersUpdate, InviteDelete,
            MessageAck, MessageDelete, MessageDeleteBulk, MessagePollVoteAdd,
            MessagePollVoteAddMany, MessagePollVoteRemove, MessagePollVoteRemoveMany,
            MessageReactionRemoveAll, MessageReactionRemoveEmoji, PresenceUpdateBulk,
            PresenceUpdateIncoming, RateLimited, RecentMentionDelete, RelationshipRemove, Resumed,
            SavedMediaDelete, SavedMessageDelete, SessionPresence, ThreadDelete,
            UserConnectionsUpdate, UserNoteUpdate, UserPrivateResponse, VoiceServerUpdate,
            VoiceSignalIncoming, VoiceStateUpdateIncoming, WebhooksUpdate,
        },
    },
    guild::Guild,
    id::{Id, marker::ChannelMarker},
    invites::InviteWithMetadata,
    user::{
        relationship::Relationship,
        settings::{SavedMedia, UserGuildSettings, UserSettings},
    },
};

use crate::{
    Cache, CacheValue, Cached, CachedGuildMember, CachedGuildRole, CachedMessage,
    CachedThreadCreate, CachedThreadListSync, CachedThreadMemberListUpdate,
    CachedThreadMemberUpdate, CachedThreadMembersUpdate,
    channel::CachedChannel,
    gateway::cached_payload::{
        CachedGuildCreate, CachedGuildMemberListUpdate, CachedGuildMembersChunk,
        CachedGuildRoleUpdateBulk, CachedMessageCreate, CachedMessageReactionAdd,
        CachedMessageReactionAddMany, CachedMessageReactionRemove, CachedPayload, CachedReady,
        CachedTypingStart,
    },
};

pub mod cached_payload;

impl CachedDispatchEvent {
    #[expect(clippy::too_many_lines)]
    pub fn from_dispatch_event(event: DispatchEvent, cache: &Arc<Cache>) -> Self {
        match event {
            DispatchEvent::Ready(payload) => {
                CachedDispatchEvent::Ready(CachedReady::cache_payload(payload, cache))
            }
            // TODO: Theoretically we can add caching for this (country code, latitude, longitude) but it doesn't really matter currently
            DispatchEvent::Resumed(payload) => CachedDispatchEvent::Resumed(payload),
            DispatchEvent::SessionsReplace(payload) => {
                CachedDispatchEvent::SessionsReplace(payload)
            }
            DispatchEvent::GuildAuditLogEntryCreate(payload) => {
                CachedDispatchEvent::GuildAuditLogEntryCreate(payload)
            }
            DispatchEvent::UserUpdate(payload) => {
                CachedDispatchEvent::UserUpdate(payload.insert_and_return(cache))
            }
            DispatchEvent::UserPinnedDmsUpdate(payload) => {
                CachedDispatchEvent::UserPinnedDmsUpdate(payload)
            }
            DispatchEvent::UserSettingsUpdate(payload) => {
                CachedDispatchEvent::UserSettingsUpdate(payload.insert_and_return(cache))
            }
            DispatchEvent::UserGuildSettingsUpdate(payload) => {
                CachedDispatchEvent::UserGuildSettingsUpdate(payload)
            }
            DispatchEvent::UserNoteUpdate(payload) => CachedDispatchEvent::UserNoteUpdate(payload),
            DispatchEvent::RecentMentionDelete(payload) => {
                CachedDispatchEvent::RecentMentionDelete(payload)
            }
            DispatchEvent::SavedMessageCreate(payload) => CachedDispatchEvent::SavedMessageCreate(
                CachedMessage::from_message(payload, cache).insert_and_return(cache),
            ),
            DispatchEvent::SavedMessageDelete(payload) => {
                CachedDispatchEvent::SavedMessageDelete(payload)
            }
            DispatchEvent::SavedMediaCreate(payload) => {
                CachedDispatchEvent::SavedMediaCreate(payload)
            }
            DispatchEvent::SavedMediaUpdate(payload) => {
                CachedDispatchEvent::SavedMediaUpdate(payload)
            }
            DispatchEvent::SavedMediaDelete(payload) => {
                CachedDispatchEvent::SavedMediaDelete(payload)
            }
            DispatchEvent::AuthSessionChange(payload) => {
                CachedDispatchEvent::AuthSessionChange(payload)
            }
            DispatchEvent::PresenceUpdate(payload) => CachedDispatchEvent::PresenceUpdate(payload),
            DispatchEvent::GuildCreate(payload) => {
                CachedDispatchEvent::GuildCreate(CachedGuildCreate::cache_payload(payload, cache))
            }
            DispatchEvent::GuildUpdate(payload) => {
                CachedDispatchEvent::GuildUpdate(payload.insert_and_return(cache))
            }
            DispatchEvent::GuildSync(payload) => {
                CachedDispatchEvent::GuildSync(CachedGuildCreate::cache_payload(payload, cache))
            }
            DispatchEvent::GuildDelete(payload) => {
                CachedDispatchEvent::GuildDelete(GuildDelete::cache_payload(payload, cache))
            }
            DispatchEvent::GuildMemberAdd(payload) => CachedDispatchEvent::GuildMemberAdd(
                CachedGuildMember::cache_payload((payload.member, payload.guild_id), cache)
                    .insert_and_return(cache),
            ),
            DispatchEvent::GuildMemberUpdate(payload) => CachedDispatchEvent::GuildMemberUpdate(
                CachedGuildMember::cache_payload((payload.member, payload.guild_id), cache)
                    .insert_and_return(cache),
            ),
            DispatchEvent::GuildMemberRemove(payload) => {
                if let Some(members) = cache.guild_members.get(&payload.guild_id) {
                    let _ = members.try_modify(|members| {
                        let mut member_found = false;
                        members.retain(|member| {
                            if member.load().id == payload.user.id {
                                member_found = true;
                                false
                            } else {
                                true
                            }
                        });
                        if member_found { Ok(()) } else { Err(()) }
                    });
                }
                CachedDispatchEvent::GuildMemberRemove(payload)
            }
            DispatchEvent::GuildRoleCreate(payload) => CachedDispatchEvent::GuildRoleCreate(
                Cached::<CachedGuildRole>::cache_payload(payload, cache),
            ),
            DispatchEvent::GuildRoleUpdate(payload) => CachedDispatchEvent::GuildRoleUpdate(
                // Need to convert GuildRoleUpdate to GuildRoleCreate because I can't have two types for
                // CachedPayload::NonCached (obviously). But the result is the same, so this is fine™
                Cached::<CachedGuildRole>::cache_payload(
                    GuildRoleCreate {
                        role: payload.role,
                        guild_id: payload.guild_id,
                    },
                    cache,
                ),
            ),
            DispatchEvent::GuildRoleUpdateBulk(payload) => {
                CachedDispatchEvent::GuildRoleUpdateBulk(CachedGuildRoleUpdateBulk::cache_payload(
                    payload, cache,
                ))
            }
            DispatchEvent::GuildRoleDelete(payload) => {
                CachedDispatchEvent::GuildRoleDelete(payload)
            }
            DispatchEvent::GuildEmojisUpdate(payload) => {
                CachedDispatchEvent::GuildEmojisUpdate(payload)
            }
            DispatchEvent::GuildStickersUpdate(payload) => {
                CachedDispatchEvent::GuildStickersUpdate(payload)
            }
            DispatchEvent::GuildBanAdd(payload) => CachedDispatchEvent::GuildBanAdd(payload),
            DispatchEvent::GuildBanRemove(payload) => CachedDispatchEvent::GuildBanRemove(payload),
            DispatchEvent::ChannelCreate(payload) => CachedDispatchEvent::ChannelCreate(
                CachedChannel::from((payload, cache)).insert_and_return(cache),
            ),
            DispatchEvent::ChannelUpdate(payload) => CachedDispatchEvent::ChannelUpdate(
                CachedChannel::from((payload, cache)).insert_and_return(cache),
            ),
            DispatchEvent::ChannelUpdateBulk(payload) => {
                CachedDispatchEvent::ChannelUpdateBulk(payload)
            }
            DispatchEvent::ChannelDelete(payload) => {
                CachedDispatchEvent::ChannelDelete(CachedChannel::from((payload, cache)))
            }
            DispatchEvent::ChannelPinsUpdate(payload) => {
                CachedDispatchEvent::ChannelPinsUpdate(payload)
            }
            DispatchEvent::ChannelPinsAck(payload) => CachedDispatchEvent::ChannelPinsAck(payload),
            DispatchEvent::ChannelRecipientAdd(payload) => {
                CachedDispatchEvent::ChannelRecipientAdd(payload)
            }
            DispatchEvent::ChannelRecipientRemove(payload) => {
                CachedDispatchEvent::ChannelRecipientRemove(payload)
            }
            DispatchEvent::MessageCreate(payload) => CachedDispatchEvent::MessageCreate(
                CachedMessageCreate::cache_payload(payload, cache),
            ),
            DispatchEvent::MessageUpdate(payload) => CachedDispatchEvent::MessageUpdate(
                CachedMessage::from_message(payload, cache).insert_and_return(cache),
            ),
            DispatchEvent::MessageDelete(payload) => {
                CachedDispatchEvent::MessageDelete(MessageDelete::cache_payload(payload, cache))
            }
            DispatchEvent::MessageDeleteBulk(payload) => {
                CachedDispatchEvent::MessageDeleteBulk(payload)
            }
            DispatchEvent::MessageReactionAdd(payload) => CachedDispatchEvent::MessageReactionAdd(
                CachedMessageReactionAdd::cache_payload(payload, cache),
            ),
            DispatchEvent::MessageReactionRemove(payload) => {
                CachedDispatchEvent::MessageReactionRemove(
                    CachedMessageReactionRemove::cache_payload(payload, cache),
                )
            }
            DispatchEvent::MessageReactionRemoveAll(payload) => {
                CachedDispatchEvent::MessageReactionRemoveAll(payload)
            }
            DispatchEvent::MessageReactionRemoveEmoji(payload) => {
                CachedDispatchEvent::MessageReactionRemoveEmoji(payload)
            }
            DispatchEvent::MessageAck(payload) => CachedDispatchEvent::MessageAck(payload),
            DispatchEvent::TypingStart(payload) => {
                CachedDispatchEvent::TypingStart(CachedTypingStart::cache_payload(payload, cache))
            }
            DispatchEvent::WebhooksUpdate(payload) => CachedDispatchEvent::WebhooksUpdate(payload),
            DispatchEvent::InviteCreate(payload) => CachedDispatchEvent::InviteCreate(payload),
            DispatchEvent::InviteDelete(payload) => CachedDispatchEvent::InviteDelete(payload),
            DispatchEvent::RelationshipAdd(payload) => {
                CachedDispatchEvent::RelationshipAdd(payload)
            }
            DispatchEvent::RelationshipUpdate(payload) => {
                CachedDispatchEvent::RelationshipUpdate(payload)
            }
            DispatchEvent::RelationshipRemove(payload) => {
                CachedDispatchEvent::RelationshipRemove(payload)
            }
            DispatchEvent::VoiceStateUpdate(payload) => {
                CachedDispatchEvent::VoiceStateUpdate(payload)
            }
            DispatchEvent::VoiceServerUpdate(payload) => {
                CachedDispatchEvent::VoiceServerUpdate(payload)
            }
            DispatchEvent::CallCreate(payload) => CachedDispatchEvent::CallCreate(payload),
            DispatchEvent::CallUpdate(payload) => CachedDispatchEvent::CallUpdate(payload),
            DispatchEvent::CallDelete(payload) => CachedDispatchEvent::CallDelete(payload),
            DispatchEvent::PassiveUpdates(payload) => CachedDispatchEvent::PassiveUpdates(payload),
            DispatchEvent::GuildMembersChunk(payload) => CachedDispatchEvent::GuildMembersChunk(
                CachedGuildMembersChunk::cache_payload(payload, cache),
            ),
            DispatchEvent::GuildMemberListUpdate(payload) => {
                CachedDispatchEvent::GuildMemberListUpdate(
                    CachedGuildMemberListUpdate::cache_payload(payload, cache),
                )
            }
            DispatchEvent::GuildCountsUpdate(payload) => {
                CachedDispatchEvent::GuildCountsUpdate(payload)
            }
            DispatchEvent::ThreadCreate(payload) => {
                CachedDispatchEvent::ThreadCreate((payload, cache).into())
            }
            DispatchEvent::ThreadUpdate(payload) => {
                CachedDispatchEvent::ThreadUpdate(payload.insert_and_return(cache))
            }
            DispatchEvent::ThreadDelete(payload) => CachedDispatchEvent::ThreadDelete(payload),
            DispatchEvent::ThreadListSync(payload) => {
                CachedDispatchEvent::ThreadListSync((payload, cache).into())
            }
            DispatchEvent::ThreadMemberUpdate(payload) => {
                CachedDispatchEvent::ThreadMemberUpdate((payload, cache).into())
            }
            DispatchEvent::ThreadMembersUpdate(payload) => {
                CachedDispatchEvent::ThreadMembersUpdate((payload, cache).into())
            }
            DispatchEvent::ThreadMemberListUpdate(payload) => {
                CachedDispatchEvent::ThreadMemberListUpdate((payload, cache).into())
            }
            DispatchEvent::ForumUnreads(payload) => CachedDispatchEvent::ForumUnreads(payload),
            DispatchEvent::RateLimited(payload) => CachedDispatchEvent::RateLimited(payload),
            DispatchEvent::UserConnectionsUpdate(payload) => {
                CachedDispatchEvent::UserConnectionsUpdate(payload)
            }
            #[cfg(feature = "user_api")]
            DispatchEvent::WebAuthnCredentialsUpdate(payload) => {
                CachedDispatchEvent::WebAuthnCredentialsUpdate(payload)
            }
            DispatchEvent::PresenceUpdateBulk(payload) => {
                CachedDispatchEvent::PresenceUpdateBulk(payload)
            }
            DispatchEvent::MessageReactionAddMany(payload) => {
                CachedDispatchEvent::MessageReactionAddMany(
                    CachedMessageReactionAddMany::cache_payload(payload, cache),
                )
            }
            DispatchEvent::VoiceSignal(payload) => CachedDispatchEvent::VoiceSignal(payload),
            DispatchEvent::EntranceSoundPlay(payload) => {
                CachedDispatchEvent::EntranceSoundPlay(payload)
            }
            DispatchEvent::ChannelMemberCountsUpdate(payload) => {
                CachedDispatchEvent::ChannelMemberCountsUpdate(payload)
            }
            DispatchEvent::MessagePollVoteAdd(payload) => CachedDispatchEvent::MessagePollVoteAdd(
                MessagePollVoteAdd::cache_payload(payload, cache),
            ),
            DispatchEvent::MessagePollVoteAddMany(payload) => {
                CachedDispatchEvent::MessagePollVoteAddMany(MessagePollVoteAddMany::cache_payload(
                    payload, cache,
                ))
            }
            DispatchEvent::MessagePollVoteRemove(payload) => {
                CachedDispatchEvent::MessagePollVoteRemove(MessagePollVoteRemove::cache_payload(
                    payload, cache,
                ))
            }
            DispatchEvent::MessagePollVoteRemoveMany(payload) => {
                CachedDispatchEvent::MessagePollVoteRemoveMany(
                    MessagePollVoteRemoveMany::cache_payload(payload, cache),
                )
            }
        }
    }
}

pub enum CachedDispatchEvent {
    Ready(CachedReady),
    /// The presence of this event indicates a successful resume.
    Resumed(Resumed),
    SessionsReplace(Vec<SessionPresence>),
    RateLimited(RateLimited),
    UserConnectionsUpdate(UserConnectionsUpdate),
    /// Replaces `webauthn_credentials` from `Ready`.
    #[cfg(feature = "user_api")]
    WebAuthnCredentialsUpdate(Vec<WebAuthnCredential>),
    GuildAuditLogEntryCreate(GuildAuditLogEntryCreate),
    UserUpdate(Cached<UserPrivateResponse>),
    UserPinnedDmsUpdate(Vec<Id<ChannelMarker>>),
    UserSettingsUpdate(Cached<UserSettings>),
    UserGuildSettingsUpdate(UserGuildSettings),
    UserNoteUpdate(UserNoteUpdate),
    RecentMentionDelete(RecentMentionDelete),
    SavedMessageCreate(Cached<CachedMessage>),
    SavedMessageDelete(SavedMessageDelete),
    SavedMediaCreate(SavedMedia),
    SavedMediaUpdate(SavedMedia),
    SavedMediaDelete(SavedMediaDelete),
    AuthSessionChange(AuthSessionChange),
    PresenceUpdate(PresenceUpdateIncoming),
    PresenceUpdateBulk(PresenceUpdateBulk),
    GuildCreate(CachedGuildCreate),
    GuildUpdate(Cached<Guild>),
    GuildSync(CachedGuildCreate),
    // I think not deleting a guild from the cache even when it is "deleted" could be a good thing
    // Might need to ask some people about that
    GuildDelete(GuildDelete),
    /// Sent when a user joins a guild.
    GuildMemberAdd(Cached<CachedGuildMember>),
    GuildMemberUpdate(Cached<CachedGuildMember>),
    GuildMemberRemove(GuildMemberRemove),
    GuildRoleCreate(Cached<CachedGuildRole>),
    GuildRoleUpdate(Cached<CachedGuildRole>),
    GuildRoleUpdateBulk(CachedGuildRoleUpdateBulk),
    GuildRoleDelete(GuildRoleDelete),
    GuildEmojisUpdate(GuildEmojisUpdate),
    GuildStickersUpdate(GuildStickersUpdate),
    GuildBanAdd(GuildBanAdd),
    GuildBanRemove(GuildBanRemove),
    ChannelCreate(Cached<CachedChannel>),
    ChannelUpdate(Cached<CachedChannel>),
    ChannelUpdateBulk(ChannelUpdateBulk),
    // Not caching this because why have a nonexistent channel in the cache?
    // Only CachedChannel without Cached<T> wrapper
    ChannelDelete(CachedChannel),
    /// Sent when a mesage is pinned or unpinned.
    ChannelPinsUpdate(ChannelPinsUpdate),
    ChannelPinsAck(ChannelPinsAck),
    /// Sent when a user is added to a group DM.
    /// Only existing members of the group DM will receive this message,
    /// the new user receives a `ChannelCreate` event instead.
    ChannelRecipientAdd(ChannelRecipientAdd),
    /// Sent when a user is removed from a group DM.
    ChannelRecipientRemove(ChannelRecipientRemove),
    MessageCreate(CachedMessageCreate),
    MessageUpdate(Cached<CachedMessage>),
    MessageDelete(MessageDelete),
    MessageDeleteBulk(MessageDeleteBulk),
    MessageReactionAdd(CachedMessageReactionAdd),
    MessageReactionAddMany(CachedMessageReactionAddMany),
    MessageReactionRemove(CachedMessageReactionRemove),
    MessageReactionRemoveAll(MessageReactionRemoveAll),
    MessageReactionRemoveEmoji(MessageReactionRemoveEmoji),
    MessagePollVoteAdd(MessagePollVoteAdd),
    MessagePollVoteAddMany(MessagePollVoteAddMany),
    MessagePollVoteRemove(MessagePollVoteRemove),
    MessagePollVoteRemoveMany(MessagePollVoteRemoveMany),
    MessageAck(MessageAck),
    TypingStart(CachedTypingStart),
    /// Sent when a guild channel webhooks is created, updated, or deleted.
    /// Indicates that webhooks for the channel should be re-fetched.
    WebhooksUpdate(WebhooksUpdate),
    InviteCreate(InviteWithMetadata),
    InviteDelete(InviteDelete),
    RelationshipAdd(Relationship),
    RelationshipUpdate(Relationship),
    RelationshipRemove(RelationshipRemove),
    /// Sent when a user’s voice state is updated (join/leave/move voice channel, mute/deafen).
    VoiceStateUpdate(VoiceStateUpdateIncoming),
    VoiceServerUpdate(VoiceServerUpdate),
    CallCreate(CallCreate),
    CallUpdate(CallUpdate),
    /// Dispatched to all recipients when the call terminates (all participants leave or timeout).
    CallDelete(CallDelete),
    PassiveUpdates(neptunium_model::gateway::payload::incoming::PassiveUpdates),
    /// Sent in response to `RequestGuildMembers`.
    GuildMembersChunk(CachedGuildMembersChunk),
    GuildMemberListUpdate(CachedGuildMemberListUpdate),
    GuildCountsUpdate(GuildCountsUpdate),
    ThreadCreate(CachedThreadCreate),
    ThreadUpdate(Cached<ThreadChannel>),
    ThreadDelete(ThreadDelete),
    ThreadListSync(CachedThreadListSync),
    ThreadMemberUpdate(CachedThreadMemberUpdate),
    ThreadMembersUpdate(CachedThreadMembersUpdate),
    ThreadMemberListUpdate(CachedThreadMemberListUpdate),
    ForumUnreads(ForumUnreads),
    /// A signaling message from another peer-to-peer connection.
    VoiceSignal(VoiceSignalIncoming),
    /// A participant's entrance sound plays in a voice channel.
    EntranceSoundPlay(EntranceSoundPlay),
    /// Per-channel member and online counts are returned for one guild.
    ChannelMemberCountsUpdate(ChannelMemberCountsUpdate),
}
