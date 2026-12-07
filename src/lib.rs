#![allow(unused_imports)]
#![allow(clippy::too_many_arguments)]

extern crate reqwest;
extern crate serde;
extern crate serde_json;
extern crate serde_repr;
extern crate url;

#[cfg(feature = "v1")]
pub mod apis;
#[cfg(feature = "v1")]
pub mod models;
#[cfg(feature = "v2")]
pub mod v2;
