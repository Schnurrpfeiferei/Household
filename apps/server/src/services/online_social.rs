//! Friends, visits, gifts and trades from the instance's side (#285). What a
//! person sends is taken here first and given back when the Hub refuses;
//! what they receive is given here once the Hub records the claim.

use crate::protocol::UserId;
use crate::protocol::hub::{
    FRIEND_ACCEPT, FRIEND_ADD, FRIEND_REMOVE, FRIENDS, FriendCode, FriendRef, Friends, GIFT,
    GIFT_CLAIM, GiftRef, INBOX, Inbox, LIKE, OfferTrade, PlayerRef, SHOWCASE, SendGift, Showcase,
    ShowcaseCreature, TRADE_ACT, TRADE_CLAIM, TRADE_OFFER, Trade, TradeAction, TradeItem,
    TradeKind, TradeMove, TradeRef, VISIT, Visit,
};
use crate::protocol::online::{AddFriend, OfferTradeRequest, SendGiftRequest};
use crate::quests::CATALOG;

use super::house::{starter_layout, starter_owned};
use super::{HouseholdService, Result, ServiceError};
use crate::hub::social::valid_trade_item;

impl HouseholdService {
    /// Sends the person's house and creatures, so friends see them as they
    /// are now. A failure only means friends see an older picture.
    async fn share_showcase(&self, user: UserId) {
        let result = async {
            let (house, _) = self
                .store
                .house(user, &starter_layout(), &starter_owned())
                .await?;
            let creatures = self
                .store
                .owned_creatures(user)
                .await?
                .into_iter()
                .map(|c| ShowcaseCreature {
                    species: c.species,
                    level: c.level,
                })
                .collect();
            self.hub_send::<_, serde_json::Value>(
                SHOWCASE,
                &Showcase {
                    player: user.0,
                    house,
                    creatures,
                },
            )
            .await
        }
        .await;
        if let Err(error) = result {
            tracing::info!(%error, "could not share a house with the Hub");
        }
    }

