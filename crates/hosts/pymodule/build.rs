// SPDX-License-Identifier: MIT OR Apache-2.0
//! Gives the linker what an extension module needs: on macOS, the symbols that Python itself provides are left to be found when Python loads the module.

fn main() {
    pyo3_build_config::add_extension_module_link_args();
}
