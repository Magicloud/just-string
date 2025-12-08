#![warn(clippy::cargo)]
#![warn(clippy::complexity)]
#![warn(clippy::correctness)]
#![warn(clippy::nursery)]
#![warn(clippy::pedantic)]
#![warn(clippy::perf)]
#![warn(clippy::style)]
#![warn(clippy::suspicious)]
#![allow(clippy::future_not_send)]
#![allow(clippy::multiple_crate_versions)]
#![allow(clippy::wildcard_dependencies)]
#![doc = include_str!("../README.md")]

mod impls;
mod traits_a;
mod traits_b;
mod traits_d;
mod traits_e;
mod traits_f;
mod traits_h;
mod traits_i;
mod traits_o;
mod traits_p;
mod traits_t;

use std::borrow::Cow;

use serde::Serialize;

#[derive(Serialize, Clone, Debug)]
#[serde(untagged)]
pub enum JustString<'a> {
    RefStr(&'a str),
    CowStr(Cow<'a, str>),
    BoxStr(Box<str>),
    RefString(&'a String),
    String(String),
}
