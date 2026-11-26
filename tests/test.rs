#![cfg(feature = "snowball")]

use language_tokenizer::*;

const FUZZY_THRESHOLD: f64 = 0.8;

macro_rules! text_match_tests {
    (
        $(
            $(#[$meta:meta])*
            $name:ident {
                term: $term:expr,
                term_translation: $term_translation:expr,
                source_text: $source_text:expr,
                source_translation: $source_translation:expr,
                source_algorithm: $source_algorithm:expr,
                translation_algorithm: $translation_algorithm:expr,
                source_case_sensitivity: $source_case_sensitivity:expr,
                translation_case_sensitivity: $translation_case_sensitivity:expr,
                match_mode: $match_mode:expr,
                should_match: $should_match:expr,
                permissive_match: $permissive_match:expr,
            }
        ),* $(,)?
    ) => {
        $(
            $(#[$meta])*
            #[test]
            fn $name() {
                let (term_tokens, term_translation_tokens) = (
                    tokenize(
                        $term,
                        $source_algorithm,
                        $source_case_sensitivity,
                    ).unwrap(),
                    tokenize(
                        $term_translation,
                        $translation_algorithm,
                        $translation_case_sensitivity
                    ).unwrap()
                );

                let (source_tokens, translation_tokens) = (
                    tokenize(
                        $source_text,
                        $source_algorithm,
                        $source_case_sensitivity,
                    ).unwrap(),
                    tokenize(
                        $source_translation,
                        $translation_algorithm,
                        $translation_case_sensitivity
                    ).unwrap()
                );

                let source_match = find_match(
                    &source_tokens,
                    &term_tokens,
                    $source_algorithm,
                    $match_mode,
                    $permissive_match
                );

                let translation_match = find_match(
                    &translation_tokens,
                    &term_translation_tokens,
                    $translation_algorithm,
                    $match_mode,
                    $permissive_match,
                );

                assert_eq!(
                    source_match.is_some(), $should_match,
                    "Matching {source_tokens:?} and {term_tokens:?} failed",
                );

                assert_eq!(
                    translation_match.is_some(), $should_match,
                    "Matching {translation_tokens:?} and {term_translation_tokens:?} failed",
                );
            }
        )*
    };
}

text_match_tests! {
    exact_english_match {
        term: "climate change",
        term_translation: "climate change",
        source_text: "The effects of climate change are accelerating.",
        source_translation: "The effects of climate change are accelerating.",
        source_algorithm: Algorithm::English,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Exact,
        should_match: true,
        permissive_match: false,
    },
    stemmed_english_match {
        term: "run fast",
        term_translation: "run fast",
        source_text: "She was running fast to catch the bus.",
        source_translation: "She was running fast to catch the bus.",
        source_algorithm: Algorithm::English,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Exact,
        should_match: true,
        permissive_match: false,
    },
    fuzzy_english_match {
        term: "color theory",
        term_translation: "color theory",
        source_text: "This course focuses on colour theory fundamentals.",
        source_translation: "This course focuses on colour theory fundamentals.",
        source_algorithm: Algorithm::English,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Fuzzy {threshold: FUZZY_THRESHOLD},
        should_match: true,
        permissive_match: false,
    },
    #[cfg(any(
        feature = "japanese-icu",
        feature = "japanese-lindera-embed-ipadic",
        feature = "japanese-lindera-embed-ipadic-neologd",
        feature = "japanese-lindera-embed-unidic",
    ))]
    japanese_to_english_match {
        term: "人工知能",
        term_translation: "artificial intelligence",
        source_text: "人工知能は多くの分野で使われています。",
        source_translation: "Artificial intelligence is used in many fields.",
        source_algorithm: Algorithm::Japanese,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Exact,
        should_match: true,
        permissive_match: false,
    },
    #[cfg(any(feature = "chinese-icu", feature = "chinese-lindera-embed"))]
    chinese_to_english_fuzzy_translation {
        term: "机器学习",
        term_translation: "machine learning",
        source_text: "机器学习正在改变世界。",
        source_translation: "Machine-learning techniques are changing the world.",
        source_algorithm: Algorithm::Chinese,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Fuzzy {threshold: FUZZY_THRESHOLD},
        should_match: true,
        permissive_match: false,
    },
    term_not_present {
        term: "quantum computing",
        term_translation: "quantum computing",
        source_text: "Classical computers are widely used.",
        source_translation: "Classical computers are widely used.",
        source_algorithm: Algorithm::English,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Fuzzy {threshold: FUZZY_THRESHOLD},
        should_match: false,
        permissive_match: false,
    },
    french_to_english_match {
        term: "apprentissage automatique",
        term_translation: "machine learning",
        source_text: "L'apprentissage automatique transforme de nombreux secteurs.",
        source_translation: "Machine learning is transforming many industries.",
        source_algorithm: Algorithm::French,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Exact,
        should_match: true,
        permissive_match: false,
    },
    russian_to_english_match {
        term: "искусственный интеллект",
        term_translation: "artificial intelligence",
        source_text: "Искусственный интеллект развивается быстро.",
        source_translation: "Artificial intelligence is developing rapidly.",
        source_algorithm: Algorithm::Russian,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Exact,
        should_match: true,
        permissive_match: false,
    },
    norwegian_to_english_match {
        term: "maskinlæring",
        term_translation: "machine learning",
        source_text: "Maskinlæring brukes i mange bransjer.",
        source_translation: "Machine learning is used in many industries.",
        source_algorithm: Algorithm::Norwegian,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Exact,
        should_match: true,
        permissive_match: false,
    },
    indonesian_to_english_match {
        term: "pembelajaran mesin",
        term_translation: "machine learning",
        source_text: "Pembelajaran mesin mengubah cara kita bekerja.",
        source_translation: "Machine learning is changing how we work.",
        source_algorithm: Algorithm::Indonesian,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Exact,
        should_match: true,
        permissive_match: false,
    },
    #[cfg(feature = "southeast-asian")]
    thai_to_english_match {
        term: "การเรียนรู้ของเครื่อง",
        term_translation: "machine learning",
        source_text: "การเรียนรู้ของเครื่องกำลังเปลี่ยนแปลงโลก",
        source_translation: "Machine learning is changing the world.",
        source_algorithm: Algorithm::Thai,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Exact,
        should_match: true,
        permissive_match: false,
    },
    greek_to_english_match {
        term: "τεχνητή νοημοσύνη",
        term_translation: "artificial intelligence",
        source_text: "Η τεχνητή νοημοσύνη έχει πολλές εφαρμογές.",
        source_translation: "Artificial intelligence has many applications.",
        source_algorithm: Algorithm::Greek,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Exact,
        should_match: true,
        permissive_match: false,
    },
    german_to_english_match {
        term: "künstliche Intelligenz",
        term_translation: "artificial intelligence",
        source_text: "Künstliche Intelligenz verändert unsere Gesellschaft.",
        source_translation: "Artificial intelligence is transforming our society.",
        source_algorithm: Algorithm::German,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Exact,
        should_match: true,
        permissive_match: false,
    },
    german_fuzzy_match {
        term: "maschinelles Lernen",
        term_translation: "machine learning",
        source_text: "Maschinen-Lernen ist eine Schlüsseltechnologie.",
        source_translation: "Machine-learning is a key technology.",
        source_algorithm: Algorithm::German,
        translation_algorithm: Algorithm::English,
        source_case_sensitivity: false,
        translation_case_sensitivity: false,
        match_mode: MatchMode::Fuzzy {threshold: FUZZY_THRESHOLD},
        should_match: true,
        permissive_match: false,
    },
    lowercase_no_match {
        term: "Downtown",
        term_translation: "Даунтаун",
        source_text: "There are strange things going in the downtown.",
        source_translation: "Странные вещи творятся в деловом районе.",
        source_algorithm: Algorithm::English,
        translation_algorithm: Algorithm::Russian,
        source_case_sensitivity: true,
        translation_case_sensitivity: true,
        match_mode: MatchMode::Exact,
        should_match: false,
        permissive_match: false,
    },
    lowercase_match {
        term: "Downtown",
        term_translation: "Даунтаун",
        source_text: "There are strange things going in The Downtown.",
        source_translation: "Странные вещи творятся в Даунтауне.",
        source_algorithm: Algorithm::English,
        translation_algorithm: Algorithm::Russian,
        source_case_sensitivity: true,
        translation_case_sensitivity: true,
        match_mode: MatchMode::Exact,
        should_match: true,
        permissive_match: false,
    },
    permissive_match {
        term: "Downtown",
        term_translation: "Даунтаун",
        source_text: "There are strange things going in THE DOWNTOWN.",
        source_translation: "Странные вещи творятся в ДАУНТАУНЕ.",
        source_algorithm: Algorithm::English,
        translation_algorithm: Algorithm::Russian,
        source_case_sensitivity: true,
        translation_case_sensitivity: true,
        match_mode: MatchMode::Both {threshold: 0.85},
        should_match: true,
        permissive_match: true,
    },
}

