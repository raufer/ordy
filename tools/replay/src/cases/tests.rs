// SPDX-License-Identifier: MIT OR Apache-2.0
//! A case read into its two layers, each fault of its blocks refused, and words written as JSON.

use super::{Block, Case, Layer, Sketch, Sketched, Unread, json, raw_html, read, sketches};

/// A case of a heading, a paragraph, a block of another language and the two layers' blocks.
const CASE: &str = "# A case\n\nWho it is for.\n\n```sh\nimporta check\n```\n\n```toml layer-1\n[graphs.tree]\nfiles = []\n```\n\nThen:\n\n~~~ toml layer-2 \nwaits_for = [\"graph.md 2.6\"]\n~~~\n";

/// A case's two layers are the blocks of their info strings, each with the line where its text starts.
///
/// Scenario: the case of this module, whose first layer's text starts on line 10 and whose second layer's, fenced by tildes with white space around its info string, on line 17, is read.
///
/// Expected behavior:
/// - the first layer holds the two lines of its block, from line 10;
/// - the second layer holds its one line, from line 17, and the block of `sh` is neither.
#[test]
fn a_case_s_two_layers_are_the_blocks_of_their_info_strings() {
    let case = read(CASE);

    assert_eq!(
        case,
        Ok(Case {
            first: Block {
                text: "[graphs.tree]\nfiles = []\n".to_owned(),
                line: 10,
            },
            second: Block {
                text: "waits_for = [\"graph.md 2.6\"]\n".to_owned(),
                line: 17,
            },
        })
    );
}

/// A case that holds nothing, or lacks a layer, or holds one twice, is refused.
///
/// Scenario: an empty text, a text of white space alone, the case with no block of the first layer, the case with no block of the second, and the case with a second block of the first layer after its last line, are each read.
///
/// Expected behavior:
/// - the empty text and the white space are each refused as empty;
/// - the case with no first layer is refused for it, and so is the case with no second;
/// - the case with a second block of the first layer is refused at that block's fence, line 20.
#[test]
fn a_case_that_holds_nothing_or_lacks_a_layer_or_holds_one_twice_is_refused() {
    let no_first = CASE.replace("toml layer-1", "toml");
    let no_second = CASE.replace("toml layer-2", "toml");
    let twice = format!("{CASE}\n```toml layer-1\n```\n");

    assert_eq!(read(""), Err(Unread::Empty));
    assert_eq!(read(" \n\t\n"), Err(Unread::Empty));
    assert_eq!(read(&no_first), Err(Unread::Missing(Layer::First)));
    assert_eq!(read(&no_second), Err(Unread::Missing(Layer::Second)));
    assert_eq!(read(&twice), Err(Unread::Twice(Layer::First, 20)));
}

/// A layer's info string is exactly its language and its name.
///
/// Scenario: the info strings `toml layer-1`, `toml layer-2`, ` toml layer-1 `, `toml layer-3`, `toml  layer-1`, `layer-1` and `toml` are each asked for their layer.
///
/// Expected behavior:
/// - the first three name the first, the second and the first layer;
/// - the other four name none.
#[test]
fn a_layer_s_info_string_is_exactly_its_language_and_its_name() {
    let asked = [
        "toml layer-1",
        "toml layer-2",
        " toml layer-1 ",
        "toml layer-3",
        "toml  layer-1",
        "layer-1",
        "toml",
    ];

    let layers: Vec<Option<Layer>> = asked.iter().map(|info| Layer::of(info)).collect();

    assert_eq!(
        layers,
        [
            Some(Layer::First),
            Some(Layer::Second),
            Some(Layer::First),
            None,
            None,
            None,
            None,
        ]
    );
}

