use serde_repr::{Deserialize_repr, Serialize_repr};

use crate::id::{Id, marker::EmojiMarker};

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct Poll {
    pub question: PollQuestion,
    /// The answers in the order they were sent.
    pub answers: Vec<PollAnswer>,
    // ISO8601
    pub expiry: jiff::Timestamp,
    pub allow_multiselect: bool,
    pub anonymous_voting: bool,
    pub moderators_see_votes: bool,
    pub results_visibility: PollResultsVisibility,
    pub layout_type: PollLayoutType,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub results: Option<PollResults>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PollQuestion {
    /// `1`-`300` characters.
    pub text: String,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PollAnswer {
    pub answer_id: u64,
    pub poll_media: PollMedia,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PollMedia {
    /// `1`-`55` characters.
    pub text: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub emoji: Option<PollEmoji>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PollEmoji {
    /// `None` when the emoji is a unicode emoji.
    pub id: Option<Id<EmojiMarker>>,
    /// The unicode emoji or the name of the custom emoji.
    pub name: String,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub animated: Option<bool>,
}

#[derive(serde::Serialize, serde::Deserialize, Clone, Debug, PartialEq, Eq)]
pub struct PollResults {
    pub is_finalized: bool,
    pub total_votes: usize,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub answer_counts: Option<Vec<PollAnswerCount>>,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub me_answer_ids: Option<Vec<u64>>,
}

#[derive(serde::Serialize, serde::Deserialize, Copy, Clone, Debug, PartialEq, Eq)]
pub struct PollAnswerCount {
    pub id: u64,
    pub count: usize,
    /// Absent from message create and message update events.
    #[serde(skip_serializing_if = "Option::is_none")]
    pub me_voted: Option<bool>,
}

#[derive(Serialize_repr, Deserialize_repr, Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PollResultsVisibility {
    Always = 0,
    AfterVoting = 1,
    AfterEnd = 2,
}

#[derive(Serialize_repr, Deserialize_repr, Copy, Clone, Debug, PartialEq, Eq)]
#[repr(u8)]
pub enum PollLayoutType {
    /// The only layout.
    Default = 1,
}
