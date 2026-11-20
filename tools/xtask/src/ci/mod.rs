// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the workflow `.github/workflows/ci.yml` asks of the tool, so that
//! each of its decisions is code with tests and no YAML.
//!
//! [`archives`] holds the table that the workflow installs the pinned tools
//! from to the pins.

pub mod archives;
