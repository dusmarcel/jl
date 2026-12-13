//! Idiomatic, async access to the REST API of [j-lawyer.org] from Rust.
//!
//! j-lawyer.org is an open-source law office management software. Its
//! server provides a REST API (documented with Swagger) below
//! `/j-lawyer-io/rest`. This crate wraps that API in typed Rust methods.
//!
//! # Getting started
//!
//! Create a [`JLC`] (*j-lawyer client*) with the server address and the
//! credentials of a j-lawyer user, then call the API methods on it:
//!
//! ```no_run
//! #[tokio::main]
//! async fn main() -> Result<(), jl::Error> {
//!     let jlc = jl::JLC::new("admin", "secret", "jlawyer.example.com", 8080, false);
//!
//!     for case in jlc.cases_list().await? {
//!         println!("{case}\n");
//!     }
//!     Ok(())
//! }
//! ```
//!
//! All API methods are `async`. They are built on [`reqwest`], which needs a
//! [Tokio](https://tokio.rs) runtime.
//!
//! # Supported endpoints
//!
//! | Endpoint                 | Method                  | Returns               |
//! |--------------------------|-------------------------|-----------------------|
//! | `GET /v1/cases/list`     | [`JLC::cases_list`]     | `Vec<`[`Case`]`>`     |
//! | `GET /v4/calendars/list` | [`JLC::calendars_list`] | `Vec<`[`Calendar`]`>` |
//!
//! Endpoints not wrapped yet can be called with [`JLC::get`], which returns
//! the raw HTTP response.
//!
//! # Errors
//!
//! All API methods return `Result<_, `[`Error`]`>`, which distinguishes
//! network failures, non-success HTTP status codes (e.g. wrong credentials)
//! and unexpected response bodies.
//!
//! # Language
//!
//! The API and this documentation are in English. Text meant for end users,
//! such as the [`Display`](std::fmt::Display) output of [`Case`] and
//! [`Calendar`] and the
//! messages of [`Error`], is in German, because j-lawyer.org is used almost
//! exclusively in German-speaking countries.
//!
//! [j-lawyer.org]: https://www.j-lawyer.org

#![warn(missing_docs)]

mod error;
pub use error::Error;

mod jlc;
pub use jlc::JLC;

mod case;
pub use case::Case;

mod cases;

mod calendar;
pub use calendar::{Calendar, EventType};

mod calendars;
