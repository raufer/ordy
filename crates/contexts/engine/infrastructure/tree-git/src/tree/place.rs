// SPDX-License-Identifier: MIT OR Apache-2.0
//! Where a file that a repository's rules come from stands, inside the
//! repository or outside it, judged by the way to it and by what the
//! folders on that way are.
//!
//! The rules come from three files: the exclude file that the
//! repository's own configuration states, its `info/exclude` and its
//! `config`. Each is the repository's own only where the way to it lies
//! in the repository: a file that is reached from outside is the
//! machine's or the asker's, and would change the answer with them.
//!
//! The judgment has three answers, and passes no failure of its own on
//! as one of them. **Inside**: some part of the path, as it is written,
//! is a folder of the repository, its working tree's top or the folder
//! that it shares, and from there on every step stays in that folder: no
//! `..` climbs above it, and each link met there leads, from the folder
//! that holds the link, to a place that is inside by this same rule.
//! **Nowhere**: nothing stands at the path, or a part of it is no folder.
//! **Outside**: anything else that stands, a file inside the repository
//! among it where the way to it passes a link that stands outside. Where
//! the system will not say what stands on the way, that is the answer,
//! and a caller refuses.
//!
//! How the repository's own folder is reached does not decide: a folder
//! is what the system says it is, on Unix the device that holds it and
//! its number there, which the system tells of any folder that the asker
//! may reach, one that it may not list among them. So no link above the
//! top, no `..`, no other case of letters and no second name by which a
//! system gives one folder without a link changes the answer. On a system
//! that is not Unix, what a folder is, is the text that the system
//! resolves its path to, so that a second name that is no link is there
//! another folder.
//!
//! Each path that the system is asked is a part of the path as written,
//! and no longer; only a link inside the repository is asked with the
//! path of the folder that holds it before its target, so where those
//! two together pass the system's limit, the system will not say. The
//! links that the judgment follows itself on one way are counted, up to
//! [`LINKS`], as many as the system follows; one more, and the system
//! will not say either.
//!
//! What stands outside the repository is asked what it is, and never
//! opened. What stands inside is opened once and read from that opening.
//! The way is judged and the file opened in one step, when a tree is
//! made; a writer that changes the folders between the two is not guarded
//! against, and nothing that a path can be asked would guard against one.
//! A hard link is a file of each folder that names it: one inside the
//! repository to a file that also stands outside is read, as git reads
//! it.

use std::io::Read as _;
use std::path::{Component, Path, PathBuf};

use super::failure::absent;

/// How many links the judgment follows on one way: as many as the system
/// that the crate is built for follows on one path.
#[cfg(target_os = "macos")]
const LINKS: usize = 32;

/// How many links the judgment follows on one way: as many as the system
/// that the crate is built for follows on one path.
#[cfg(not(target_os = "macos"))]
const LINKS: usize = 40;

/// Is what the system says a folder is: the device that holds it, and
/// its number there.
#[cfg(unix)]
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) struct Is {
    /// The device that holds the folder.
    device: u64,
    /// The folder's number on that device.
    number: u64,
}

#[cfg(unix)]
impl Is {
    /// Returns what a folder is that the device `device` holds under the
    /// number `number`.
    pub(super) const fn of(device: u64, number: u64) -> Self {
        Self { device, number }
    }
}

/// Is what the system says a folder is: the text that it resolves the
/// folder's path to, every link resolved.
#[cfg(not(unix))]
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) struct Is(PathBuf);

/// Returns what the system says the folder at `folder` is, whatever link
/// or spelling leads to it. Nothing is opened: the asker need only reach
/// the folder.
#[cfg(unix)]
fn what_is(folder: &Path) -> std::io::Result<Is> {
    use std::os::unix::fs::MetadataExt as _;

    let told = std::fs::metadata(folder)?;
    Ok(Is::of(told.dev(), told.ino()))
}

/// Returns what the system says the folder at `folder` is.
#[cfg(not(unix))]
fn what_is(folder: &Path) -> std::io::Result<Is> {
    std::fs::canonicalize(folder).map(Is)
}

/// Returns whether the two places are one folder: spelled alike, or one
/// by what the system says each is. Two places of which the system will
/// not say what they are, are one only where they are spelled alike.
pub(super) fn one_folder(one: &Path, other: &Path) -> bool {
    one == other || what_is(one).is_ok_and(|one| what_is(other).is_ok_and(|other| one == other))
}

/// Says where a path of the repository's own leads.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Stood {
    /// Nowhere: nothing stands there, or a part of the path is no folder.
    Nowhere,
    /// To what stands, by a way that does not lie in the repository.
    Outside,
    /// To what stands, by a way that lies in the repository.
    Inside,
}

/// Says where a way stands, at one of its steps.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Way {
    /// Outside the repository, or not yet at a folder of it.
    Outside,
    /// Inside the repository: so many folders beneath the folder of the
    /// repository's that the way passed last.
    Inside(usize),
}

/// Is where a way ended, and whether a folder stands there.
#[derive(Clone, Copy, Debug)]
struct Ended {
    /// Where the way stands at its end.
    way: Way,
    /// Whether what stands there is a folder.
    folder: bool,
}

