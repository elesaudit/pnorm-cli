//! `pnorm` rewrites path arguments lexically and reports traversal attempts.

mod normalize;
mod scan;

use std::env;
use std::io::{self, Write};
use std::process::ExitCode;

use normalize::normalize;
use scan::Report;

const USAGE: &str = "usage: pnorm [OPTIONS] [PATH ...]\n\nRewrite PATH arguments lexically and report traversal attempts.\nWith no PATH, one path is read per line from standard input.\n\noptions:\n  -q, --quiet   keep the exit status, suppress the per-line output\n      --json    print one JSON object per path instead of plain text\n  -h, --help    show this message\n";

struct Options {
    quiet: bool,
    json: bool,
    paths: Vec<String>,
}

impl Default for Options {
    fn default() -> Self {
        Options {
            quiet: false,
            json: false,
            paths: Vec::new(),
        }
    }
}

fn parse_args(argv: Vec<String>) -> Result<Options, String> {
    let mut options = Options::default();
    let mut literal = false;

    for arg in argv {
        if literal {
            options.paths.push(arg);
            continue;
        }
        match arg.as_str() {
            "--" => literal = true,
            "-q" | "--quiet" => options.quiet = true,
            "--json" => options.json = true,
            "-" => options.paths.push(arg),
            other if other.starts_with('-') => {
                return Err(format!("unknown option: {}", other));
            }
            other => options.paths.push(other.to_string()),
        }
    }

    Ok(options)
}

fn emit<W: Write>(raw: &str, writer: &mut W, options: &Options) -> io::Result<Report> {
    let mut report = Report {
        lines: 1,
        ..Report::default()
    };

    match normalize(raw) {
        Ok(result) => {
            if result.escaped {
                report.escaped = 1;
            }
            if !options.quiet {
                if options.json {
                    let flag = if result.escaped { "true" } else { "false" };
                    writeln!(
                        writer,
                        "{{\"path\":\"{}\",\"escaped\":{}}}",
                        result.text, flag
                    )?;
                } else {
                    writeln!(writer, "{}", result.text)?;
                }
            }
        }
        Err(error) => {
            report.rejected = 1;
            if !options.quiet {
                writeln!(writer, "! {}: {}", raw, error)?;
            }
        }
    }

    Ok(report)
}

fn main() -> ExitCode {
    let argv: Vec<String> = env::args().skip(1).collect();
    if argv.iter().any(|arg| arg == "-h" || arg == "--help") {
        print!("{}", USAGE);
        return ExitCode::SUCCESS;
    }

    let options = match parse_args(argv) {
        Ok(options) => options,
        Err(message) => {
            eprintln!("pnorm: {}", message);
            eprint!("{}", USAGE);
            return ExitCode::from(2);
        }
    };

    let stdin = io::stdin();
    let stdout = io::stdout();
    let mut writer = stdout.lock();
    let mut total = Report::default();

    if options.paths.is_empty() {
        match scan::scan(stdin.lock(), &mut writer, options.quiet) {
            Ok(report) => total.merge(report),
            Err(error) => {
                eprintln!("pnorm: {}", error);
                return ExitCode::from(2);
            }
        }
    } else {
        for path in &options.paths {
            let step = if path == "-" {
                scan::scan(stdin.lock(), &mut writer, options.quiet)
            } else {
                emit(path, &mut writer, &options)
            };
            match step {
                Ok(report) => total.merge(report),
                Err(error) => {
                    eprintln!("pnorm: {}", error);
                    return ExitCode::from(2);
                }
            }
        }
    }

    if total.clean() {
        ExitCode::SUCCESS
    } else {
        ExitCode::from(1)
    }
}
