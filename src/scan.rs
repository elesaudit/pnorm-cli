//! Buffered, line oriented driver shared by standard input and file input.

use std::io::{self, BufRead, Write};

use crate::normalize::normalize;

/// Aggregate counters returned to `main` so the exit code can reflect them.
#[derive(Debug, Default, Clone, Copy, PartialEq, Eq)]
pub struct Report {
    pub lines: usize,
    pub escaped: usize,
    pub rejected: usize,
}

impl Report {
    /// A report is clean when no line escaped its starting point and no line
    /// was rejected outright.
    pub fn clean(&self) -> bool {
        self.escaped == 0 && self.rejected == 0
    }

    /// Fold another report into this one.
    pub fn merge(&mut self, other: Report) {
        self.lines += other.lines;
        self.escaped += other.escaped;
        self.rejected += other.rejected;
    }
}

/// Read `reader` line by line, writing one normalised path per line.
///
/// Blank lines are skipped without counting. `quiet` keeps the counters but
/// suppresses the output, which is what the exit-code-only mode needs.
pub fn scan<R: BufRead, W: Write>(mut reader: R, writer: &mut W, quiet: bool) -> io::Result<Report> {
    let mut report = Report::default();
    let mut line = String::new();

    loop {
        line.clear();
        if reader.read_line(&mut line)? == 0 {
            break;
        }
        let raw = line.trim_end_matches(|c| c == '\n' || c == '\r');
        if raw.is_empty() {
            continue;
        }
        report.lines += 1;
        match normalize(raw) {
            Ok(result) => {
                if result.escaped {
                    report.escaped += 1;
                }
                if !quiet {
                    writeln!(writer, "{}", result.text)?;
                }
            }
            Err(error) => {
                report.rejected += 1;
                if !quiet {
                    writeln!(writer, "! {}: {}", raw, error)?;
                }
            }
        }
    }

    Ok(report)
}
