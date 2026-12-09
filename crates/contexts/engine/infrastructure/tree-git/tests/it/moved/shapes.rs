// SPDX-License-Identifier: MIT OR Apache-2.0
//! Three moves of a project's history, each in a small tree: a vendored folder renamed, a package moved under a new root with its imports rewritten, and modules moved into a subpackage, one of them renamed and changed.

use ports_suite::tree::Prepared;

use super::oracle::{assert_moves, recorded};

/// The bytes of `app/locations.py`, its import naming `package`.
fn locations(package: &str) -> String {
    format!(
        "\"\"\"Where things are kept.\"\"\"\nfrom {package} import util\n\nSITE = \"site-packages\"\nUSER = \"user\"\n\n\ndef site():\n    return util.joined(SITE)\n\n\ndef user():\n    return util.joined(USER)\n"
    )
}

/// The bytes of `app/util.py`, its import naming `package`.
fn util(package: &str) -> String {
    format!(
        "\"\"\"Small helpers.\"\"\"\nimport os\n\nfrom {package} import locations\n\n\ndef joined(name):\n    return os.path.join(locations.SITE, name)\n\n\ndef quiet():\n    return True\n"
    )
}

/// The bytes of the package's first `__init__.py`, its import naming
/// `package`.
fn first(package: &str) -> String {
    format!(
        "\"\"\"The package.\"\"\"\nfrom {package} import locations\n\n__all__ = [\"locations\"]\nVERSION = \"1.0\"\n"
    )
}

/// The bytes of the base command, its imports naming `options` and
/// `codes`.
fn command(options: &str, codes: &str) -> String {
    format!(
        "\"\"\"The base of every command.\"\"\"\nfrom app import main\nfrom {options} import general\nfrom {codes} import SUCCESS\n\n\nclass Command:\n    name = None\n    usage = None\n\n    def __init__(self):\n        self.options = general()\n\n    def run(self, args):\n        main.prepare(args)\n        return SUCCESS\n"
    )
}

/// A vendored folder renamed moves each of its files whole.
///
/// Scenario: a base whose `app/vendor/` holds a small web library, whose three modules import one another by relative imports, and whose `app/__init__.py` imports it; a head where the folder is `app/_vendor/`, each file of it with the same bytes, and `app/__init__.py` imports it from there. The two are recorded, and the head's revision and the working tree are each asked what changed since the base's revision.
///
/// Expected behavior:
/// - the folder's four files are each moved whole to the same path under `app/_vendor/`, and `app/__init__.py` is no move;
/// - the working tree tells the same as the head's revision;
/// - `git` finds the same four moves.
#[test]
fn a_vendored_folder_renamed_moves_each_of_its_files_whole() {
    let library = |folder: &str| {
        Prepared::new()
            .file(
                format!("app/{folder}/__init__.py"),
                "\"\"\"Vendored packages.\"\"\"\n",
            )
            .file(
                format!("app/{folder}/web/__init__.py"),
                "from . import sessions\n",
            )
            .file(
                format!("app/{folder}/web/sessions.py"),
                "from . import adapters\n",
            )
            .file(
                format!("app/{folder}/web/adapters.py"),
                "from . import __version__\n",
            )
            .file("app/__init__.py", format!("from app.{folder} import web\n"))
    };
    let recorded = recorded("moved-vendored", &library("vendor"), &library("_vendor"));

    assert_moves(
        &recorded,
        &[
            ("app/vendor/__init__.py", "app/_vendor/__init__.py", true),
            (
                "app/vendor/web/__init__.py",
                "app/_vendor/web/__init__.py",
                true,
            ),
            (
                "app/vendor/web/adapters.py",
                "app/_vendor/web/adapters.py",
                true,
            ),
            (
                "app/vendor/web/sessions.py",
                "app/_vendor/web/sessions.py",
                true,
            ),
        ],
    );
}

/// A package moved under a new root moves each module, its imports rewritten, by likeness.
///
/// Scenario: a base whose package `app/` holds `__init__.py`, `locations.py` and `util.py`, the last two importing each other; a head where the three stand under `src/app/_internal/`, each import naming `app._internal`, and a new, short `src/app/__init__.py`. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - each of the three modules is moved to its path under `src/app/_internal/`, by likeness, and the new `src/app/__init__.py` is added;
/// - the working tree tells the same as the head's revision;
/// - `git` finds the same three moves.
#[test]
fn a_package_moved_under_a_new_root_moves_each_module_by_likeness() {
    let base = Prepared::new()
        .file("app/__init__.py", first("app"))
        .file("app/locations.py", locations("app"))
        .file("app/util.py", util("app"));
    let head = Prepared::new()
        .file("src/app/__init__.py", "from app._internal import VERSION\n")
        .file("src/app/_internal/__init__.py", first("app._internal"))
        .file("src/app/_internal/locations.py", locations("app._internal"))
        .file("src/app/_internal/util.py", util("app._internal"));
    let recorded = recorded("moved-under-a-root", &base, &head);

    assert_moves(
        &recorded,
        &[
            ("app/__init__.py", "src/app/_internal/__init__.py", false),
            ("app/locations.py", "src/app/_internal/locations.py", false),
            ("app/util.py", "src/app/_internal/util.py", false),
        ],
    );
}

/// Modules moved into a subpackage move, one renamed and changed by likeness, the others whole.
///
/// Scenario: a base whose package `app/` holds `main.py`, `basecommand.py`, `cmdoptions.py` and `status_codes.py`, `main.py` and `basecommand.py` importing each other; a head where the last three stand in a new subpackage `app/cli/`, `basecommand.py` renamed `base_command.py` and its imports naming the subpackage, the other two with the same bytes, and `main.py` stays, importing the command from its new place. The two are recorded and asked what changed.
///
/// Expected behavior:
/// - `app/basecommand.py` is moved to `app/cli/base_command.py` by likeness, and `app/cmdoptions.py` and `app/status_codes.py` are moved whole into `app/cli/`; `app/main.py` and the new `app/cli/__init__.py` are no move;
/// - the working tree tells the same as the head's revision;
/// - `git` finds the same three moves.
#[test]
fn modules_moved_into_a_subpackage_move_one_renamed_and_changed_by_likeness() {
    let options = "\"\"\"The options that every command takes.\"\"\"\n\n\ndef general():\n    return [\"--verbose\", \"--quiet\"]\n";
    let codes = "SUCCESS = 0\nERROR = 1\nUNKNOWN = 2\n";
    let base = Prepared::new()
        .file(
            "app/main.py",
            "from app.basecommand import Command\n\n\ndef prepare(args):\n    return args\n",
        )
        .file(
            "app/basecommand.py",
            command("app.cmdoptions", "app.status_codes"),
        )
        .file("app/cmdoptions.py", options)
        .file("app/status_codes.py", codes);
    let head = Prepared::new()
        .file(
            "app/main.py",
            "from app.cli.base_command import Command\n\n\ndef prepare(args):\n    return args\n",
        )
        .file("app/cli/__init__.py", "\"\"\"The command line.\"\"\"\n")
        .file(
            "app/cli/base_command.py",
            command("app.cli.cmdoptions", "app.cli.status_codes"),
        )
        .file("app/cli/cmdoptions.py", options)
        .file("app/cli/status_codes.py", codes);
    let recorded = recorded("moved-into-a-subpackage", &base, &head);

    assert_moves(
        &recorded,
        &[
            ("app/basecommand.py", "app/cli/base_command.py", false),
            ("app/cmdoptions.py", "app/cli/cmdoptions.py", true),
            ("app/status_codes.py", "app/cli/status_codes.py", true),
        ],
    );
}
