//! The game rules that the household server and the Hub share (#297): the
//! battle engine, the catalog of quests, creatures and chests, the furniture
//! of the houses, what the world gives, the dungeons, and the wire types these
//! rules speak. Pure data and functions, with no storage, so that both apps
//! judge a team, a house or a recipe the same way.

#![forbid(unsafe_code)]

pub mod battle;
pub mod dungeons;
pub mod house;
pub mod protocol;
pub mod quests;
pub mod town;
pub mod world;
