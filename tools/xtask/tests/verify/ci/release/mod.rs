// SPDX-License-Identifier: MIT OR Apache-2.0
//! The committed workflow of the release's dry run: held whole by equality
//! with the tables of `table.rs`, `table/` and `scripts/`, as the other
//! workflows are by theirs; and held to admit no credential, by the allow-lists of
//! `credentials.rs` through the holder of `../credentials/`, so that an edit that changes the workflow and its
//! tables together still cannot make it publish. `planted.rs` plants each
//! way in, and `profiles.rs` holds what it builds with; `whole.rs` holds
//! the workflow whole to its tables.

mod credentials;
mod notices;
mod planted;
mod profiles;
mod scripts;
mod table;
mod tools;
mod whole;
