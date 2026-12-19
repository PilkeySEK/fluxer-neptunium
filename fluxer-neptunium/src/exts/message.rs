// TODO: Add some of the saved_media API here.

use async_trait::async_trait;
use neptunium_cache_inmemory::{CachableEndpoint, Cached, CachedMessage};
use neptunium_model::{
    channel::{
        message::{Message, MessageReference},
        thread::ThreadChannel,
    },
    id::{
        Id,
        marker::{AttachmentMarker, ChannelMarker, MessageMarker, UserMarker},
    },
    user::PartialUser,
};

use crate::{
    client::error::ClientError,
    events::context::{ApplyDefaultAllowedMentions, Context},
};

use neptunium_http::endpoints::channel::{
    AddReaction, CreateMessage, CreateMessageBody, CrosspostMessage, CrosspostSource,
    DeleteAllReactions, DeleteAllReactionsOfEmoji, DeleteMessage, DeleteMessageAttachment,
    DeleteOwnReaction, DeleteReaction, EditMessage, EditMessageBody, EndPoll, FetchMessage,
    GetMessageCrosspostSource, GetPollAnswerVoters, GetPollAnswerVotersParams, PinMessage,
    Reaction, StartThreadFromMessage, StartThreadFromMessageData, UnpinMessage, VoteOnPoll,
    VoteOnPollBody,
};

// TODO: Many methods in MessageExt could be implemented for Id<MessageMarker> too:
// Should make those functions be in MessageIdExt and impl MessageIdExt for Message.

#[async_trait]
pub trait MessageExt {
    async fn reply(
        &self,
        ctx: &Context,
        message_body: impl Into<CreateMessageBody> + Send,
    ) -> Result<Cached<CachedMessage>, ClientError>;

    async fn add_reaction(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
    ) -> Result<(), ClientError>;

    async fn delete_own_reaction(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
    ) -> Result<(), ClientError>;

    async fn delete_reaction(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
        target: Id<UserMarker>,
    ) -> Result<(), ClientError>;

    async fn delete_all_reactions_of_emoji(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
    ) -> Result<(), ClientError>;

    async fn delete_all_reactions(&self, ctx: &Context) -> Result<(), ClientError>;

    /// Delete this message.
    async fn delete(&self, ctx: &Context) -> Result<(), ClientError>;

    /// Edit this message.
    async fn edit(
        &self,
        ctx: &Context,
        updates: impl Into<EditMessageBody> + Send,
    ) -> Result<Cached<CachedMessage>, ClientError>;

    /// Re-fetches this message and returns the result.
    async fn fetch(&self, ctx: &Context) -> Result<Cached<CachedMessage>, ClientError>;

    /// Mark the message as read.
    #[cfg(feature = "user_api")]
    async fn acknowledge(&self, ctx: &Context) -> Result<(), ClientError>;

    /// Mark the message as read.
    #[cfg(feature = "user_api")]
    async fn acknowledge_with_options(
        &self,
        ctx: &Context,
        mention_count: Option<u64>,
        manual: Option<bool>,
    ) -> Result<(), ClientError>;

    async fn delete_attachment(
        &self,
        ctx: &Context,
        attachment_id: Id<AttachmentMarker>,
    ) -> Result<(), ClientError>;