/// Words are written as one JSON array, each quotation mark, reverse solidus and control character escaped.
///
/// Scenario: no word; the words `check` and `--human`; and one word that holds a quotation mark, a reverse solidus, a tab, the character 0x1f, a space, `é` and a parenthesis, are written.
///
/// Expected behavior:
/// - no word is `[]`;
/// - the two words are `["check","--human"]`;
/// - the one word is written with `\"`, `\\`, `\u0009` and `\u001f`, and its space, `é` and parenthesis as they are.
#[test]
fn words_are_written_as_one_json_array_with_their_specials_escaped() {
    let two = ["check".to_owned(), "--human".to_owned()];
    let one = ["a\"b\\c\td\u{1f}e é(".to_owned()];

    assert_eq!(json(&[]), "[]");
    assert_eq!(json(&two), r#"["check","--human"]"#);
    assert_eq!(json(&one), r#"["a\"b\\c\u0009d\u001fe é("]"#);
}

/// A case's sketches are its strong spans that open with `Sketch, `, each read as the page and the number it cites, a line break in one read as a space.
///
/// Scenario: a text holds, on line 3, a sketch whose page is a link with code; on line 4, a sketch of plain text whose span ends with no colon; on line 5, a sketch wrapped onto line 6 between its page and its number; on line 7, a sketch wrapped onto line 8 after its comma; on line 9, a strong span of other words; on line 10, the word `Sketches` opening a paragraph; and on line 13, a code block that holds the words of a sketch.
///
/// Expected behavior:
/// - the sketches are `graph.md 2.6` on line 3, `rules.md 9` on line 4, `selector.md 3.1` on line 5 and `output.md 6.1` on line 7, and no other;
/// - no text opens with the word `Sketch` otherwise.
#[test]
fn a_case_s_sketches_are_its_strong_spans_that_open_with_sketch() {
    let text = "# A case\n\n- **Sketch, [`graph.md`](../graph.md) 2.6:** a part.\n- **Sketch, rules.md 9** a part.\n- **Sketch, [`selector.md`](../selector.md)\n  3.1:** a wrapped part.\n- **Sketch,\n  [`output.md`](../output.md) 6.1:** wrapped after its comma.\n- **For** a person.\n\nSketches:\n\n```text\n**Sketch, output.md 6.1:**\n```\n";

    let found = sketches(text);

    assert_eq!(
        found,
        Sketched {
            cited: vec![
                Sketch {
                    cited: "graph.md 2.6".to_owned(),
                    line: 3,
                },
                Sketch {
                    cited: "rules.md 9".to_owned(),
                    line: 4,
                },
                Sketch {
                    cited: "selector.md 3.1".to_owned(),
                    line: 5,
                },
                Sketch {
                    cited: "output.md 6.1".to_owned(),
                    line: 7,
                },
            ],
            otherwise: Vec::new(),
        }
    );
}

/// Each text that opens with the word `Sketch` in another form than the bold one is found at its line, and is no sketch.
///
/// Scenario: the members are six lines, each a list item of its own text, from line 1: the sketch in one emphasis; plain; the bold word alone with the rest after it; bold with its citation in parentheses; bold in small letters; and in one emphasis of underscores.
///
/// Expected behavior:
/// - each member's line is found, 1 to 6, and none is read as a sketch.
#[test]
fn each_text_that_opens_with_sketch_in_another_form_is_found() {
    let forms = [
        "*Sketch, [`graph.md`](../graph.md) 9.9:* a part.",
        "Sketch, [`graph.md`](../graph.md) 9.9: a part.",
        "**Sketch**, [`graph.md`](../graph.md) 9.9: a part.",
        "**Sketch (graph.md 9.9):** a part.",
        "**sketch, [`graph.md`](../graph.md) 9.9:** a part.",
        "_Sketch, graph.md 9.9:_ a part.",
    ];
    let text = forms.iter().fold(String::new(), |mut text, form| {
        text.push_str("- ");
        text.push_str(form);
        text.push('\n');
        text
    });

    let found = sketches(&text);

    assert_eq!(
        found,
        Sketched {
            cited: Vec::new(),
            otherwise: (1..=6).collect()
        }
    );
}

/// A case's raw HTML is found at each line that holds it, each line once.
///
/// Scenario: a text holds an HTML block on line 1, a list item of inline HTML, two tags of one line, on line 3, inline HTML nested in a list inside a block quote on line 4, and a code span and a code block that hold the text of tags, on lines 6 and 8.
///
/// Expected behavior:
/// - the lines found are exactly 1, 3 and 4.
#[test]
fn a_case_s_raw_html_is_found_at_each_line() {
    let text = "<p><strong>Sketch, graph.md 9.9:</strong> another part.</p>\n\n- a part, <strong>a word</strong>.\n> - a <em>part</em>.\n\nA code span, `<p>`.\n\n```text\n<p>a part</p>\n```\n";

    let found = raw_html(text);

    assert_eq!(found, [1, 3, 4]);
}
