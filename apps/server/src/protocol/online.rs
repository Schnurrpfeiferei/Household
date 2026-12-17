//! The app's side of the Hub (#282). The app talks only to its own server,
//! which talks to the Hub for it, so the app never holds the instance's key.
//! An instance is offline unless its admin connects it, and a person shares
//! nothing unless they opt in.

use serde::{Deserialize, Serialize};

use super::hub::InstanceStatus;

/// `GET`: what the person shares. `PUT` ([`JoinOnline`]): opt in or change
/// the public name. `DELETE`: opt out; the Hub forgets the person.
pub const ONLINE_PATH: &str = "/api/online";

/// Admin only. `GET`: the connection. `PUT` ([`ConnectHub`]): connect.
/// `DELETE`: disconnect.
pub const ADMIN_HUB_PATH: &str = "/api/admin/hub";
/// Admin only, `POST`: run the domain check again.
pub const ADMIN_HUB_VERIFY_PATH: &str = "/api/admin/hub/verify";

/// Connects the instance. With no `url` the server is its own Hub, which
/// needs `HUB_ENABLED`; then `domain` and `email` are not needed.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ConnectHub {
    pub url: Option<String>,
    pub domain: Option<String>,
    pub email: Option<String>,
    /// The instance's name that others see.
    pub name: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HubConnection {
    pub connected: bool,
    /// The Hub's address; none when the server is its own Hub.
    pub url: Option<String>,
    /// The Hub the operator suggests (`HUB_URL`); empty for none.
    pub default_url: String,
    /// This server is a Hub, so it can be its own.
    pub can_be_own_hub: bool,
    /// What the Hub says about the instance; none when not connected or when
    /// the Hub did not answer.
    pub status: Option<InstanceStatus>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct JoinOnline {
    pub public_name: String,
    /// Also share self-reported numbers, such as tasks done, on boards
    /// marked unverified.
    pub share_stats: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OnlineResponse {
    /// The instance is connected to a Hub.
    pub available: bool,
    pub opted_in: bool,
    pub public_name: Option<String>,
    pub share_stats: bool,
    pub friend_code: Option<String>,
}

// ---- Async PvP (#283) ----

/// `PUT` ([`SetTeam`]): the team others fight. `GET /api/online/arena`: the
/// arena ([`super::hub::Arena`]).
pub const ONLINE_TEAM_PATH: &str = "/api/online/team";
pub const ONLINE_ARENA_PATH: &str = "/api/online/arena";
/// `POST`: fight someone ([`super::hub::Duel`]). `GET /api/online/duels/{id}`:
/// one duel again.
pub const ONLINE_DUELS_PATH: &str = "/api/online/duels";
/// `GET /api/online/leaderboards/{board}?scope=global|instance`.
pub const ONLINE_LEADERBOARDS_PATH: &str = "/api/online/leaderboards";

/// The species of the team, from the person's own collection. The server
/// sends the Hub their level and stats as it has them; the app sends none.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SetTeam {
    pub species: Vec<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ScopeQuery {
    pub scope: Option<super::hub::Scope>,
}

// ---- Leagues and seasons (#284) ----

/// `GET`: the household league ([`super::hub::League`]).
pub const ONLINE_LEAGUE_PATH: &str = "/api/online/league";
/// `GET`: the season and its reward track ([`super::hub::Season`]).
/// `POST /api/online/season/tiers/{tier}`: claim a tier; the reward is given
/// at once ([`super::hub::Reward`]).
pub const ONLINE_SEASON_PATH: &str = "/api/online/season";

// ---- Friends, visits, gifts and trades (#285) ----

/// `GET`: friends and requests ([`super::hub::Friends`]). `POST`
/// ([`AddFriend`]): ask someone by friend code, or accept. `DELETE
/// /api/online/friends/{id}`: end a friendship or a request.
/// `GET /api/online/friends/{id}/visit`, `POST .../like`, `POST .../gift`
/// ([`SendGiftRequest`]), `POST .../accept` (accept their request).
pub const ONLINE_FRIENDS_PATH: &str = "/api/online/friends";
/// `GET`: gifts to take and trades ([`super::hub::Inbox`]).
pub const ONLINE_INBOX_PATH: &str = "/api/online/inbox";
/// `POST /api/online/gifts/{id}/claim`: take a gift into the pocket.
pub const ONLINE_GIFTS_PATH: &str = "/api/online/gifts";
/// `POST` ([`OfferTradeRequest`]): offer a trade. `POST
/// /api/online/trades/{id}` ([`TradeMoveRequest`]): accept, decline or
/// cancel. `POST /api/online/trades/{id}/claim`: take what it gives back.
pub const ONLINE_TRADES_PATH: &str = "/api/online/trades";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct AddFriend {
    pub code: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendGiftRequest {
    pub item: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferTradeRequest {
    /// The friend's id at the Hub.
    pub friend: u64,
    pub give: super::hub::TradeItem,
    pub want: super::hub::TradeItem,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeMoveRequest {
    pub action: super::hub::TradeMove,
}

// ---- Global events, the ghost raid and the recipe exchange (#286) ----

/// `GET`: events ([`super::hub::Events`]). `POST
/// /api/online/events/{id}/claim`: take the reward ([`super::hub::Reward`]).
pub const ONLINE_EVENTS_PATH: &str = "/api/online/events";
/// `GET`: the raid ([`super::hub::RaidView`]). `POST /api/online/raid/attack`:
/// fight the boss with the saved team ([`super::hub::RaidHit`]). `POST
/// /api/online/raid/{id}/claim`: take the reward of a defeated raid.
pub const ONLINE_RAID_PATH: &str = "/api/online/raid";
/// `GET ?search=`: shared recipes ([`super::hub::SharedRecipes`]). `POST`
/// ([`ShareRecipeRequest`]): share one of the person's recipes. `GET
/// /api/online/recipes/{id}`: one ([`super::hub::SharedRecipe`]). `POST
/// /api/online/recipes/{id}/copy` ([`CopyRecipe`]): save a copy here
/// ([`super::recipe::Recipe`]); cooking it tells the Hub.
pub const ONLINE_RECIPES_PATH: &str = "/api/online/recipes";

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShareRecipeRequest {
    /// The id of the person's recipe here.
    pub recipe: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeSearchQuery {
    pub search: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct CopyRecipe {
    pub key: super::Uuid,
    pub space: super::task::TaskSpace,
}
