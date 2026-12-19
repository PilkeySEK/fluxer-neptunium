use neptunium_model::{
    channel::message::Message,
    id::{
        Id,
        marker::{ChannelMarker, MessageMarker, UserMarker},
    },
    user::PartialUser,
};
use reqwest::Method;
use serde::{Deserialize, Serialize};

use crate::{endpoints::Endpoint, request::Request};

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, bon::Builder)]
pub struct VoteOnPollBody {
    /// Answers to vote for.
    pub answer_ids: Vec<u64>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, bon::Builder)]
pub struct VoteOnPollParams {
    // TODO: Don't make it cause caching problems :D
    /// Currently will potentially cause caching problems if set to `Some(...)`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub session_id: Option<String>,
}

#[derive(Clone, Debug, bon::Builder, PartialEq, Eq)]
pub struct VoteOnPoll {
    pub channel_id: Id<ChannelMarker>,
    pub message_id: Id<MessageMarker>,
    pub body: VoteOnPollBody,
    pub params: Option<VoteOnPollParams>,
}

impl Endpoint for VoteOnPoll {
    type Response = ();
    fn into_request(self) -> crate::request::Request {
        Request::builder()
            .method(Method::PUT)
            .body(serde_json::to_string(&self.body).unwrap())
            .maybe_params(
                self.params
                    .map(|params| serde_qs::to_string(&params).unwrap()),
            )
            .path(format!(
                "/channels/{}/polls/{}/answers/@me",
                self.channel_id, self.message_id
            ))
            .build()
    }
}

#[derive(Serialize, Deserialize, Copy, Clone, Debug, PartialEq, Eq, bon::Builder)]
pub struct GetPollAnswerVotersParams {
    /// How many users to return, `1`-`100`, default `25`.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub limit: Option<usize>,
    /// Return users with an ID after this one.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub after: Option<Id<UserMarker>>,
}

#[derive(Copy, Clone, Debug, bon::Builder, PartialEq, Eq)]
pub struct GetPollAnswerVoters {
    pub channel_id: Id<ChannelMarker>,
    pub message_id: Id<MessageMarker>,
    pub answer_id: u64,
    pub params: Option<GetPollAnswerVotersParams>,
}

#[derive(Serialize, Deserialize, Clone, Debug, PartialEq, Eq, bon::Builder)]
pub struct PollAnswerVotersResponse {
    /// Ordered by user ID.
    pub users: Vec<PartialUser>,
}

impl Endpoint for GetPollAnswerVoters {
    type Response = PollAnswerVotersResponse;
    fn into_request(self) -> Request {
        Request::builder()
            .method(Method::GET)
            .maybe_params(
                self.params
                    .map(|params| serde_qs::to_string(&params).unwrap()),
            )
            .path(format!(
                "/channels/{}/polls/{}/answers/{}",
                self.channel_id, self.message_id, self.answer_id
            ))
            .build()
    }
}

#[derive(Copy, Clone, Debug, bon::Builder, PartialEq, Eq)]
pub struct EndPoll {
    pub channel_id: Id<ChannelMarker>,
    pub message_id: Id<MessageMarker>,
}

impl Endpoint for EndPoll {
    type Response = Message;
    fn into_request(self) -> Request {
        Request::builder()
            .method(Method::POST)
            .path(format!(
                "/channels/{}/polls/{}/expire",
                self.channel_id, self.message_id
            ))
            .build()
    }
}