    async fn pin(&self, ctx: &Context) -> Result<(), ClientError>;
    async fn unpin(&self, ctx: &Context) -> Result<(), ClientError>;
    /// If this message mentions the current user, deletes it from the user's mention
    /// history. Note that this does not delete the message.
    #[cfg(feature = "user_api")]
    async fn delete_mention(&self, ctx: &Context) -> Result<(), ClientError>;
    /// Saves a message for the current user. Saved messages can be accessed
    /// later from the saved messages list. Messages are saved privately.
    #[cfg(feature = "user_api")]
    async fn save(&self, ctx: &Context) -> Result<(), ClientError>;
    /// Removes a message from the current user’s saved messages.
    /// Does not delete the original message, only removes it from the user’s saved collection.
    #[cfg(feature = "user_api")]
    async fn unsave(&self, ctx: &Context) -> Result<(), ClientError>;
    /// Publishes a message in an announcement channel to every channel that follows it.
    async fn crosspost(&self, ctx: &Context) -> Result<Cached<CachedMessage>, ClientError>;
    /// Same as [`crosspost`].
    ///
    /// [`crosspost`]: Self::crosspost
    async fn publish(&self, ctx: &Context) -> Result<Cached<CachedMessage>, ClientError> {
        self.crosspost(ctx).await
    }
    async fn get_crosspost_source(&self, ctx: &Context) -> Result<CrosspostSource, ClientError>;
    /// Start a thread from this message.
    async fn start_thread(
        &self,
        ctx: &Context,
        data: StartThreadFromMessageData,
    ) -> Result<Cached<ThreadChannel>, ClientError>;
    async fn vote_on_poll(&self, ctx: &Context, body: VoteOnPollBody) -> Result<(), ClientError>;
    async fn get_poll_answer_voters(
        &self,
        ctx: &Context,
        answer_id: u64,
    ) -> Result<Vec<Cached<PartialUser>>, ClientError>;
    async fn end_poll(&self, ctx: &Context) -> Result<Cached<CachedMessage>, ClientError>;
}

#[async_trait]
impl MessageExt for Message {
    async fn reply(
        &self,
        ctx: &Context,
        message_body: impl Into<CreateMessageBody> + Send,
    ) -> Result<Cached<CachedMessage>, crate::client::error::ClientError> {
        let mut message_body = message_body.into().apply_default_allowed_mentions(ctx);
        message_body.message_reference = Some(
            MessageReference::builder()
                .channel_id(self.channel_id)
                .message_id(self.id)
                .build(),
        );
        Ok(CreateMessage::builder()
            .channel_id(self.channel_id)
            .message(message_body)
            .build()
            .execute_cached(ctx.get_http_client(), &ctx.cache)
            .await?)
    }

