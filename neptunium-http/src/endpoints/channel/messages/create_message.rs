use bon::Builder;
use reqwest::Method;
use serde::Serialize;

use neptunium_model::{
    channel::message::{
        Message, MessageFlags, MessageReference, PollMedia, PollQuestion, embed::RichEmbed,
        nonce::Nonce,
    },
    id::{
        Id,
        marker::{ChannelMarker, StickerMarker},
    },
    time::duration::{Duration, Hours},
};

use crate::{
    endpoints::{
        Endpoint,
        channel::{
            EditMessageBody,
            messages::{allowed_mentions::AllowedMentions, attachment::AttachmentRequest},
        },
    },
    request::Request,
};

/// [Source](https://github.com/fluxerapp/fluxer/blob/03813bbe17db008452f0f1be3090a7d2970a5447/packages/schema/src/domains/message/MessageRequestSchemas.tsx#L247).
#[derive(Builder, Serialize, Clone, Debug)]
pub struct CreateMessageBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    #[builder(into)]
    pub content: Option<String>,
    #[builder(default = Vec::new())]
    pub embeds: Vec<RichEmbed>,
    #[builder(default = Vec::new())]
    pub attachments: Vec<AttachmentRequest>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub message_reference: Option<MessageReference>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub allowed_mentions: Option<AllowedMentions>,
    #[builder(default)]
    pub flags: MessageFlags,
    #[builder(default = Nonce::generate())]
    pub nonce: Nonce,
    #[serde(skip_serializing_if = "Option::is_none", rename = "favorite_meme_id")]
    pub saved_media_id: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub sticker_ids: Option<Vec<Id<StickerMarker>>>,
    // #[serde(skip_serializing_if = "Option::is_none")]
    // pub tts: Option<bool>,
    #[builder(default = false)]
    #[serde(skip_serializing_if = "std::ops::Not::not")]
    pub tts: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub poll: Option<PollCreate>,
}

impl From<String> for CreateMessageBody {
    fn from(value: String) -> Self {
        Self {
            content: Some(value),
            embeds: vec![],
            attachments: vec![],
            message_reference: None,
            allowed_mentions: None,
            flags: MessageFlags::empty(),
            nonce: Nonce::generate(),
            saved_media_id: None,
            sticker_ids: None,
            tts: false,
            poll: None,
        }
    }
}

impl From<&str> for CreateMessageBody {
    fn from(value: &str) -> Self {
        Self::from(value.to_string())
    }
}

impl From<RichEmbed> for CreateMessageBody {
    fn from(value: RichEmbed) -> Self {
        Self::from(vec![value])
    }
}

impl From<Vec<RichEmbed>> for CreateMessageBody {
    fn from(value: Vec<RichEmbed>) -> Self {
        Self {
            content: None,
            embeds: value,
            attachments: Vec::new(),
            message_reference: None,
            allowed_mentions: None,
            flags: MessageFlags::empty(),
            nonce: Nonce::generate(),
            saved_media_id: None,
            sticker_ids: None,
            tts: false,
            poll: None,
        }
    }
}

#[derive(Builder, Clone, Debug)]
pub struct CreateMessage {
    pub channel_id: Id<ChannelMarker>,
    pub message: CreateMessageBody,
}

impl Endpoint for CreateMessage {
    type Response = Message;

    fn into_request(self) -> crate::request::Request {
        Request::builder()
            .body(serde_json::to_string(&self.message).unwrap())
            .method(Method::POST)
            .path(format!("/channels/{}/messages", self.channel_id))
            .build()
    }
}

impl From<EditMessageBody> for CreateMessageBody {
    fn from(value: EditMessageBody) -> Self {
        Self {
            content: value.content,
            embeds: value.embeds.unwrap_or_default(),
            attachments: value.attachments.unwrap_or_default(),
            allowed_mentions: value.allowed_mentions,
            flags: value.flags.unwrap_or_default(),
            message_reference: None,
            nonce: Nonce::generate(),
            saved_media_id: None,
            sticker_ids: None,
            tts: false,
            poll: None,
        }
    }
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq, bon::Builder)]
pub struct PollCreate {
    pub question: PollQuestion,
    /// `1`-`10` answers.
    pub answers: Vec<PollAnswerCreate>,
    pub duration: Option<Duration<Hours>>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq, bon::Builder)]
pub struct PollAnswerCreate {
    pub poll_media: PollMedia,
}
