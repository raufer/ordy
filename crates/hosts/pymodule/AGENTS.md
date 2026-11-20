The extension module that the Python package loads: it composes what Python may call, and holds no logic.
A crate of the row `hosts`, whose caller is Python. It depends on no crate of the workspace so far; the supplier's crate PyO3 enters here.

## Rules

- **The module composes and decides nothing,** so that every behaviour is tested in the crate that owns it: a function of the module hands Python's values to a crate below, and returns what comes back. It exposes one function so far, `version`.
- **Python finds the module as `importa._native`, inside the import package,** so that no caller outside the package names it. The name is stated here, in `#[pymodule(name = "_native")]`; in `module-name` of [`python/pyproject.toml`](../../../python/pyproject.toml), which builds the wheel; and by the stub [`_native.pyi`](../../../python/src/importa/_native.pyi), which a Python test holds to the names this module has.
- **Its version is the workspace's, and the Python package refuses to load beside a module built from another,** so that the two halves of one wheel are never from two builds. Held by the tests of [`python/tests/test_native.py`](../../../python/tests/test_native.py).
- **It is built on Python's stable ABI from 3.11,** the feature `abi3-py311` of PyO3, so that one build serves every later version of Python.
- **The build reads no Python of the machine:** [`pyo3-config.txt`](pyo3-config.txt) gives PyO3 the stable ABI for 3.11 as its configuration, named by `PYO3_CONFIG_FILE` in the tree's [`.cargo/config.toml`](../../../.cargo/config.toml), so that bare cargo builds the workspace where `python3` is old or missing. The file admits no comment: a line of it is a key and a value. Its last line tells PyO3 to name no Python library to the linker, and `build.rs` gives the linker PyO3's own arguments for an extension module.
- **A caller that sets `PYO3_CONFIG_FILE` itself replaces that file,** as maturin does when it builds the wheel on the stable ABI: the tree's entry is not forced.
- **`cargo xtask` starts maturin without the tree's entry.** cargo gives an entry of `[env]` to a program that `cargo run` starts too, and maturin, finding `PYO3_CONFIG_FILE` set, takes it for its caller's choice and writes no configuration of its own. So the stage `pytest` unsets it for maturin, and the wheel is built as maturin builds it by hand. Held by `the_stage_compiles_the_crate_builds_the_wheel_installs_it_and_runs_the_tests_on_it`, in [`tools/xtask/tests/verify/python/wheel.rs`](../../../tools/xtask/tests/verify/python/wheel.rs).
- **A build that is not on the stable ABI gives PyO3 its own configuration, or reads the tree's in silence:** without the feature `abi3-py311`, maturin names an interpreter to PyO3 and sets no file, so PyO3 reads the tree's, and builds as for 3.11 whatever interpreter was named. Such a build, the free-threaded one among them, sets `PYO3_CONFIG_FILE` to a file of its own first; `PYO3_PRINT_CONFIG=1` shows which configuration a build read.
- **PyO3 enters the workspace through this crate and the face `python` alone,** so that Python's objects are named in two crates and no third. Held by the stage `deny` (`MAP-006`), from the line for `pyo3` in [`deny.toml`](../../../deny.toml).
- **The crate lifts `unsafe_code` nowhere:** PyO3's macros write the `unsafe` that loading a module needs inside their own expansion, which the workspace's lint does not read.
- **The module has no test in Rust, and is tested as its caller meets it, from Python,** since a test's program would need Python's own library to link: `test = false` and `doctest = false` in `Cargo.toml`. The stage `pytest` builds the wheel that holds it and runs the Python tests on that wheel whenever a change touches this crate.

## Commands

```sh
cargo clippy -p importa-pymodule --all-targets  # the crate under the workspace's lints
cargo build -p importa-pymodule  # the library alone, under <target>/debug
cargo xtask verify --tests  # builds the wheel that holds it, and runs the Python tests on that wheel
```

## Pointers

- [`../AGENTS.md`](../AGENTS.md), the row's rules
- [`../../../python/AGENTS.md`](../../../python/AGENTS.md), the package that loads it
- [`../../../tools/xtask/src/stages/python/wheel.rs`](../../../tools/xtask/src/stages/python/wheel.rs), how `verify` builds and installs the wheel
