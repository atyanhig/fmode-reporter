//! Symbolic permission expressions such as `u+x` or `go-w`.

use crate::mode::{ModeError, PERM_MASK};

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Op {
    Add,
    Remove,
    Set,
}

/// Applies a comma separated symbolic expression to a base mode.
pub fn apply(base: u32, expr: &str) -> Result<u32, ModeError> {
    let mut mode = base & PERM_MASK;
    for clause in expr.split(',') {
        let clause = clause.trim();
        if clause.is_empty() {
            return Err(ModeError::BadSymbolic(expr.to_string()));
        }
        mode = apply_clause(mode, clause).map_err(|()| ModeError::BadSymbolic(clause.to_string()))?;
    }
    Ok(mode & PERM_MASK)
}

fn apply_clause(mode: u32, clause: &str) -> Result<u32, ()> {
    let bytes = clause.as_bytes();
    let mut index = 0usize;
    let mut who_mask = 0u32;
    while index < bytes.len() {
        let mask = match bytes[index] {
            b'u' => 0o700,
            b'g' => 0o070,
            b'o' => 0o007,
            b'a' => 0o777,
            _ => break,
        };
        who_mask |= mask;
        index += 1;
    }
    if who_mask == 0 {
        who_mask = 0o777;
    }
    if index >= bytes.len() {
        return Err(());
    }
    let op = match bytes[index] {
        b'+' => Op::Add,
        b'-' => Op::Remove,
        b'=' => Op::Set,
        _ => return Err(()),
    };
    index += 1;
    let mut bits = 0u32;
    while index < bytes.len() {
        bits |= match bytes[index] {
            b'r' => 0o444,
            b'w' => 0o222,
            b'x' => 0o111,
            _ => return Err(()),
        };
        index += 1;
    }
    let bits = bits & who_mask;
    Ok(match op {
        Op::Add => mode | bits,
        Op::Remove => mode & !bits,
        Op::Set => (mode & !who_mask) | bits,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn adds_execute_for_user() {
        assert_eq!(apply(0o644, "u+x"), Ok(0o744));
    }

    #[test]
    fn removes_group_and_other_write() {
        assert_eq!(apply(0o666, "go-w"), Ok(0o644));
    }

    #[test]
    fn assigns_with_equals() {
        assert_eq!(apply(0o777, "u=rw,go=r"), Ok(0o644));
        assert_eq!(apply(0o777, "a="), Ok(0o000));
    }

    #[test]
    fn defaults_to_all_when_who_is_omitted() {
        assert_eq!(apply(0o600, "+r"), Ok(0o644));
    }

    #[test]
    fn rejects_unknown_letters() {
        assert!(apply(0o644, "u+z").is_err());
        assert!(apply(0o644, "u").is_err());
        assert!(apply(0o644, "").is_err());
    }
}
