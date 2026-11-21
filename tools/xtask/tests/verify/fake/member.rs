// SPDX-License-Identifier: MIT OR Apache-2.0
//! What the fake machine holds of the Python member: the report that pytest
//! writes of its suite.

/// The report that pytest writes of the Python member's suite: where
/// `verify` reads it, and the text of one whose one case passed. The clean
/// machine holds no Python member, and so no report.
pub(crate) const PYTEST_REPORT: (&str, &str) = (
    "/r/target/xtask/pytest/python.xml",
    r#"<?xml version="1.0" encoding="utf-8"?><testsuites name="pytest tests"><testsuite name="pytest" errors="0" failures="0" skipped="0" tests="1"><testcase classname="tests.test_one" name="test_one" file="tests/test_one.py" line="3" /></testsuite></testsuites>"#,
);
