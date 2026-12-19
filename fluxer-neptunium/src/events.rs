use std::sync::Arc;

use async_trait::async_trait;
use bon::Builder;
use neptunium_cache_inmemory::{
    Cached, CachedGuildMember, CachedGuildRole, CachedMessage, CachedThreadCreate,
    CachedThreadListSync, CachedThreadMemberListUpdate, CachedThreadMemberUpdate,
    CachedThreadMembersUpdate,
    channel::CachedChannel,
    gateway::cached_payload::{
        CachedGuildCreate, CachedGuildMemberListUpdate, CachedGuildMembersChunk,
        CachedGuildRoleUpdateBulk, CachedMessageCreate, CachedMessageReactionAdd,
        CachedMessageReactionAddMany, CachedMessageReactionRemove, CachedReady, CachedTypingStart,
    },
};
#[cfg(feature = "user_api")]
use neptunium_model::user::auth::WebAuthnCredential;
use neptunium_model::{
    channel::thread::ThreadChannel,
    gateway::payload::incoming::{
        AuthSessionChange, CallCreate, CallDelete, CallUpdate, ChannelMemberCountsUpdate,
        ChannelPinsAck, ChannelPinsUpdate, ChannelRecipientAdd, ChannelRecipientRemove,
        ChannelUpdateBulk, EntranceSoundPlay, ForumUnreads, GuildAuditLogEntryCreate, GuildBanAdd,
        GuildBanRemove, GuildCountsUpdate, GuildDelete, GuildEmojisUpdate, GuildMemberRemove,
        GuildRoleDelete, GuildStickersUpdate, InviteDelete, MessageAck, MessageDelete,
        MessageDeleteBulk, MessagePollVoteAdd, MessagePollVoteAddMany, MessagePollVoteRemove,
        MessagePollVoteRemoveMany, MessageReactionRemoveAll, MessageReactionRemoveEmoji,
        PresenceUpdateBulk, PresenceUpdateIncoming, RateLimited, RecentMentionDelete,
        RelationshipRemove, Resumed, SavedMediaDelete, SavedMessageDelete, SessionPresence,
        ThreadDelete, UserConnectionsUpdate, UserNoteUpdate, UserPrivateResponse,
        VoiceServerUpdate, VoiceSignalIncoming, VoiceStateUpdateIncoming, WebhooksUpdate,
    },
    guild::Guild,
    id::{Id, marker::ChannelMarker},
    invites::InviteWithMetadata,
    user::{
        relationship::Relationship,
        settings::{SavedMedia, UserGuildSettings, UserSettings},
    },
};

use crate::events::context::Context;

pub mod context;

