// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every script of the release's workflow, whole: those that build, those
//! that hold or report what was built, and those that publish it.

pub(super) mod build;
pub(super) mod hold;
pub(super) mod publish;
