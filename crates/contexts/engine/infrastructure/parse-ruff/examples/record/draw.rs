// SPDX-License-Identifier: MIT OR Apache-2.0
//! Draws the files that the recorder puts to Python: the names that a
//! module binds, then each marked computed string, at the module's top, in
//! a function, in a class's body or in a method, from the pools below.

use std::error::Error;

/// How many expressions each file marks.
const DRAWS: usize = 8;

/// The strings that each function and each method is called with.
const VALUES: &str = "VALUES = [\"\", \"x\", \".y\", \"z.w\", \"a b\"]";

/// The statements that open every drawn file: the stub imported four ways.
const HEADER: [&str; 5] = [
    "import s.t",
    "import s.t as m",
    "from s import t",
    "from s import S",
    "FLAG = True",
];

/// The names that an import binds, each read as a module's `__name__`.
const IMPORTED: [&str; 3] = ["s", "m", "t"];

/// The texts of a string literal that may make a dotted name.
const NAMED: [&str; 11] = [
    "a", "b", "pkg", "sub", "x.y", "pkg.sub", ".c", "d.", ".", "", "a.",
];

/// The texts of a string literal that make no dotted name, one literal in
/// six.
const ODD: [&str; 5] = ["a b", "%s", "{}", "1x", "\u{fc}"];

/// The texts of a literal part of an f-string, braces doubled.
const TEXTS: [&str; 12] = [
    "", ".", ".", "a.", ".b", "x", "pkg.", ".sub", "a b", "{{", "}}", "%",
];

/// The templates of `%`.
const PERCENT: [&str; 9] = [
    "%s.%s", "%s.x", "a.%s", "%s.%d", "%%s.%s", "%s.%r", "%5s.y", "%s", "a.%(k)s",
];

/// The templates of `.format`.
const FORMAT: [&str; 9] = [
    "{}.{}",
    "{0}.{1}.{0}",
    "{}.{!r}",
    "{{}}.{}",
    "{}.{:>3}",
    "{a}.{}",
    "{0}",
    "x.{}",
    "{}.{0}",
];

/// The separators of `.join`.
const SEPARATORS: [&str; 4] = [".", "", "/", ". "];

/// The fields of an f-string, around its expression.
const FIELDS: [(&str, &str); 8] = [
    ("{", "}"),
    ("{", "}"),
    ("{", "}"),
    ("{", "}"),
    ("{", "!s}"),
    ("{", "!r}"),
    ("{", ":>3}"),
    ("{", "=}"),
];

/// The statements that may bind a module's names where the text does not
/// say, one of which a file in twenty holds.
const UNSEEN: [&str; 3] = [
    "globals()[\"A\"] = \"g.h\"",
    "exec(\"B = 'e.f'\")",
    "from s import *",
];

/// The names that a drawn module may bind.
const NAMES: [&str; 3] = ["A", "B", "C"];

/// What an expression may read where it is drawn.
#[derive(Clone)]
struct Scope {
    /// The names bound where it reads them, besides the anchors and the
    /// imported names.
    names: Vec<&'static str>,
    /// Whether `p`, a parameter, may be read.
    parameter: Parameter,
}

/// Whether a scope has the parameter `p`.
#[derive(Clone, Copy, PartialEq, Eq)]
enum Parameter {
    /// It has it.
    Given,
    /// It has none.
    Absent,
}

/// One drawn file: its lines, and each mark's key, line and column.
pub(crate) struct Drawn {
    /// The lines of the file.
    pub(crate) lines: Vec<String>,
    /// Each mark: its key, and the line and the column, from 1, of its
    /// expression.
    pub(crate) marks: Vec<(usize, usize, usize)>,
}

/// Draws the files from one generator.
pub(crate) struct Drawer {
    /// The generator.
    rng: fastrand::Rng,
}

impl Drawer {
    /// Returns a drawer whose generator starts from `seed`.
    pub(crate) fn seeded(seed: u64) -> Self {
        Self {
            rng: fastrand::Rng::with_seed(seed),
        }
    }

    /// Returns one of `choices`.
    fn pick<T: Copy>(&mut self, choices: &[T]) -> Result<T, Box<dyn Error>> {
        let index = self.rng.usize(..choices.len());
        choices
            .get(index)
            .copied()
            .ok_or_else(|| "nothing to choose from".into())
    }

    /// Returns whether a draw of `percent` in a hundred falls.
    fn chance(&mut self, percent: u8) -> bool {
        self.rng.u8(..100) < percent
    }

    /// Returns an expression of at most `depth` nested forms that `scope`
    /// may read.
    fn expression(&mut self, depth: usize, scope: &Scope) -> Result<String, Box<dyn Error>> {
        if depth == 0 || self.chance(35) {
            return self.atom(scope);
        }
        let inner = depth - 1;
        Ok(match self.rng.u8(..10) {
            0 => format!("str({})", self.expression(inner, scope)?),
            1 => {
                let test = match scope.parameter {
                    Parameter::Given => "p",
                    Parameter::Absent => "FLAG",
                };
                format!(
                    "({} if {test} else {})",
                    self.expression(inner, scope)?,
                    self.expression(inner, scope)?
                )
            }
            _ => self.computed(inner, scope)?,
        })
    }

