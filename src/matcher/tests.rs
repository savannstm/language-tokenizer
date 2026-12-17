use super::lowercase;
use crate::types::Algorithm;

#[test]
fn armenian_ech_before_yiwn_lowercases_to_ev() {
    assert_eq!(lowercase("Եւ", Algorithm::Armenian), "եվ");
    assert_eq!(lowercase("ե", Algorithm::Armenian), "ե");
    assert_eq!(lowercase("և", Algorithm::Armenian), "եվ");
}
