//! Lexical path normalisation.
//!
//! Nothing here touches the filesystem: the input is rewritten as a string so
//! the result can be inspected before any `open` call is attempted.

use std::fmt;

/// Reasons a path can be rejected before it is normalised.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum PathError {
    /// The input was an empty string.
    Empty,
    /// The input contained a NUL byte and cannot reach a syscall.
    NulByte,
}

impl fmt::Display for PathError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            PathError::Empty => f.write_str("empty path"),
            PathError::NulByte => f.write_str("path contains a NUL byte"),
        }
    }
}

impl std::error::Error for PathError {}

/// Result of a successful rewrite.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Normalized {
    /// The rewritten path.
    pub text: String,
    /// True when a `..` segment was seen at all.
    pub had_parent: bool,
    /// True when a `..` segment climbed above the starting point.
    pub escaped: bool,
}

/// Collapse `.`, `..` and repeated separators in `input`.
pub fn normalize(input: &str) -> Result<Normalized, PathError> {
    if input.is_empty() {
        return Err(PathError::Empty);
    }
    if input.contains('\0') {
        return Err(PathError::NulByte);
    }

    let absolute = input.starts_with('/');
    let mut segments: Vec<&str> = Vec::new();
    let mut had_parent = false;
    let mut escaped = false;

    for segment in input.split('/') {
        match segment {
            "" | "." => {}
            ".." => {
                had_parent = true;
                match segments.last() {
                    Some(last) if *last != ".." => {
                        segments.pop();
                    }
                    _ if absolute => escaped = true,
                    _ => {
                        segments.push("..");
                        escaped = true;
                    }
                }
            }
            other => segments.push(other),
        }
    }

    let body = segments.join("/");
    let text = if absolute {
        format!("/{}", body)
    } else if body.is_empty() {
        String::from(".")
    } else {
        body
    };

    Ok(Normalized {
        text,
        had_parent,
        escaped,
    })
}

/// True when `candidate` stays inside `root` after both are normalised.
pub fn is_within(root: &str, candidate: &str) -> bool {
    let root = match normalize(root) {
        Ok(value) => value.text,
        Err(_) => return false,
    };
    let candidate = match normalize(candidate) {
        Ok(value) => value,
        Err(_) => return false,
    };
    if candidate.escaped {
        return false;
    }
    let prefix = if root == "/" {
        String::from("/")
    } else {
        format!("{}/", root)
    };
    candidate.text == root || candidate.text.starts_with(&prefix)
}
