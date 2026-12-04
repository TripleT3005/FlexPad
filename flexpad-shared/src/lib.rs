#![cfg_attr(not(any(test, feature = "layout-files")), no_std)]

pub mod components;
pub mod keys;
#[cfg(feature = "layout-files")]
#[path = "../build/layouts.rs"]
pub mod layout_files;
pub mod layouts;
pub mod protocol;