fn match_offsets(results: &[MatchResult]) -> Vec<u32> {
    results
        .iter()
        .map(|result| match *result {
            MatchResult::Exact { offset, .. } | MatchResult::Fuzzy { offset, .. } => offset,
        })
        .collect()
}

#[test]
fn find_all_matches_reports_char_offsets_of_every_match() {
    // Token char offsets are 0, 4, 8, ...; token indices are 0, 1, 2, ...
    let cases = [
        ("the cat dog the cat dog", "cat dog", vec![4, 16]),
        ("cat dog cat dog", "cat dog", vec![0, 8]),
        ("the cat", "dog", vec![]),
        ("cat", "cat dog", vec![]),
    ];

    for (haystack, needle, expected) in cases {
        let haystack = tokenize(haystack, Algorithm::English, false).unwrap();
        let needle = tokenize(needle, Algorithm::English, false).unwrap();

        for mode in [MatchMode::Exact, MatchMode::Fuzzy {threshold: 1.0}] {
            let results = find_all_matches(&haystack, &needle, Algorithm::English, mode, false);
            assert_eq!(match_offsets(&results), expected, "mode {mode:?}");
        }
    }
}

#[test]
fn find_match_rejects_empty_and_oversized_needles() {
    let haystack = tokenize("cat", Algorithm::English, false).unwrap();
    let needle = tokenize("cat dog", Algorithm::English, false).unwrap();
    let empty = tokenize("", Algorithm::English, false).unwrap();

    for mode in [
        MatchMode::Exact,
        MatchMode::Fuzzy {threshold: 0.0},
        MatchMode::Both {threshold: 0.0},
    ] {
        assert!(find_match(&[], &needle, Algorithm::English, mode, false).is_none());
        assert!(find_match(&haystack, &needle, Algorithm::English, mode, false).is_none());
        assert!(find_match(&haystack, &empty, Algorithm::English, mode, false).is_none());
    }
}

