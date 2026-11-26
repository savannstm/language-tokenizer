#![cfg(feature = "serde")]

use language_tokenizer::{Algorithm, MatchResult};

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
fn unknown_algorithm_number_is_rejected() {
    assert_eq!(serde_json::from_str::<Algorithm>("-1").unwrap(), Algorithm::None);
    assert!(serde_json::from_str::<Algorithm>("99").is_err());
}
