// SPDX-License-Identifier: MIT OR Apache-2.0
//! The extractor through its one way in, bytes in and facts out: each form of import statement, the bodies and guards that a statement stands in, the uses of a bound name while its module loads, the definitions, the two name lists, what a reader needs to say when an import loads, the bound on nesting, what the upstream tests of scanning show, the goldens of three sources, the law that facts are pure, and the seeded fuzz.

mod definitions;
mod fuzz;
mod given;
mod goldens;
mod imports;
mod limits;
mod loading;
mod names;
mod purity;
mod upstream;
mod uses;
mod within;
