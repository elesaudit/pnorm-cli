#[path = "../src/normalize.rs"]
mod normalize;
#[path = "../src/scan.rs"]
mod scan;

use std::io::Cursor;

use normalize::{is_within, normalize, PathError};
use scan::Report;

#[test]
fn collapses_redundant_segments() {
    let out = normalize("./a/../b//c").expect("valid path");
    assert_eq!(out.text, "b/c");
    assert!(out.had_parent);
    assert!(!out.escaped);
}

#[test]
fn keeps_leading_root() {
    assert_eq!(normalize("/var//log/./x").unwrap().text, "/var/log/x");
    assert_eq!(normalize("/").unwrap().text, "/");
}

#[test]
fn flags_escapes() {
    let out = normalize("../../etc/passwd").expect("valid path");
    assert!(out.escaped);
    assert_eq!(out.text, "../../etc/passwd");
    assert!(normalize("/../etc").unwrap().escaped);
}

#[test]
fn rejects_bad_input() {
    assert_eq!(normalize(""), Err(PathError::Empty));
    assert_eq!(normalize("a\0b"), Err(PathError::NulByte));
}

#[test]
fn containment_uses_prefix_boundary() {
    assert!(is_within("/srv/app", "/srv/app/logs/x"));
    assert!(!is_within("/srv/app", "/srv/application"));
    assert!(!is_within("/srv/app", "/srv/app/../../etc"));
}

#[test]
fn scanner_counts_escaped_lines() {
    let input = Cursor::new("a/../b\n\n../etc/passwd\n");
    let mut out = Vec::new();
    let report = scan::scan(input, &mut out, false).expect("io");
    assert_eq!(report.lines, 2);
    assert_eq!(report.escaped, 1);
    assert!(!report.clean());
    assert_eq!(String::from_utf8(out).unwrap(), "b\n../etc/passwd\n");
}

#[test]
fn quiet_scanner_suppresses_output() {
    let input = Cursor::new("x/y\n");
    let mut out = Vec::new();
    let report = scan::scan(input, &mut out, true).expect("io");
    assert_eq!(
        report,
        Report {
            lines: 1,
            escaped: 0,
            rejected: 0
        }
    );
    assert!(out.is_empty());
}
