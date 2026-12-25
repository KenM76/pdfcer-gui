//! PASS, FAIL, SKIPPED — and why the third one has to exist.
//!
//! Design and rationale: `docs/modules/ui-verify-core/report.md`.

use std::path::PathBuf;

/// One check's verdict.
#[derive(Clone, Debug, PartialEq, Eq)]
pub enum Outcome {
    /// It ran and the assertion held.
    Pass,
    /// It ran and the assertion did not hold. The string is the reason, in a
    /// form a reader can act on.
    Fail(String),
    /// A precondition was absent. The string names the missing thing.
    Skip(String),
}

impl Outcome {
    /// Four characters, for a column.
    #[must_use]
    pub fn tag(&self) -> &'static str {
        match self {
            Self::Pass => "PASS",
            Self::Fail(_) => "FAIL",
            Self::Skip(_) => "SKIP",
        }
    }

    /// The reason, if there is one.
    #[must_use]
    pub fn reason(&self) -> Option<&str> {
        match self {
            Self::Pass => None,
            Self::Fail(r) | Self::Skip(r) => Some(r),
        }
    }
}

/// What one check produced.
#[derive(Clone, Debug)]
pub struct CheckReport {
    /// The check's name, as `--check` accepts it.
    pub name: &'static str,
    /// Which defect it detects, in one line.
    pub defect: &'static str,
    /// The verdict.
    pub outcome: Outcome,
    /// Observations made along the way, in order.
    ///
    /// Printed for every outcome, not only failures. On a PASS these are what
    /// show the check actually did something — a pass with no notes is a pass
    /// that should be read sceptically, which is the whole thesis of this
    /// crate applied to itself.
    pub notes: Vec<String>,
    /// Files written: screenshots, trace captures.
    pub artifacts: Vec<PathBuf>,
}

impl CheckReport {
    /// A report in progress.
    #[must_use]
    pub fn new(name: &'static str, defect: &'static str) -> Self {
        Self {
            name,
            defect,
            outcome: Outcome::Skip("the check did not reach a verdict".to_owned()),
            notes: Vec::new(),
            artifacts: Vec::new(),
        }
    }

    /// Record an observation.
    pub fn note(&mut self, note: impl Into<String>) -> &mut Self {
        self.notes.push(note.into());
        self
    }

    /// Record a written file.
    pub fn artifact(&mut self, path: impl Into<PathBuf>) -> &mut Self {
        self.artifacts.push(path.into());
        self
    }

    /// Finish as a pass.
    #[must_use]
    pub fn pass(mut self) -> Self {
        self.outcome = Outcome::Pass;
        self
    }

    /// Finish as a failure.
    #[must_use]
    pub fn fail(mut self, reason: impl Into<String>) -> Self {
        self.outcome = Outcome::Fail(reason.into());
        self
    }

    /// Finish as a skip.
    #[must_use]
    pub fn skip(mut self, reason: impl Into<String>) -> Self {
        self.outcome = Outcome::Skip(reason.into());
        self
    }

    /// **Finish from an `Error`, letting the error decide skip or fail.**
    #[must_use]
    pub fn from_error(self, err: &crate::error::Error) -> Self {
        if err.is_fatal() {
            self.fail(err.message().to_owned())
        } else {
            self.skip(err.message().to_owned())
        }
    }

    /// **Run `drive` and finish from its verdict**: `Ok(Some(why))` fails,
    /// `Ok(None)` passes, and an `Err` decides skip or fail by itself.
    #[must_use]
    pub fn conclude(
        name: &'static str,
        defect: &'static str,
        drive: impl FnOnce(&mut Self) -> crate::error::Result<Option<String>>,
    ) -> Self {
        let mut report = Self::new(name, defect);
        match drive(&mut report) {
            Ok(Some(failure)) => report.fail(failure),
            Ok(None) => report.pass(),
            Err(why) => report.from_error(&why),
        }
    }

    /// Print the full report for one check.
    pub fn print(&self) {
        println!("[{}] {}", self.outcome.tag(), self.name);
        println!("       detects: {}", self.defect);
        for note in &self.notes {
            println!("       · {note}");
        }
        if let Some(reason) = self.outcome.reason() {
            for (i, line) in wrap(reason, 76).into_iter().enumerate() {
                if i == 0 {
                    println!("       → {line}");
                } else {
                    println!("         {line}");
                }
            }
        }
        for a in &self.artifacts {
            println!("       artifact: {}", a.display());
        }
        println!();
    }
}

