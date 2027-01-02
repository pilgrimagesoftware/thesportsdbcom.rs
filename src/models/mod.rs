//! Typed models for TheSportsDB resources.

mod event;
mod league;
mod livescore;
mod player;
mod season;
mod sport;
mod table;
mod team;
mod venue;

pub use event::{Event, EventResult};
pub use league::League;
pub use livescore::LiveScore;
pub use player::{Player, PlayerSearchResult};
pub use season::Season;
pub use sport::Sport;
pub use table::Standing;
pub use team::Team;
pub use venue::Venue;
