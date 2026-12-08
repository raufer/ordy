// SPDX-License-Identifier: MIT OR Apache-2.0
//! The registry: the exit classes, the codes and the reasons, each against the table that `docs/spec/output.md` gives.

use crate::{Code, ExitClass, Reason, Refusal};

/// The words that a message never says.
const NEVER_SAID: [&str; 7] = [
    "please",
    "sorry",
    "illegal",
    "bad",
    "soon",
    "new",
    "currently",
];

/// The seven exit classes have the page's numbers, names and meanings.
///
/// Scenario: every exit class is asked for its number, its name and its meaning.
///
/// Expected behavior:
/// - the classes are `0`, `1`, `2`, `3`, `4`, `6` and `7`, in that order, and none is `5`;
/// - each has the name and the meaning of the page's table.
#[test]
fn the_seven_exit_classes_have_the_page_s_numbers_names_and_meanings() {
    let table: Vec<(u8, &str, &str)> = ExitClass::ALL
        .iter()
        .map(|class| (class.number(), class.name(), class.meaning()))
        .collect();

    assert_eq!(
        table,
        [
            (0, "success", "The command ran."),
            (1, "generic", "A failure that no other class describes."),
            (
                2,
                "usage",
                "The command was called in a form that it does not take."
            ),
            (
                3,
                "not found",
                "What the command was asked about does not exist."
            ),
            (
                4,
                "refused",
                "What was asked is not allowed as things stand."
            ),
            (
                6,
                "invalid input",
                "A file or a value that the command was given does not have the form that it reads."
            ),
            (
                7,
                "transient",
                "The command could not finish, and the same call may succeed later."
            ),
        ]
    );
}

/// The six codes are spelt as the page spells them, and each sets its own exit class.
///
/// Scenario: every code is asked for its name, the exit class it sets and its meaning.
///
/// Expected behavior:
/// - the names are `generic`, `usage`, `not_found`, `refused`, `invalid_input` and `transient`;
/// - they set `1`, `2`, `3`, `4`, `6` and `7`, and none sets success;
/// - a name read back gives its code, and a name that no code has gives none.
#[test]
fn the_six_codes_are_spelt_as_the_page_spells_them_and_each_sets_its_own_exit_class() {
    let table: Vec<(&str, u8, &str)> = Code::ALL
        .iter()
        .map(|code| (code.name(), code.exit_class().number(), code.meaning()))
        .collect();

    assert_eq!(
        table,
        [
            ("generic", 1, "A failure that no other code describes."),
            (
                "usage",
                2,
                "The command was called in a form that it does not take."
            ),
            (
                "not_found",
                3,
                "What the command was asked about does not exist."
            ),
            (
                "refused",
                4,
                "What was asked is not allowed as things stand."
            ),
            (
                "invalid_input",
                6,
                "A file or a value that the command was given does not have the form that it reads."
            ),
            (
                "transient",
                7,
                "The command could not finish, and the same call may succeed later."
            ),
        ]
    );
    for code in Code::ALL {
        assert_eq!(Code::named(code.name()), Some(code));
    }
    assert_eq!(Code::named("unauthenticated"), None);
}

/// Every reason has the page's code and declared keys.
///
/// Scenario: every reason of the registry is asked for its name, its code and the keys of its details.
///
/// Expected behavior:
/// - the reasons are `unknown_command`, `unknown_option`, `unknown_name`, `invalid_setting`, `invalid_word`, `unknown_folder`, `no_repository`, `inside_repository`, `bare_repository`, `unreadable_folder`, `not_a_tree`, `unbuilt_graph`, `invalid_option_use`, `missing_option`, `invalid_point`, `invalid_selector`, `names_nothing`, `no_such_revision`, `shallow_history`, `missing_objects`, `invalid_path`, `no_contract_file`, `invalid_contract_file` and `no_reading`, in that order;
/// - `unknown_command`, `unknown_option`, `invalid_setting`, `invalid_word`, `invalid_option_use`, `missing_option` and `no_reading` have the code `usage`; `unknown_name`, `unknown_folder`, `no_repository`, `no_such_revision`, `shallow_history` and `no_contract_file` the code `not_found`; `inside_repository`, `bare_repository`, `invalid_point`, `invalid_selector`, `names_nothing`, `invalid_path` and `invalid_contract_file` the code `invalid_input`; and `unreadable_folder`, `not_a_tree`, `unbuilt_graph` and `missing_objects` the code `generic`;
/// - each declares the keys that the page's table gives it.
#[test]
fn every_reason_has_the_page_s_code_and_declared_keys() {
    let table: Vec<(&str, Code, Vec<&str>)> = Reason::ALL
        .iter()
        .map(|reason| {
            let keys = reason.details().iter().map(|(key, _)| *key).collect();
            (reason.name(), reason.code(), keys)
        })
        .collect();

    assert_eq!(
        table,
        [
            ("unknown_command", Code::Usage, vec!["command"]),
            ("unknown_option", Code::Usage, vec!["option"]),
            ("unknown_name", Code::NotFound, vec!["name"]),
            (
                "invalid_setting",
                Code::Usage,
                vec!["setting", "value", "expected"]
            ),
            ("invalid_word", Code::Usage, vec!["place"]),
            ("unknown_folder", Code::NotFound, vec!["folder"]),
            ("no_repository", Code::NotFound, vec!["folder"]),
            (
                "inside_repository",
                Code::InvalidInput,
                vec!["folder", "top"]
            ),
            ("bare_repository", Code::InvalidInput, vec!["folder"]),
            ("unreadable_folder", Code::Generic, vec!["folder", "why"]),
            ("not_a_tree", Code::Generic, vec!["folder", "path", "why"]),
            ("unbuilt_graph", Code::Generic, vec!["folder", "why"]),
            ("invalid_option_use", Code::Usage, vec!["option", "why"]),
            ("missing_option", Code::Usage, vec!["option"]),
            ("invalid_point", Code::InvalidInput, vec!["option", "value"]),
            (
                "invalid_selector",
                Code::InvalidInput,
                vec!["option", "at", "why"]
            ),
            (
                "names_nothing",
                Code::InvalidInput,
                vec!["option", "selector"]
            ),
            (
                "no_such_revision",
                Code::NotFound,
                vec!["folder", "revision"]
            ),
            (
                "shallow_history",
                Code::NotFound,
                vec!["folder", "revision"]
            ),
            (
                "missing_objects",
                Code::Generic,
                vec!["folder", "revision", "path"]
            ),
            (
                "invalid_path",
                Code::InvalidInput,
                vec!["folder", "revision", "path", "why"]
            ),
            ("no_contract_file", Code::NotFound, vec!["folder", "file"]),
            (
                "invalid_contract_file",
                Code::InvalidInput,
                vec!["file", "why"]
            ),
            ("no_reading", Code::Usage, vec!["option"]),
        ]
    );
    for reason in Reason::ALL {
        assert_eq!(Reason::named(reason.name()), Some(reason));
    }
    assert_eq!(Reason::named("timed_out"), None);
}

