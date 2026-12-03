#![deny(missing_docs)]

//! Framework-agnostic vCard 3.0 and 4.0 generator.
//!
//! `rumenx-vcard` checks contact fields when they are set. It does not read
//! files, open a socket, or depend on a web framework.

mod error;
mod render;

pub use chrono::{DateTime, NaiveDate, Utc};
pub use error::Error;
pub use render::{
    Address, AddressKind, Email, EmailKind, Link, LinkKind, Organization, Phone, PhoneKind, Photo,
    VCARD_MIME, VCard, Version,
};

#[cfg(test)]
mod tests;
