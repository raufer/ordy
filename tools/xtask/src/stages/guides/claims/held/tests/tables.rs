// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a holder stands in a table whose column the words head.

use pulldown_cmark::Options;

use super::given::{read, read_with};

/// The cells of the column that the words head hold from their start, and no cell of another column does.
///
/// Scenario: a table of two columns whose second is headed `Held by`. Its rows in turn: a key in the first cell and a test first in the second; a lint id and then a test after a comma; "the stage" and a name, then a test after "and for Rust by"; a test in the first cell alone; a key after "nothing yet; the key"; a test, a full stop, and two names after "The keys"; a test and, with a space alone between them, a second name; and a name after "Read by" in the first cell. Then a table of four columns whose last is headed `held by` in small letters, with a test in its third cell and one in its last.
///
/// Expected behavior:
/// - the test that stands first in its cell is read, and the key of the first cell is not;
/// - the test after the lint id and the test after `by` are read, and the name after "the stage" is not;
/// - the test of the first cell and the key after other words are not read;
/// - the test before the full stop is read, and the two names after it are not;
/// - of two names with a space alone between them the first is read, and the name after `by` in the first cell is not;
/// - of the second table the test of the last cell is read, and the one of the third cell is not.
#[test]
fn the_cells_of_the_column_that_the_words_head_hold_from_their_start() {
    let text = "| Rule | Held by |\n|---|---|\n| A key, `format_version`, is plain | `a_cell_names_a_test` |\n| Another | `OUT-003`, `a_cell_joins_a_second` |\n| A third | the stage `py_test`, and for Rust by `a_cell_says_by` |\n| `a_first_cell_names_one` shows it | nothing yet |\n| A fifth | nothing yet; the key `a_key_in_a_cell` |\n| A sixth | `a_cell_before_a_stop`. The keys `x_key` and `y_key` |\n| A seventh | `a_cell_opens_once` `not_the_second_of_a_cell` |\n| Read by `a_first_cell_after_by` | nothing yet |\n\n| Rule | In Rust | Exemplar | held by |\n|---|---|---|:--|\n| A rule | a form | `an_exemplar_is_shown` | `a_last_cell_names_a_test` |\n";

    assert_eq!(
        read(text),
        [
            "3:a_cell_names_a_test",
            "4:a_cell_joins_a_second",
            "5:a_cell_says_by",
            "8:a_cell_before_a_stop",
            "9:a_cell_opens_once",
            "14:a_last_cell_names_a_test",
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
    let open = "Held by | Rule\n---|---\n`a_cell_at_the_line_s_start` | a rule\n";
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
