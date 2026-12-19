use std::sync::Arc;

#[cfg(feature = "user_api")]
use std::{collections::HashMap, sync::atomic::Ordering};

#[cfg(feature = "user_api")]
use mini_moka::sync::ConcurrentCacheExt;
#[cfg(feature = "user_api")]
use neptunium_http::endpoints::{
    channel::PreloadMessagesForChannels,
    guild::{CreateGuild, DeleteGuild, TransferGuildOwnership},
    users::{
        GetUserSettings, ListCurrentUserMentions, UpdateCurrentUserProfile, UpdateUserSettings,
    },
};

#[cfg(feature = "user_api")]
use neptunium_model::{
    id::{Id, marker::ChannelMarker},
    user::settings::UserSettings,
};

use async_trait::async_trait;
use neptunium_http::{
    client::HttpClient,
    endpoints::{
        Endpoint, ExecuteEndpointRequestError,
        channel::{
            AddUserToGroupDm, BulkDeleteMessages, CreateMessage, CreatePrivateChannel,
            CrosspostMessage, DeleteMessage, DeleteMessageAttachment, DeleteOrLeaveChannel,
            DeletePermissionOverwrite, EditMessage, EndPoll, FetchMessage, GetChannel,
            GetPollAnswerVoters, ListActiveGuildThreads, ListArchivedThreads, ListChannelMessages,
            ListJoinedPrivateArchivedThreads, ListPrivateChannels, PollAnswerVotersResponse,
            RemoveUserFromGroupDm, SearchThreads, SetPermissionOverwrite, StartThreadFromMessage,
            ThreadVisibilityMarker, UpdateCallRegion, UpdateChannelSettings,
        },
        guild::{
            CreateGuildChannel, CreateGuildRole, DeleteGuildRole, GetCurrentUserGuildMember,
            GetGuildBan, GetGuildInformation, GetGuildMember, LeaveGuild, ListCurrentUserGuilds,
            ListGuildBans, ListGuildChannels, ListGuildMembers, ListGuildRoles, ModifyGuildRole,
            ToggleDetachedBanner, ToggleGuildTextChannelFlexibleNames,
            UpdateCurrentUserGuildMember, UpdateGuildMember, UpdateGuildRoleHoistPositions,
            UpdateGuildRoleHoistPositionsEntry, UpdateGuildRolePositions,
            UpdateGuildRolePositionsEntry, UpdateGuildSettings, UpdateGuildVanityUrl,
            UpdateGuildVanityUrlResponse,
        },
        invites::{CreateChannelInvite, ListChannelInvites, ListGuildInvites},
        users::{GetCurrentUserProfile, GetUserById, GetUserProfile},
    },
};
use neptunium_model::{
    channel::thread::ThreadChannel, guild::Guild, invites::InviteWithMetadata, user::PartialUser,
};

use crate::{
    CachableEndpoint, Cache, Cached, CachedActiveGuildThreads, CachedArchivedThreads,
    CachedChannel, CachedGuildBan, CachedGuildMember, CachedGuildRole, CachedMessage,
    CachedSearchThreadsResponse, CachedUserProfileFullResponse, channel::CachedChannelData,
    gateway::cached_payload::cache_vec, traits::CacheValue,
};

pub const USER_MAX_GUILDS: usize = 200;

#[async_trait]
impl CachableEndpoint for GetUserById {
    type Response = Cached<<Self as Endpoint>::Response>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        if let Some(cached_user) = cache.users.get(&self.user_id) {
            return Ok(cached_user);
        }
        let res = client.execute(self).await?;
        let user_id = res.id;
        let user = Cached::new(res);
        cache.users.insert(user_id, user.clone());
        Ok(user)
    }
}

