//! Chat state and the pure rules that update it. No I/O happens here.

use std::collections::{BTreeMap, HashMap};

use protocol::{Channel, ChannelId, ErrorCode, Message, Sequenced, User, Uuid};

use crate::view::{ChannelRow, DeliveryStatus, MessageRow, UserRow, ViewModel};

pub(crate) const MAX_WINDOW: u32 = 500;

#[derive(Debug, Clone, Copy, Default, PartialEq, Eq)]
pub(crate) enum History {
    #[default]
    NotLoaded,
    Loading,
    Loaded,
}

#[derive(Debug, Default)]
pub(crate) struct ChannelLog {
    /// Confirmed messages by sequence number.
    pub messages: BTreeMap<u64, Message>,
    pub history: History,
    /// The server holds messages older than the oldest one cached.
    pub has_older: bool,
    pub loading_older: bool,
    /// Window size; zero means one page.
    pub limit: u32,
    pub skip_newest: u32,
    pub unread: u32,
    pub draft: String,
}

/// How long a queued message looks like a sent one before it shows as sending.
pub(crate) const SENDING_DELAY_MS: u64 = 300;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub(crate) enum Delivery {
    /// Not yet confirmed. Sent again after every reconnect.
    Queued,
    /// Confirmed, waiting for the message itself to arrive.
    Acked,
    Failed,
}

#[derive(Debug)]
pub(crate) struct Pending {
    pub nonce: Uuid,
    pub channel: ChannelId,
    pub text: String,
    pub created_ms: u64,
    pub delivery: Delivery,
}

#[derive(Debug, Default)]
pub(crate) struct Chat {
    pub me: Option<User>,
    pub channels: Vec<Channel>,
    pub logs: HashMap<ChannelId, ChannelLog>,
    pub selected: Option<ChannelId>,
    /// Messages written here that the server has not echoed back, oldest first.
    pub outbox: Vec<Pending>,
    /// Counts full resyncs, so that older history responses are ignored.
    pub epoch: u64,
}

impl Chat {
    pub fn log(&mut self, channel: ChannelId) -> &mut ChannelLog {
        self.logs.entry(channel).or_default()
    }

    /// The connection to the server was made, or made again. What was cached
    /// may be stale, so it is dropped and fetched again.
    pub fn ready(&mut self, user: User) {
        self.me = Some(user);
        self.epoch += 1;
        for log in self.logs.values_mut() {
            log.messages.clear();
            log.history = History::NotLoaded;
            log.has_older = false;
            log.loading_older = false;
            log.skip_newest = 0;
        }
    }

    /// Stores a message that arrived, from a history page or as the reply to a
    /// send. A message already cached is ignored.
    pub fn message_created(&mut self, seq: u64, msg: Message) {
        let channel = msg.channel;
        let mine = self.is_mine(&msg);
        let selected = self.selected == Some(channel);
        let is_new = self.insert(seq, msg);
        if is_new {
            let log = self.log(channel);
            // Keep a scrolled-back window on the same messages.
            if log.skip_newest > 0 {
                log.skip_newest += 1;
            }
            if !selected && !mine {
                log.unread += 1;
            }
        }
    }

    /// Merges a history page into a channel.
    pub fn history(&mut self, channel: ChannelId, page: Vec<Sequenced>, has_more: bool) {
        for item in page {
            if item.msg.channel == channel {
                self.insert(item.seq, item.msg);
            }
        }
        let log = self.log(channel);
        log.history = History::Loaded;
        log.loading_older = false;
        log.has_older = has_more;
    }

    /// The server confirmed a send.
    pub fn ack(&mut self, nonce: Uuid) {
        let Some(index) = self.outbox.iter().position(|p| p.nonce == nonce) else {
            return;
        };
        let channel = self.outbox[index].channel;
        let arrived = self.logs.get(&channel).is_some_and(|log| {
            log.messages
                .values()
                .rev()
                .any(|m| m.nonce == nonce && self.is_mine(m))
        });
        if arrived {
            self.outbox.remove(index);
        } else {
            self.outbox[index].delivery = Delivery::Acked;
        }
    }

    /// The server rejected a send.
    pub fn reject(&mut self, nonce: Uuid, _code: ErrorCode) {
        if let Some(pending) = self.outbox.iter_mut().find(|p| p.nonce == nonce) {
            pending.delivery = Delivery::Failed;
        }
    }

    fn is_mine(&self, msg: &Message) -> bool {
        self.me.as_ref().is_some_and(|me| me.id == msg.author.id)
    }

    /// Stores a confirmed message and retires its pending copy. Returns
    /// whether the message was not cached before.
    fn insert(&mut self, seq: u64, msg: Message) -> bool {
        if self.is_mine(&msg) {
            self.outbox.retain(|p| p.nonce != msg.nonce);
        }
        self.log(msg.channel).messages.insert(seq, msg).is_none()
    }

