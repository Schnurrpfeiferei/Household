//! The Hub (#281): one central server that self-hosted instances may connect
//! to, for leaderboards, async PvP and shared events.
//!
//! An instance is never trusted, because its owner controls its database. So
//! the Hub ranks only what it computed or checked itself. Every call is a
//! `POST {HUB_PATH}/{method}` with a JSON body, signed with the instance's
//! Ed25519 key in the headers below; only [`REGISTER`] is unsigned.
//!
//! What is signed is [`signed_text`]: the method, the time, a nonce and the
//! SHA-256 of the body, so a call cannot be replayed or moved to another
//! method.

use serde::{Deserialize, Serialize};

/// Where the Hub answers. A server that is not a Hub answers 404 here.
pub const HUB_PATH: &str = "/api/hub";

pub fn hub_call_path(method: &str) -> String {
    format!("{HUB_PATH}/{method}")
}

/// What an instance serves so that the Hub can check it owns its domain: the
/// challenge the Hub gave at registration, as plain text.
pub const WELL_KNOWN_PATH: &str = "/.well-known/household-hub";

/// The instance's id at the Hub.
pub const HEADER_INSTANCE: &str = "x-hub-instance";
/// Milliseconds since 1970, when the call was signed.
pub const HEADER_TIME: &str = "x-hub-time";
/// A value the instance uses once.
pub const HEADER_NONCE: &str = "x-hub-nonce";
/// The Ed25519 signature of [`signed_text`], in base64.
pub const HEADER_SIGNATURE: &str = "x-hub-signature";

/// How far the time of a call may be from the Hub's clock.
pub const MAX_CLOCK_SKEW_MS: u64 = 5 * 60 * 1000;
/// Days after the domain check in which an instance has no ranked access.
pub const PROBATION_DAYS: u64 = 7;
/// The longest nonce.
pub const MAX_NONCE_CHARS: usize = 64;

/// What the signature covers. `body_sha256` is the lower-case hex SHA-256 of
/// the body as sent.
pub fn signed_text(method: &str, time_ms: u64, nonce: &str, body_sha256: &str) -> String {
    format!("household-hub/1\n{method}\n{time_ms}\n{nonce}\n{body_sha256}")
}

/// Unsigned: tells the Hub about an instance and its public key.
pub const REGISTER: &str = "register";
/// Asks the Hub to read [`WELL_KNOWN_PATH`] on the instance's domain.
pub const VERIFY: &str = "verify";
/// The instance as the Hub sees it ([`InstanceStatus`]).
pub const STATUS: &str = "status";

/// Registers an instance. A domain that is registered already keeps its old
/// key until the new one passes the domain check, so nobody can take over a
/// domain they do not control.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RegisterInstance {
    /// The host name the instance is reached at, such as `home.example.org`.
    pub domain: String,
    /// The admin's contact address at the Hub.
    pub email: String,
    /// A name for the instance that others see.
    pub name: String,
    /// The Ed25519 public key, 32 bytes in base64.
    pub public_key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Registered {
    pub instance: u64,
    /// What [`WELL_KNOWN_PATH`] must serve.
    pub challenge: String,
}

/// An instance as the Hub sees it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstanceStatus {
    pub instance: u64,
    pub domain: String,
    pub name: String,
    /// The domain check passed.
    pub verified: bool,
    /// Until when it has no ranked access; none before the domain check.
    pub probation_until_ms: Option<u64>,
    /// Verified and out of probation: its people count in ranked play.
    pub ranked: bool,
}

/// An instance in the Hub admin's list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HubInstance {
    pub id: u64,
    pub domain: String,
    pub name: String,
    pub email: String,
    pub created_at_ms: u64,
    pub verified_at_ms: Option<u64>,
    pub probation_until_ms: Option<u64>,
    pub banned: bool,
    pub ban_reason: Option<String>,
    /// How often its data failed a plausibility check.
    pub flags: u32,
    /// The Hub itself, as an instance of its own.
    pub local: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct HubInstancesResponse {
    pub instances: Vec<HubInstance>,
}

/// Bans an instance as a whole: all its calls are refused, and its domain and
/// email cannot register again.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct BanInstance {
    pub reason: String,
}

pub const ADMIN_INSTANCES_PATH: &str = "/api/admin/hub/instances";

pub fn admin_ban_path(instance: u64) -> String {
    format!("{ADMIN_INSTANCES_PATH}/{instance}/ban")
}

pub fn admin_unban_path(instance: u64) -> String {
    format!("{ADMIN_INSTANCES_PATH}/{instance}/unban")
}

