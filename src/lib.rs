//! Platform-independent parts of restina, kept apart from the Win32 code so
//! they can be unit-tested on any OS with `cargo test --lib`.

#![cfg_attr(not(test), no_std)]

pub mod config;
pub mod wide;
