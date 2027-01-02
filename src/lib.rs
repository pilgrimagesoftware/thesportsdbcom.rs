//! A Rust client for [TheSportsDB](https://www.thesportsdb.com/) API.
//!
//! The default `http-client` feature adds [`Client`] and the network methods on
//! each model. With `default-features = false` the crate provides only the
//! [`models`] and their `serde` implementations.
//!
//! ```
//! let sport: thesportsdbcom::models::Sport =
//!     serde_json::from_str(r#"{"idSport":"102","strSport":"Soccer"}"#)?;
//! assert_eq!(sport.id_sport, 102);
//! # Ok::<(), serde_json::Error>(())
//! ```
#![warn(missing_docs)]
#![warn(rust_2018_idioms)]

#[cfg(feature = "http-client")]
mod client;
pub mod constants;
#[cfg(feature = "http-client")]
mod error;
pub mod models;
mod util;

// Compiles the README examples as doc tests.
#[cfg(all(doctest, feature = "http-client"))]
#[doc = include_str!("../README.md")]
struct ReadmeDoctests;

#[cfg(feature = "http-client")]
pub use client::Client;
#[cfg(feature = "http-client")]
pub use error::Error;
