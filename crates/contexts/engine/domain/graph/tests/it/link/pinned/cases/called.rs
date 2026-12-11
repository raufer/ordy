// SPDX-License-Identifier: MIT OR Apache-2.0
//! The case of the pin written by hand of what calls that name modules
//! load.

use std::num::NonZeroU32;

use facts::{Anchor, Call, Callee, Place, Values};

use super::super::Input;
use super::{case, holding, module};

/// Returns the case written by hand of what calls that name modules load
/// (2.83 to 2.85): `app` lists the modules of `pkg.plugins` by
/// `walk_packages` on the path of the package that it imports and by
/// `iter_modules` on an open prefix, and imports `pkg.models` by
/// `import_module`, `patch` and `resolve_name`, and a plugin by an open
/// name.
pub(super) fn of_calls() -> Input {
    let none = || holding(&[], &[]);
    let mut app = holding(&[module("pkg.plugins")], &[]);
    let known = |text: &str| Values::Known(vec![text.to_owned()]);
    let open = || Values::Open {
        prefix: "pkg.plugins.".to_owned(),
        suffix: String::new(),
    };
    let calls = [
        (Callee::WalkPackages, Some(Anchor::Imported(0)), known(".")),
        (Callee::IterModules, None, open()),
        (Callee::ImportModule, None, known("pkg.models")),
        (Callee::ImportModule, None, open()),
        (Callee::Patch, None, known("pkg.models.Thing")),
        (Callee::ResolveName, None, known("pkg.models:Thing")),
    ];
    for (line, (callee, start, value)) in (2..).zip(calls) {
        let line = NonZeroU32::MIN.saturating_add(line);
        app.calls.push(Call {
            callee,
            called: None,
            start,
            value,
            place: Place {
                line,
                column: NonZeroU32::MIN,
            },
            last: line,
            within: None,
        });
    }
    case(
        vec![
            ("pkg/__init__.py", none()),
            ("pkg/models.py", none()),
            ("pkg/plugins/__init__.py", none()),
            ("pkg/plugins/a.py", none()),
            ("app.py", app),
        ],
        &["."],
        Vec::new(),
    )
}
