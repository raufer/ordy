// SPDX-License-Identifier: MIT OR Apache-2.0
//! The adapter through its public surface, on repositories that each test
//! makes in a folder of its own, under cargo's folder for a test's files,
//! with the `git` program: the oracle, which the tests alone run, as a
//! user that the test made, by a home of its own or by the variables that
//! the test names. `repository.rs` holds what is opened and
//! what is refused, `dot_git.rs` what stands as a folder's `.git`,
//! `working.rs` the working tree, `rules.rs` its exclude rules, `names.rs`
//! the names that it lists, `nested.rs` which folders are nested
//! repositories, `reading.rs` what one tree remembers and what it looks at
//! again, `user.rs` the user whose exclude file it honours, and
//! `variables.rs` the user that the variables of a process name; `home.rs`
//! makes a user's home and lists a working tree as a user, `git.rs`
//! runs the program, and `room.rs` says where the folders are made. The
//! prepared trees hold links, which the tests make on Unix.

#[cfg(unix)]
mod dot_git;
#[cfg(unix)]
mod git;
#[cfg(unix)]
mod home;
#[cfg(unix)]
mod names;
#[cfg(unix)]
mod nested;
#[cfg(unix)]
mod reading;
#[cfg(unix)]
mod repository;
#[cfg(unix)]
mod room;
#[cfg(unix)]
mod rules;
#[cfg(unix)]
mod user;
#[cfg(unix)]
mod variables;
#[cfg(unix)]
mod working;
