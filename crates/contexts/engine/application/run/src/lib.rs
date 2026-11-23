// SPDX-License-Identifier: MIT OR Apache-2.0
//! A run: it builds the graph asked, applies the domain's decisions, and spells the answers in the published language.
//!
//! A face asks through one function for each question, and is handed the
//! answer in the published language of `formats`, or the refusal.
//! [`profile()`] is the one question today: given an [`Engine`], the graph
//! that is [`Asked`] and the program's version, it returns what
//! `docs/spec/profile.md` states. An engine answers in the engine's own
//! words, a [`Profile`] with the [`Revision`] that it read, its [`Files`],
//! each [`Cycle`] and what is [`Unread`], or says why it has no answer
//! ([`Unanswered`]); the spelling of either is this crate's alone.
//!
//! The crate holds one engine, [`InMemory`], which answers what it was
//! given and stands for the engine in a face's tests. It composes nothing:
//! no code here reads a tree of files.
//!
//! # Examples
//!
//! ```
//! use ordy_run::{Asked, Cycle, Files, InMemory, Profile, Revision, Unread, profile};
//!
//! let cycle = Cycle::of(["b.py".to_owned(), "a.py".to_owned()]).ok_or("two files make a cycle")?;
//! let held = Profile::new(
//!     Revision::Working,
//!     Files { source: 3, test: 1 },
//!     vec![cycle],
//!     Unread::default(),
//! );
//! let engine = InMemory::new().with_profile(Asked::HERE, held);
//!
//! let spelled = profile(&engine, &Asked::here(), "0.1.0").map_err(|refusal| refusal.reason().to_owned())?;
//! assert_eq!(
//!     spelled.value().to_string(),
//!     r#"{"format_version":0,"producer":"ordy 0.1.0","revision":{"working":{}},"files":{"source":3,"test":1},"cycles":{"when":"at-import","count":1,"largest":{"count":2,"total":2,"truncated":false,"files":["a.py","b.py"]}},"unread":{"not_admitted":{"count":0,"total":0,"truncated":false,"files":[]},"capped":{"count":0,"total":0,"truncated":false,"files":[]},"missing_imports":0}}"#
//! );
//!
//! let refused = profile(&engine, &Asked::at("nope"), "0.1.0").err().ok_or("no folder is there")?;
//! assert_eq!(refused.reason(), "unknown_folder");
//! # Ok::<(), Box<dyn std::error::Error>>(())
//! ```

mod engine;
mod profile;
mod spell;

pub use engine::{Asked, Engine, InMemory, Unanswered};
pub use profile::{Cycle, Files, Profile, Revision, Unread};
pub use spell::profile;
