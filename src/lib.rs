#![forbid(unsafe_code)]

mod application;
pub mod config;
mod domain;
mod http;
pub mod persistence;

pub use http::router;
