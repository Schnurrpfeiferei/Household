//! Friends, visits, likes, gifts and trades at the Hub (#285). Only friends
//! see or send anything to each other. A gift or a trade passes through the
//! Hub, which records it once, so a repeated claim gives nothing twice.

use crate::house::{FLOORS, Placement, WALLPAPERS, fits, piece_def};
use crate::protocol::hub::{
    FRIEND_ACCEPT, FRIEND_ADD, FRIEND_REMOVE, FRIENDS, Friend, FriendCode, FriendRef, GIFT,
    GIFT_CLAIM, GIFTS_PER_DAY, GiftRef, INBOX, Inbox, LIKE, MAX_GIFT_COUNT, OfferTrade, PlayerRef,
    SHOWCASE, SendGift, Showcase, TRADE_ACT, TRADE_CLAIM, TRADE_OFFER, Trade, TradeAction,
    TradeItem, TradeKind, TradeMove, TradeRef, TradeStatus, VISIT, Visit,
};
use crate::quests::{CATALOG, LEVEL_CAP};
use crate::repositories::{HubPlayer, StoredTrade};
use crate::world::WORLD_ITEMS;

use super::hub::{HubCaller, answer, parse};
use super::quest::today;
use super::{HouseholdService, Result, ServiceError};

/// Whether `item` names something that exists, in an amount that may move.
pub(super) fn valid_trade_item(item: &TradeItem) -> bool {
    let known = match item.kind {
        TradeKind::Piece => piece_def(&item.key).is_some(),
        TradeKind::Creature => CATALOG.creature(&item.key).is_some() && item.count == 1,
        TradeKind::Item => WORLD_ITEMS.iter().any(|(key, _)| *key == item.key),
    };
    known && (1..=MAX_GIFT_COUNT).contains(&item.count)
}

fn valid_showcase(showcase: &Showcase) -> bool {
    let house = &showcase.house;
    let placements: Vec<Placement<'_>> = house
        .pieces
        .iter()
        .map(|p| Placement {
            piece: &p.piece,
            x: p.x,
            z: p.z,
            turn: p.turn,
        })
        .collect();
    WALLPAPERS.contains(&house.wallpaper.as_str())
        && FLOORS.contains(&house.floor.as_str())
        && fits(&placements)
        && showcase.creatures.len() <= CATALOG.creatures.len()
        && showcase
            .creatures
            .iter()
            .all(|c| CATALOG.creature(&c.species).is_some() && (1..=LEVEL_CAP).contains(&c.level))
}

