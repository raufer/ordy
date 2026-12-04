// SPDX-License-Identifier: MIT OR Apache-2.0
//! Records Python's own answers for the folded strings: draws files of computed strings from a seed, runs each as three modules of a tree under two stubs, and writes what each marked expression made to `tests/it/folded/python/drawn.txt`.
//!
//! `cargo run -p ordy-parse-ruff --example record -- <python>` records with
//! the interpreter at the path `<python>` and writes the file. With
//! `--check` after the path it writes no file of the tree: it records again
//! into the temporary place, compares the text with the committed file byte
//! for byte, prints `same <file>` or `differs <file>` with where the text
//! recorded again lies, and exits 1 where it differs.
//!
//! Each file is drawn from [`SEED`], by `draw.rs`: the names that its module binds, then
//! `DRAWS` expressions, each at the module's top, in a function, in a
//! class's body or in a method, each the second argument of a call
//! `mark(<key>, <expression>)` written on one line. The file stands in the
//! tree four times, as `m<n>`, `p.m<n>`, `p.q.m<n>` and the `__init__.py` of
//! the package `p.i.m<n>`, beside a package `s` and its module `s.t`, which
//! the file imports. The interpreter is
//! started once for each stub, isolated (`-I -S -B`), in an empty folder, on
//! `tests/it/folded/python/ask.py`, which imports each module and prints
//! each string that `mark` is given; the functions and the methods are
//! called at the module's end with each of five strings. Nothing but that
//! file and the drawn files is run, and nothing is fetched. A command line
//! that it does not take, a file that it cannot write, and a tree that the
//! interpreter does not answer for, is one line on standard error and exit 2.

mod draw;

use std::collections::BTreeMap;
use std::error::Error;
use std::io::Write as _;
use std::path::Path;
use std::process::{Command, ExitCode, Stdio};

use self::draw::{Drawer, Drawn, drawn};

/// The program that imports each drawn module and prints what it marks.
const ASK: &str = include_str!("../../tests/it/folded/python/ask.py");

/// What prints an interpreter's own name and version.
const NAMING: &str =
    "import platform; print(platform.python_implementation(), platform.python_version())";

/// The seed of every draw.
const SEED: u64 = 0x00f0_1d5e;

/// How many files are drawn.
const FILES: usize = 1_000;

/// Where each drawn file stands, as the start of its module's name and
/// what follows the name in the record: `.__init__` for a package's
/// `__init__.py`, which the record names so and Python by the package's
/// name alone.
const PLACES: [(&str, &str); 4] = [("", ""), ("p.", ""), ("p.q.", ""), ("p.i.", ".__init__")];

/// Returns the name that the record gives the drawn file `number` at
/// `place`, and the name that Python imports it by.
fn names(number: usize, (start, end): (&str, &str)) -> (String, String) {
    let imported = format!("{start}m{number}");
    (format!("{imported}{end}"), imported)
}

/// The value of the stub's `S`, one for each run of the interpreter.
const STUBS: [&str; 2] = ["u.v", "w"];

/// Returns what `python` prints of itself, isolated: its name and version.
fn named(python: &str) -> Result<String, Box<dyn Error>> {
    let said = Command::new(python)
        .args(["-I", "-S", "-B", "-c", NAMING])
        .output()?;
    let name = String::from_utf8(said.stdout)?.trim().to_owned();
    if !said.status.success() || name.is_empty() {
        return Err(format!("`{python}` does not say what interpreter it is").into());
    }
    Ok(name)
}

