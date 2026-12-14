//! Decode one printed quantity without consulting a source ledger.
use anyhow::{Context, Result, ensure};
#[derive(Debug, PartialEq)]
pub struct Reading {
    pub printed: Option<i64>,
    pub factor: i64,
    pub messages: Option<i64>,
    pub status: &'static str,
}
pub fn parse(s: &str) -> Result<Reading> {
    if s == "..." {
        return Ok(Reading {
            printed: None,
            factor: 1000,
            messages: None,
            status: "unavailable",
        });
    }
    let digits = s.trim_start_matches('*').trim_end_matches('M');
    ensure!(
        digits.bytes().all(|b| b.is_ascii_digit()) && !digits.is_empty(),
        "invalid digits"
    );
    ensure!(
        !s.starts_with("**") && !s.ends_with("MM"),
        "repeated marker"
    );
    let factor = if s.ends_with('M') { 1_000_000 } else { 1000 };
    let value = digits.parse::<i64>()?;
    let total = value.checked_mul(factor).context("unit overflow")?;
    Ok(Reading {
        printed: Some(value),
        factor,
        messages: Some(total),
        status: if s.starts_with('*') {
            "provisional_or_estimated"
        } else {
            "reported"
        },
    })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn unit_safety() {
        assert_eq!(parse("154M").unwrap().messages, Some(154_000_000));
        assert_eq!(parse("*998").unwrap().status, "provisional_or_estimated");
    }
    #[test]
    fn missing_is_not_zero() {
        assert_eq!(parse("...").unwrap().messages, None);
        assert_eq!(parse("0").unwrap().messages, Some(0));
    }
    #[test]
    fn reject_garbage() {
        for x in [
            "-1",
            "12.3",
            "..",
            "O1",
            "10MM",
            "**7",
            "99999999999999999M",
        ] {
            assert!(parse(x).is_err())
        }
    }
}