    /// Fills the chat part of a view model.
    pub fn render(&self, page_size: u32, now_ms: u64, vm: &mut ViewModel) {
        vm.me = self.me.as_ref().map(|u| UserRow {
            id: u.id,
            name: u.name.clone(),
        });
        vm.channels = self
            .channels
            .iter()
            .map(|c| ChannelRow {
                id: c.id,
                name: c.name.clone(),
                selected: self.selected == Some(c.id),
                unread: self.logs.get(&c.id).map_or(0, |log| log.unread),
            })
            .collect();
        vm.selected_channel = self.selected;

        let Some(channel) = self.selected else { return };
        let empty = ChannelLog::default();
        let log = self.logs.get(&channel).unwrap_or(&empty);

        let limit = match log.limit {
            0 => page_size,
            limit => limit,
        } as usize;
        let total = log.messages.len();
        let skip = (log.skip_newest as usize).min(total);
        let end = total - skip;
        let start = end.saturating_sub(limit);

        vm.messages = log
            .messages
            .iter()
            .skip(start)
            .take(end - start)
            .map(|(&seq, m)| MessageRow {
                key: m.nonce.to_string(),
                author: m.author.name.clone(),
                text: m.text.clone(),
                sent_at_ms: m.sent_at_ms,
                mine: self.is_mine(m),
                status: DeliveryStatus::Sent,
                seq: Some(seq),
            })
            .collect();

        if skip == 0 {
            let me = self.me.as_ref().map_or("", |u| u.name.as_str());
            vm.messages.extend(
                self.outbox
                    .iter()
                    .filter(|p| p.channel == channel)
                    .map(|p| MessageRow {
                        key: p.nonce.to_string(),
                        author: me.to_owned(),
                        text: p.text.clone(),
                        sent_at_ms: p.created_ms,
                        mine: true,
                        status: match p.delivery {
                            // A fast confirmation must not flash "sending".
                            Delivery::Queued
                                if now_ms.saturating_sub(p.created_ms) < SENDING_DELAY_MS =>
                            {
                                DeliveryStatus::Sent
                            }
                            Delivery::Queued => DeliveryStatus::Sending,
                            Delivery::Acked => DeliveryStatus::Sent,
                            Delivery::Failed => DeliveryStatus::Failed,
                        },
                        seq: None,
                    }),
            );
        }

        vm.has_older = start > 0 || log.has_older;
        vm.has_newer = skip > 0;
        vm.loading = log.history == History::Loading || log.loading_older;
        vm.draft = log.draft.clone();
    }
}

#[cfg(test)]
mod tests {
    use protocol::{MessageId, UserId};

    use super::*;

    const GENERAL: ChannelId = ChannelId(1);
    const RANDOM: ChannelId = ChannelId(2);

    fn user(id: u64) -> User {
        User {
            id: UserId(id),
            name: format!("user{id}"),
        }
    }

    fn message(seq: u64, channel: ChannelId, author: u64) -> Message {
        Message {
            id: MessageId(seq),
            channel,
            author: user(author),
            text: format!("m{seq}"),
            sent_at_ms: seq,
            nonce: Uuid::from_u128(seq.into()),
        }
    }

    fn chat() -> Chat {
        let mut chat = Chat::default();
        chat.ready(user(1));
        chat.selected = Some(GENERAL);
        chat
    }

    fn texts(chat: &Chat, page_size: u32) -> Vec<String> {
        let mut vm = ViewModel::default();
        chat.render(page_size, 0, &mut vm);
        vm.messages.into_iter().map(|m| m.text).collect()
    }

    fn pending(seq: u64) -> Pending {
        Pending {
            nonce: Uuid::from_u128(seq.into()),
            channel: GENERAL,
            text: format!("m{seq}"),
            created_ms: 0,
            delivery: Delivery::Queued,
        }
    }

    #[test]
    fn ignores_a_message_seen_before() {
        let mut chat = chat();
        chat.message_created(1, message(1, RANDOM, 2));
        chat.message_created(1, message(1, RANDOM, 2));
        assert_eq!(chat.logs[&RANDOM].unread, 1);
    }

    #[test]
    fn echo_retires_the_pending_copy() {
        let mut chat = chat();
        chat.outbox.push(pending(1));
        assert_eq!(texts(&chat, 10), ["m1"]);
        chat.message_created(1, message(1, GENERAL, 1));
        assert!(chat.outbox.is_empty());
        assert_eq!(texts(&chat, 10), ["m1"]);
    }

    #[test]
    fn another_user_cannot_retire_our_pending_message() {
        let mut chat = chat();
        chat.outbox.push(pending(1));
        chat.message_created(1, message(1, GENERAL, 2));
        assert_eq!(chat.outbox.len(), 1);
    }

    #[test]
    fn ack_after_history_retires_the_pending_copy() {
        let mut chat = chat();
        chat.outbox.push(pending(1));
        chat.ack(Uuid::from_u128(1));
        assert_eq!(chat.outbox[0].delivery, Delivery::Acked);
        chat.history(
            GENERAL,
            vec![Sequenced {
                seq: 1,
                msg: message(1, GENERAL, 1),
            }],
            false,
        );
        assert!(chat.outbox.is_empty());
    }

    #[test]
    fn resync_drops_cache_but_keeps_outbox_and_drafts() {
        let mut chat = chat();
        chat.message_created(1, message(1, GENERAL, 2));
        chat.log(GENERAL).draft = "half typed".into();
        chat.outbox.push(pending(9));
        chat.ready(user(1));
        assert!(chat.logs[&GENERAL].messages.is_empty());
        assert_eq!(chat.logs[&GENERAL].draft, "half typed");
        assert_eq!(chat.outbox.len(), 1);
    }

    #[test]
    fn window_covers_the_newest_page_and_scrolls() {
        let mut chat = chat();
        for seq in 1..=10 {
            chat.message_created(seq, message(seq, GENERAL, 2));
        }
        assert_eq!(texts(&chat, 3), ["m8", "m9", "m10"]);

        chat.log(GENERAL).skip_newest = 4;
        assert_eq!(texts(&chat, 3), ["m4", "m5", "m6"]);

        // A new message does not move a scrolled-back window.
        chat.message_created(11, message(11, GENERAL, 2));
        assert_eq!(texts(&chat, 3), ["m4", "m5", "m6"]);

        chat.log(GENERAL).skip_newest = 100;
        assert!(texts(&chat, 3).is_empty());
    }
}