/// The longest ban reason.
pub const MAX_BAN_REASON_CHARS: usize = 500;
/// The longest instance name.
pub const MAX_INSTANCE_NAME_CHARS: usize = 60;

/// Links a person of the instance to the Hub, or renames them. `player` is
/// the person's id on the instance; the Hub never learns more about them
/// than the public name.
pub const PLAYER: &str = "player";
/// Forgets a person and all the Hub keeps about them.
pub const LEAVE: &str = "leave";

/// The longest public name at the Hub.
pub const MAX_PUBLIC_NAME_CHARS: usize = 30;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkPlayer {
    pub player: u64,
    pub name: String,
    /// The person shares self-reported numbers (#284). Turning it off makes
    /// the Hub forget the numbers it has.
    #[serde(default)]
    pub share_stats: bool,
}

/// A call about one person of the instance.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlayerRef {
    pub player: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LinkedPlayer {
    /// The person's id at the Hub.
    pub id: u64,
    /// What friends type to find them.
    pub friend_code: String,
}

// ---- Async PvP (#283) ----

/// Saves the person's team for duels ([`TeamSnapshot`]).
pub const TEAM: &str = "team";
/// The person's arena: team, rating and recent duels ([`Arena`]).
pub const ARENA: &str = "arena";
/// Fights the saved team of someone near the person's rating ([`Duel`]).
pub const DUEL: &str = "duel";
/// One duel of the person, with its events ([`DuelRef`] → [`Duel`]).
pub const DUEL_GET: &str = "duel_get";
/// A leaderboard ([`LeaderboardQuery`] → [`Leaderboard`]).
pub const LEADERBOARD: &str = "leaderboard";

/// Duels a person may start in a UTC day.
pub const DUELS_PER_DAY: u32 = 10;
/// The rating everyone starts at.
pub const START_RATING: i32 = 1000;

/// A creature of a team as the instance says it is. The Hub checks the stats
/// against the species, level and bonus, and fights with its own numbers.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SnapshotCreature {
    pub species: String,
    pub level: u32,
    pub bonus: super::quest::Stats,
    pub stats: super::quest::Stats,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TeamSnapshot {
    pub player: u64,
    /// One to [`super::battle::TEAM_SIZE`] creatures of different species.
    pub team: Vec<SnapshotCreature>,
    /// All the experience of the person's whole collection: what every level
    /// took plus the experience towards the next one, summed over species.
    pub collection_experience: u64,
}

/// A duel in a list.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelSummary {
    pub id: u64,
    pub at_ms: u64,
    /// The person started it; otherwise someone fought their saved team.
    pub attacked: bool,
    pub opponent: String,
    pub opponent_instance: String,
    /// From the person's side.
    pub outcome: super::battle::Outcome,
    pub ranked: bool,
    pub rating_change: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Arena {
    pub team: Vec<SnapshotCreature>,
    pub rating: i32,
    pub wins: u32,
    pub losses: u32,
    pub draws: u32,
    pub duels_today: u32,
    pub duels_per_day: u32,
    /// The instance is out of probation, so duels change the rating.
    pub ranked: bool,
    pub recent: Vec<DuelSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct DuelRef {
    pub player: u64,
    pub duel: u64,
}

/// A whole duel from the person's side: side 0 is always theirs.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Duel {
    pub summary: DuelSummary,
    pub you: Vec<super::battle::Fighter>,
    pub foe: Vec<super::battle::Fighter>,
    pub events: Vec<super::battle::BattleEvent>,
    pub rating: i32,
}

/// Which leaderboard. `verified` ones the Hub computed itself.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Board {
    /// PvP rating. Verified.
    Pvp,
    /// Tasks and routines done this week, as instances say. Unverified.
    TasksDone,
    /// Meals cooked to the end of cook mode this week. Unverified.
    MealsCooked,
    /// Daily and weekly quests done this week. Unverified.
    QuestsDone,
    /// Season points. Unverified, because league places count.
    Season,
    /// Damage to the current ghost raid. Verified: the Hub fought every hit.
    Raid,
}