#[async_trait]
impl CachableEndpoint for GetUserProfile {
    type Response = Cached<CachedUserProfileFullResponse>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let cache_key = (self.user_id, self.params.guild_id);
        let cached_profile = cache.user_profiles.get(&cache_key);
        let return_cached_profile = 'blk: {
            let Some(cached_profile) = &cached_profile else {
                break 'blk false;
            };
            let profile = cached_profile.load();
            if self.params.with_mutual_friends && profile.mutual_friends.is_none() {
                false
            } else {
                !(self.params.with_mutual_guilds && profile.mutual_guilds.is_none())
            }
        };
        if return_cached_profile {
            // Will never panic because the code that determines whether to return the cached profile already checks for Some(...)
            return Ok(cached_profile.unwrap());
        }

        let guild_id = self.params.guild_id;
        let res = client.execute(self).await?;
        let mut cached_res =
            CachedUserProfileFullResponse::from_user_profile_full_response(res, guild_id, cache);
        if let Some(cached_profile) = cached_profile {
            {
                let profile = cached_profile.load();
                if cached_res.mutual_friends.is_none()
                    && let Some(mutual_friends) = &profile.mutual_friends
                {
                    let mutual_friends = mutual_friends.clone();
                    cached_res.mutual_friends = Some(mutual_friends);
                }
                if cached_res.mutual_guilds.is_none()
                    && let Some(mutual_guilds) = &profile.mutual_guilds
                {
                    let mutual_guilds = mutual_guilds.clone();
                    cached_res.mutual_guilds = Some(mutual_guilds);
                }
            }
            Ok(cached_profile.store_and_return(cached_res))
        } else {
            let id = cached_res.user.load().id;
            let guild_id = self.params.guild_id;
            let cached = Cached::new(cached_res);
            cache.user_profiles.insert((id, guild_id), cached.clone());
            Ok(cached)
        }
    }
}

