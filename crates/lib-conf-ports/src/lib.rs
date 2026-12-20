#![cfg_attr(docsrs, feature(doc_cfg))]
#![deny(rustdoc::broken_intra_doc_links)]
#![warn(missing_docs)]
#![warn(unreachable_pub)]

#![doc = include_str!("../README.md")]

#[cfg(feature = "sqlx")]
#[cfg_attr(
    feature = "sqlx",
    doc = "Contains `lib-conf` ports of [`sqlx`](::sqlx) types")]
#[cfg_attr(docsrs, doc(cfg(feature = "sqlx")))]
pub mod sqlx;