#[expect(unused)]
#[async_trait]
pub trait EventHandler: Send {
    async fn on_ready(&self, ctx: Context, data: Arc<CachedReady>) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_resumed(&self, ctx: Context, data: Arc<Resumed>) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_sessions_replace(
        &self,
        ctx: Context,
        data: Arc<Vec<SessionPresence>>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_audit_log_entry_create(
        &self,
        ctx: Context,
        data: Arc<GuildAuditLogEntryCreate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_user_update(
        &self,
        ctx: Context,
        data: Cached<UserPrivateResponse>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_user_pinned_dms_update(
        &self,
        ctx: Context,
        data: Arc<Vec<Id<ChannelMarker>>>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_user_settings_update(
        &self,
        ctx: Context,
        data: Cached<UserSettings>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_user_guild_settings_update(
        &self,
        ctx: Context,
        data: Arc<UserGuildSettings>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_user_note_update(
        &self,
        ctx: Context,
        data: Arc<UserNoteUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_recent_mention_delete(
        &self,
        ctx: Context,
        data: Arc<RecentMentionDelete>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_saved_message_create(
        &self,
        ctx: Context,
        data: Cached<CachedMessage>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_saved_message_delete(
        &self,
        ctx: Context,
        data: Arc<SavedMessageDelete>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_saved_media_create(
        &self,
        ctx: Context,
        data: Arc<SavedMedia>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_saved_media_update(
        &self,
        ctx: Context,
        data: Arc<SavedMedia>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_saved_media_delete(
        &self,
        ctx: Context,
        data: Arc<SavedMediaDelete>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_auth_session_change(
        &self,
        ctx: Context,
        data: Arc<AuthSessionChange>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_presence_update(
        &self,
        ctx: Context,
        data: Arc<PresenceUpdateIncoming>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_create(
        &self,
        ctx: Context,
        data: Arc<CachedGuildCreate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_update(&self, ctx: Context, data: Cached<Guild>) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_sync(
        &self,
        ctx: Context,
        data: Arc<CachedGuildCreate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_delete(
        &self,
        ctx: Context,
        data: Arc<GuildDelete>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_member_add(
        &self,
        ctx: Context,
        data: Cached<CachedGuildMember>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_member_update(
        &self,
        ctx: Context,
        data: Cached<CachedGuildMember>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_member_remove(
        &self,
        ctx: Context,
        data: Arc<GuildMemberRemove>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_role_create(
        &self,
        ctx: Context,
        data: Cached<CachedGuildRole>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_role_update(
        &self,
        ctx: Context,
        data: Cached<CachedGuildRole>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_role_update_bulk(
        &self,
        ctx: Context,
        data: Arc<CachedGuildRoleUpdateBulk>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_role_delete(
        &self,
        ctx: Context,
        data: Arc<GuildRoleDelete>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_emojis_update(
        &self,
        ctx: Context,
        data: Arc<GuildEmojisUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_stickers_update(
        &self,
        ctx: Context,
        data: Arc<GuildStickersUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_ban_add(
        &self,
        ctx: Context,
        data: Arc<GuildBanAdd>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_ban_remove(
        &self,
        ctx: Context,
        data: Arc<GuildBanRemove>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_channel_create(
        &self,
        ctx: Context,
        data: Cached<CachedChannel>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_channel_update(
        &self,
        ctx: Context,
        data: Cached<CachedChannel>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_channel_update_bulk(
        &self,
        ctx: Context,
        data: Arc<ChannelUpdateBulk>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_channel_delete(
        &self,
        ctx: Context,
        data: Arc<CachedChannel>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_channel_pins_update(
        &self,
        ctx: Context,
        data: Arc<ChannelPinsUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_channel_pins_ack(
        &self,
        ctx: Context,
        data: Arc<ChannelPinsAck>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_channel_recipient_add(
        &self,
        ctx: Context,
        data: Arc<ChannelRecipientAdd>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_channel_recipient_remove(
        &self,
        ctx: Context,
        data: Arc<ChannelRecipientRemove>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_create(
        &self,
        ctx: Context,
        data: Arc<CachedMessageCreate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_update(
        &self,
        ctx: Context,
        data: Cached<CachedMessage>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_delete(
        &self,
        ctx: Context,
        data: Arc<MessageDelete>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_delete_bulk(
        &self,
        ctx: Context,
        data: Arc<MessageDeleteBulk>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_reaction_add(
        &self,
        ctx: Context,
        data: Arc<CachedMessageReactionAdd>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_reaction_remove(
        &self,
        ctx: Context,
        data: Arc<CachedMessageReactionRemove>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_reaction_remove_all(
        &self,
        ctx: Context,
        data: Arc<MessageReactionRemoveAll>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_reaction_remove_emoji(
        &self,
        ctx: Context,
        data: Arc<MessageReactionRemoveEmoji>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_ack(&self, ctx: Context, data: Arc<MessageAck>) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_typing_start(
        &self,
        ctx: Context,
        data: Arc<CachedTypingStart>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_webhooks_update(
        &self,
        ctx: Context,
        data: Arc<WebhooksUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_invite_create(
        &self,
        ctx: Context,
        data: Arc<InviteWithMetadata>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_invite_delete(
        &self,
        ctx: Context,
        data: Arc<InviteDelete>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_relationship_add(
        &self,
        ctx: Context,
        data: Arc<Relationship>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_relationship_update(
        &self,
        ctx: Context,
        data: Arc<Relationship>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_relationship_remove(
        &self,
        ctx: Context,
        data: Arc<RelationshipRemove>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_voice_state_update(
        &self,
        ctx: Context,
        data: Arc<VoiceStateUpdateIncoming>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_voice_server_update(
        &self,
        ctx: Context,
        data: Arc<VoiceServerUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_call_create(&self, ctx: Context, data: Arc<CallCreate>) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_call_update(&self, ctx: Context, data: Arc<CallUpdate>) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_call_delete(&self, ctx: Context, data: Arc<CallDelete>) -> Result<(), EventError> {
        Ok(())
    }
    // #[cfg(feature = "user_api")]
    async fn on_passive_updates(
        &self,
        ctx: Context,
        data: Arc<neptunium_model::gateway::payload::incoming::PassiveUpdates>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_members_chunk(
        &self,
        ctx: Context,
        data: Arc<CachedGuildMembersChunk>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_member_list_update(
        &self,
        ctx: Context,
        data: Arc<CachedGuildMemberListUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_guild_counts_update(
        &self,
        ctx: Context,
        data: Arc<GuildCountsUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_thread_create(
        &self,
        ctx: Context,
        data: Arc<CachedThreadCreate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_thread_update(
        &self,
        ctx: Context,
        data: Cached<ThreadChannel>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_thread_delete(
        &self,
        ctx: Context,
        data: Arc<ThreadDelete>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_thread_list_sync(
        &self,
        ctx: Context,
        data: Arc<CachedThreadListSync>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_thread_member_update(
        &self,
        ctx: Context,
        data: Arc<CachedThreadMemberUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_thread_members_update(
        &self,
        ctx: Context,
        data: Arc<CachedThreadMembersUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_thread_member_list_update(
        &self,
        ctx: Context,
        data: Arc<CachedThreadMemberListUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_forum_unreads(
        &self,
        ctx: Context,
        data: Arc<ForumUnreads>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_rate_limited(
        &self,
        ctx: Context,
        data: Arc<RateLimited>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_user_connections_update(
        &self,
        ctx: Context,
        data: Arc<UserConnectionsUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    #[cfg(feature = "user_api")]
    async fn on_webauthn_credentials_update(
        &self,
        ctx: Context,
        data: Arc<Vec<WebAuthnCredential>>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_presence_update_bulk(
        &self,
        ctx: Context,
        data: Arc<PresenceUpdateBulk>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_reaction_add_many(
        &self,
        ctx: Context,
        data: Arc<CachedMessageReactionAddMany>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_voice_signal(
        &self,
        ctx: Context,
        data: Arc<VoiceSignalIncoming>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_entrance_sound_play(
        &self,
        ctx: Context,
        data: Arc<EntranceSoundPlay>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_channel_member_counts_update(
        &self,
        ctx: Context,
        data: Arc<ChannelMemberCountsUpdate>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_poll_vote_add(
        &self,
        ctx: Context,
        data: Arc<MessagePollVoteAdd>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_poll_vote_add_many(
        &self,
        ctx: Context,
        data: Arc<MessagePollVoteAddMany>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_poll_vote_remove(
        &self,
        ctx: Context,
        data: Arc<MessagePollVoteRemove>,
    ) -> Result<(), EventError> {
        Ok(())
    }
    async fn on_message_poll_vote_remove_many(
        &self,
        ctx: Context,
        data: Arc<MessagePollVoteRemoveMany>,
    ) -> Result<(), EventError> {
        Ok(())
    }
}

/// An error returned by an event handler.
#[derive(Builder, Debug)]
pub struct EventError {
    /// Whether the error should be propagated to the `Client::start()` caller.
    /// If `true`, the client will be stopped.
    #[builder(default = false)]
    pub propagate: bool,
    /// The kind of error.
    pub kind: EventErrorKind,
}

impl EventError {
    #[must_use]
    pub fn new(kind: EventErrorKind, propagate: bool) -> Self {
        Self { propagate, kind }
    }
}

#[derive(Debug)]
pub enum EventErrorKind {
    ClientError(crate::client::error::ClientError),
}

// Mainly for use with the `?` operator.
impl From<crate::client::error::ClientError> for EventError {
    fn from(value: crate::client::error::ClientError) -> Self {
        Self {
            propagate: false,
            kind: EventErrorKind::ClientError(value),
        }
    }
}

impl std::fmt::Display for EventError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match &self.kind {
            EventErrorKind::ClientError(err) => f.write_fmt(format_args!("Client Error: {err}")),
        }
    }
}
