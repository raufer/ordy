// SPDX-License-Identifier: MIT OR Apache-2.0
//! How many threads read a codebase's files at once.

use std::ffi::OsStr;
use std::num::NonZeroUsize;

/// Holds how many threads read a codebase's files at once: one at least.
///
/// The number changes how soon an answer comes, and never the answer:
/// each file's facts are kept at its place, whichever thread read it.
#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub struct Threads(NonZeroUsize);

impl Default for Threads {
    /// Returns one thread.
    fn default() -> Self {
        Self::ONE
    }
}

impl Threads {
    /// One thread, which reads each file in turn.
    pub const ONE: Self = Self(NonZeroUsize::MIN);

    /// Returns `count` threads.
    #[must_use]
    pub const fn new(count: NonZeroUsize) -> Self {
        Self(count)
    }

    /// Returns the threads that a run reads with on a machine that runs
    /// `available` threads at once, where it is known, and where `asked`
    /// is the value of the setting that lowers them, as the process gives
    /// it, where it is set.
    ///
    /// They are as many as `available`, or one where it is not known; and
    /// as many as `asked` where that is fewer: a whole number from 1,
    /// written in digits alone. Any other value of `asked` is not taken,
    /// and the machine's number stands, since the number of threads changes
    /// no answer.
    ///
    /// # Examples
    ///
    /// ```
    /// use std::ffi::OsStr;
    /// use std::num::NonZeroUsize;
    ///
    /// use ordy_run::Threads;
    ///
    /// let eight = NonZeroUsize::new(8);
    /// assert_eq!(Threads::of(eight, Some(OsStr::new("2"))).get(), 2);
    /// assert_eq!(Threads::of(eight, Some(OsStr::new("64"))).get(), 8);
    /// assert_eq!(Threads::of(eight, Some(OsStr::new("0"))).get(), 8);
    /// assert_eq!(Threads::of(None, None).get(), 1);
    /// ```
    #[must_use]
    pub fn of(available: Option<NonZeroUsize>, asked: Option<&OsStr>) -> Self {
        let available = available.unwrap_or(NonZeroUsize::MIN);
        let asked = asked
            .and_then(OsStr::to_str)
            .filter(|text| !text.is_empty() && text.bytes().all(|byte| byte.is_ascii_digit()))
            .and_then(|text| text.parse::<NonZeroUsize>().ok());
        Self(asked.map_or(available, |asked| asked.min(available)))
    }

    /// Returns how many threads these are.
    #[must_use]
    pub const fn get(self) -> usize {
        self.0.get()
    }
}
