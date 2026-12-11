#![doc = include_str!("../README.md")]

mod r#impl;
pub(crate) use r#impl::data;
pub(crate) use r#impl::domain;
pub(crate) use r#impl::exports::*;
pub(crate) use r#impl::presentation;

mod impl_ext;
pub(crate) mod ext {
    pub(crate) use super::impl_ext::exports::*;
}

mod errors;
mod util;

mod hdr;
pub use hdr::*;
