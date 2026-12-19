use neptunium_model::gateway::payload::incoming::{
    MessagePollVoteAdd, MessagePollVoteAddMany, MessagePollVoteRemove, MessagePollVoteRemoveMany,
};

use crate::gateway::cached_payload::CachedPayload;

impl CachedPayload for MessagePollVoteAdd {
    type NonCached = MessagePollVoteAdd;
    fn cache_payload(non_cached: Self::NonCached, cache: &std::sync::Arc<crate::Cache>) -> Self {
        if let Some(message) = cache.messages.get(&non_cached.message_id) {
            message.modify(|message| {
                let Some(poll) = &mut message.poll else {
                    tracing::warn!(payload = ?non_cached, "No `poll` on cached message.");
                    return;
                };
                if let Some(results) = &mut poll.results {
                    results.total_votes += 1;
                    if let Some(answer_counts) = &mut results.answer_counts {
                        if let Some(answer) = answer_counts
                            .iter_mut()
                            .find(|answer| Some(answer.id) == non_cached.answer_id)
                        {
                            answer.count += 1;
                            // TODO: me_voted ?
                        }
                    }
                }
            });
        }

        non_cached
    }
}

impl CachedPayload for MessagePollVoteRemove {
    type NonCached = MessagePollVoteRemove;
    fn cache_payload(non_cached: Self::NonCached, cache: &std::sync::Arc<crate::Cache>) -> Self {
        if let Some(message) = cache.messages.get(&non_cached.message_id) {
            message.modify(|message| {
                let Some(poll) = &mut message.poll else {
                    tracing::warn!(payload = ?non_cached, "No `poll` on cached message.");
                    return;
                };
                if let Some(results) = &mut poll.results {
                    results.total_votes = results.total_votes.saturating_sub(1);
                    if let Some(answer_counts) = &mut results.answer_counts {
                        if let Some(answer) = answer_counts
                            .iter_mut()
                            .find(|answer| Some(answer.id) == non_cached.answer_id)
                        {
                            answer.count = answer.count.saturating_sub(1);
                            // TODO: me_voted ?
                        }
                    }
                }
            });
        }

        non_cached
    }
}

impl CachedPayload for MessagePollVoteAddMany {
    type NonCached = MessagePollVoteAddMany;
    fn cache_payload(non_cached: Self::NonCached, cache: &std::sync::Arc<crate::Cache>) -> Self {
        if let Some(message) = cache.messages.get(&non_cached.message_id) {
            message.modify(|message| {
                let Some(poll) = &mut message.poll else {
                    tracing::warn!(payload = ?non_cached, "No `poll` on cached message.");
                    return;
                };
                if let Some(results) = &mut poll.results {
                    results.total_votes += 1;
                    if let Some(answer_counts) = &mut results.answer_counts {
                        for vote in &non_cached.votes {
                            if let Some(answer) = answer_counts
                                .iter_mut()
                                .find(|answer| Some(answer.id) == vote.answer_id)
                            {
                                answer.count += 1;
                                // TODO: me_voted ?
                            }
                        }
                    }
                }
            });
        }

        non_cached
    }
}

impl CachedPayload for MessagePollVoteRemoveMany {
    type NonCached = MessagePollVoteRemoveMany;
    fn cache_payload(non_cached: Self::NonCached, cache: &std::sync::Arc<crate::Cache>) -> Self {
        if let Some(message) = cache.messages.get(&non_cached.message_id) {
            message.modify(|message| {
                let Some(poll) = &mut message.poll else {
                    tracing::warn!(payload = ?non_cached, "No `poll` on cached message.");
                    return;
                };
                if let Some(results) = &mut poll.results {
                    results.total_votes = results.total_votes.saturating_sub(1);
                    if let Some(answer_counts) = &mut results.answer_counts {
                        for vote in &non_cached.votes {
                            if let Some(answer) = answer_counts
                                .iter_mut()
                                .find(|answer| Some(answer.id) == vote.answer_id)
                            {
                                answer.count = answer.count.saturating_sub(1);
                                // TODO: me_voted ?
                            }
                        }
                    }
                }
            });
        }

        non_cached
    }
}