#[test]
fn snowball_case_sensitivity_controls_token_text() {
    let cased = tokenize("Cat", Algorithm::English, true).unwrap();
    let lowered = tokenize("Cat", Algorithm::English, false).unwrap();

    assert_eq!(cased[0].text, "Cat");
    assert_eq!(lowered[0].text, "cat");
}

#[test]
fn token_equals_str_and_string_by_text() {
    let token = tokenize("cat", Algorithm::English, false).unwrap().remove(0);

    assert!(token == "cat");
    assert!(token == String::from("cat"));
    assert!(token != "dog");
}

#[test]
fn token_positions_and_match_length_cover_the_original_text() {
    let haystack = tokenize("Ünïcode — «running»  dogs", Algorithm::English, false).unwrap();
    let positions: Vec<_> = haystack.iter().map(|t| (t.start, t.len)).collect();
    assert_eq!(positions, [(0, 7), (11, 7), (21, 4)]);

    let needle = tokenize("run dog", Algorithm::English, false).unwrap();

    assert_eq!(
        find_match(&haystack, &needle, Algorithm::English, MatchMode::Exact, false),
        Some(MatchResult::Exact { offset: 11, len: 14 })
    );
    assert_eq!(
        find_match(&haystack, &needle, Algorithm::English, MatchMode::Fuzzy { threshold: 1.0 }, false),
        Some(MatchResult::Fuzzy {
            offset: 11,
            len: 14,
            score: 1.0
        })
    );
}

#[test]
fn both_mode_finds_fuzzy_matches_before_exact_ones() {
    let haystack = tokenize("colour x color", Algorithm::English, false).unwrap();
    let needle = tokenize("color", Algorithm::English, false).unwrap();
    let mode = MatchMode::Both { threshold: 0.8 };

    assert_eq!(match_offsets(&find_all_matches(&haystack, &needle, Algorithm::English, mode, false)), [0, 9]);
    // A single match still prefers the exact one.
    assert_eq!(
        find_match(&haystack, &needle, Algorithm::English, mode, false),
        Some(MatchResult::Exact { offset: 9, len: 5 })
    );
}

#[test]
fn case_sensitive_mode_stems_capitalized_words() {
    let tokens = tokenize("RUNNING Running running", Algorithm::English, true).unwrap();

    assert_eq!(tokens, ["RUN", "Run", "run"]);
}

#[test]
fn turkish_capitals_lowercase_to_dotted_and_dotless_i() {
    let upper = tokenize("KAPI İZMİR", Algorithm::Turkish, false).unwrap();
    let lower = tokenize("kapı izmir", Algorithm::Turkish, false).unwrap();
    assert_eq!(upper, lower);

    let cased = tokenize("İZMİR", Algorithm::Turkish, true).unwrap();
    assert_eq!(cased, ["İZMİR"]);
}

#[test]
fn permissive_matching_lowercases_by_language() {
    let cases = [
        (Algorithm::Turkish, "KAPI", "kapı", true),
        (Algorithm::Turkish, "KAPI", "kapi", false),
        (Algorithm::Turkish, "İZMİR", "izmir", true),
        (Algorithm::English, "KAPI", "kapi", true),
    ];

    for (algorithm, haystack, needle, expected) in cases {
        // Hand-built tokens, so that the stemmer can't strip the letters under test.
        let token = |text: &str| Token {
            text: text.to_owned(),
            start: 0,
            len: text.chars().count() as u32,
        };
        let found = find_match(&[token(haystack)], &[token(needle)], algorithm, MatchMode::Exact, true);

        assert_eq!(found.is_some(), expected, "{algorithm:?} {haystack} {needle}");
    }
}

#[test]
fn irish_mutations_keep_capitals_on_their_letters() {
    // Eclipsis and lenition drop a letter before or after the capital.
    let tokens = tokenize("mBád Bhád MBÁD nAthair", Algorithm::Irish, true).unwrap();
    assert_eq!(tokens, ["Bád", "Bád", "BÁD", "Athair"]);

    // `nAthair` is "father" with a mutation, `nathair` is "snake".
    let tokens = tokenize("nAthair nathair", Algorithm::Irish, false).unwrap();
    assert_eq!(tokens[0].text, "athair");
    assert_ne!(tokens[1].text, "athair");
}
