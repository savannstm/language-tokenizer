use language_tokenizer::{Algorithm, Error, MatchMode, MatchResult, Token, find_all_matches, find_match, tokenize};

#[test]
fn algorithm_names_round_trip_case_insensitively() {
    for raw in (Algorithm::None as i8..).take_while(|&raw| Algorithm::try_from(raw).is_ok()) {
        let alg = Algorithm::try_from(raw).unwrap();
        let name = alg.name();
        assert_eq!(name, format!("{alg:?}"));
        assert_eq!(alg.c_name().to_str().unwrap(), name);
        assert_eq!(Algorithm::from_name(name), Some(alg));
        assert_eq!(Algorithm::from_name(&name.to_ascii_lowercase()), Some(alg));
    }
    assert_eq!(Algorithm::from_name("unknown"), None);
}

#[test]
fn matcher_span_saturates_on_u32_overflow() {
    let overflow = [Token {
        text: "a".into(),
        start: u32::MAX,
        len: 1,
    }];
    assert_eq!(
        find_match(&overflow, &overflow, Algorithm::English, MatchMode::Exact, false),
        Some(MatchResult::Exact {
            offset: u32::MAX,
            len: 0
        })
    );
}

#[test]
fn find_all_matches_allows_overlaps() {
    let hay = [
        Token {
            text: "a".into(),
            start: 0,
            len: 1,
        },
        Token {
            text: "a".into(),
            start: 2,
            len: 1,
        },
        Token {
            text: "a".into(),
            start: 4,
            len: 1,
        },
    ];
    let ndl = &hay[..2];
    assert_eq!(
        find_all_matches(&hay, ndl, Algorithm::English, MatchMode::Exact, false),
        vec![
            MatchResult::Exact { offset: 0, len: 3 },
            MatchResult::Exact { offset: 2, len: 3 },
        ]
    );
}

#[test]
fn empty_token_fuzzy_match_needs_threshold() {
    let empty_tok = [Token {
        text: String::new(),
        start: 0,
        len: 1,
    }];
    let abc_tok = [Token {
        text: "abc".into(),
        start: 0,
        len: 3,
    }];
    assert_eq!(
        find_match(
            &empty_tok,
            &abc_tok,
            Algorithm::English,
            MatchMode::Fuzzy { threshold: 0.0 },
            false
        ),
        Some(MatchResult::Fuzzy {
            offset: 0,
            len: 1,
            score: 0.0
        })
    );
    assert!(
        find_match(
            &empty_tok,
            &abc_tok,
            Algorithm::English,
            MatchMode::Fuzzy { threshold: 0.1 },
            false
        )
        .is_none()
    );
}

#[test]
fn unavailable_backends_report_no_tokenizer() {
    assert!(matches!(
        tokenize("text", Algorithm::None, true),
        Err(Error::NoTokenizer(Algorithm::None))
    ));

    // A row is checked only when its backend is compiled out.
    let rows = [
        (Algorithm::None, "text", true),
        (
            Algorithm::English,
            "text",
            cfg!(not(any(feature = "snowball", feature = "system-snowball"))),
        ),
        (
            Algorithm::Japanese,
            "テキスト",
            cfg!(not(any(feature = "japanese-lindera", feature = "japanese-icu"))),
        ),
        (
            Algorithm::Chinese,
            "中文",
            cfg!(not(any(feature = "chinese-lindera", feature = "chinese-icu"))),
        ),
        (Algorithm::Korean, "한국어", cfg!(not(feature = "korean-lindera"))),
    ];

    for (algorithm, text, unavailable) in rows {
        if unavailable {
            assert!(matches!(
                tokenize(text, algorithm, false),
                Err(Error::NoTokenizer(alg)) if alg == algorithm
            ));
        }
    }
}

#[cfg(not(feature = "southeast-asian"))]
#[test]
fn southeast_asian_without_feature_is_no_tokenizer() {
    for (algorithm, text) in [
        (Algorithm::Thai, "ข้อความ"),
        (Algorithm::Burmese, "စာသား"),
        (Algorithm::Lao, "ຂໍ້ຄວາມ"),
        (Algorithm::Khmer, "អត្ថបទ"),
    ] {
        assert!(matches!(
            tokenize(text, algorithm, false),
            Err(Error::NoTokenizer(alg)) if alg == algorithm
        ));
    }
}

#[cfg(feature = "system-snowball")]
#[test]
fn system_snowball_stems_common_languages_and_reports_unavailable_cleanly() {
    let english = tokenize("Running runners ran quickly", Algorithm::English, false).unwrap();
    assert_eq!(english, vec!["run", "runner", "ran", "quick"]);

    let russian = tokenize("бегущие бегуны", Algorithm::Russian, false).unwrap();
    assert!(!russian.is_empty());

    // Stock `libstemmer` builds often omit experimental/legacy algorithms such as `Lovins`.
    // When absent (`sb_stemmer_new` returns NULL), `tokenize` must return `Error::NoTokenizer(Algorithm::Lovins)`.
    for text in ["", "computational"] {
        match tokenize(text, Algorithm::Lovins, false) {
            Ok(tokens) => {
                if text.is_empty() {
                    assert!(tokens.is_empty());
                } else {
                    assert!(!tokens.is_empty());
                }
            }
            Err(err) => assert!(matches!(err, Error::NoTokenizer(Algorithm::Lovins))),
        }
    }
}

