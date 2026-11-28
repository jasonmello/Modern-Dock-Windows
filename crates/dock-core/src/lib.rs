//! Platform-independent logic for the dock: no Windows calls, no I/O.
//! Everything here is unit-tested on any operating system.

#![forbid(unsafe_code)]

pub mod genie;
pub mod geometry;
pub mod hit;
pub mod magnify;
pub mod roster;
pub mod spring;
pub mod visibility;

pub use geometry::Rect;
