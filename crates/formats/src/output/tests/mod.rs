// SPDX-License-Identifier: MIT OR Apache-2.0
//! The tests of the output, a file for each behaviour: the line as written, the line as read, the registry, the committed schemas, what a change to a schema breaks, the closed sets, the pairing of alternatives, and the formats that a folder publishes.

mod breaks;
mod closed;
mod line;
mod pairing;
mod published;
mod read;
mod registry;
mod schema;
