# thesportsdbcom.rs

[![Crates.io](https://img.shields.io/crates/v/thesportsdbcom.svg)](https://crates.io/crates/thesportsdbcom)
[![docs.rs](https://img.shields.io/docsrs/thesportsdbcom)](https://docs.rs/thesportsdbcom)
[![CI](https://github.com/pilgrimagesoftware/thesportsdbcom.rs/actions/workflows/ci.yaml/badge.svg)](https://github.com/pilgrimagesoftware/thesportsdbcom.rs/actions/workflows/ci.yaml)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

This is a Rust client for accessing the [TheSportsDB API](https://www.thesportsdb.com/api.php).

## Usage

Add this to your `Cargo.toml`:

```toml
[dependencies]
thesportsdbcom = "0.1"
```

You always pass the API key to the client; the crate never reads the environment.
`123` is TheSportsDB's public free key.

```rust,no_run
use thesportsdbcom::{
    models::{Event, League},
    Client,
};

# async fn run() -> Result<(), thesportsdbcom::Error> {
let client = Client::new("123")?;

for league in League::list(&client).await? {
    println!("{}: {:?}", league.id_league, league.league);
}

// English Premier League
for event in Event::season(&client, 4328, "2023-2024").await? {
    println!("{:?} {:?}-{:?}", event.event, event.home_score, event.away_score);
}
# Ok(())
# }
```

Run it inside an async runtime such as [Tokio](https://tokio.rs).

## Feature flags

| Feature | Default | Provides |
|---------|---------|----------|
| `http-client` | yes | `Client`, `Error` and the network methods (`reqwest`) |

With `default-features = false` you get only the models and their `serde` implementations.

## API key tiers

| | Free (`123`) | Premium |
|---|---|---|
| Requests per minute | 30 | 100 |
| Result size | Truncated, often 1 to 10 records | Larger |
| `LiveScore` (v2 API) | No | Yes |

Team search on the free key only finds "Arsenal". League tables cover featured soccer
leagues only. A `429` response returns `Error::RateLimited`; wait a minute before retrying.
See the [vendor documentation](https://www.thesportsdb.com/documentation) for per-endpoint limits.

## Change log

[CHANGELOG](CHANGELOG.md)

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md) for the development workflow and commit conventions, and [RELEASING.md](RELEASING.md) for how versions get cut.
This project follows the [Code of Conduct](CODE_OF_CONDUCT.md).

## Security

See [SECURITY.md](SECURITY.md) to report a vulnerability.

## License

Licensed under:

* MIT license ([LICENSE.md](LICENSE.md) or <https://opensource.org/licenses/MIT>)

## Contribution

Unless explicitly stated otherwise, any contribution intentionally submitted for inclusion in the work by you shall be licensed as above.
