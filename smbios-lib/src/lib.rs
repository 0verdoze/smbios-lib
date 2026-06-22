//! SMBIOS Library
//!
//! Implements the DMTF [System Management BIOS (SMBIOS) Reference Specification 3.5.0](https://www.dmtf.org/sites/default/files/standards/documents/DSP0134_3.5.0.pdf).
//!
//! This library focuses on the tasks involved with reading and interpreting
//! BIOS data.

#![cfg_attr(not(feature = "std"), no_std)]
#![warn(missing_docs)]
#![deny(rust_2018_idioms)]

extern crate alloc;

mod core;
mod error;
#[cfg(feature = "std")]
mod file_io;
mod macos;
mod structs;
#[cfg(feature = "std")]
mod unix;
mod windows;

pub use structs::*;

pub use crate::core::*;
#[cfg(feature = "std")]
pub use file_io::*;

#[cfg(all(target_family = "windows", feature = "std"))]
pub use windows::{load_windows_smbios_data, raw_smbios_from_device, table_load_from_device};

pub use windows::WinSMBiosData;

#[cfg(all(any(target_os = "linux", target_os = "android", target_os = "freebsd"), feature = "std"))]
pub use unix::*;

#[cfg(all(any(target_os = "macos", target_os = "ios"), feature = "std"))]
pub use macos::*;