    /// Returns a string literal.
    fn literal(&mut self) -> Result<String, Box<dyn Error>> {
        let pool: &[&str] = if self.chance(17) { &ODD } else { &NAMED };
        Ok(format!("\"{}\"", self.pick(pool)?))
    }

    /// Returns an expression of no nested form.
    fn atom(&mut self, scope: &Scope) -> Result<String, Box<dyn Error>> {
        Ok(match self.rng.u8(..12) {
            4 | 5 if !scope.names.is_empty() => self.pick(&scope.names)?.to_owned(),
            6 if scope.parameter == Parameter::Given => "p".to_owned(),
            7 => self
                .pick(&["__name__", "__package__", "__spec__.parent"])?
                .to_owned(),
            8 => format!("{}.__name__", self.pick(&IMPORTED)?),
            9 => self.pick(&["S", "7", "True", "None"])?.to_owned(),
            _ => self.literal()?,
        })
    }

    /// Returns a computed string: a `+`, an f-string, a `%`, a `.format` or
    /// a `.join`, whose operands are of at most `depth` nested forms.
    fn computed(&mut self, depth: usize, scope: &Scope) -> Result<String, Box<dyn Error>> {
        Ok(match self.rng.u8(..5) {
            0 => format!(
                "{} + {}",
                self.operand(depth, scope)?,
                self.operand(depth, scope)?
            ),
            1 => self.fstring(depth, scope)?,
            2 => self.percent(depth, scope)?,
            3 => self.format(depth, scope)?,
            _ => self.join(depth, scope)?,
        })
    }

    /// Returns an operand of a `+`, between parentheses.
    fn operand(&mut self, depth: usize, scope: &Scope) -> Result<String, Box<dyn Error>> {
        Ok(format!("({})", self.expression(depth, scope)?))
    }

    /// Returns an f-string of one to three fields.
    fn fstring(&mut self, depth: usize, scope: &Scope) -> Result<String, Box<dyn Error>> {
        let mut text = format!("f\"{}", self.pick(&TEXTS)?);
        for _ in 0..self.rng.usize(1..=3) {
            let (open, close) = self.pick(&FIELDS)?;
            text.push_str(open);
            text.push_str(&self.expression(depth, scope)?);
            text.push_str(close);
            text.push_str(self.pick(&TEXTS)?);
        }
        text.push('"');
        Ok(text)
    }

    /// Returns a template of `%` and its arguments.
    fn percent(&mut self, depth: usize, scope: &Scope) -> Result<String, Box<dyn Error>> {
        let template = self.pick(&PERCENT)?;
        if template.contains("%(") {
            return Ok(format!(
                "\"{template}\" % {{\"k\": {}}}",
                self.expression(depth, scope)?
            ));
        }
        let holes = template.matches('%').count() - 2 * template.matches("%%").count();
        if holes == 1 && self.chance(50) {
            return Ok(format!("\"{template}\" % {}", self.operand(depth, scope)?));
        }
        let mut arguments = Vec::new();
        for _ in 0..holes {
            arguments.push(self.expression(depth, scope)?);
        }
        if self.chance(10) {
            arguments.push("*VALUES".to_owned());
        }
        Ok(format!("\"{template}\" % ({},)", arguments.join(", ")))
    }

    /// Returns a template of `.format` and its arguments.
    fn format(&mut self, depth: usize, scope: &Scope) -> Result<String, Box<dyn Error>> {
        let template = self.pick(&FORMAT)?;
        if self.chance(8) {
            return Ok(format!("\"{template}\".format(*VALUES)"));
        }
        let mut arguments = vec![
            self.expression(depth, scope)?,
            self.expression(depth, scope)?,
        ];
        if template.contains("{a}") {
            arguments.push(format!("a={}", self.expression(depth, scope)?));
        }
        Ok(format!("\"{template}\".format({})", arguments.join(", ")))
    }

    /// Returns a `.join` of a tuple or a list.
    fn join(&mut self, depth: usize, scope: &Scope) -> Result<String, Box<dyn Error>> {
        let separator = self.pick(&SEPARATORS)?;
        let mut items = Vec::new();
        for _ in 0..self.rng.usize(0..=3) {
            items.push(self.expression(depth, scope)?);
        }
        if self.chance(10) {
            items.push("*VALUES".to_owned());
        }
        Ok(if self.chance(50) {
            format!("\"{separator}\".join([{}])", items.join(", "))
        } else {
            format!("\"{separator}\".join(({},))", items.join(", "))
        }
        .replace("((,))", "(())"))
    }

    /// Returns the expression that a mark is given: a computed string, of at
    /// most three nested forms.
    fn marked(&mut self, scope: &Scope) -> Result<String, Box<dyn Error>> {
        self.computed(2, scope)
    }
}

