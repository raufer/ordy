// SPDX-License-Identifier: MIT OR Apache-2.0
//! Every script of the committed workflow that looks at the rules of
//! `main`, whole, each under the name of its step. The table of the steps
//! (`rules_table.rs`) names each, and the tests hold the workflow's
//! scripts equal to them, line for line.

/// The script of the step "Install the pinned Rust toolchain".
pub(super) const INSTALL_THE_PINNED_RUST_TOOLCHAIN: &str = r"set -euo pipefail
rustup toolchain install
";

/// The script of the step "Make every tracked file newer than the restored build".
pub(super) const MAKE_EVERY_TRACKED_FILE_NEWER_THAN_THE_RESTORED_BUILD: &str = r"set -euo pipefail
git ls-files -z | xargs -0 touch -h --
";

/// The script of the step "Build the tool".
pub(super) const BUILD_THE_TOOL: &str = r"set -euo pipefail
cargo build --locked --quiet --package xtask
";

/// The script of the step "Ask which rules hold main".
pub(super) const ASK_WHICH_RULES_HOLD_MAIN: &str = r#"set -euo pipefail
gh api --paginate "repos/$GITHUB_REPOSITORY/rules/branches/main?per_page=100" \
  --jq '.[]' | jq --slurp '.' > "$RUNNER_TEMP/rules.json"
"#;

/// The script of the step "Hold the rules to what the repository expects".
pub(super) const HOLD_THE_RULES_TO_WHAT_THE_REPOSITORY_EXPECTS: &str = r#"set -euo pipefail
target/debug/xtask drift --expected .github/rules.toml \
  --answer "$RUNNER_TEMP/rules.json" --summary "$GITHUB_STEP_SUMMARY"
"#;
