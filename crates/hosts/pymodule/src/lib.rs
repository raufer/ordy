// SPDX-License-Identifier: MIT OR Apache-2.0
//! The extension module that the Python package loads: it composes what Python may call, and holds no logic.
//!
//! Python finds it as `importa._native`, inside the import package. It is
//! built on Python's stable ABI from 3.11, so one build serves every later
//! version. It exposes one function so far, the version of the workspace it
//! was built from, which the Python package holds against its own.

mod native;