    /// The person's friends. Their own house is shared on the way.
    pub async fn online_friends(&self, token: &str) -> Result<Friends> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.share_showcase(user.id).await;
        self.hub_send(FRIENDS, &PlayerRef { player: user.id.0 })
            .await
    }

    /// Asks someone by friend code, or accepts when they asked first.
    pub async fn add_online_friend(&self, token: &str, request: AddFriend) -> Result<Friends> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.hub_send(
            FRIEND_ADD,
            &FriendCode {
                player: user.id.0,
                code: request.code,
            },
        )
        .await
    }

    /// Accepts a request of someone who asked the person.
    pub async fn accept_online_friend(&self, token: &str, friend: u64) -> Result<Friends> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.hub_send(
            FRIEND_ACCEPT,
            &FriendRef {
                player: user.id.0,
                friend,
            },
        )
        .await
    }

    pub async fn remove_online_friend(&self, token: &str, friend: u64) -> Result<Friends> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.hub_send(
            FRIEND_REMOVE,
            &FriendRef {
                player: user.id.0,
                friend,
            },
        )
        .await
    }

    pub async fn visit_online_friend(&self, token: &str, friend: u64) -> Result<Visit> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.hub_send(
            VISIT,
            &FriendRef {
                player: user.id.0,
                friend,
            },
        )
        .await
    }

    pub async fn like_online_friend(&self, token: &str, friend: u64) -> Result<Visit> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.hub_send(
            LIKE,
            &FriendRef {
                player: user.id.0,
                friend,
            },
        )
        .await
    }

    /// Sends pocket items to a friend. They leave the pocket now.
    pub async fn gift_online_friend(
        &self,
        token: &str,
        friend: u64,
        request: SendGiftRequest,
    ) -> Result<Inbox> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let item = TradeItem {
            kind: TradeKind::Item,
            key: request.item.clone(),
            count: request.count,
        };
        if !valid_trade_item(&item) {
            return Err(ServiceError::BadRequest);
        }
        self.take(user.id, &item).await?;
        let sent = self
            .hub_send::<_, serde_json::Value>(
                GIFT,
                &SendGift {
                    player: user.id.0,
                    friend,
                    item: request.item,
                    count: request.count,
                },
            )
            .await;
        if let Err(error) = sent {
            self.give(user.id, &item).await?;
            return Err(error);
        }
        self.hub_send(INBOX, &PlayerRef { player: user.id.0 }).await
    }

    pub async fn online_inbox(&self, token: &str) -> Result<Inbox> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        self.hub_send(INBOX, &PlayerRef { player: user.id.0 }).await
    }

    /// Takes a gift into the pocket.
    pub async fn claim_online_gift(&self, token: &str, gift: u64) -> Result<TradeItem> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let item: TradeItem = self
            .hub_send(
                GIFT_CLAIM,
                &GiftRef {
                    player: user.id.0,
                    gift,
                },
            )
            .await?;
        self.give(user.id, &item).await?;
        Ok(item)
    }

    /// Offers a trade to a friend. What the person gives leaves now and comes
    /// back if the offer is declined or cancelled.
    pub async fn offer_online_trade(
        &self,
        token: &str,
        request: OfferTradeRequest,
    ) -> Result<Trade> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        if !valid_trade_item(&request.give) || !valid_trade_item(&request.want) {
            return Err(ServiceError::BadRequest);
        }
        self.take(user.id, &request.give).await?;
        let offered = self
            .hub_send::<_, Trade>(
                TRADE_OFFER,
                &OfferTrade {
                    player: user.id.0,
                    friend: request.friend,
                    give: request.give.clone(),
                    want: request.want,
                },
            )
            .await;
        if offered.is_err() {
            self.give(user.id, &request.give).await?;
        }
        offered
    }

    /// Accepts, declines or cancels a trade. Accepting takes what was asked
    /// for here and gives what was offered; cancelling gives the person's own
    /// part back.
    pub async fn act_online_trade(
        &self,
        token: &str,
        trade: u64,
        action: TradeMove,
    ) -> Result<Trade> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let inbox: Inbox = self
            .hub_send(INBOX, &PlayerRef { player: user.id.0 })
            .await?;
        let found = inbox
            .trades
            .into_iter()
            .find(|t| t.id == trade)
            .ok_or(ServiceError::NotFound)?;
        if action == TradeMove::Accept {
            self.take(user.id, &found.want).await?;
        }
        let request = TradeAction {
            player: user.id.0,
            trade,
            action,
        };
        let done = self.hub_send::<_, Trade>(TRADE_ACT, &request).await;
        match (&done, action) {
            (Err(_), TradeMove::Accept) => self.give(user.id, &found.want).await?,
            (Ok(_), TradeMove::Accept) => self.give(user.id, &found.give).await?,
            (Ok(_), TradeMove::Cancel) => self.give(user.id, &found.give).await?,
            _ => {}
        }
        done
    }

    /// The offerer takes what a finished trade gives, or their part of a
    /// declined one back.
    pub async fn claim_online_trade(&self, token: &str, trade: u64) -> Result<TradeItem> {
        let user = self.authenticate(token).await?;
        self.online_person_of(user.id).await?;
        let item: TradeItem = self
            .hub_send(
                TRADE_CLAIM,
                &TradeRef {
                    player: user.id.0,
                    trade,
                },
            )
            .await?;
        self.give(user.id, &item).await?;
        Ok(item)
    }

    /// Takes what is to leave: refused with [`ServiceError::NotEnoughMaterials`]
    /// when the person does not have it free.
    async fn take(&self, user: UserId, item: &TradeItem) -> Result<()> {
        let taken = match item.kind {
            TradeKind::Item => self.store.take_pocket(user, &item.key, item.count).await?,
            TradeKind::Piece => {
                let (layout, _) = self
                    .store
                    .house(user, &starter_layout(), &starter_owned())
                    .await?;
                let placed = layout.pieces.iter().filter(|p| p.piece == item.key).count();
                let placed = u32::try_from(placed).unwrap_or(u32::MAX);
                self.store
                    .take_piece(user, &item.key, item.count, placed)
                    .await?
            }
            TradeKind::Creature => self.store.take_creature(user, &item.key).await?,
        };
        if taken {
            Ok(())
        } else {
            Err(ServiceError::NotEnoughMaterials)
        }
    }

    /// Gives what arrived, if the catalogs know it.
    async fn give(&self, user: UserId, item: &TradeItem) -> Result<()> {
        if !valid_trade_item(item) {
            return Err(ServiceError::Internal);
        }
        match item.kind {
            TradeKind::Item => self.store.give_pocket(user, &item.key, item.count).await?,
            TradeKind::Piece => {
                self.store
                    .house(user, &starter_layout(), &starter_owned())
                    .await?;
                for _ in 0..item.count {
                    self.store.give_piece(user, &item.key).await?;
                }
            }
            TradeKind::Creature => {
                let rarity = CATALOG
                    .creature(&item.key)
                    .map_or("common", |c| c.rarity.as_str());
                self.store.give_creature(user, &item.key, rarity).await?;
            }
        }
        Ok(())
    }
}
