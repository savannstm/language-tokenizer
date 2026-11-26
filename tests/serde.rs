#![cfg(feature = "serde")]

use language_tokenizer::{Algorithm, Error, MatchMode, MatchResult};

#[test]
fn match_results_round_trip_in_text_and_binary_formats() {
    let results = vec![
        MatchResult::Exact { offset: 1, len: 2 },
        MatchResult::Fuzzy {
            offset: 3,
            len: 4,
            score: 0.5,
        },
    ];

    let json = serde_json::to_string(&results).unwrap();
    assert_eq!(json, "[[1,2],[3,4,0.5]]");
    assert_eq!(serde_json::from_str::<Vec<MatchResult>>(&json).unwrap(), results);

    let binary = postcard::to_allocvec(&results).unwrap();
    assert_eq!(postcard::from_bytes::<Vec<MatchResult>>(&binary).unwrap(), results);
}

#[test]
fn match_modes_and_errors_round_trip_in_text_and_binary_formats() {
    let modes = vec![
        MatchMode::Exact,
        MatchMode::Fuzzy { threshold: 0.75 },
        MatchMode::Both { threshold: 0.85 },
    ];

    let json = serde_json::to_string(&modes).unwrap();
    assert_eq!(json, "[[0,0.0],[1,0.75],[2,0.85]]");

    for decoded in [
        serde_json::from_str::<Vec<MatchMode>>(&json).unwrap(),
        postcard::from_bytes(&postcard::to_allocvec(&modes).unwrap()).unwrap(),
    ] {
        assert!(matches!(decoded[0], MatchMode::Exact));
        assert!(matches!(decoded[1], MatchMode::Fuzzy { threshold } if (threshold - 0.75).abs() < f64::EPSILON));
        assert!(matches!(decoded[2], MatchMode::Both { threshold } if (threshold - 0.85).abs() < f64::EPSILON));
    }

    assert!(serde_json::from_str::<MatchMode>("[3,0.5]").is_err());

    let err = Error::NoDictionary(Algorithm::Japanese, "missing".into());
    let round_tripped: Error = postcard::from_bytes(&postcard::to_allocvec(&err).unwrap()).unwrap();
    assert_eq!(round_tripped.to_string(), err.to_string());
}

#[test]
fn unknown_algorithm_number_is_rejected() {
    assert_eq!(serde_json::from_str::<Algorithm>("-1").unwrap(), Algorithm::None);
    assert_eq!(serde_json::from_str::<Algorithm>("39").unwrap(), Algorithm::Khmer);
    assert!(serde_json::from_str::<Algorithm>("-2").is_err());
    assert!(serde_json::from_str::<Algorithm>("40").is_err());
    assert!(serde_json::from_str::<Algorithm>("99").is_err());
}
