//! Amounts are whole units, 100,000,000 per SMOL. Never floating point: above about
//! 90 million SMOL a floating-point number loses units.

use crate::Result;

pub const COIN: u64 = 100_000_000;

/// Reads "12", "12.5" or "0.00000001" as units.
pub fn parse(text: &str) -> Result<u64> {
    let text = text.trim();
    let bad = || format!("not an amount: {text:?}");
    let (whole, fraction) = text.split_once('.').unwrap_or((text, ""));
    let digits = |s: &str| s.bytes().all(|b| b.is_ascii_digit());
    if whole.is_empty() || fraction.len() > 8 || !digits(whole) || !digits(fraction) {
        return Err(bad());
    }
    let whole: u64 = whole.parse().map_err(|_| bad())?;
    let fraction: u64 = format!("{fraction:0<8}").parse().map_err(|_| bad())?;
    whole
        .checked_mul(COIN)
        .and_then(|w| w.checked_add(fraction))
        .ok_or_else(bad)
}

/// Same, with an optional minus sign (the node reports payments as negative).
pub fn parse_signed(text: &str) -> Result<i64> {
    let (sign, digits) = match text.strip_prefix('-') {
        Some(rest) => (-1, rest),
        None => (1, text),
    };
    let units = i64::try_from(parse(digits)?).map_err(|_| format!("amount too large: {text}"))?;
    Ok(sign * units)
}

pub fn format(units: u64) -> String {
    let (whole, fraction) = (units / COIN, units % COIN);
    if fraction == 0 {
        return whole.to_string();
    }
    format!("{whole}.{}", format!("{fraction:08}").trim_end_matches('0'))
}

pub fn format_signed(units: i64) -> String {
    let sign = if units < 0 { '-' } else { '+' };
    format!("{sign}{}", format(units.unsigned_abs()))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn reads_and_writes_exactly() {
        assert_eq!(parse("1").unwrap(), COIN);
        assert_eq!(parse("0.00000001").unwrap(), 1);
        assert_eq!(parse("8000000000").unwrap(), 800_000_000_000_000_000);
        assert_eq!(
            parse("7999999999.99999999").unwrap(),
            799_999_999_999_999_999
        );
        assert_eq!(format(799_999_999_999_999_999), "7999999999.99999999");
        assert_eq!(format(150_000_000), "1.5");
        assert_eq!(parse_signed("-0.00001000").unwrap(), -1000);
        for bad in ["", ".5", "1.123456789", "1,5", "-1", "1e8", " 1 2"] {
            assert!(parse(bad).is_err(), "{bad}");
        }
    }
}