impl HouseholdService {
    pub(super) async fn hub_social_call(
        &self,
        caller: &HubCaller,
        method: &str,
        body: &[u8],
    ) -> Result<Option<serde_json::Value>> {
        Ok(Some(match method {
            FRIENDS => {
                let request: PlayerRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                answer(&self.store.hub_friends_of(me.id).await?)?
            }
            FRIEND_ADD => {
                let request: FriendCode = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                let code = request.code.trim().to_ascii_uppercase();
                let other = self
                    .store
                    .hub_player_by_code(&code)
                    .await?
                    .filter(|other| other.id != me.id)
                    .ok_or(ServiceError::NotFound)?;
                // A player of a banned instance cannot be found.
                self.store
                    .hub_friend(other.id)
                    .await?
                    .ok_or(ServiceError::NotFound)?;
                self.store.hub_request_friend(me.id, other.id).await?;
                answer(&self.store.hub_friends_of(me.id).await?)?
            }
            FRIEND_ACCEPT => {
                let request: FriendRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                if !self
                    .store
                    .hub_friend_requested(request.friend, me.id)
                    .await?
                {
                    return Err(ServiceError::NotFound);
                }
                self.store.hub_request_friend(me.id, request.friend).await?;
                answer(&self.store.hub_friends_of(me.id).await?)?
            }
            FRIEND_REMOVE => {
                let request: FriendRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                self.store.hub_remove_friend(me.id, request.friend).await?;
                answer(&self.store.hub_friends_of(me.id).await?)?
            }
            SHOWCASE => {
                let showcase: Showcase = parse(body)?;
                let me = self.hub_player_for(caller, showcase.player).await?;
                if !valid_showcase(&showcase) {
                    return Err(self.implausible(caller, "showcase").await);
                }
                self.store
                    .hub_save_showcase(me.id, &showcase.house, &showcase.creatures)
                    .await?;
                answer(&serde_json::json!({}))?
            }
            VISIT => {
                let request: FriendRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                answer(&self.hub_visit(&me, request.friend).await?)?
            }
            LIKE => {
                let request: FriendRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                self.require_friends(me.id, request.friend).await?;
                self.store.hub_like(me.id, request.friend, &today()).await?;
                answer(&self.hub_visit(&me, request.friend).await?)?
            }
            GIFT => {
                let gift: SendGift = parse(body)?;
                let me = self.hub_player_for(caller, gift.player).await?;
                self.require_friends(me.id, gift.friend).await?;
                let item = TradeItem {
                    kind: TradeKind::Item,
                    key: gift.item.clone(),
                    count: gift.count,
                };
                if !valid_trade_item(&item) {
                    return Err(ServiceError::BadRequest);
                }
                if self.store.hub_gifts_sent_today(me.id).await? >= GIFTS_PER_DAY {
                    return Err(ServiceError::DailyLimit);
                }
                self.store
                    .hub_send_gift(me.id, gift.friend, &gift.item, gift.count)
                    .await?;
                answer(&serde_json::json!({}))?
            }
            INBOX => {
                let request: PlayerRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                answer(&self.hub_inbox(&me).await?)?
            }
            GIFT_CLAIM => {
                let request: GiftRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                let (key, count) = self
                    .store
                    .hub_claim_gift(me.id, request.gift)
                    .await?
                    .ok_or(ServiceError::AlreadyClaimed)?;
                answer(&TradeItem {
                    kind: TradeKind::Item,
                    key,
                    count,
                })?
            }
            TRADE_OFFER => {
                let offer: OfferTrade = parse(body)?;
                let me = self.hub_player_for(caller, offer.player).await?;
                self.require_friends(me.id, offer.friend).await?;
                if !valid_trade_item(&offer.give) || !valid_trade_item(&offer.want) {
                    return Err(ServiceError::BadRequest);
                }
                let id = self
                    .store
                    .hub_offer_trade(me.id, offer.friend, &offer.give, &offer.want)
                    .await?;
                let trade = self
                    .store
                    .hub_trade(id)
                    .await?
                    .ok_or(ServiceError::Internal)?;
                answer(&self.trade_view(trade, me.id).await?)?
            }
            TRADE_ACT => {
                let request: TradeAction = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                let trade = self
                    .store
                    .hub_trade(request.trade)
                    .await?
                    .ok_or(ServiceError::NotFound)?;
                let (allowed, status) = match request.action {
                    TradeMove::Accept => (trade.to == me.id, TradeStatus::Done),
                    TradeMove::Decline => (trade.to == me.id, TradeStatus::Declined),
                    TradeMove::Cancel => (trade.from == me.id, TradeStatus::Cancelled),
                };
                if !allowed {
                    return Err(ServiceError::NotFound);
                }
                if request.action == TradeMove::Accept {
                    self.require_friends(me.id, trade.from).await?;
                }
                if !self.store.hub_close_trade(trade.id, status).await? {
                    return Err(ServiceError::AlreadyClaimed);
                }
                let trade = self
                    .store
                    .hub_trade(trade.id)
                    .await?
                    .ok_or(ServiceError::Internal)?;
                answer(&self.trade_view(trade, me.id).await?)?
            }
            TRADE_CLAIM => {
                let request: TradeRef = parse(body)?;
                let me = self.hub_player_for(caller, request.player).await?;
                let trade = self
                    .store
                    .hub_claim_trade(request.trade, me.id)
                    .await?
                    .ok_or(ServiceError::AlreadyClaimed)?;
                answer(&if trade.status == TradeStatus::Done {
                    trade.want
                } else {
                    trade.give
                })?
            }
            _ => return Ok(None),
        }))
    }

    async fn require_friends(&self, me: u64, other: u64) -> Result<()> {
        if self.store.hub_are_friends(me, other).await?
            && self.store.hub_friend(other).await?.is_some()
        {
            Ok(())
        } else {
            Err(ServiceError::NotFriends)
        }
    }

    async fn hub_visit(&self, me: &HubPlayer, friend: u64) -> Result<Visit> {
        if friend != me.id {
            self.require_friends(me.id, friend).await?;
        }
        let who = self
            .store
            .hub_friend(friend)
            .await?
            .ok_or(ServiceError::NotFound)?;
        let showcase = self.store.hub_showcase(friend).await?;
        let (likes, _, liked_today) = self.store.hub_likes(me.id, friend, &today()).await?;
        let (house, creatures) = match showcase {
            Some((house, creatures)) => (Some(house), creatures),
            None => (None, Vec::new()),
        };
        Ok(Visit {
            friend: who,
            house,
            creatures,
            likes,
            liked_today,
        })
    }

    async fn hub_inbox(&self, me: &HubPlayer) -> Result<Inbox> {
        let gifts = self.store.hub_open_gifts(me.id).await?;
        let mut trades = Vec::new();
        for trade in self.store.hub_trades_of(me.id).await? {
            trades.push(self.trade_view(trade, me.id).await?);
        }
        let (_, likes_today, _) = self.store.hub_likes(me.id, me.id, &today()).await?;
        Ok(Inbox {
            gifts,
            trades,
            likes_today,
        })
    }

    async fn trade_view(&self, trade: StoredTrade, me: u64) -> Result<Trade> {
        let mine = trade.from == me;
        let other_id = if mine { trade.to } else { trade.from };
        let other = self.store.hub_friend(other_id).await?.unwrap_or(Friend {
            id: other_id,
            name: String::new(),
            instance: String::new(),
        });
        Ok(Trade {
            id: trade.id,
            mine,
            other,
            give: trade.give,
            want: trade.want,
            status: trade.status,
            claimed: trade.claimed,
            at_ms: trade.at_ms,
        })
    }
}