/// Makes the tree of `files` under `place`, a folder that is not there yet,
/// with the stub whose `S` is `stub`, and an empty folder `place/empty` to
/// start the interpreter in.
fn made(place: &Path, files: &[Drawn], stub: &str) -> Result<(), Box<dyn Error>> {
    if place.exists() {
        return Err(format!("{} is there already", place.display()).into());
    }
    std::fs::create_dir_all(place.join("empty"))?;
    let tree = place.join("tree");
    std::fs::create_dir_all(tree.join("p/q"))?;
    std::fs::create_dir_all(tree.join("p/i"))?;
    std::fs::create_dir_all(tree.join("s"))?;
    std::fs::write(tree.join("p/__init__.py"), "")?;
    std::fs::write(tree.join("p/q/__init__.py"), "")?;
    std::fs::write(tree.join("p/i/__init__.py"), "")?;
    std::fs::write(tree.join("s/__init__.py"), format!("S = \"{stub}\"\n"))?;
    std::fs::write(tree.join("s/t.py"), "")?;
    for (number, file) in files.iter().enumerate() {
        let text = joined(&file.lines);
        for place in PLACES {
            let (recorded, _) = names(number, place);
            let path = tree.join(format!("{}.py", recorded.replace('.', "/")));
            if let Some(folder) = path.parent() {
                std::fs::create_dir_all(folder)?;
            }
            std::fs::write(path, &text)?;
        }
    }
    Ok(())
}

/// What Python marked: for each file and key, each module and string.
type Marked = BTreeMap<(usize, usize), Vec<(String, String)>>;

/// Records under `place` what `python`, started on the program at `ask`,
/// marks of each module of `files` with the stub whose `S` is `stub`, into
/// `marked`.
fn asked(
    python: &str,
    ask: &Path,
    place: &Path,
    files: &[Drawn],
    stub: &str,
    marked: &mut Marked,
) -> Result<(), Box<dyn Error>> {
    made(place, files, stub)?;
    let mut modules = Vec::new();
    for number in 0..files.len() {
        for place in PLACES {
            let (recorded, imported) = names(number, place);
            modules.push((number, recorded, imported));
        }
    }
    let imported: Vec<String> = modules
        .iter()
        .map(|(_, _, imported)| imported.clone())
        .collect();
    let questions = joined(&imported);
    let mut child = Command::new(python)
        .args(["-I", "-S", "-B"])
        .arg(ask)
        .arg(place.join("tree"))
        .current_dir(place.join("empty"))
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::piped())
        .spawn()?;
    if let Some(mut stdin) = child.stdin.take() {
        stdin.write_all(questions.as_bytes())?;
    }
    let said = child.wait_with_output()?;
    if !said.status.success() {
        let why = String::from_utf8_lossy(&said.stderr);
        return Err(format!("the tree is not answered for: {}", why.trim()).into());
    }
    let said = String::from_utf8(said.stdout)?;
    let numbers: BTreeMap<&str, (usize, &str)> = modules
        .iter()
        .map(|(number, recorded, imported)| (imported.as_str(), (*number, recorded.as_str())))
        .collect();
    let mut ended = 0;
    for line in said.lines() {
        let mut parts = line.splitn(3, '\t');
        let (Some(module), Some(key)) = (parts.next(), parts.next()) else {
            return Err(format!("`{line}` is no mark").into());
        };
        let (number, recorded) = numbers
            .get(module)
            .copied()
            .ok_or_else(|| format!("`{module}` is no module asked"))?;
        if key == "." {
            ended += 1;
            continue;
        }
        let value = parts
            .next()
            .ok_or_else(|| format!("`{line}` has no value"))?;
        marked
            .entry((number, key.parse()?))
            .or_default()
            .push((recorded.to_owned(), value.to_owned()));
    }
    if ended != modules.len() {
        return Err(format!("{ended} of {} modules were run", modules.len()).into());
    }
    Ok(())
}

/// The lines that open the recorded file, save the name of the
/// interpreter, which stands where `{interpreter}` does.
const OPENING: &str = "\
# SPDX-License-Identifier: MIT OR Apache-2.0
# What CPython itself makes of each marked expression of drawn files: recorded
# from real runs, never typed.
# Recorded by {interpreter}, isolated (`-I -S -B`), with:
#     cargo run -p ordy-parse-ruff --example record -- <python>
# `file <n>` opens a file, which stood in the tree as `m<n>`, `p.m<n>`,
# `p.q.m<n>` and `p.i.m<n>.__init__`, the `__init__.py` of the package
# `p.i.m<n>`, beside the stub's package `s` and its module `s.t`. `| ` opens each
# of its lines. `mark <key> <line>:<column>` names the expression that the file
# gives `mark` under that key, where it starts; under it, one line for each
# string that it made, in some run: `= <module> <string>$`, the `$` ending the
# string. A mark with no line under it made no string.
";