/// Returns where `path` leads: nowhere, or by a way that lies in the
/// repository whose folders are `repository`, its working tree's top and
/// the folder that it shares, or by one that does not.
///
/// # Errors
///
/// The system's own, where it will not say what stands on the way or
/// what a folder of `repository` is, as where a folder may not be
/// entered, or links outside the repository lead in a circle; and this
/// function's own, where the way passes more links inside the repository
/// than the system follows. Who may enter then decides between an answer
/// and a refusal, and never between two answers.
pub(super) fn stood(path: &Path, repository: &[&Path]) -> std::io::Result<Stood> {
    let own = repository
        .iter()
        .map(|folder| what_is(folder))
        .collect::<std::io::Result<Vec<Is>>>()?;
    let ended = gone(Path::new(""), Way::Outside, path, &own, &mut 0)?;
    Ok(match ended.map(|ended| ended.way) {
        None => Stood::Nowhere,
        Some(Way::Outside) => Stood::Outside,
        Some(Way::Inside(_)) => Stood::Inside,
    })
}

/// Returns where the way `along` ends, taken part by part from the folder
/// `from`, at which the way stands as `way` says, among the repository's
/// folders `own`; and nothing where nothing stands at its end. A way from
/// the system's root starts outside, and `links` counts the links that
/// the judgment has followed.
///
/// Inside the repository a `..` is one step up, which leaves the
/// repository from its own folder, and a name is asked as itself
/// ([`named`]); outside, each part is asked of the system ([`met`]).
fn gone(
    from: &Path,
    mut way: Way,
    along: &Path,
    own: &[Is],
    links: &mut usize,
) -> std::io::Result<Option<Ended>> {
    let mut at = from.to_path_buf();
    let mut folder = true;
    for part in along.components() {
        let next = match part {
            Component::CurDir => continue,
            Component::Prefix(prefix) => {
                at = PathBuf::from(prefix.as_os_str());
                way = Way::Outside;
                continue;
            }
            Component::RootDir => {
                way = Way::Outside;
                at.join(part)
            }
            Component::ParentDir | Component::Normal(_) => at.join(part),
        };
        if !folder {
            return Ok(None);
        }
        let up = matches!(part, Component::ParentDir);
        let ended = match way {
            Way::Inside(beneath) if up && beneath > 0 => Some(Ended {
                way: Way::Inside(beneath - 1),
                folder,
            }),
            Way::Inside(beneath) if !up => named(&at, &next, beneath, own, links)?,
            Way::Inside(_) | Way::Outside => met(&next, own)?,
        };
        let Some(ended) = ended else {
            return Ok(None);
        };
        (way, folder, at) = (ended.way, ended.folder, next);
    }
    Ok((folder || !written_as_a_folder(along)).then_some(Ended { way, folder }))
}

/// Returns where a way ends that takes the name at `next`, in the folder
/// `at`, which stands `beneath` folders beneath a folder of the
/// repository's: one folder further down, where a folder or a file stands
/// there; where its target ends, from the folder that holds it, where a
/// link does, which is counted in `links`; and nothing where nothing
/// stands there. The name is asked as itself, and no link is followed
/// unseen.
fn named(
    at: &Path,
    next: &Path,
    beneath: usize,
    own: &[Is],
    links: &mut usize,
) -> std::io::Result<Option<Ended>> {
    let Some(told) = asked(std::fs::symlink_metadata(next))? else {
        return Ok(None);
    };
    if !told.is_symlink() {
        return Ok(Some(Ended {
            way: Way::Inside(beneath + 1),
            folder: told.is_dir(),
        }));
    }
    *links += 1;
    if *links > LINKS {
        return Err(std::io::Error::other(format!(
            "the way to it passes more than {LINKS} links, and the system follows no more on one path"
        )));
    }
    gone(
        at,
        Way::Inside(beneath),
        &std::fs::read_link(next)?,
        own,
        links,
    )
}

/// Returns where a way ends that takes, outside the repository, the part
/// at `next`: the system is asked, and follows what links it meets; the
/// way comes inside where a folder stands there that is one of `own`,
/// the repository's, and stays outside otherwise. Nothing where nothing
/// stands there.
fn met(next: &Path, own: &[Is]) -> std::io::Result<Option<Ended>> {
    let Some(told) = asked(std::fs::metadata(next))? else {
        return Ok(None);
    };
    let folder = told.is_dir();
    let way = if folder && own.contains(&what_is(next)?) {
        Way::Inside(0)
    } else {
        Way::Outside
    };
    Ok(Some(Ended { way, folder }))
}

/// Returns what the system told of a place, or nothing where it says that
/// nothing stands there.
fn asked(told: std::io::Result<std::fs::Metadata>) -> std::io::Result<Option<std::fs::Metadata>> {
    match told {
        Ok(told) => Ok(Some(told)),
        Err(error) if absent(&error) => Ok(None),
        Err(error) => Err(error),
    }
}

/// Returns whether `path` is written as a folder's is: with a separator
/// at its end, or a `.` after one, which only a folder answers to.
fn written_as_a_folder(path: &Path) -> bool {
    let written = path.as_os_str().as_encoded_bytes();
    let before_a_dot = written.strip_suffix(b".").unwrap_or(written);
    before_a_dot
        .last()
        .is_some_and(|last| std::path::is_separator(char::from(*last)))
}

/// Returns the bytes of the file at `path`, where the way to it lies in
/// the repository whose folders are `repository`; and nothing where it
/// leads nowhere, or by a way that does not.
///
/// # Errors
///
/// As [`stood`]; and the system's own, where what stands inside the
/// repository cannot be opened or read, a folder among it, which is no
/// file of rules.
pub(super) fn read(path: &Path, repository: &[&Path]) -> std::io::Result<Option<Vec<u8>>> {
    match stood(path, repository)? {
        Stood::Nowhere | Stood::Outside => return Ok(None),
        Stood::Inside => {}
    }
    let mut bytes = Vec::new();
    std::fs::File::open(path)?.read_to_end(&mut bytes)?;
    Ok(Some(bytes))
}
