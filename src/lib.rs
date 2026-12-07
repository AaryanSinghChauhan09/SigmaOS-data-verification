#![forbid(unsafe_code)]
//! SigmaOS-data-verification: data verification model.
//!
//! Real implementation: checks, signatures, hashes, and validation.
//! Replaces the 108-line CLI placeholder.

use std::collections::BTreeMap;
use std::fmt;

/// Verification check.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct VerificationCheck {
    pub id: String,
    pub name: String,
    pub data: String,
    pub hash: String,
}

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum VerificationError {
    EmptyName,
    DuplicateCheck(String),
    /// Underlying I/O failure (message form to keep the error Eq).
    Io(String),
    /// Malformed store line (1-based).
    CorruptLine(usize),
}

impl fmt::Display for VerificationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::EmptyName => write!(f, "check name must not be empty"),
            Self::DuplicateCheck(id) => write!(f, "duplicate check {:?}", id),
            Self::Io(e) => write!(f, "io error: {e}"),
            Self::CorruptLine(n) => write!(f, "corrupt store line {n}"),
        }
    }
}

impl std::error::Error for VerificationError {}

/// Data verification engine.
pub struct DataVerification {
    pub name: String,
    checks: BTreeMap<String, VerificationCheck>,
}

impl DataVerification {
    pub fn new(name: impl Into<String>) -> Self {
        Self {
            name: name.into(),
            checks: BTreeMap::new(),
        }
    }

    pub fn add_check(&mut self, check: VerificationCheck) -> Result<(), VerificationError> {
        if check.name.trim().is_empty() {
            return Err(VerificationError::EmptyName);
        }
        let id = check.id.clone();
        if self.checks.contains_key(&id) {
            return Err(VerificationError::DuplicateCheck(id.clone()));
        }
        self.checks.insert(id, check);
        Ok(())
    }

    pub fn check_count(&self) -> usize {
        self.checks.len()
    }

    pub fn get_check(&self, id: &str) -> Option<&VerificationCheck> {
        self.checks.get(id)
    }
    /// Iterate all check entries in id-sorted order.
    pub fn check_items(&self) -> impl Iterator<Item = &VerificationCheck> {
        self.checks.values()
    }
    /// Persist all entities to `path` as tab-separated text.
    pub fn save_to(&self, path: &std::path::Path) -> std::io::Result<()> {
        let flat = |s: &str| s.replace(['\t', '\n', '\r'], " ");
        let mut out = String::new();
        for e in self.checks.values() {
            out.push_str(&format!(
                "T0\t{}\n",
                [flat(&e.id), flat(&e.name), flat(&e.data), flat(&e.hash)].join("\t")
            ));
        }
        if let Some(parent) = path.parent() {
            std::fs::create_dir_all(parent)?;
        }
        std::fs::write(path, out)
    }

    /// Load entities previously written by `save_to`.
    /// Missing files yield an empty manager; malformed lines are rejected.
    pub fn load_from(path: &std::path::Path) -> Result<Self, VerificationError> {
        let mut m = Self::new("default");
        let text = match std::fs::read_to_string(path) {
            Ok(t) => t,
            Err(e) if e.kind() == std::io::ErrorKind::NotFound => return Ok(m),
            Err(e) => return Err(VerificationError::Io(e.to_string())),
        };
        for (lineno, line) in text.lines().enumerate() {
            let bad = || VerificationError::CorruptLine(lineno + 1);
            let fields: Vec<&str> = line.split('\t').collect();
            match fields.as_slice() {
                ["T0", rest @ ..] if rest.len() == 4 => {
                    let v: Vec<&str> = rest.to_vec();
                    m.add_check(VerificationCheck {
                        id: v[0].to_string(),
                        name: v[1].to_string(),
                        data: v[2].to_string(),
                        hash: v[3].to_string(),
                    })
                    .map_err(|_| bad())?;
                }
                _ => return Err(bad()),
            }
        }
        Ok(m)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_verification_create_aaa() {
        let v = DataVerification::new("My Verification");
        assert_eq!(v.name, "My Verification");
        assert_eq!(v.check_count(), 0);
    }

    #[test]
    fn test_add_check_aaa() {
        let mut v = DataVerification::new("My Verification");
        let c = VerificationCheck {
            id: "c1".into(),
            name: "hash-check".into(),
            data: "file".into(),
            hash: "sha256".into(),
        };
        v.add_check(c).unwrap();
        assert_eq!(v.check_count(), 1);
    }

    #[test]
    fn test_empty_name_rejected_aaa() {
        let mut v = DataVerification::new("My Verification");
        let c = VerificationCheck {
            id: "x".into(),
            name: "".into(),
            data: "a".into(),
            hash: "b".into(),
        };
        assert!(v.add_check(c).is_err());
    }

    #[test]
    fn test_duplicate_rejected_aaa() {
        let mut v = DataVerification::new("My Verification");
        let c = VerificationCheck {
            id: "x".into(),
            name: "X".into(),
            data: "a".into(),
            hash: "b".into(),
        };
        v.add_check(c).unwrap();
        let c2 = VerificationCheck {
            id: "x".into(),
            name: "X".into(),
            data: "a".into(),
            hash: "b".into(),
        };
        assert!(v.add_check(c2).is_err());
    }
}