#[cfg(feature = "serde")]
mod serde_roundtrips {
    use language_tokenizer::{Algorithm, Error, MatchMode, MatchResult, Token, UnknownAlgorithm};

    #[test]
    fn match_result_error_names_the_expected_tuple_shape() {
        assert!(serde_json::from_str::<MatchResult>("\"x\"").is_err());
        assert!(serde_json::from_str::<MatchResult>("[1]").is_err());
    }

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
    fn match_modes_round_trip_in_text_and_binary_formats() {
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
    }

    #[test]
    fn errors_round_trip_in_text_and_binary_formats() {
        let err = Error::NoDictionary(Algorithm::Japanese, "missing".into());

        let json = serde_json::to_string(&err).unwrap();
        let json_round_tripped: Error = serde_json::from_str(&json).unwrap();
        assert_eq!(json_round_tripped.to_string(), err.to_string());
        assert!(matches!(
            json_round_tripped,
            Error::NoDictionary(Algorithm::Japanese, ref msg) if msg == "missing"
        ));

        let binary_round_tripped: Error = postcard::from_bytes(&postcard::to_allocvec(&err).unwrap()).unwrap();
        assert_eq!(binary_round_tripped.to_string(), err.to_string());
        assert!(matches!(
            binary_round_tripped,
            Error::NoDictionary(Algorithm::Japanese, ref msg) if msg == "missing"
        ));
    }

    #[test]
    fn unknown_algorithm_number_is_rejected() {
        assert_eq!(serde_json::from_str::<Algorithm>("-1").unwrap(), Algorithm::None);
        assert_eq!(
            serde_json::from_str::<Algorithm>(&(Algorithm::Khmer as i8).to_string()).unwrap(),
            Algorithm::Khmer
        );
        assert!(serde_json::from_str::<Algorithm>(&(Algorithm::None as i8 - 1).to_string()).is_err());
        assert!(serde_json::from_str::<Algorithm>(&(Algorithm::LAST_DISCRIMINANT + 1).to_string()).is_err());
        assert!(serde_json::from_str::<Algorithm>("99").is_err());
    }

    #[test]
    fn tokens_round_trip_in_text_and_binary_formats() {
        let token = Token {
            text: "hello".into(),
            start: 3,
            len: 5,
        };
        let json = serde_json::to_string(&token).unwrap();
        let from_json: Token = serde_json::from_str(&json).unwrap();
        assert_eq!(from_json.text, token.text);
        assert_eq!(from_json.start, token.start);
        assert_eq!(from_json.len, token.len);

        let binary = postcard::to_allocvec(&token).unwrap();
        let from_bin: Token = postcard::from_bytes(&binary).unwrap();
        assert_eq!(from_bin.text, token.text);
        assert_eq!(from_bin.start, token.start);
        assert_eq!(from_bin.len, token.len);
    }

    #[test]
    fn unknown_algorithm_round_trips() {
        let unknown = UnknownAlgorithm(99);
        assert_eq!(
            serde_json::from_str::<UnknownAlgorithm>(&serde_json::to_string(&unknown).unwrap()).unwrap(),
            unknown
        );
        assert_eq!(
            postcard::from_bytes::<UnknownAlgorithm>(&postcard::to_allocvec(&unknown).unwrap()).unwrap(),
            unknown
        );
    }

    #[cfg(feature = "japanese-lindera")]
    #[test]
    fn japanese_dictionary_kind_round_trips() {
        use language_tokenizer::JapaneseDictionaryKind;

        for kind in [
            JapaneseDictionaryKind::Ipadic,
            JapaneseDictionaryKind::IpadicNeologd,
            JapaneseDictionaryKind::Unidic,
        ] {
            let json = serde_json::to_string(&kind).unwrap();
            assert_eq!(serde_json::from_str::<JapaneseDictionaryKind>(&json).unwrap(), kind);
            let binary = postcard::to_allocvec(&kind).unwrap();
            assert_eq!(postcard::from_bytes::<JapaneseDictionaryKind>(&binary).unwrap(), kind);
        }
    }
}

#[test]
fn fuzzy_matching_skips_overlong_tokens() {
    let token = |len: usize| Token {
        text: "a".repeat(len),
        start: 0,
        len: len as u32,
    };
    let mode = MatchMode::Fuzzy { threshold: 0.9 };
    let matches = |a, b| find_match(&[token(a)], &[token(b)], Algorithm::English, mode, false).is_some();

    assert!(matches(256, 255));
    assert!(!matches(257, 256));
    assert!(matches(257, 257));
}

#[test]
fn match_mode_validate_rejects_bad_thresholds() {
    assert!(MatchMode::Exact.validate().is_ok());
    for threshold in [0.0, 0.75, 1.0] {
        assert!(MatchMode::Fuzzy { threshold }.validate().is_ok());
        assert!(MatchMode::Both { threshold }.validate().is_ok());
    }
    for threshold in [-0.01, 1.01, f64::NAN, f64::INFINITY] {
        assert!(matches!(
            MatchMode::Fuzzy { threshold }.validate(),
            Err(Error::InvalidThreshold(_))
        ));
        assert!(MatchMode::Both { threshold }.validate().is_err());
    }
}