#[async_trait]
impl CachableEndpoint for DeleteOrLeaveChannel {
    type Response = <Self as Endpoint>::Response;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let channel_id = self.channel_id;
        client.execute(self).await?;
        cache.channels.invalidate(&channel_id);
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for GetChannel {
    type Response = Cached<CachedChannel>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        if let Some(cached_channel) = cache.channels.get(&self.channel_id) {
            return Ok(cached_channel);
        }
        let res = client.execute(self).await?;
        Ok(CachedChannel::from((res, cache)).insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for UpdateChannelSettings {
    type Response = Cached<CachedChannel>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok(CachedChannel::from((res, cache)).insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for UpdateCallRegion {
    type Response = <Self as Endpoint>::Response;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let channel_id = self.channel_id;
        let region_clone = self.region.clone();
        client.execute(self).await?;
        if let Some(cached_channel) = cache.channels.get(&channel_id) {
            cached_channel.modify(move |channel| match &mut channel.data {
                CachedChannelData::GuildVoice { rtc_region, .. } => {
                    *rtc_region = region_clone;
                }
                CachedChannelData::GuildStageVoice { rtc_region, .. } => {
                    *rtc_region = region_clone;
                }
                _ => {}
            });
        }
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for BulkDeleteMessages {
    type Response = <Self as Endpoint>::Response;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let messages = self.messages.clone();
        client.execute(self).await?;
        for message in messages {
            cache.messages.invalidate(&message);
        }
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for ListChannelMessages {
    type Response = Vec<Cached<CachedMessage>>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        let mut cached_messages = Vec::with_capacity(res.len());
        for message in res {
            cached_messages
                .push(CachedMessage::from_message(message, cache).insert_and_return(cache));
        }
        Ok(cached_messages)
    }
}

#[async_trait]
impl CachableEndpoint for GetCurrentUserProfile {
    type Response = Cached<<Self as Endpoint>::Response>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok(res.insert_and_return(cache))
    }
}

#[cfg(feature = "user_api")]
#[async_trait]
impl CachableEndpoint for UpdateCurrentUserProfile {
    type Response = Cached<<Self as Endpoint>::Response>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok(res.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for ListPrivateChannels {
    type Response = Vec<Cached<CachedChannel>>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        let mut cached_channels = Vec::with_capacity(res.len());
        for channel in res {
            cached_channels.push(CachedChannel::from((channel, cache)).insert_and_return(cache));
        }
        Ok(cached_channels)
    }
}

#[async_trait]
impl CachableEndpoint for CreatePrivateChannel {
    type Response = Cached<CachedChannel>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        Ok(CachedChannel::from((client.execute(self).await?, cache)).insert_and_return(cache))
    }
}

#[cfg(feature = "user_api")]
#[async_trait]
impl CachableEndpoint for ListCurrentUserMentions {
    type Response = Vec<Cached<CachedMessage>>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        let mut cached_messages = Vec::with_capacity(res.len());
        for message in res {
            cached_messages
                .push(CachedMessage::from_message(message, cache).insert_and_return(cache));
        }
        Ok(cached_messages)
    }
}

#[cfg(feature = "user_api")]
#[async_trait]
impl CachableEndpoint for PreloadMessagesForChannels {
    type Response = HashMap<Id<ChannelMarker>, Cached<CachedMessage>>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        let mut cached_messages = HashMap::with_capacity(res.len());
        for (id, message) in res {
            cached_messages.insert(
                id,
                CachedMessage::from_message(message, cache).insert_and_return(cache),
            );
        }
        Ok(cached_messages)
    }
}

#[async_trait]
impl CachableEndpoint for CreateMessage {
    type Response = Cached<CachedMessage>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        Ok(
            CachedMessage::from_message(client.execute(self).await?, cache)
                .insert_and_return(cache),
        )
    }
}

#[async_trait]
impl CachableEndpoint for SetPermissionOverwrite {
    type Response = <Self as Endpoint>::Response;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        _cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        client.execute(self).await?;
        // TODO: (currently its wrong ???)
        // Is it even needed if the gateway is going to tell us anyways?
        /*
        if let Some(existing_channel) = cache.channels.get(&self.channel_id) {
            existing_channel.modify(|channel| {
                if let Some(existing_overwrites) = channel.permission_overwrites_mut() {
                    for existing_overwrite in existing_overwrites {
                        if existing_overwrite.entity == self.overwrite.entity {
                            // https://github.com/fluxerapp/fluxer/blob/5da26d4ed5ef9f3fe8bef993c0f10ea4f4ee9c1d/packages/api/src/channel/controllers/ChannelController.tsx#L272
                            // Permission overwrites are set to 0 (empty) if they were not provided in the request.
                            // Docs source: https://docs.fluxer.com/http-api/channels/#set-channel-permission-overwrite
                            existing_overwrite.allow =
                                self.overwrite.allow.unwrap_or(Permissions::empty());
                            existing_overwrite.deny =
                                self.overwrite.deny.unwrap_or(Permissions::empty());
                        }
                    }
                }
            });
        }
        */
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for DeletePermissionOverwrite {
    type Response = <Self as Endpoint>::Response;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        client.execute(self).await?;
        if let Some(existing_channel) = cache.channels.get(&self.channel_id) {
            existing_channel.modify(|channel| {
                if let Some(existing_overwrites) = channel.permission_overwrites_mut() {
                    existing_overwrites
                        .retain(|overwrite| overwrite.entity.id() != self.overwrite_id);
                }
            });
        }
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for AddUserToGroupDm {
    type Response = ();
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        client.execute(self).await?;
        let Some(cached_user) = cache.users.get(&self.user_id) else {
            // TODO: Maybe spawn a new task to fetch the user, but this might not be a good idea
            return Ok(());
        };
        if let Some(existing_channel) = cache.channels.get(&self.channel_id) {
            existing_channel.modify(|channel| {
                let Some(recipients) = channel.recipients_mut() else {
                    tracing::warn!(%self.channel_id, "Cached group DM channel does not have recipients.");
                    return;
                };
                recipients.push(cached_user);
            });
        }
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for RemoveUserFromGroupDm {
    type Response = ();
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        client.execute(self).await?;
        if let Some(existing_channel) = cache.channels.get(&self.channel_id) {
            let _ = existing_channel.try_modify(|channel| {
                let Some(recipients) = channel.recipients_mut() else {
                    tracing::warn!(%self.channel_id, "Cached group DM channel does not have recipients.");
                    return Err(());
                };
                let mut index = None;
                for (i, recipient) in recipients.iter().enumerate() {
                    let recipient = recipient.load();
                    if recipient.id == self.user_id {
                        index = Some(i);
                        break;
                    }
                }
                let Some(index) = index else {
                    tracing::trace!("Group DM recipient was not cached.");
                    return Err(());
                };
                recipients.remove(index);
                Ok(())
            });
        }
        Ok(())
    }
}

#[cfg(feature = "user_api")]
#[async_trait]
impl CachableEndpoint for GetUserSettings {
    type Response = Cached<UserSettings>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        if let Some(cached_settings) = cache.current_user_settings.get() {
            return Ok(cached_settings.clone());
        }
        let res = client.execute(self).await;
        Ok(cache
            .current_user_settings
            .get_or_try_init(|| res.map(Cached::new))?
            .clone())
    }
}

#[cfg(feature = "user_api")]
#[async_trait]
impl CachableEndpoint for UpdateUserSettings {
    type Response = Cached<UserSettings>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let settings = client.execute(self).await?;
        if let Some(cached_settings) = cache.current_user_settings.get() {
            return Ok(cached_settings.store_and_return(settings));
        }
        Ok(cache
            .current_user_settings
            .get_or_init(|| Cached::new(settings))
            .clone())
    }
}

#[async_trait]
impl CachableEndpoint for CreateChannelInvite {
    type Response = Cached<InviteWithMetadata>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        Ok(client.execute(self).await?.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for ListChannelInvites {
    type Response = Vec<Cached<InviteWithMetadata>>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let invites = client.execute(self).await?;
        let cached_invites = cache_vec!(invites, cache);
        Ok(cached_invites)
    }
}

#[async_trait]
impl CachableEndpoint for ListGuildInvites {
    type Response = Vec<Cached<InviteWithMetadata>>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let invites = client.execute(self).await?;
        let cached_invites = cache_vec!(invites, cache);
        Ok(cached_invites)
    }
}

#[async_trait]
impl CachableEndpoint for GetGuildInformation {
    type Response = Cached<Guild>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        if let Some(cached_guild) = cache.guilds.get(&self.guild_id) {
            return Ok(cached_guild);
        }
        let guild = client.execute(self).await?;
        Ok(guild.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for ListGuildChannels {
    type Response = Vec<Cached<CachedChannel>>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let channels = client.execute(self).await?;
        let mut cached_channels = Vec::with_capacity(channels.len());
        for channel in channels {
            cached_channels.push(CachedChannel::from((channel, cache)).insert_and_return(cache));
        }
        Ok(cached_channels)
    }
}

#[async_trait]
impl CachableEndpoint for CreateGuildChannel {
    type Response = Cached<CachedChannel>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok(CachedChannel::from((res, cache)).insert_and_return(cache))
    }
}

#[cfg(feature = "user_api")]
#[async_trait]
impl CachableEndpoint for DeleteGuild {
    type Response = ();
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild_id = self.guild_id;
        client.execute(self).await?;
        cache.guilds.invalidate(&guild_id);
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for ToggleDetachedBanner {
    type Response = Cached<Guild>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild = client.execute(self).await?;
        Ok(guild.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for ListGuildRoles {
    type Response = Vec<Cached<CachedGuildRole>>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild_id = self.guild_id;
        let roles = client.execute(self).await?;
        Ok(roles
            .into_iter()
            .map(|role| CachedGuildRole::from_guild_role(role, guild_id).insert_and_return(cache))
            .collect())
    }
}

#[async_trait]
impl CachableEndpoint for CreateGuildRole {
    type Response = Cached<CachedGuildRole>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild_id = self.guild_id;
        let role = client.execute(self).await?;
        Ok(CachedGuildRole::from_guild_role(role, guild_id).insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for UpdateGuildRolePositions {
    type Response = ();
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let entries = self.body.clone();
        client.execute(self).await?;
        for UpdateGuildRolePositionsEntry { id, position } in entries {
            if let Some(cached_role) = cache.roles.get(&id) {
                cached_role.modify(|role| role.position = position);
            }
        }
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for UpdateGuildRoleHoistPositions {
    type Response = ();
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let entries = self.body.clone();
        client.execute(self).await?;
        for UpdateGuildRoleHoistPositionsEntry {
            id,
            hoist_position: position,
        } in entries
        {
            if let Some(cached_role) = cache.roles.get(&id) {
                cached_role.modify(|role| role.hoist_position = Some(position));
            }
        }
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for DeleteGuildRole {
    type Response = ();
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let role_id = self.role_id;
        client.execute(self).await?;
        cache.roles.invalidate(&role_id);
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for ModifyGuildRole {
    type Response = Cached<CachedGuildRole>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild_id = self.guild_id;
        let role = client.execute(self).await?;
        Ok(CachedGuildRole::from_guild_role(role, guild_id).insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for ToggleGuildTextChannelFlexibleNames {
    type Response = Cached<Guild>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild = client.execute(self).await?;
        Ok(guild.insert_and_return(cache))
    }
}

#[cfg(feature = "user_api")]
#[async_trait]
impl CachableEndpoint for TransferGuildOwnership {
    type Response = Cached<Guild>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild = client.execute(self).await?;
        Ok(guild.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for UpdateGuildVanityUrl {
    type Response = UpdateGuildVanityUrlResponse;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild_id = self.guild_id;
        let res = client.execute(self).await?;
        let code = res.code.clone();
        if let Some(cached_guild) = cache.guilds.get(&guild_id) {
            cached_guild.modify(|guild| guild.vanity_url_code = Some(code));
        }
        Ok(res)
    }
}

#[async_trait]
impl CachableEndpoint for LeaveGuild {
    type Response = ();
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild_id = self.guild_id;
        client.execute(self).await?;
        cache.guilds.invalidate(&guild_id);
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for DeleteMessage {
    type Response = ();
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let message_id = self.message_id;
        client.execute(self).await?;
        cache.messages.invalidate(&message_id);
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for EditMessage {
    type Response = Cached<CachedMessage>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let message = client.execute(self).await?;
        Ok(CachedMessage::from_message(message, cache).insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for FetchMessage {
    type Response = Cached<CachedMessage>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        if let Some(cached_message) = cache.messages.get(&self.message_id) {
            return Ok(cached_message);
        }
        let message = client.execute(self).await?;
        Ok(CachedMessage::from_message(message, cache).insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for DeleteMessageAttachment {
    type Response = ();
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let attachment_id = self.attachment_id;
        let message_id = self.message_id;
        client.execute(self).await?;
        if let Some(cached_message) = cache.messages.get(&message_id) {
            cached_message.modify(|message| {
                message
                    .attachments
                    .retain(|attachment| attachment.id != attachment_id);
            });
        }
        Ok(())
    }
}

#[async_trait]
impl CachableEndpoint for ListGuildMembers {
    type Response = Vec<Cached<CachedGuildMember>>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild_id = self.guild_id;
        let res = client.execute(self).await?;
        Ok(res
            .into_iter()
            .map(|member| {
                CachedGuildMember::from_guild_member(member, guild_id, cache)
                    .insert_and_return(cache)
            })
            .collect::<Vec<_>>())
    }
}

#[async_trait]
impl CachableEndpoint for ListCurrentUserGuilds {
    type Response = Vec<Cached<Guild>>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        #[cfg(feature = "user_api")]
        use neptunium_http::client::TokenType;
        #[cfg(feature = "user_api")]
        if client.token_type == TokenType::User
            && cache.guild_list_is_complete.load(Ordering::Acquire)
        {
            return Ok(cache
                .guilds
                .iter()
                .map(|entry_ref| entry_ref.value().clone())
                .collect());
        }
        #[cfg(feature = "user_api")]
        let is_max_amount = self
            .params
            .limit
            .is_some_and(|value| value == USER_MAX_GUILDS);
        let res = client.execute(self).await?;
        let cached = res
            .into_iter()
            .map(|guild| guild.insert_and_return(cache))
            .collect::<Vec<Cached<Guild>>>();
        #[cfg(feature = "user_api")]
        if client.token_type == TokenType::User && is_max_amount || {
            cache.guilds.sync();
            cache.guilds.entry_count() == USER_MAX_GUILDS as u64
        } {
            cache.guild_list_is_complete.store(true, Ordering::Release);
        }
        Ok(cached)
    }
}

#[cfg(feature = "user_api")]
#[async_trait]
impl CachableEndpoint for CreateGuild {
    type Response = Cached<Guild>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok(res.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for GetGuildMember {
    type Response = Cached<CachedGuildMember>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        if let Some(existing_guild_members) = cache.guild_members.get(&self.guild_id) {
            let existing_guild_members = existing_guild_members.load();
            if let Some(existing_member) = existing_guild_members
                .iter()
                .find(|member| member.load().user.load().id == self.user_id)
            {
                return Ok(Cached::clone(existing_member));
            }
        }
        let guild_id = self.guild_id;
        let res = client.execute(self).await?;
        let cached = CachedGuildMember::from_guild_member(res, guild_id, cache);
        Ok(cached.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for GetCurrentUserGuildMember {
    type Response = Cached<CachedGuildMember>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        if let Some(own_profile) = cache.current_user.get()
            && let Some(existing_guild_members) = cache.guild_members.get(&self.guild_id)
        {
            let own_id = own_profile.load().id;
            let existing_guild_members = existing_guild_members.load();
            if let Some(existing_member) = existing_guild_members
                .iter()
                .find(|member| member.load().user.load().id == own_id)
            {
                return Ok(Cached::clone(existing_member));
            }
        }
        let guild_id = self.guild_id;
        let res = client.execute(self).await?;
        let cached = CachedGuildMember::from_guild_member(res, guild_id, cache);
        Ok(cached.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for UpdateCurrentUserGuildMember {
    type Response = Cached<CachedGuildMember>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild_id = self.guild_id;
        let res = client.execute(self).await?;
        let cached = CachedGuildMember::from_guild_member(res, guild_id, cache);
        Ok(cached.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for UpdateGuildMember {
    type Response = Cached<CachedGuildMember>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let guild_id = self.guild_id;
        let res = client.execute(self).await?;
        let cached = CachedGuildMember::from_guild_member(res, guild_id, cache);
        Ok(cached.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for UpdateGuildSettings {
    type Response = Cached<Guild>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok(res.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for CrosspostMessage {
    type Response = Cached<CachedMessage>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok(CachedMessage::from_message(res, cache).insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for StartThreadFromMessage {
    type Response = Cached<ThreadChannel>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok(res.insert_and_return(cache))
    }
}

#[async_trait]
impl CachableEndpoint for ListActiveGuildThreads {
    type Response = CachedActiveGuildThreads;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok((res, cache).into())
    }
}

#[async_trait]
impl<Vis: ThreadVisibilityMarker> CachableEndpoint for ListArchivedThreads<Vis> {
    type Response = CachedArchivedThreads;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok((res, cache).into())
    }
}

#[async_trait]
impl CachableEndpoint for ListJoinedPrivateArchivedThreads {
    type Response = CachedArchivedThreads;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok((res, cache).into())
    }
}

#[async_trait]
impl CachableEndpoint for SearchThreads {
    type Response = CachedSearchThreadsResponse;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok((res, cache).into())
    }
}

#[async_trait]
impl CachableEndpoint for ListGuildBans {
    type Response = Vec<CachedGuildBan>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok(res.into_iter().map(|ban| (ban, cache).into()).collect())
    }
}

#[async_trait]
impl CachableEndpoint for GetGuildBan {
    type Response = CachedGuildBan;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok((res, cache).into())
    }
}

#[async_trait]
impl CachableEndpoint for GetPollAnswerVoters {
    type Response = Vec<Cached<PartialUser>>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let PollAnswerVotersResponse { users } = client.execute(self).await?;
        Ok(users
            .into_iter()
            .map(|user| user.insert_and_return(cache))
            .collect())
    }
}

#[async_trait]
impl CachableEndpoint for EndPoll {
    type Response = Cached<CachedMessage>;
    async fn execute_cached(
        self,
        client: &Arc<HttpClient>,
        cache: &Arc<Cache>,
    ) -> Result<<Self as CachableEndpoint>::Response, ExecuteEndpointRequestError> {
        let res = client.execute(self).await?;
        Ok(CachedMessage::from_message(res, cache).insert_and_return(cache))
    }
}
