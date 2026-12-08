// SPDX-License-Identifier: AGPL-3.0-only
//! Portable project contract for Motion Foundry.
//!
//! This crate currently provides the integer rational timebase that every
//! timeline position, trim, transition handle and fade is measured in (see
//! `docs/adr/0001-architecture-and-plugin-sandbox.md`). The versioned project
//! model, missing-media diagnostics and atomic save/reopen land next
//! (quests `MF-Q01` and `MF-Q03`).

pub mod time;

pub use time::{FrameRate, TimeError, Timebase, DEFAULT_TICKS_PER_SECOND};