/// Each constructor gives its reason's code, texts and declared keys.
///
/// Scenario: a refusal is made by the constructor of each reason, by a match that the compiler holds whole.
///
/// Expected behavior:
/// - its code, its message and its fix are the registry's for that reason;
/// - its details hold exactly the keys that the reason declares, in order, each with the value that was given.
#[test]
fn each_constructor_gives_its_reason_s_code_texts_and_declared_keys() {
    for reason in Reason::ALL {
        let refusal = match reason {
            Reason::UnknownCommand => Refusal::unknown_command("a"),
            Reason::UnknownOption => Refusal::unknown_option("a"),
            Reason::UnknownName => Refusal::unknown_name("a"),
            Reason::InvalidSetting => Refusal::invalid_setting("a", "b", "c"),
            Reason::InvalidWord => Refusal::invalid_word("a"),
            Reason::UnknownFolder => Refusal::unknown_folder("a"),
            Reason::NoRepository => Refusal::no_repository("a"),
            Reason::InsideRepository => Refusal::inside_repository("a", "b"),
            Reason::BareRepository => Refusal::bare_repository("a"),
            Reason::UnreadableFolder => Refusal::unreadable_folder("a", "b"),
            Reason::NotATree => Refusal::not_a_tree("a", "b", "c"),
            Reason::UnbuiltGraph => Refusal::unbuilt_graph("a", "b"),
            Reason::InvalidOptionUse => Refusal::invalid_option_use("a", "b"),
            Reason::MissingOption => Refusal::missing_option("a"),
            Reason::InvalidPoint => Refusal::invalid_point("a", "b"),
            Reason::InvalidSelector => Refusal::invalid_selector("a", "b", "c"),
            Reason::NamesNothing => Refusal::names_nothing("a", "b"),
            Reason::NoSuchRevision => Refusal::no_such_revision("a", "b"),
            Reason::ShallowHistory => Refusal::shallow_history("a", "b"),
            Reason::MissingObjects => Refusal::missing_objects("a", "b", "c"),
            Reason::InvalidPath => Refusal::invalid_path("a", "b", "c", "d"),
            Reason::NoContractFile => Refusal::no_contract_file("a", "b"),
            Reason::InvalidContractFile => Refusal::invalid_contract_file("a", "b"),
            Reason::NoReading => Refusal::no_reading("a"),
        };

        let keys: Vec<&str> = refusal.details().keys().map(String::as_str).collect();
        let declared: Vec<&str> = reason.details().iter().map(|(key, _)| *key).collect();
        assert_eq!(keys, declared, "{reason:?}");
        assert_eq!(refusal.details().values().next().unwrap(), "a");
        assert_eq!(refusal.known(), Some(reason));
        assert_eq!(
            (refusal.code(), refusal.message(), refusal.fix()),
            (reason.code(), reason.message(), reason.fix())
        );
    }
}

/// Every text of the registry is a full sentence that says none of the words a message never says, and no fix repeats its message.
///
/// Scenario: the message, the fix and the meaning of each key of every reason, and the meaning of every code and every exit class, are read.
///
/// Expected behavior:
/// - each begins with a capital letter and ends with a full stop;
/// - none holds "please", "sorry", "illegal", "bad", "soon", "new" or "currently" as a word;
/// - no reason's fix holds its message, and no message its fix.
#[test]
fn every_text_of_the_registry_is_a_full_sentence_and_no_fix_repeats_its_message() {
    let mut texts: Vec<&str> = Vec::new();
    for reason in Reason::ALL {
        texts.extend([reason.message(), reason.fix()]);
        texts.extend(reason.details().iter().map(|(_, meaning)| *meaning));
        assert!(!reason.fix().contains(reason.message()), "{reason:?}");
        assert!(!reason.message().contains(reason.fix()), "{reason:?}");
    }
    texts.extend(Code::ALL.iter().map(|code| code.meaning()));
    texts.extend(ExitClass::ALL.iter().map(|class| class.meaning()));

    for text in texts {
        assert!(text.starts_with(char::is_uppercase), "{text}");
        assert!(text.ends_with('.'), "{text}");
        let lower = text.to_lowercase();
        let said: Vec<&str> = lower
            .split(|character: char| !character.is_alphabetic())
            .filter(|word| NEVER_SAID.contains(word))
            .collect();
        assert_eq!(said, Vec::<&str>::new(), "{text}");
    }
}
