//! Values as shown in the window: decibels are written by one function rather than a `format!` at each
//! site, otherwise rounding and sign drift apart. The minus is a real one (U+2212), above zero there
//! is a "+", anything that rounds to zero has no sign, and silence is "−∞ dB".

/// A real minus: a hyphen reads worse in numbers and has a different width.
const MINUS: &str = "\u{2212}";

/// "−6.0 dB", "+1.5 dB", "0.0 dB", "−∞ dB": tenths.
pub fn db(db: f32) -> String {
    signed(db, 1)
}

/// "−12 dB", "+3 dB", "0 dB", "−∞ dB": whole numbers (input meter, listening steps).
pub fn db_whole(db: f32) -> String {
    signed(db, 0)
}

fn signed(db: f32, places: usize) -> String {
    if db.is_nan() || db == f32::NEG_INFINITY {
        return format!("{MINUS}∞ dB");
    }
    if db == f32::INFINITY {
        return "+∞ dB".to_owned();
    }
    // What rounds to zero is written without a sign: "−0.0" would read as quieter than zero.
    let shown = format!("{:.places$}", db.abs());
    let zero = shown.chars().all(|c| c == '0' || c == '.');
    let sign = if zero {
        ""
    } else if db < 0.0 {
        MINUS
    } else {
        "+"
    };
    format!("{sign}{shown} dB")
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Labels: silence, zero without a sign (also what rounds to zero), minus U+2212, plus above zero,
    /// rounding to tenths and to whole numbers.
    #[test]
    fn decibels_are_written_one_way() {
        assert_eq!(db(f32::NEG_INFINITY), "−∞ dB");
        assert_eq!(db(f32::INFINITY), "+∞ dB");
        assert_eq!(db(f32::NAN), "−∞ dB");
        assert_eq!(db(0.0), "0.0 dB");
        assert_eq!(db(-0.04), "0.0 dB");
        assert_eq!(db(0.04), "0.0 dB");
        assert_eq!(db(-6.0206), "−6.0 dB");
        assert_eq!(db(1.46), "+1.5 dB");
        assert_eq!(db_whole(-12.4), "−12 dB");
        assert_eq!(db_whole(-0.4), "0 dB");
        assert_eq!(db_whole(3.0), "+3 dB");
        assert_eq!(db_whole(f32::NEG_INFINITY), "−∞ dB");
        assert!(!db(-3.0).contains('-'), "the minus is not a hyphen");
    }
}