/// The whole run.
#[derive(Clone, Debug, Default)]
pub struct RunReport {
    /// One entry per check, in the order they ran.
    pub checks: Vec<CheckReport>,
}

impl RunReport {
    /// Print every check and a summary.
    pub fn print(&self) {
        for c in &self.checks {
            c.print();
        }
        let passed = self.count(|o| matches!(o, Outcome::Pass));
        let failed = self.count(|o| matches!(o, Outcome::Fail(_)));
        let skipped = self.count(|o| matches!(o, Outcome::Skip(_)));

        println!("------------------------------------------------------------------------");
        println!("  {passed} passed, {failed} failed, {skipped} skipped");
        println!();
        if failed > 0 {
            println!(
                "RESULT: FAIL — a check drove the application and the assertion did not hold."
            );
        } else if passed == 0 {
            println!("RESULT: NOTHING VERIFIED — no check reached a verdict.");
            println!();
            println!("  This is NOT a pass. Every check above was unable to begin, and the");
            println!("  reasons are printed with each one. A suite that cannot run has told");
            println!("  you nothing about the application, and 'told you nothing' rendered");
            println!("  as green is the exact failure this harness exists to remove.");
        } else if skipped > 0 {
            println!("RESULT: INCOMPLETE — {passed} verified, {skipped} could not run.");
            println!();
            println!("  Read each SKIP reason and decide whether it is expected. While the");
            println!("  application is under construction, most of them will be.");
        } else {
            println!("RESULT: PASS — every check drove the application and every assertion held.");
        }
    }

    /// The process exit code.
    #[must_use]
    pub fn exit_code(&self) -> i32 {
        if self.count(|o| matches!(o, Outcome::Fail(_))) > 0 {
            return 1;
        }
        if self.count(|o| matches!(o, Outcome::Skip(_))) > 0 || self.checks.is_empty() {
            return 3;
        }
        0
    }

    fn count(&self, f: impl Fn(&Outcome) -> bool) -> usize {
        self.checks.iter().filter(|c| f(&c.outcome)).count()
    }
}

/// Wrap a reason to a width, so a long explanation stays readable in a
/// terminal instead of becoming one unbroken line.
fn wrap(text: &str, width: usize) -> Vec<String> {
    let mut out = Vec::new();
    let mut line = String::new();
    for word in text.split_whitespace() {
        if !line.is_empty() && line.len() + 1 + word.len() > width {
            out.push(std::mem::take(&mut line));
        }
        if !line.is_empty() {
            line.push(' ');
        }
        line.push_str(word);
    }
    if !line.is_empty() {
        out.push(line);
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn report(outcome: Outcome) -> CheckReport {
        let mut r = CheckReport::new("x", "y");
        r.outcome = outcome;
        r
    }

    /// The rule this whole module exists for.
    #[test]
    fn a_suite_that_only_skipped_does_not_exit_zero() {
        let run = RunReport {
            checks: vec![report(Outcome::Skip("no binary".into()))],
        };
        assert_eq!(run.exit_code(), 3);
    }

    #[test]
    fn an_empty_suite_does_not_exit_zero_either() {
        assert_eq!(RunReport::default().exit_code(), 3);
    }

    #[test]
    fn a_failure_outranks_a_skip() {
        let run = RunReport {
            checks: vec![
                report(Outcome::Skip("no binary".into())),
                report(Outcome::Fail("delete did nothing".into())),
            ],
        };
        assert_eq!(run.exit_code(), 1);
    }

    #[test]
    fn all_passing_exits_zero() {
        let run = RunReport {
            checks: vec![report(Outcome::Pass), report(Outcome::Pass)],
        };
        assert_eq!(run.exit_code(), 0);
    }

    #[test]
    fn a_mixed_pass_and_skip_run_is_incomplete_not_a_pass() {
        let run = RunReport {
            checks: vec![report(Outcome::Pass), report(Outcome::Skip("x".into()))],
        };
        assert_eq!(run.exit_code(), 3);
    }
}