/// Returns the text of the recorded file: its opening, then each file's
/// lines and each mark's strings.
fn written(interpreter: &str, files: &[Drawn], marked: &Marked) -> String {
    let mut text = Vec::new();
    for (number, file) in files.iter().enumerate() {
        text.push(format!("file {number}"));
        for line in &file.lines {
            text.push(format!("| {line}").trim_end().to_owned());
        }
        for (key, line, column) in &file.marks {
            text.push(format!("mark {key} {line}:{column}"));
            let mut strings = marked.get(&(number, *key)).cloned().unwrap_or_default();
            strings.sort();
            strings.dedup();
            for (module, string) in strings {
                text.push(format!("= {module} {string}$"));
            }
        }
    }
    OPENING.replace("{interpreter}", interpreter) + &joined(&text)
}

/// Returns `lines`, each ended by a line end.
fn joined(lines: &[String]) -> String {
    let mut text = lines.join("\n");
    text.push('\n');
    text
}

#[expect(
    clippy::disallowed_methods,
    reason = "OUT-001: this command's report is read by a person, and its failure is one line on standard error"
)]
fn main() -> ExitCode {
    let mut lines = Vec::new();
    let code = match run(&mut lines) {
        Ok(code) => code,
        Err(failed) => {
            let mut stderr = std::io::stderr().lock();
            return match writeln!(stderr, "error: {failed}") {
                Ok(()) | Err(_) => ExitCode::from(2),
            };
        }
    };
    let mut stdout = std::io::stdout().lock();
    for line in lines {
        if writeln!(stdout, "{line}").is_err() {
            return ExitCode::from(2);
        }
    }
    code
}

/// Does what the command line asks, puts each line to print in `lines`, and returns the exit.
fn run(lines: &mut Vec<String>) -> Result<ExitCode, Box<dyn Error>> {
    let words: Vec<String> = std::env::args().skip(1).collect();
    let (python, check) = match words.as_slice() {
        [python] => (python.as_str(), false),
        [python, flag] if flag == "--check" => (python.as_str(), true),
        _ => {
            return Err(
                "give the path of the interpreter, and `--check` after it to write no file".into(),
            );
        }
    };
    let interpreter = named(python)?;
    let file = Path::new(env!("CARGO_MANIFEST_DIR")).join("tests/it/folded/python/drawn.txt");
    let scratch = std::env::temp_dir().join(format!("ordy-folded-{}", std::process::id()));
    std::fs::create_dir_all(&scratch)?;
    let ask = scratch.join("ask.py");
    std::fs::write(&ask, ASK)?;
    let mut drawer = Drawer::seeded(SEED);
    let files = (0..FILES)
        .map(|_| drawn(&mut drawer))
        .collect::<Result<Vec<_>, _>>()?;
    let mut marked = Marked::new();
    for (number, stub) in STUBS.iter().enumerate() {
        let place = scratch.join(number.to_string());
        asked(python, &ask, &place, &files, stub, &mut marked)?;
        std::fs::remove_dir_all(place)?;
    }
    let text = written(&interpreter, &files, &marked);
    if !check {
        std::fs::write(&file, text)?;
        lines.push(format!("wrote {}", file.display()));
    } else if std::fs::read_to_string(&file).is_ok_and(|committed| committed == text) {
        lines.push(format!("same {}", file.display()));
    } else {
        let again = scratch.join("drawn.txt");
        std::fs::write(&again, text)?;
        lines.push(format!(
            "differs {}: recorded again at {}",
            file.display(),
            again.display()
        ));
        return Ok(ExitCode::FAILURE);
    }
    std::fs::remove_dir_all(&scratch)?;
    Ok(ExitCode::SUCCESS)
}
