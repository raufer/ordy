// SPDX-License-Identifier: MIT OR Apache-2.0
//! Reads a recorded case of `cases/rules/`, and runs it again.

use crate::fake::{Fake, Run, run};
use crate::map::planted;

/// Returns the fake machine of a recorded case, the command that its real
/// run was made with, and what that run printed. The case is read as the
/// map's are ([`planted`]); the section whose title opens with `verify`
/// names the command, and holds what it printed.
pub(crate) fn recorded(case: &str) -> (Fake, String, Vec<String>) {
    let mut command = String::new();
    let mut printed = Vec::new();
    let mut rest = String::new();
    for (index, section) in case.split("=== ").enumerate() {
        let (title, body) = section.split_once('\n').unwrap_or((section, ""));
        if index > 0 && title.starts_with("verify") {
            title.clone_into(&mut command);
            printed = body.lines().map(str::to_owned).collect();
        } else if index > 0 {
            rest.push_str("=== ");
            rest.push_str(section);
        }
    }
    let (fake, _) = planted(&rest);
    (fake, command, printed)
}

/// Runs a recorded case's own command on its fake machine, and returns the
/// machine, the run, and what the real run printed.
pub(crate) fn replay(case: &str) -> (Fake, Run, Vec<String>) {
    let (fake, command, printed) = recorded(case);
    let run = run(&command, &fake);
    (fake, run, printed)
}