    async fn add_reaction(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
    ) -> Result<(), crate::client::error::ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(
                AddReaction::builder()
                    .channel_id(self.channel_id)
                    .message_id(self.id)
                    .reaction(reaction.into())
                    .build(),
            )
            .await?)
    }

    async fn delete_own_reaction(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
    ) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(
                DeleteOwnReaction::builder()
                    .channel_id(self.channel_id)
                    .message_id(self.id)
                    .reaction(reaction.into())
                    .build(),
            )
            .await?)
    }

    async fn delete_reaction(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
        target: Id<UserMarker>,
    ) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(
                DeleteReaction::builder()
                    .channel_id(self.channel_id)
                    .message_id(self.id)
                    .reaction(reaction.into())
                    .target(target)
                    .build(),
            )
            .await?)
    }

    async fn delete_all_reactions_of_emoji(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
    ) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(
                DeleteAllReactionsOfEmoji::builder()
                    .channel_id(self.channel_id)
                    .message_id(self.id)
                    .reaction(reaction.into())
                    .build(),
            )
            .await?)
    }

    async fn delete_all_reactions(&self, ctx: &Context) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(
                DeleteAllReactions::builder()
                    .channel_id(self.channel_id)
                    .message_id(self.id)
                    .build(),
            )
            .await?)
    }

    async fn delete(&self, ctx: &Context) -> Result<(), ClientError> {
        Ok(DeleteMessage {
            channel_id: self.channel_id,
            message_id: self.id,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn edit(
        &self,
        ctx: &Context,
        updates: impl Into<EditMessageBody> + Send,
    ) -> Result<Cached<CachedMessage>, ClientError> {
        Ok(EditMessage {
            channel_id: self.channel_id,
            message_id: self.id,
            body: updates.into().apply_default_allowed_mentions(ctx),
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn fetch(&self, ctx: &Context) -> Result<Cached<CachedMessage>, ClientError> {
        Ok(FetchMessage {
            channel_id: self.channel_id,
            message_id: self.id,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    #[cfg(feature = "user_api")]
    async fn acknowledge(&self, ctx: &Context) -> Result<(), ClientError> {
        use neptunium_http::endpoints::channel::AcknowledgeMessage;

        Ok(ctx
            .get_http_client()
            .execute(
                AcknowledgeMessage::builder()
                    .message_id(self.id)
                    .channel_id(self.channel_id)
                    .build(),
            )
            .await?)
    }

    #[cfg(feature = "user_api")]
    async fn acknowledge_with_options(
        &self,
        ctx: &Context,
        mention_count: Option<u64>,
        manual: Option<bool>,
    ) -> Result<(), ClientError> {
        use neptunium_http::endpoints::channel::AcknowledgeMessage;

        Ok(ctx
            .get_http_client()
            .execute(AcknowledgeMessage {
                message_id: self.id,
                channel_id: self.channel_id,
                mention_count,
                manual,
            })
            .await?)
    }

    async fn delete_attachment(
        &self,
        ctx: &Context,
        attachment_id: Id<AttachmentMarker>,
    ) -> Result<(), ClientError> {
        Ok(DeleteMessageAttachment {
            channel_id: self.channel_id,
            message_id: self.id,
            attachment_id,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn pin(&self, ctx: &Context) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(PinMessage {
                channel_id: self.channel_id,
                message_id: self.id,
            })
            .await?)
    }

    async fn unpin(&self, ctx: &Context) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(UnpinMessage {
                channel_id: self.channel_id,
                message_id: self.id,
            })
            .await?)
    }

    #[cfg(feature = "user_api")]
    async fn delete_mention(&self, ctx: &Context) -> Result<(), ClientError> {
        use neptunium_http::endpoints::users::DeleteMention;

        Ok(ctx
            .get_http_client()
            .execute(DeleteMention {
                message_id: self.id,
            })
            .await?)
    }

    #[cfg(feature = "user_api")]
    async fn save(&self, ctx: &Context) -> Result<(), ClientError> {
        use neptunium_http::endpoints::channel::SaveMessage;

        Ok(ctx
            .get_http_client()
            .execute(SaveMessage {
                message_id: self.id,
                channel_id: self.channel_id,
            })
            .await?)
    }
    #[cfg(feature = "user_api")]
    async fn unsave(&self, ctx: &Context) -> Result<(), ClientError> {
        use neptunium_http::endpoints::channel::UnsaveMessage;

        Ok(ctx
            .get_http_client()
            .execute(UnsaveMessage {
                message_id: self.id,
            })
            .await?)
    }

    async fn crosspost(&self, ctx: &Context) -> Result<Cached<CachedMessage>, ClientError> {
        Ok(CrosspostMessage {
            message_id: self.id,
            channel_id: self.channel_id,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn get_crosspost_source(&self, ctx: &Context) -> Result<CrosspostSource, ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(GetMessageCrosspostSource {
                message_id: self.id,
                channel_id: self.channel_id,
            })
            .await?)
    }

    async fn start_thread(
        &self,
        ctx: &Context,
        data: StartThreadFromMessageData,
    ) -> Result<Cached<ThreadChannel>, ClientError> {
        Ok(StartThreadFromMessage {
            channel_id: self.channel_id,
            message_id: self.id,
            data,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn vote_on_poll(&self, ctx: &Context, body: VoteOnPollBody) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(VoteOnPoll {
                channel_id: self.channel_id,
                message_id: self.id,
                body,
                params: None,
            })
            .await?)
    }

    async fn get_poll_answer_voters(
        &self,
        ctx: &Context,
        answer_id: u64,
    ) -> Result<Vec<Cached<PartialUser>>, ClientError> {
        Ok(GetPollAnswerVoters {
            channel_id: self.channel_id,
            message_id: self.id,
            answer_id,
            params: Some(GetPollAnswerVotersParams {
                limit: Some(100),
                after: None,
            }),
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn end_poll(&self, ctx: &Context) -> Result<Cached<CachedMessage>, ClientError> {
        Ok(EndPoll {
            channel_id: self.channel_id,
            message_id: self.id,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }
}

#[async_trait]
impl MessageExt for CachedMessage {
    async fn reply(
        &self,
        ctx: &Context,
        message_body: impl Into<CreateMessageBody> + Send,
    ) -> Result<Cached<CachedMessage>, crate::client::error::ClientError> {
        let mut message_body = message_body.into().apply_default_allowed_mentions(ctx);
        message_body.message_reference = Some(
            MessageReference::builder()
                .channel_id(self.channel_id)
                .message_id(self.id)
                .build(),
        );
        Ok(CreateMessage::builder()
            .channel_id(self.channel_id)
            .message(message_body)
            .build()
            .execute_cached(ctx.get_http_client(), &ctx.cache)
            .await?)
    }

    async fn add_reaction(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
    ) -> Result<(), crate::client::error::ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(
                AddReaction::builder()
                    .channel_id(self.channel_id)
                    .message_id(self.id)
                    .reaction(reaction.into())
                    .build(),
            )
            .await?)
    }

    async fn delete_own_reaction(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
    ) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(
                DeleteOwnReaction::builder()
                    .channel_id(self.channel_id)
                    .message_id(self.id)
                    .reaction(reaction.into())
                    .build(),
            )
            .await?)
    }

    async fn delete_reaction(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
        target: Id<UserMarker>,
    ) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(
                DeleteReaction::builder()
                    .channel_id(self.channel_id)
                    .message_id(self.id)
                    .reaction(reaction.into())
                    .target(target)
                    .build(),
            )
            .await?)
    }

    async fn delete_all_reactions_of_emoji(
        &self,
        ctx: &Context,
        reaction: impl Into<Reaction> + Send,
    ) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(
                DeleteAllReactionsOfEmoji::builder()
                    .channel_id(self.channel_id)
                    .message_id(self.id)
                    .reaction(reaction.into())
                    .build(),
            )
            .await?)
    }

    async fn delete_all_reactions(&self, ctx: &Context) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(
                DeleteAllReactions::builder()
                    .channel_id(self.channel_id)
                    .message_id(self.id)
                    .build(),
            )
            .await?)
    }

    async fn delete(&self, ctx: &Context) -> Result<(), ClientError> {
        Ok(DeleteMessage {
            channel_id: self.channel_id,
            message_id: self.id,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn edit(
        &self,
        ctx: &Context,
        updates: impl Into<EditMessageBody> + Send,
    ) -> Result<Cached<CachedMessage>, ClientError> {
        Ok(EditMessage {
            channel_id: self.channel_id,
            message_id: self.id,
            body: updates.into().apply_default_allowed_mentions(ctx),
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn fetch(&self, ctx: &Context) -> Result<Cached<CachedMessage>, ClientError> {
        Ok(FetchMessage {
            channel_id: self.channel_id,
            message_id: self.id,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    #[cfg(feature = "user_api")]
    async fn acknowledge(&self, ctx: &Context) -> Result<(), ClientError> {
        use neptunium_http::endpoints::channel::AcknowledgeMessage;

        Ok(ctx
            .get_http_client()
            .execute(
                AcknowledgeMessage::builder()
                    .message_id(self.id)
                    .channel_id(self.channel_id)
                    .build(),
            )
            .await?)
    }

    #[cfg(feature = "user_api")]
    async fn acknowledge_with_options(
        &self,
        ctx: &Context,
        mention_count: Option<u64>,
        manual: Option<bool>,
    ) -> Result<(), ClientError> {
        use neptunium_http::endpoints::channel::AcknowledgeMessage;

        Ok(ctx
            .get_http_client()
            .execute(AcknowledgeMessage {
                message_id: self.id,
                channel_id: self.channel_id,
                mention_count,
                manual,
            })
            .await?)
    }

    async fn delete_attachment(
        &self,
        ctx: &Context,
        attachment_id: Id<AttachmentMarker>,
    ) -> Result<(), ClientError> {
        Ok(DeleteMessageAttachment {
            channel_id: self.channel_id,
            message_id: self.id,
            attachment_id,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn pin(&self, ctx: &Context) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(PinMessage {
                channel_id: self.channel_id,
                message_id: self.id,
            })
            .await?)
    }

    async fn unpin(&self, ctx: &Context) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(UnpinMessage {
                channel_id: self.channel_id,
                message_id: self.id,
            })
            .await?)
    }

    #[cfg(feature = "user_api")]
    async fn delete_mention(&self, ctx: &Context) -> Result<(), ClientError> {
        use neptunium_http::endpoints::users::DeleteMention;

        Ok(ctx
            .get_http_client()
            .execute(DeleteMention {
                message_id: self.id,
            })
            .await?)
    }

    #[cfg(feature = "user_api")]
    async fn save(&self, ctx: &Context) -> Result<(), ClientError> {
        use neptunium_http::endpoints::channel::SaveMessage;

        Ok(ctx
            .get_http_client()
            .execute(SaveMessage {
                message_id: self.id,
                channel_id: self.channel_id,
            })
            .await?)
    }
    #[cfg(feature = "user_api")]
    async fn unsave(&self, ctx: &Context) -> Result<(), ClientError> {
        use neptunium_http::endpoints::channel::UnsaveMessage;

        Ok(ctx
            .get_http_client()
            .execute(UnsaveMessage {
                message_id: self.id,
            })
            .await?)
    }

    async fn crosspost(&self, ctx: &Context) -> Result<Cached<CachedMessage>, ClientError> {
        Ok(CrosspostMessage {
            message_id: self.id,
            channel_id: self.channel_id,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn get_crosspost_source(&self, ctx: &Context) -> Result<CrosspostSource, ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(GetMessageCrosspostSource {
                message_id: self.id,
                channel_id: self.channel_id,
            })
            .await?)
    }

    async fn start_thread(
        &self,
        ctx: &Context,
        data: StartThreadFromMessageData,
    ) -> Result<Cached<ThreadChannel>, ClientError> {
        Ok(StartThreadFromMessage {
            channel_id: self.channel_id,
            message_id: self.id,
            data,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn vote_on_poll(&self, ctx: &Context, body: VoteOnPollBody) -> Result<(), ClientError> {
        Ok(ctx
            .get_http_client()
            .execute(VoteOnPoll {
                channel_id: self.channel_id,
                message_id: self.id,
                body,
                params: None,
            })
            .await?)
    }

    async fn get_poll_answer_voters(
        &self,
        ctx: &Context,
        answer_id: u64,
    ) -> Result<Vec<Cached<PartialUser>>, ClientError> {
        Ok(GetPollAnswerVoters {
            channel_id: self.channel_id,
            message_id: self.id,
            answer_id,
            params: Some(GetPollAnswerVotersParams {
                limit: Some(100),
                after: None,
            }),
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    async fn end_poll(&self, ctx: &Context) -> Result<Cached<CachedMessage>, ClientError> {
        Ok(EndPoll {
            channel_id: self.channel_id,
            message_id: self.id,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }
}

#[async_trait]
pub trait MessageIdExt {
    async fn fetch(
        &self,
        ctx: &Context,
        channel_id: Id<ChannelMarker>,
    ) -> Result<Cached<CachedMessage>, ClientError>;
    /// Saves a message for the current user. Saved messages can be accessed
    /// later from the saved messages list. Messages are saved privately.
    #[cfg(feature = "user_api")]
    async fn save(&self, ctx: &Context, channel_id: Id<ChannelMarker>) -> Result<(), ClientError>;
    /// Removes a message from the current user’s saved messages.
    /// Does not delete the original message, only removes it from the user’s saved collection.
    #[cfg(feature = "user_api")]
    async fn unsave(&self, ctx: &Context) -> Result<(), ClientError>;
}

#[async_trait]
impl MessageIdExt for Id<MessageMarker> {
    async fn fetch(
        &self,
        ctx: &Context,
        channel_id: Id<ChannelMarker>,
    ) -> Result<Cached<CachedMessage>, ClientError> {
        Ok(FetchMessage {
            channel_id,
            message_id: *self,
        }
        .execute_cached(ctx.get_http_client(), &ctx.cache)
        .await?)
    }

    #[cfg(feature = "user_api")]
    async fn save(&self, ctx: &Context, channel_id: Id<ChannelMarker>) -> Result<(), ClientError> {
        use neptunium_http::endpoints::channel::SaveMessage;

        Ok(ctx
            .get_http_client()
            .execute(SaveMessage {
                message_id: *self,
                channel_id,
            })
            .await?)
    }

    #[cfg(feature = "user_api")]
    async fn unsave(&self, ctx: &Context) -> Result<(), ClientError> {
        use neptunium_http::endpoints::channel::UnsaveMessage;

        Ok(ctx
            .get_http_client()
            .execute(UnsaveMessage { message_id: *self })
            .await?)
    }
}
