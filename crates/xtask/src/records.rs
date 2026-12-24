//! What a package's tests ran of its layer, read from llvm-cov's line records
//! in lcov's format: the C and C++ gates hold the lines and the functions to
//! the whole layer, and the Swift gates print them.

use std::collections::{BTreeMap, HashMap};
use std::fmt::{self, Write as _};

use crate::Failure;

/// How much of one kind of code the tests ran: of the lines, the functions,
/// or the branches.
#[derive(Debug, Default, PartialEq, Eq)]
pub(crate) struct Tally {
    pub(crate) ran: usize,
    pub(crate) all: usize,
    /// What did not run, each on a line of its own.
    pub(crate) unrun: String,
}

impl Tally {
    /// Counts `all` more, of which `ran` ran, and names them as `unrun` when
    /// one did not.
    pub(crate) fn add(&mut self, ran: usize, all: usize, unrun: fmt::Arguments<'_>) {
        self.ran += ran;
        self.all += all;

        if ran < all {
            // A `String` takes every write.
            write!(self.unrun, "\n  {unrun}").unwrap_or_default();
        }
    }
}

impl fmt::Display for Tally {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{} of {}", self.ran, self.all)
    }
}

/// A line of a source file.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Place<'report> {
    file: &'report str,
    line: u32,
}

impl fmt::Display for Place<'_> {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(formatter, "{}:{}", self.file, self.line)
    }
}

/// A function: the line it starts on, and its name without the source file
/// that llvm-cov writes before the name of a file's own copy.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Function<'report> {
    place: Place<'report>,
    name: &'report str,
}

/// One outcome of a condition: llvm-cov numbers the conditions of a line and
/// the outcomes of each.
#[derive(Debug, Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
struct Branch<'report> {
    place: Place<'report>,
    /// The condition and the outcome, as the record writes them.
    outcome: &'report str,
}

/// Whether the tests ran each function, line, and branch, in any of the
/// copies that the source files including a header hold.
#[derive(Debug, Default)]
pub(crate) struct Records<'report> {
    functions: BTreeMap<Function<'report>, bool>,
    lines: BTreeMap<Place<'report>, bool>,
    branches: BTreeMap<Branch<'report>, bool>,
}

impl<'report> Records<'report> {
    /// Reads `report`, llvm-cov's line records in lcov's format: for each
    /// file `SF:<path>`; `FN:<line>,<name>`, then `FNDA:<runs>,<name>`, for
    /// each copy of a function; `DA:<line>,<runs>` for each line of code;
    /// `BRDA:<line>,<condition>,<outcome>,<runs>` for each branch, with `-`
    /// for a condition that never ran; totals, which are left out; and
    /// `end_of_record`.
    ///
    /// # Errors
    ///
    /// [`Failure::CoverageRecords`] with the first record of another form,
    /// and when the records stop within a file or hold no line or no
    /// function, since a report of nothing would pass for a whole one.
    pub(crate) fn parse(report: &'report str) -> Result<Self, Failure> {
        let mut records = Self::default();
        let mut current = None;
        let mut copies = HashMap::new();

        for record in report.lines() {
            let unreadable = || Failure::CoverageRecords(format!("`{record}`"));

            if "end_of_record" == record {
                current.take().ok_or_else(unreadable)?;
                copies.clear();
                continue;
            }

            let (kind, value) = record.split_once(':').ok_or_else(unreadable)?;

            if "SF" == kind {
                if current.replace(value).is_some() {
                    return Err(unreadable());
                }

                continue;
            }

            let file = current.ok_or_else(unreadable)?;
            let fields = || value.split_once(',').ok_or_else(unreadable);

            match kind {
                "FN" => {
                    let (line, name) = fields()?;
                    let line = line.parse().map_err(|_| unreadable())?;
                    let function = Function {
                        place: Place { file, line },
                        name: name.rsplit(':').next().unwrap_or(name),
                    };

                    copies.insert(name, function);
                    records.functions.entry(function).or_default();
                }
                "FNDA" => {
                    let (runs, name) = fields()?;
                    let runs: u64 = runs.parse().map_err(|_| unreadable())?;
                    let ran = copies
                        .get(name)
                        .and_then(|function| records.functions.get_mut(function))
                        .ok_or_else(unreadable)?;

                    *ran |= 0 < runs;
                }
                "DA" => {
                    let (line, runs) = fields()?;
                    let line = line.parse().map_err(|_| unreadable())?;
                    let runs: u64 = runs.parse().map_err(|_| unreadable())?;

                    *records.lines.entry(Place { file, line }).or_default() |= 0 < runs;
                }
                "BRDA" => {
                    let (line, rest) = fields()?;
                    let line = line.parse().map_err(|_| unreadable())?;
                    let (outcome, runs) = rest.rsplit_once(',').ok_or_else(unreadable)?;
                    let runs: u64 = match runs {
                        "-" => 0,
                        _ => runs.parse().map_err(|_| unreadable())?,
                    };
                    let branch = Branch {
                        place: Place { file, line },
                        outcome,
                    };

                    *records.branches.entry(branch).or_default() |= 0 < runs;
                }
                "FNF" | "FNH" | "BRF" | "BRH" | "LF" | "LH" => {}
                _ => return Err(unreadable()),
            }
        }

        if let Some(file) = current {
            return Err(Failure::CoverageRecords(format!("{file} has no end")));
        }

        if records.functions.is_empty() || records.lines.is_empty() {
            return Err(Failure::CoverageRecords(
                "they hold no function or no line".to_owned(),
            ));
        }

        Ok(records)
    }

    /// How many functions the tests ran, where each name is a function of its
    /// own, as in Swift, whose closures and getters can start on one line.
    pub(crate) fn functions(&self) -> Tally {
        let mut tally = Tally::default();

        for (function, &ran) in &self.functions {
            let place = function.place;
            tally.add(usize::from(ran), 1, format_args!("a function at {place}"));
        }

        tally
    }

    /// How many functions the tests ran, where the functions that start on
    /// one line are one: the instantiations of a C++ template have names of
    /// their own and are copies of it.
    pub(crate) fn functions_by_line(&self) -> Tally {
        let mut copies = self.functions.iter().peekable();
        let mut tally = Tally::default();

        // The functions are in the order of their places, so copies are
        // neighbours.
        while let Some((&Function { place, name }, &ran)) = copies.next() {
            let mut ran = ran;

            while let Some((_, &copy)) = copies.next_if(|(copy, _)| place == copy.place) {
                ran |= copy;
            }

            tally.add(
                usize::from(ran),
                1,
                format_args!("the function {name} at {place}"),
            );
        }

        tally
    }

    /// How many lines of code the tests ran.
    pub(crate) fn lines(&self) -> Tally {
        let mut tally = Tally::default();

        for (place, &ran) in &self.lines {
            tally.add(usize::from(ran), 1, format_args!("the line {place}"));
        }

        tally
    }

    /// How many branches the tests took.
    pub(crate) fn branches(&self) -> Tally {
        let mut tally = Tally::default();

        for (branch, &ran) in &self.branches {
            let place = branch.place;
            tally.add(usize::from(ran), 1, format_args!("a branch at {place}"));
        }

        tally
    }
}

#[cfg(test)]
mod tests;
