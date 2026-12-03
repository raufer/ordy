// SPDX-License-Identifier: MIT OR Apache-2.0
//! The extractor through its one way in, bytes in and facts out: each form of import statement, the bodies and guards that a statement stands in, the uses of a bound name while its module loads, the definitions, the three name lists, the dotted strings, the chains, pytest's fixtures and requests, the pragmas, what a reader needs to say when an import loads, a declared encoding, the bound on nesting, the texts that are not well formed, the time that a reading takes, what the upstream tests of scanning show, the goldens of three sources, the law that facts are pure, the trait of a parser, and the seeded fuzz.

mod bounds;
mod chains;
mod definitions;
mod encoding;
mod fuzz;
mod given;
mod goldens;
mod imports;
mod loading;
mod names;
mod parser;
mod pragmas;
mod purity;
mod pytest;
mod strings;
mod upstream;
mod uses;
mod within;
