//! Reading the fields of an entry's parameters. These take any JSON, as a script may send it, and
//! never panic: a wrong value gives the reason to show next to its field.

use serde_json::Value;

/// A plain number with no unit, as a slope 1:N.
pub fn number(p: &Value, field: &str) -> Result<Option<f64>, &'static str> {
    match p.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_f64().map(Some).ok_or("expected a number"),
    }
}

/// A length in millimetres.
pub fn length(p: &Value, field: &str) -> Result<Option<f64>, &'static str> {
    match p.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v.as_f64().map(Some).ok_or("expected a number of millimetres"),
    }
}

/// A whole number; a script may send 2.0 for 2.
pub fn count(p: &Value, field: &str) -> Result<Option<u32>, &'static str> {
    match p.get(field) {
        None | Some(Value::Null) => Ok(None),
        Some(v) => v
            .as_u64()
            .or_else(|| v.as_f64().filter(|f| *f >= 0.0 && f.fract() == 0.0 && *f <= f64::from(u32::MAX)).map(|f| f as u64))
            .and_then(|k| u32::try_from(k).ok())
            .map(Some)
            .ok_or("expected a whole number"),
    }
}

/// A switch; `default` when the field is missing or empty.
pub fn flag(p: &Value, field: &str, default: bool) -> Result<bool, &'static str> {
    match p.get(field) {
        None | Some(Value::Null) => Ok(default),
        Some(v) => v.as_bool().ok_or("expected true or false"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;

    #[test]
    fn a_missing_or_empty_field_is_none() {
        let p = json!({ "slope": null });
        assert_eq!(number(&p, "slope"), Ok(None));
        assert_eq!(number(&p, "other"), Ok(None));
        assert_eq!(length(&p, "slope"), Ok(None));
        assert_eq!(count(&p, "slope"), Ok(None));
        assert_eq!(flag(&p, "slope", true), Ok(true));
        assert_eq!(flag(&p, "other", false), Ok(false));
    }

    #[test]
    fn a_slope_takes_decimals_and_says_it_has_no_unit() {
        let p = json!({ "slope": 4.705, "whole": 6, "text": "1:6" });
        assert_eq!(number(&p, "slope"), Ok(Some(4.705)));
        assert_eq!(number(&p, "whole"), Ok(Some(6.0)));
        assert_eq!(number(&p, "text"), Err("expected a number"));
    }

    #[test]
    fn a_length_is_a_number_of_millimetres() {
        let p = json!({ "pin": 9.5, "lap": "5 mm", "list": [5] });
        assert_eq!(length(&p, "pin"), Ok(Some(9.5)));
        assert_eq!(length(&p, "lap"), Err("expected a number of millimetres"));
        assert_eq!(length(&p, "list"), Err("expected a number of millimetres"));
    }

    #[test]
    fn a_count_is_whole_and_fits_in_u32() {
        let p = json!({ "a": 2, "b": 2.0, "c": 2.5, "d": -1, "e": -1.0, "f": 5e9, "g": 1e300, "h": "2", "i": true });
        assert_eq!(count(&p, "a"), Ok(Some(2)));
        assert_eq!(count(&p, "b"), Ok(Some(2)));
        for field in ["c", "d", "e", "f", "g", "h", "i"] {
            assert_eq!(count(&p, field), Err("expected a whole number"), "{field}");
        }
    }

    #[test]
    fn a_flag_is_true_or_false() {
        let p = json!({ "on": true, "off": false, "one": 1, "yes": "true" });
        assert_eq!(flag(&p, "on", false), Ok(true));
        assert_eq!(flag(&p, "off", true), Ok(false));
        assert_eq!(flag(&p, "one", false), Err("expected true or false"));
        assert_eq!(flag(&p, "yes", false), Err("expected true or false"));
    }
}