/// Writes one drawn file into lines, its marks among them.
struct Writer {
    /// The lines so far.
    lines: Vec<String>,
    /// Each mark so far.
    marks: Vec<(usize, usize, usize)>,
    /// The callables that the module's end calls with each value.
    called: Vec<String>,
}

impl Writer {
    /// Writes `line`, indented by `indent` spaces.
    fn line(&mut self, indent: usize, line: &str) {
        self.lines.push(format!("{}{line}", " ".repeat(indent)));
    }

    /// Writes the mark `key` of `expression`, indented by `indent` spaces.
    fn mark(&mut self, indent: usize, key: usize, expression: &str) {
        let call = format!("mark({key}, ");
        self.marks
            .push((key, self.lines.len() + 1, indent + call.chars().count() + 1));
        self.line(indent, &format!("{call}{expression})"));
    }

    /// Writes the assignment of `value` to `name` inside a `try` statement,
    /// so that a value that raises leaves the name unbound and the module
    /// goes on.
    fn bound(&mut self, indent: usize, name: &str, value: &str) {
        self.line(indent, "try:");
        self.line(indent + 4, &format!("{name} = {value}"));
        self.line(indent, "except Exception:");
        self.line(indent + 4, "pass");
    }

    /// Writes the mark `key` of `expression` inside a `try` statement.
    fn tried(&mut self, indent: usize, key: usize, expression: &str) {
        self.line(indent, "try:");
        self.mark(indent + 4, key, expression);
        self.line(indent, "except Exception:");
        self.line(indent + 4, "pass");
    }
}

/// Returns one file drawn by `drawer`.
pub(crate) fn drawn(drawer: &mut Drawer) -> Result<Drawn, Box<dyn Error>> {
    let mut writer = Writer {
        lines: Vec::new(),
        marks: Vec::new(),
        called: Vec::new(),
    };
    for line in HEADER.iter().chain([&VALUES]) {
        writer.line(0, line);
    }
    let mut module = Scope {
        names: Vec::new(),
        parameter: Parameter::Absent,
    };
    for name in NAMES {
        if drawer.chance(75) {
            let value = drawer.expression(1, &module)?;
            writer.bound(0, name, &value);
            if drawer.chance(25) {
                let value = drawer.expression(1, &module)?;
                writer.line(0, "if FLAG:");
                writer.bound(4, name, &value);
            }
            module.names.push(name);
        }
    }
    if drawer.chance(5) {
        writer.line(0, drawer.pick(&UNSEEN)?);
    }
    for key in 0..DRAWS {
        drawn_where(drawer, &mut writer, &module, key)?;
    }
    if !writer.called.is_empty() {
        let called = format!("for call in ({},):", writer.called.join(", "));
        writer.line(0, "for v in VALUES:");
        writer.line(4, &called);
        writer.line(8, "try:");
        writer.line(12, "call(v)");
        writer.line(8, "except Exception:");
        writer.line(12, "pass");
    }
    Ok(Drawn {
        lines: writer.lines,
        marks: writer.marks,
    })
}

/// Writes the mark `key` at the module's top, in a function, in a class's
/// body or in a method, as `drawer` draws it.
fn drawn_where(
    drawer: &mut Drawer,
    writer: &mut Writer,
    module: &Scope,
    key: usize,
) -> Result<(), Box<dyn Error>> {
    let local = |name: &'static str| {
        let mut names = module.names.clone();
        if !names.contains(&name) {
            names.push(name);
        }
        names
    };
    match drawer.rng.u8(..4) {
        0 => {
            let expression = drawer.marked(module)?;
            writer.tried(0, key, &expression);
        }
        1 => {
            writer.line(0, &format!("def g{key}(p):"));
            let mut scope = Scope {
                names: module.names.clone(),
                parameter: Parameter::Given,
            };
            if drawer.chance(40) {
                let value = drawer.expression(1, &scope)?;
                writer.line(4, &format!("B = {value}"));
                scope.names = local("B");
            }
            let expression = drawer.marked(&scope)?;
            writer.mark(4, key, &expression);
            writer.called.push(format!("g{key}"));
        }
        2 => {
            writer.line(0, &format!("class c{key}:"));
            let mut scope = module.clone();
            if drawer.chance(60) {
                let value = drawer.expression(1, &scope)?;
                writer.bound(4, "A", &value);
                scope.names = local("A");
            }
            let expression = drawer.marked(&scope)?;
            writer.tried(4, key, &expression);
        }
        _ => {
            writer.line(0, &format!("class d{key}:"));
            writer.line(4, &format!("A = {}", drawer.literal()?));
            writer.line(4, "def m(self, p):");
            let scope = Scope {
                names: module.names.clone(),
                parameter: Parameter::Given,
            };
            let expression = drawer.marked(&scope)?;
            writer.mark(8, key, &expression);
            writer.called.push(format!("d{key}().m"));
        }
    }
    Ok(())
}
