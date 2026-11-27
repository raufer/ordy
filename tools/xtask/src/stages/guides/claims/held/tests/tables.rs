// SPDX-License-Identifier: MIT OR Apache-2.0
//! Which spans of a table are read as holders: those of the column that the
//! words head.

use pulldown_cmark::Options;

use super::given::{read, read_with};

/// Every span of a name's form in a cell of the column that the words head is read, and no span of another column.
///
/// Scenario: a table of two columns whose second is headed `Held by`. Its rows in turn: a key in the first cell and a test in the second; a lint id, a stage after "the stage", and a test after a semicolon; a test in the first cell alone; and a key before "of" and a TOML file. Then a table of four columns whose last is headed `held by` in small letters, with a test in its third cell and one in its last.
///
/// Expected behavior:
/// - the test of the first row's second cell is read, and the key of its first cell is not;
/// - the test after the semicolon is read;
/// - the test of the first cell is not read, and neither is the key before "of" and its file;
/// - of the second table the test of the last cell is read, and the one of the third cell is not.
#[test]
fn every_span_in_a_cell_of_the_column_that_the_words_head_is_read() {
    let text = "| Rule | Held by |\n|---|---|\n| A key, `format_version`, is plain | `a_cell_names_a_test` |\n| Another | `OUT-003`, for a schema; the stage `pytest`; `a_cell_names_a_second` |\n| `a_first_cell_names_one` shows it | nothing yet |\n| A key | `a_key_of_a_file` of `python/pyproject.toml` |\n\n| Rule | In Rust | Exemplar | held by |\n|---|---|---|:--|\n| A rule | a form | `an_exemplar_is_shown` | `a_last_cell_names_a_test` |\n";

    assert_eq!(
        read(text),
        [
            "3:a_cell_names_a_test",
            "4:a_cell_names_a_second",
            "10:a_last_cell_names_a_test",
        ]
    );
}

/// A block is a table by its rule, written with spaces or without, and the words head a column only as a cell of the heading alone.
///
/// Scenario: three tables whose rules are `|---|---|`, `| --- | --- |` and `|:--|--:|`, each with a test in the cell under `Held by`; and a table written with no `|` at its lines' ends, whose first column the words head, with a test first on its row. Then two lines with `|` and no rule under the first; three lines whose second holds `|` and spaces alone; a table whose heading says `What it is held by`; and a table of three columns with a name in the cell after the words' column.
///
/// Expected behavior:
/// - the test of each of the three tables is read, and so is the test of the table with no `|` at its lines' ends;
/// - the lines with no rule, and those with a second line of `|` alone, are no table, and their names are not read;
/// - the heading that says more than the words heads no column;
/// - the name in the column after the words' is not read.
#[test]
fn a_block_is_a_table_by_its_rule_and_the_words_head_a_column_as_a_cell_alone() {
    let ruled = "| Rule | Held by |\n|---|---|\n| A row | `a_cell_under_a_tight_rule` |\n\n| Rule | Held by |\n| --- | --- |\n| A row | `a_cell_under_a_spaced_rule` |\n\n| Rule | Held by |\n|:--|--:|\n| A row | `a_cell_under_an_aligned_rule` |\n";
    let open = "Held by | Rule\n---|---\n`a_cell_at_the_line_s_start` | `a_cell_after_the_first`\n";
    let lines = "| Rule | Held by |\n| A row | `a_line_under_no_rule` |\n";
    let bars = "| Rule | Held by |\n|   |   |\n| A row | `a_line_under_a_row_of_bars` |\n";
    let wordy = "| Rule | What it is held by |\n|---|---|\n| A row | `a_cell_under_more_words` |\n";
    let third = "| Rule | Held by | Exemplar |\n|---|---|---|\n| A row | nothing yet | `a_cell_of_the_third_column` |\n";

    assert_eq!(
        read(ruled),
        [
            "3:a_cell_under_a_tight_rule",
            "7:a_cell_under_a_spaced_rule",
            "11:a_cell_under_an_aligned_rule",
        ]
    );
    assert_eq!(read(open), ["3:a_cell_at_the_line_s_start"]);
    assert_eq!(read(lines), Vec::<String>::new());
    assert_eq!(read(bars), Vec::<String>::new());
    assert_eq!(read(wordy), Vec::<String>::new());
    assert_eq!(read(third), Vec::<String>::new());
}

/// Nothing of a code block or of front matter is read.
///
/// Scenario: a fenced code block, and a skill's index whose front matter says the words in its description, each naming a test directly after `Held by`.
///
/// Expected behavior:
/// - neither gives a holder.
#[test]
fn nothing_of_a_code_block_or_of_front_matter_is_read() {
    let code = "```text\nHeld by `a_block_of_code`.\n```\n";
    let index = "---\nname: probe\ndescription: \"Held by `a_front_matter_line`. Use when probing.\"\n---\n\n# Probe\n";

    assert_eq!(read(code), Vec::<String>::new());
    assert_eq!(
        read_with(index, Options::ENABLE_YAML_STYLE_METADATA_BLOCKS),
        Vec::<String>::new()
    );
}