impl Board {
    pub fn verified(self) -> bool {
        match self {
            Self::Pvp | Self::Raid => true,
            Self::TasksDone | Self::MealsCooked | Self::QuestsDone | Self::Season => false,
        }
    }
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum Scope {
    /// Everyone at the Hub.
    Global,
    /// Only the person's own instance.
    Instance,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaderboardQuery {
    pub player: u64,
    pub board: Board,
    pub scope: Scope,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeaderboardEntry {
    pub rank: u32,
    pub name: String,
    pub instance: String,
    pub value: i64,
    pub you: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Leaderboard {
    pub board: Board,
    pub scope: Scope,
    /// The Hub computed the values; unverified ones are what instances said.
    pub verified: bool,
    pub top: Vec<LeaderboardEntry>,
    /// The person's own place, when they are on the board.
    pub you: Option<LeaderboardEntry>,
}

/// The longest leaderboard.
pub const LEADERBOARD_SIZE: u32 = 50;

// ---- Stats, leagues and seasons (#284) ----

/// Reports this week's numbers of people who share them ([`StatsReport`]).
pub const STATS: &str = "stats";
/// The person's household league ([`PlayerRef`] → [`League`]).
pub const LEAGUE: &str = "league";
/// The person's season ([`PlayerRef`] → [`Season`]).
pub const SEASON: &str = "season";
/// Claims a tier of the reward track ([`ClaimTier`] → [`Reward`]).
pub const SEASON_CLAIM: &str = "season_claim";

/// The most a person can plausibly do in a week. More is refused.
pub const MAX_WEEK_TASKS: u32 = 700;
pub const MAX_WEEK_MEALS: u32 = 70;
/// 21 daily quests and 2 weekly ones.
pub const MAX_WEEK_QUESTS: u32 = 23;
/// Points of a daily quest and of a weekly one, for leagues.
pub const DAILY_QUEST_POINTS: u32 = 10;
pub const WEEKLY_QUEST_POINTS: u32 = 30;

/// One person's numbers of a week (Monday to Sunday, UTC).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct WeekStats {
    pub player: u64,
    /// The Monday, `YYYY-MM-DD`.
    pub week: String,
    pub tasks_done: u32,
    pub meals_cooked: u32,
    pub daily_quests: u32,
    pub weekly_quests: u32,
    /// The person's household on the instance, by its id there, for leagues.
    pub household: Option<u64>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct StatsReport {
    pub stats: Vec<WeekStats>,
}

/// Divisions of the league, 1 the best.
pub const DIVISIONS: u32 = 5;
/// Households per league group.
pub const GROUP_SIZE: usize = 10;
/// How many go up and down each week.
pub const MOVERS: usize = 2;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeagueRow {
    pub rank: u32,
    /// The public names of the members who share their numbers.
    pub name: String,
    pub points: u32,
    pub you: bool,
}

/// How the household's last closed week went.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeagueResult {
    pub week: String,
    pub division: u32,
    pub rank: u32,
    /// -1 went down, 1 went up.
    pub moved: i32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct League {
    pub week: String,
    /// None while the person's household is in no league: nobody in it
    /// shares their numbers yet.
    pub division: Option<u32>,
    pub divisions: u32,
    pub group: Vec<LeagueRow>,
    pub last: Option<LeagueResult>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum RewardKind {
    /// A chest of the quest catalog, by key.
    Chest,
    /// A furniture piece for the house, by key.
    Piece,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Reward {
    pub kind: RewardKind,
    pub key: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SeasonTier {
    pub tier: u32,
    pub points: u32,
    pub reward: Reward,
    pub claimed: bool,
}

/// A season is a calendar quarter, such as `2027-Q1`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Season {
    pub key: String,
    /// The last day, `YYYY-MM-DD`.
    pub ends_on: String,
    pub points: u32,
    pub tiers: Vec<SeasonTier>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ClaimTier {
    pub player: u64,
    pub tier: u32,
}

// ---- Friends, visits, gifts and trades (#285) ----

pub const FRIENDS: &str = "friends";
pub const FRIEND_ADD: &str = "friend_add";
pub const FRIEND_REMOVE: &str = "friend_remove";
/// Accept a request of someone who asked the person ([`FriendRef`] →
/// [`Friends`]), without their code.
pub const FRIEND_ACCEPT: &str = "friend_accept";
pub const SHOWCASE: &str = "showcase";
pub const VISIT: &str = "visit";
pub const LIKE: &str = "like";
pub const GIFT: &str = "gift";
pub const INBOX: &str = "inbox";
pub const GIFT_CLAIM: &str = "gift_claim";
pub const TRADE_OFFER: &str = "trade_offer";
/// Accept, decline or cancel a trade ([`TradeAction`]).
pub const TRADE_ACT: &str = "trade_act";
/// The offerer takes what a finished trade gives them, or gets their own
/// part back from a declined one ([`TradeRef`] → [`TradeItem`]).
pub const TRADE_CLAIM: &str = "trade_claim";

/// Gifts a person may send in a UTC day.
pub const GIFTS_PER_DAY: u32 = 10;
/// The most of one item in a gift or a trade.
pub const MAX_GIFT_COUNT: u32 = 20;

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendCode {
    pub player: u64,
    pub code: String,
}

/// A call about the person and one other player, by their id at the Hub.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct FriendRef {
    pub player: u64,
    pub friend: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Friend {
    pub id: u64,
    pub name: String,
    pub instance: String,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Friends {
    pub friends: Vec<Friend>,
    /// Asked to be the person's friend; adding their code accepts.
    pub incoming: Vec<Friend>,
    /// The person asked; waits for them.
    pub outgoing: Vec<Friend>,
}

/// A creature as friends see it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct ShowcaseCreature {
    pub species: String,
    pub level: u32,
}

/// What friends see of the person: the house and the creatures.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Showcase {
    pub player: u64,
    pub house: super::house::HouseLayout,
    pub creatures: Vec<ShowcaseCreature>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Visit {
    pub friend: Friend,
    /// None until the friend's house was shared once.
    pub house: Option<super::house::HouseLayout>,
    pub creatures: Vec<ShowcaseCreature>,
    pub likes: u32,
    pub liked_today: bool,
}

/// A pocket item sent to a friend.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SendGift {
    pub player: u64,
    pub friend: u64,
    pub item: String,
    pub count: u32,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Gift {
    pub id: u64,
    pub from: Friend,
    pub item: String,
    pub count: u32,
    pub at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GiftRef {
    pub player: u64,
    pub gift: u64,
}

/// What can change hands in a trade.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeKind {
    /// A furniture piece that is not placed in the house.
    Piece,
    /// A creature of a species the person has more than one of; the other
    /// side gets it as if from a chest.
    Creature,
    /// A pocket item.
    Item,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeItem {
    pub kind: TradeKind,
    pub key: String,
    pub count: u32,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeStatus {
    Open,
    Done,
    Declined,
    Cancelled,
}

impl TradeStatus {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Open => "open",
            Self::Done => "done",
            Self::Declined => "declined",
            Self::Cancelled => "cancelled",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::Open, Self::Done, Self::Declined, Self::Cancelled]
            .into_iter()
            .find(|s| s.as_str() == text)
    }
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct OfferTrade {
    pub player: u64,
    pub friend: u64,
    /// What the person gives. Their instance holds it back from now on.
    pub give: TradeItem,
    pub want: TradeItem,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Trade {
    pub id: u64,
    /// The person made the offer.
    pub mine: bool,
    pub other: Friend,
    pub give: TradeItem,
    pub want: TradeItem,
    pub status: TradeStatus,
    /// For the offerer: what the trade gives back has been taken.
    pub claimed: bool,
    pub at_ms: u64,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum TradeMove {
    /// The other side takes the offer; their instance has taken `want`.
    Accept,
    Decline,
    /// The offerer takes it back while it is open.
    Cancel,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeAction {
    pub player: u64,
    pub trade: u64,
    pub action: TradeMove,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct TradeRef {
    pub player: u64,
    pub trade: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Inbox {
    /// Gifts not taken yet.
    pub gifts: Vec<Gift>,
    /// Trades that are open or that the person still has to claim.
    pub trades: Vec<Trade>,
    pub likes_today: u32,
}

// ---- Global events, the ghost raid and the recipe exchange (#286) ----

/// The events of now, soon and the last two weeks ([`PlayerRef`] → [`Events`]).
pub const EVENTS: &str = "events";
/// Take the reward of an event whose goal was met ([`EventRef`] → [`Reward`]).
pub const EVENT_CLAIM: &str = "event_claim";
/// The current ghost raid ([`PlayerRef`] → [`RaidView`]).
pub const RAID: &str = "raid";
/// Fight the raid boss with the saved team, once a UTC day ([`PlayerRef`] →
/// [`RaidHit`]).
pub const RAID_ATTACK: &str = "raid_attack";
/// Take the reward of a defeated raid one hit ([`RaidRef`] → [`Reward`]).
pub const RAID_CLAIM: &str = "raid_claim";
/// Share a recipe ([`ShareRecipe`] → [`SharedRecipeSummary`]).
pub const RECIPE_SHARE: &str = "recipe_share";
/// Shared recipes, most cooked first ([`RecipeSearch`] → [`SharedRecipes`]).
pub const RECIPES: &str = "recipes";
/// One shared recipe ([`SharedRecipeRef`] → [`SharedRecipe`]).
pub const RECIPE_GET: &str = "recipe_get";
/// A copy of a shared recipe was cooked ([`SharedRecipeRef`]).
pub const RECIPE_COOKED: &str = "recipe_cooked";

/// Hub admin only. `GET`: every event ([`Events`]). `POST` ([`NewEvent`]).
pub const ADMIN_EVENTS_PATH: &str = "/api/admin/hub/events";
/// Hub admin only. `GET`: every raid ([`Raids`]). `POST` ([`NewRaid`]).
pub const ADMIN_RAIDS_PATH: &str = "/api/admin/hub/raids";

pub const MAX_EVENT_TITLE_CHARS: usize = 80;
pub const MAX_EVENT_WEEKS: u32 = 4;
pub const MAX_EVENT_GOAL: u64 = 100_000_000;
pub const MAX_RAID_DAYS: u32 = 31;
pub const MAX_RAID_HEALTH: u64 = 1_000_000_000;
/// Recipes a person may share in a UTC day.
pub const RECIPES_PER_DAY: u32 = 10;
/// How many recipes a list holds.
pub const RECIPE_LIST_SIZE: u32 = 50;

/// What everyone counts together in an event, from the weekly numbers
/// people share (so an event counts only those who share them).
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum EventMetric {
    TasksDone,
    MealsCooked,
    QuestsDone,
}

impl EventMetric {
    pub fn as_str(self) -> &'static str {
        match self {
            Self::TasksDone => "tasks_done",
            Self::MealsCooked => "meals_cooked",
            Self::QuestsDone => "quests_done",
        }
    }

    pub fn parse(text: &str) -> Option<Self> {
        [Self::TasksDone, Self::MealsCooked, Self::QuestsDone]
            .into_iter()
            .find(|m| m.as_str() == text)
    }
}

/// An event the Hub admin sets: everyone together reaches `goal` within
/// `weeks` weeks from the Monday `starts_on`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewEvent {
    pub title: String,
    pub metric: EventMetric,
    pub goal: u64,
    pub starts_on: String,
    pub weeks: u32,
    pub reward: Reward,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GlobalEvent {
    pub id: u64,
    pub title: String,
    pub metric: EventMetric,
    pub goal: u64,
    pub starts_on: String,
    /// The last day, a Sunday.
    pub ends_on: String,
    pub progress: u64,
    /// What the person added.
    pub yours: u64,
    pub reward: Reward,
    pub claimed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Events {
    pub events: Vec<GlobalEvent>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct EventRef {
    pub player: u64,
    pub event: u64,
}

/// A raid the Hub admin starts today: one boss with a health pool everyone
/// hits until `ends_on`.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct NewRaid {
    pub title: String,
    pub species: String,
    pub level: u32,
    pub health: u64,
    pub ends_on: String,
    pub reward: Reward,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Raid {
    pub id: u64,
    pub title: String,
    pub species: String,
    pub level: u32,
    pub health: u64,
    pub remaining: u64,
    pub starts_on: String,
    pub ends_on: String,
    pub reward: Reward,
    pub your_damage: u64,
    pub hit_today: bool,
    pub claimed: bool,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RaidView {
    /// None when there is no raid now or in the last two weeks.
    pub raid: Option<Raid>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Raids {
    pub raids: Vec<Raid>,
}

/// A fight against the raid boss, as the Hub fought it.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RaidHit {
    pub damage: u64,
    pub you: Vec<super::battle::Fighter>,
    pub foe: Vec<super::battle::Fighter>,
    pub events: Vec<super::battle::BattleEvent>,
    pub raid: Raid,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RaidRef {
    pub player: u64,
    pub raid: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct ShareRecipe {
    pub player: u64,
    pub recipe: super::recipe::RecipeFields,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedRecipeSummary {
    pub id: u64,
    pub title: String,
    pub tags: Vec<String>,
    pub author: String,
    pub instance: String,
    /// How many others cooked it.
    pub cooks: u32,
    pub mine: bool,
    pub at_ms: u64,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedRecipes {
    pub recipes: Vec<SharedRecipeSummary>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct RecipeSearch {
    pub player: u64,
    /// Words of the title; none lists the most cooked.
    pub search: Option<String>,
}

#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct SharedRecipeRef {
    pub player: u64,
    pub recipe: u64,
}

#[derive(Debug, Clone, PartialEq, Serialize, Deserialize)]
pub struct SharedRecipe {
    pub summary: SharedRecipeSummary,
    pub recipe: super::recipe::RecipeFields,
}
