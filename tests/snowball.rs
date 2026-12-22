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
    #[cfg(any(
        all(feature = "japanese-icu", not(feature = "japanese-lindera")),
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
    #[cfg(any(
        all(feature = "chinese-icu", not(feature = "chinese-lindera")),
        feature = "chinese-lindera-embed",
    ))]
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

        for mode in [MatchMode::Exact, MatchMode::Fuzzy { threshold: 1.0 }] {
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
        MatchMode::Fuzzy { threshold: 0.0 },
        MatchMode::Both { threshold: 0.0 },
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

    assert_eq!(token, "cat");
    assert_eq!(token, String::from("cat"));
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
        find_match(
            &haystack,
            &needle,
            Algorithm::English,
            MatchMode::Fuzzy { threshold: 1.0 },
            false
        ),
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

    assert_eq!(
        match_offsets(&find_all_matches(&haystack, &needle, Algorithm::English, mode, false)),
        [0, 9]
    );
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
    assert_eq!(texts("KAPI İZMİR", Algorithm::Turkish, false), ["kap", "izmir"]);
    assert_eq!(texts("kapı izmir", Algorithm::Turkish, false), ["kap", "izmir"]);
    // Stems keep the dotless `ı` of `ISI`, so a lowercase that collapses it to `i` gives `is`.
    assert_eq!(texts("ISI", Algorithm::Turkish, false), ["ıs"]);

    let cased = tokenize("İZMİR", Algorithm::Turkish, true).unwrap();
    assert_eq!(cased, ["İZMİR"]);
}

#[test]
fn turkish_capital_over_an_i_that_the_stemmer_wrote_is_dotted() {
    // The stemmer turns the `ı` of `linkedın` and the `e` of `ege` into `i`. `I` would lowercase back to `ı`, so that
    // the word matches no other spelling of itself.
    let upper = tokenize("LINKEDIN", Algorithm::Turkish, true).unwrap();
    let mixed = tokenize("LinkedIn", Algorithm::Turkish, true).unwrap();
    let lower = tokenize("linkedin", Algorithm::Turkish, true).unwrap();
    assert_eq!(upper, ["LINKEDİ"]);
    assert_eq!(mixed, ["Linkedİ"]);
    assert_eq!(lower, ["linkedi"]);
    assert_eq!(texts("EGE", Algorithm::Turkish, true), ["EGİ"]);

    // The first `I` of `LINKEDIN` is `ı` in Turkish, so only the mixed case is the word of `linkedin`.
    assert!(find_match(&mixed, &lower, Algorithm::Turkish, MatchMode::Exact, true).is_some());
    assert!(find_match(&upper, &lower, Algorithm::Turkish, MatchMode::Exact, true).is_none());
}

#[test]
fn case_sensitive_tokens_have_no_capital_that_lowercases_to_another_letter() {
    // A capital that lands on the wrong letter, here because the stemmer drops the `ـ` or turns the `æ` into two letters,
    // must not spell `ΐ` with its three-character capital, or `ı` with the `I` that lowercases to `i`.
    for (algorithm, text) in [(Algorithm::EarlyModernEnglish, "ÆsΐB"), (Algorithm::Arabic, "d'ólـЉı")] {
        let kept = texts(text, algorithm, true);
        let lowered = texts(text, algorithm, false);

        assert_eq!(kept[0].to_lowercase(), lowered[0], "{algorithm} {text}");
    }
}

#[test]
fn a_normalized_mark_after_a_space_keeps_the_space_out_of_its_span() {
    // `ำ` normalizes into two characters, so it is taken with the whole grapheme, which has the space before it.
    let tokens = tokenize("a \u{E33}", Algorithm::English, false).unwrap();
    let spans: Vec<_> = tokens.iter().map(|token| (token.start, token.len)).collect();

    assert_eq!(spans, [(0, 1), (2, 1), (2, 1)]);
}

#[test]
fn marks_after_compatibility_jamo_are_in_canonical_order() {
    let unordered = texts("ㅋㅋ\u{64E}\u{BCD}", Algorithm::English, false);

    assert_eq!(unordered, texts("ㅋㅋ\u{BCD}\u{64E}", Algorithm::English, false));
    assert_eq!(unordered, ["ㅋㅋ\u{BCD}\u{64E}"]);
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
    assert_eq!(tokens[1].text, "nathair");
}

fn texts(text: &str, algorithm: Algorithm, case_sensitive: bool) -> Vec<String> {
    tokenize(text, algorithm, case_sensitive)
        .unwrap()
        .into_iter()
        .map(|token| token.text)
        .collect()
}

#[test]
fn words_the_stemmer_would_erase_are_kept() {
    let cases = [
        (Algorithm::Nepali, "छ", "छ"),
        (Algorithm::Porter, "S", "s"),
        (Algorithm::Arabic, "\u{640}", "\u{640}"),
        (Algorithm::Yiddish, "\u{5b4}", "\u{5b4}"),
    ];

    for (algorithm, text, expected) in cases {
        assert_eq!(texts(text, algorithm, false), [expected], "{algorithm:?}");
    }

    assert_eq!(texts("S", Algorithm::Porter, true), ["S"]);
}

#[test]
fn spellings_of_the_same_words_give_the_same_tokens() {
    let cases = [
        (
            Algorithm::Italian,
            "l'amico dell\u{2019}arte UN'amica",
            "l amic dell arte un amic",
        ),
        (Algorithm::Catalan, "l'home d\u{2019}aigua", "l hom d aigu"),
        (Algorithm::English, "co\u{ad}operation e\u{2060}mail", "cooper email"),
        (Algorithm::English, "don\u{2bc}t \u{2bc}tis", "don't tis"),
        (Algorithm::Russian, "мо\u{301}ре", "мор"),
        (Algorithm::Russian, "бо\u{300}льшой ше\u{300}сть", "больш шест"),
        (Algorithm::Ukrainian, "украї\u{301}нська п\u{2bc}ять", "україн п'ят"),
        (Algorithm::Persian, "کتاب\u{200c}ها می\u{200c}خوریم", "کتاب خور"),
        (Algorithm::EarlyModernEnglish, "ſpeakeſt speak'st", "speak speak"),
        (
            Algorithm::Armenian,
            "Ի\u{55e}նչ ասա\u{55b} ապրե\u{55c}ս",
            "ինչ աս ապրես",
        ),
        (Algorithm::Armenian, "և տերևները", "եվ տերեվ"),
        (
            Algorithm::Hindi,
            "क\u{94d}\u{200d}ष क\u{94d}\u{200c}ष",
            "क\u{94d}ष क\u{94d}ष",
        ),
        (
            Algorithm::Italian,
            "anch'io tutt'altro senz'altro nient'altro quand'ero",
            "anch io tutt altro senz altro nient altro quand ero",
        ),
        (
            Algorithm::French,
            "jusqu'aux lorsqu'elle puisqu'on quoiqu'il",
            "jusqu aux lorsqu elle puisqu on quoiqu il",
        ),
        (Algorithm::Esperanto, "l' L\u{2019} l\u{2bc}", "la la la"),
        (Algorithm::Irish, "an t-uisce ár n\u{2010}athair", "an uisce ár athair"),
        (Algorithm::Irish, "AN T-UISCE", "an uisce"),
    ];

    // Tokens never contain a space, so joining them with one compares the whole token list.
    for (algorithm, text, expected) in cases {
        assert_eq!(
            texts(text, algorithm, false).join(" "),
            expected,
            "{algorithm:?} {text}"
        );
    }

    // A hyphenated `t` before a consonant is a word of its own, and an elided word keeps its capital.
    assert_eq!(texts("t-bone", Algorithm::Irish, false).len(), 2);
    assert_eq!(texts("L'Amico", Algorithm::Italian, true), ["L", "Amic"]);
}

#[test]
fn case_sensitive_german_capitals_stay_on_their_letters() {
    assert_eq!(
        texts("Fu\u{df}Ball STRA\u{1e9e}E MaeUSE AEpfel", Algorithm::German, true),
        ["FussBall", "STRASS", "MaUS", "Apfel"]
    );
    assert_eq!(texts("GRO\u{1e9e}", Algorithm::English, true), ["GRO\u{1e9e}"]);
}

#[test]
fn leading_apostrophes_are_outside_the_token() {
    let tokens = tokenize("\u{2bc}tis \u{2bc}tis", Algorithm::English, false).unwrap();
    let positions: Vec<_> = tokens.iter().map(|t| (t.start, t.len)).collect();

    assert_eq!(positions, [(1, 3), (6, 3)]);
}

#[test]
fn capitals_stay_on_their_letters_after_a_removed_prefix() {
    // The Indonesian stemmer drops the `mem` prefix, so the stem starts inside the word.
    let cases = [
        (Algorithm::Indonesian, "DiJakarta", true, "Jakarta"),
        (Algorithm::Dutch, "geWERKT", true, "WERK"),
        (Algorithm::Indonesian, "mempelajari", false, "ajar"),
        (Algorithm::Indonesian, "MEMPELAJARI", true, "AJAR"),
    ];

    for (algorithm, text, case_sensitive, expected) in cases {
        assert_eq!(texts(text, algorithm, case_sensitive), [expected], "{text}");
    }
}

#[test]
fn greek_final_sigma_matches_permissively() {
    let haystack = tokenize("ΚΩΣ", Algorithm::Greek, true).unwrap();
    let needle = tokenize("κως", Algorithm::Greek, true).unwrap();

    assert!(find_match(&haystack, &needle, Algorithm::Greek, MatchMode::Exact, true).is_some());
}

fn token(text: &str) -> Token {
    Token {
        text: text.to_owned(),
        start: 0,
        len: text.chars().count() as u32,
    }
}

#[test]
fn permissive_matching_compares_capital_positions() {
    let cases = [
        ("IPHONE", "iPhone", true),
        ("IPhone", "Iphone", true),
        ("iPhone", "Iphone", false),
        ("aBc", "abC", false),
    ];

    for (haystack, needle, expected) in cases {
        let found = find_match(
            &[token(haystack)],
            &[token(needle)],
            Algorithm::English,
            MatchMode::Exact,
            true,
        );

        assert_eq!(found.is_some(), expected, "{haystack} {needle}");
    }
}

#[test]
fn fuzzy_matching_rejects_a_wholly_different_word() {
    let haystack = ["alpha", "bravo", "delta", "gamma", "omega", "zzz"].map(token);
    let needle = ["alpha", "bravo", "delta", "gamma", "omega", "cat"].map(token);
    let find = |threshold| {
        find_match(
            &haystack,
            &needle,
            Algorithm::English,
            MatchMode::Fuzzy { threshold },
            false,
        )
    };

    // The average, 5/6, passes the threshold, the last word doesn't pass on its own.
    assert!(find(0.8).is_none());
    // A threshold of zero accepts anything.
    assert!(find(0.0).is_some());
}

#[test]
fn every_snowball_algorithm_stems_its_language() {
    let cases = [
        (Algorithm::Arabic, "المكتبات", "مكتب"),
        (Algorithm::Armenian, "հայաստանի", "հայաստ"),
        (Algorithm::Basque, "etxeetan", "etxe"),
        (Algorithm::Catalan, "cantaven", "cant"),
        (Algorithm::Czech, "studentům", "student"),
        (Algorithm::Danish, "husene", "hus"),
        (Algorithm::Dutch, "huizen", "huis"),
        (Algorithm::DutchPorter, "lichamelijk", "licham"),
        (Algorithm::EarlyModernEnglish, "knoweth", "know"),
        (Algorithm::English, "generously", "generous"),
        (Algorithm::Esperanto, "amikojn", "amik"),
        (Algorithm::Estonian, "majadesse", "maja"),
        (Algorithm::Finnish, "taloissamme", "talo"),
        (Algorithm::French, "continuellement", "continuel"),
        (Algorithm::German, "künstlichen", "kunstlich"),
        (Algorithm::Greek, "ανθρώπων", "ανθρωπ"),
        (Algorithm::Hindi, "लड़कियों", "लड\u{93c}क"),
        (Algorithm::Hungarian, "házakban", "ház"),
        (Algorithm::Indonesian, "pembelajaran", "ajar"),
        (Algorithm::Irish, "mBád", "bád"),
        (Algorithm::Italian, "velocemente", "veloc"),
        (Algorithm::Lithuanian, "namuose", "nam"),
        (Algorithm::Lovins, "sitting", "sit"),
        (Algorithm::Nepali, "किताबहरू", "किताब"),
        (Algorithm::Norwegian, "maskinene", "maskin"),
        (Algorithm::Persian, "کتاب‌ها", "کتاب"),
        (Algorithm::Polish, "czytaliśmy", "czyt"),
        (Algorithm::Porter, "generalizations", "gener"),
        (Algorithm::Portuguese, "computadores", "comput"),
        (Algorithm::Romanian, "naţiune", "națiun"),
        (Algorithm::Russian, "искусственный", "искусствен"),
        (Algorithm::Serbian, "градовима", "gradov"),
        (Algorithm::Sesotho, "baruti", "rut"),
        (Algorithm::Spanish, "computadoras", "comput"),
        (Algorithm::Swedish, "flickorna", "flick"),
        (Algorithm::Tamil, "பள்ளிகளில்", "பள\u{bcd}ளி"),
        (Algorithm::Turkish, "evlerimizden", "ev"),
        (Algorithm::Ukrainian, "книжками", "книжк"),
        (Algorithm::Yiddish, "ביכער", "ביכ"),
    ];

    for raw in (Algorithm::None as i8..).take_while(|&raw| Algorithm::try_from(raw).is_ok()) {
        let algorithm = Algorithm::try_from(raw).unwrap();
        assert!(
            !algorithm.is_snowball() || cases.iter().any(|(sample, _, _)| *sample == algorithm),
            "{algorithm} has no sample word"
        );
    }

    for (algorithm, word, expected) in cases {
        assert_eq!(texts(word, algorithm, false), [expected], "{algorithm}");
    }
}

#[test]
fn serbian_cyrillic_digraphs_keep_their_case() {
    assert_eq!(
        texts("Љубав ЉУБАВ ЉуБав КЊИГА ЏЕМ ПРИЈАТЕЉ ЉЕПОТА", Algorithm::Serbian, true),
        ["Ljubav", "LJUBAV", "LjuBav", "KNJIG", "DŽEM", "PRIJATELJ", "LEPOT"]
    );

    let cyrillic = tokenize("ЉУБАВ", Algorithm::Serbian, true).unwrap();
    let latin = tokenize("LJUBAV", Algorithm::Serbian, true).unwrap();
    assert!(find_match(&cyrillic, &latin, Algorithm::Serbian, MatchMode::Exact, true).is_some());
}

#[test]
fn dotted_capital_i_keeps_capitals_aligned_outside_turkish() {
    assert_eq!(
        texts("İSTANBUL İstanbul İnGilizce", Algorithm::English, true),
        ["İSTANBUL", "İstanbul", "İnGilizc"]
    );
}

#[test]
fn multi_word_compatibility_ligatures_split_and_stem() {
    let haystack = tokenize("محمد ﷺ رسول", Algorithm::Arabic, false).unwrap();
    let needle = tokenize("صلى الله عليه وسلم", Algorithm::Arabic, false).unwrap();

    assert_eq!(
        find_match(&haystack, &needle, Algorithm::Arabic, MatchMode::Exact, false),
        Some(MatchResult::Exact { offset: 5, len: 1 })
    );
}

#[test]
fn esperanto_unspaced_elisions_and_reversed_quotes_match() {
    assert_eq!(texts("de l'mondo", Algorithm::Esperanto, false), ["de", "la", "mond"]);
    assert_eq!(texts("de la mondo", Algorithm::Esperanto, false), ["de", "la", "mond"]);
    assert_eq!(texts("L'Amo", Algorithm::Esperanto, true), ["La", "Am"]);
    assert_eq!(texts("La Amo", Algorithm::Esperanto, true), ["La", "Am"]);
    assert_eq!(
        texts("l\u{201b}école c\u{201a}est", Algorithm::French, false),
        ["l", "écol", "c", "est"]
    );
    assert_eq!(
        texts("l'école c'est", Algorithm::French, false),
        ["l", "écol", "c", "est"]
    );
}

#[test]
fn yiddish_digraphs_and_clitics_normalize_together() {
    assert_eq!(
        texts(
            "ײ\u{5b4}דיש ײדיש כ'הא\u{5b8}ב ס\u{5f3}איז מ'קען",
            Algorithm::Yiddish,
            false
        ),
        ["ייד", "ײדיש", "כ", "האב", "ס", "איז", "מ", "קענ"]
    );
    assert_eq!(
        texts("יי\u{5b4}דיש יידיש כ'הא\u{5b8}ב ס'איז מ'קען", Algorithm::Yiddish, false),
        ["ייד", "ײדיש", "כ", "האב", "ס", "איז", "מ", "קענ"]
    );
}

#[test]
fn english_phrases_match_stemmed_fuzzy_or_not_at_all() {
    let fuzzy = MatchMode::Fuzzy {
        threshold: FUZZY_THRESHOLD,
    };
    let cases = [
        (
            "climate change",
            "The effects of climate change are accelerating.",
            MatchMode::Exact,
            true,
        ),
        (
            "run fast",
            "She was running fast to catch the bus.",
            MatchMode::Exact,
            true,
        ),
        (
            "color theory",
            "This course focuses on colour theory fundamentals.",
            fuzzy,
            true,
        ),
        (
            "quantum computing",
            "Classical computers are widely used.",
            fuzzy,
            false,
        ),
    ];

    for (term, text, mode, expected) in cases {
        let haystack = tokenize(text, Algorithm::English, false).unwrap();
        let needle = tokenize(term, Algorithm::English, false).unwrap();
        let found = find_match(&haystack, &needle, Algorithm::English, mode, false);

        assert_eq!(found.is_some(), expected, "{term}");
    }
}

#[test]
fn french_elisions_keep_capitals_on_their_letters() {
    assert_eq!(
        texts("l'Élève d'Animaux D'animaux L'Hôpitaux", Algorithm::French, true),
        ["l", "Élev", "d", "Animal", "D", "animal", "L", "Hôpital"]
    );
}

#[test]
fn esperanto_elided_vowels_match_their_full_words() {
    let cases = [
        ("'stas bela", false, "est bel"),
        ("famili' granda", false, "famili grand"),
        ("un' tago", false, "unu tag"),
        ("presk' ĉiuj", false, "preskaŭ ĉiu"),
        ("ank' mi", false, "ankaŭ mi"),
        ("ĉirk' la domo", false, "ĉirkaŭ la dom"),
        // A word in single quotes is not elided.
        ("'saluton' mondo", false, "salut mond"),
        ("'stato' mondo", false, "stat mond"),
        ("'saluton bona mondo' tago", false, "salut bon mond tag"),
        ("'Saluton. famili' granda", false, "salut famili grand"),
        ("'stas bela famili' granda", false, "est bel famili grand"),
        ("'Stas bela", true, "Est bel"),
        ("'STAS BELA", true, "EST BEL"),
    ];

    // Tokens never contain a space, so joining them with one compares the whole token list.
    for (elided, case_sensitive, expected) in cases {
        assert_eq!(
            texts(elided, Algorithm::Esperanto, case_sensitive).join(" "),
            expected,
            "{elided}"
        );
    }

    // `l` is followed by an ignorable character in the original text.
    let tokens = tokenize("l\u{ad}'mondo", Algorithm::Esperanto, false).unwrap();
    let positions: Vec<_> = tokens.iter().map(|t| (t.text.as_str(), t.start, t.len)).collect();
    assert_eq!(positions, [("la", 0, 2), ("mond", 3, 5)]);

    // The word starts with characters that aren't the `l`, and a joiner after the apostrophe removes the one-to-one match.
    let tokens = tokenize("r'\u{203f}\u{5f3}l'\u{200d}\u{5d1}", Algorithm::Esperanto, false).unwrap();
    let la = tokens.iter().find(|t| t.text == "la").expect("the split `la`");
    assert_eq!((la.start, la.len), (4, 1));
}

#[test]
fn irish_unstemmed_long_word_keeps_no_hyphen_in_either_case_mode() {
    // Over `MAX_STEMMED_BYTES` the stemmer is skipped, and the lowercase path must not keep the hyphen of `n-eh`.
    let word = format!("nEh{}", "r".repeat(1000));
    let folded = tokenize(&word, Algorithm::Irish, false).unwrap();
    let sensitive = tokenize(&word, Algorithm::Irish, true).unwrap();

    assert!(!folded[0].text.contains('-'));
    assert_eq!(folded[0].text.to_lowercase(), sensitive[0].text.to_lowercase());

    // `İ` lowercases to `i` as elsewhere, not to `i` and a combining dot.
    let dotted = tokenize(&"İ".repeat(1001), Algorithm::Irish, false).unwrap();
    assert_eq!(dotted[0].text, "i".repeat(1001));
}

#[test]
fn irish_h_prothesis_is_dropped_like_n_and_t() {
    assert_eq!(
        texts("na hÉireann na h-áite NA H-ÁITE", Algorithm::Irish, false),
        ["na", "éireann", "na", "áite", "na", "áite"]
    );
}

#[test]
fn persian_and_arabic_optional_marks_are_ignored() {
    assert_eq!(
        texts("کِتاب مُعلّم کتـــاب", Algorithm::Persian, false),
        ["کتاب", "معلم", "کتاب"]
    );
    assert_eq!(
        texts("کتاب معلم کتاب", Algorithm::Persian, false),
        ["کتاب", "معلم", "کتاب"]
    );
    assert_eq!(texts("الرَّحْمٰن", Algorithm::Arabic, false), ["رحم"]);
    assert_eq!(texts("الرحمن", Algorithm::Arabic, false), ["رحم"]);
}

#[test]
fn parts_split_at_a_letter_like_apostrophe_get_their_own_positions() {
    for text in ["3's", "3\u{2bc}s"] {
        let tokens = tokenize(text, Algorithm::English, false).unwrap();
        let positions: Vec<_> = tokens.iter().map(|t| (t.start, t.len)).collect();

        assert_eq!(positions, [(0, 1), (2, 1)], "{text}");
    }
}

#[test]
fn permissive_capitals_of_different_lengths_need_a_leading_capital() {
    let found = |haystack: &str, needle: &str| {
        find_match(
            &[token(haystack)],
            &[token(needle)],
            Algorithm::English,
            MatchMode::Fuzzy { threshold: 0.7 },
            true,
        )
    };

    assert!(found("applePie", "Applepies").is_none());
    assert!(found("ApplePie", "Applepies").is_some());
}

#[test]
fn fuzzy_threshold_outside_of_zero_to_one_matches_nothing() {
    let tokens = [token("cat")];

    for threshold in [-0.1, 1.5, f64::NAN] {
        let mode = MatchMode::Fuzzy { threshold };
        assert!(find_match(&tokens, &tokens, Algorithm::English, mode, false).is_none());
    }
}

#[test]
fn empty_whitespace_and_punctuation_only_produce_no_tokens() {
    let inputs = [
        "",
        "   \t\n\r\u{3000}\u{00a0}",
        "!@#$%^&*()_+-=[]{}|;':\",./<>?—–‘’“”«»…·",
    ];

    for algorithm in [
        Algorithm::English,
        Algorithm::French,
        Algorithm::Irish,
        Algorithm::Russian,
        Algorithm::Arabic,
        Algorithm::Turkish,
        Algorithm::Esperanto,
    ] {
        for input in inputs {
            for case_sensitive in [false, true] {
                assert!(
                    tokenize(input, algorithm, case_sensitive).unwrap().is_empty(),
                    "{algorithm} {input:?}"
                );
            }
        }
    }
}

#[test]
fn typographic_apostrophes_match_across_languages() {
    let quotes = [
        "'", "\u{2018}", "\u{2019}", "\u{201a}", "\u{201b}", "\u{02bc}", "\u{05f3}",
    ];

    for q in quotes {
        assert_eq!(
            texts(&format!("don{q}t"), Algorithm::English, false),
            ["don't"],
            "{q:?}"
        );
        assert_eq!(
            texts(&format!("l{q}école"), Algorithm::French, false),
            ["l", "écol"],
            "{q:?}"
        );
        assert_eq!(
            texts(&format!("l{q}amico"), Algorithm::Italian, false),
            ["l", "amic"],
            "{q:?}"
        );
        assert_eq!(
            texts(&format!("l{q}home dona{q}m"), Algorithm::Catalan, false),
            ["l", "hom", "don"],
            "{q:?}"
        );
        assert_eq!(texts(&format!("d{q}fhág"), Algorithm::Irish, false), ["fág"], "{q:?}");
        assert_eq!(
            texts(&format!("п{q}ять"), Algorithm::Ukrainian, false),
            ["п'ят"],
            "{q:?}"
        );
        assert_eq!(
            texts(&format!("Türkiye{q}dir"), Algorithm::Turkish, false),
            texts("Türkiye", Algorithm::Turkish, false),
            "{q:?}"
        );
        assert_eq!(
            texts(&format!("l{q}amo"), Algorithm::Esperanto, false),
            ["la", "am"],
            "{q:?}"
        );
    }
}

#[test]
fn typographic_dashes_split_words_across_languages() {
    for dash in [
        "-", "\u{2010}", "\u{2011}", "\u{2012}", "\u{2013}", "\u{2014}", "\u{2015}",
    ] {
        assert_eq!(
            texts(&format!("well{dash}known"), Algorithm::English, false),
            ["well", "known"],
            "{dash:?}"
        );
        assert_eq!(
            texts(&format!("an t{dash}uisce"), Algorithm::Irish, false),
            ["an", "uisce"],
            "{dash:?}"
        );
    }
}

#[test]
fn typographic_quotes_are_outside_words() {
    for open_close in [
        ("\"", "\""),
        ("\u{201c}", "\u{201d}"),
        ("\u{201e}", "\u{201f}"),
        ("«", "»"),
    ] {
        let (open, close) = open_close;
        assert_eq!(
            texts(&format!("{open}running{close}"), Algorithm::English, false),
            ["run"]
        );
    }
}

#[test]
fn every_snowball_algorithm_conflates_inflections_and_preserves_char_offsets() {
    let pairs = [
        (Algorithm::Arabic, "المسلمون", "المسلمين"),
        (Algorithm::Armenian, "հայաստանի", "հայաստան"),
        (Algorithm::Basque, "etxeetan", "etxe"),
        (Algorithm::Catalan, "cantaven", "cantar"),
        (Algorithm::Czech, "studentům", "student"),
        (Algorithm::Danish, "husene", "hus"),
        (Algorithm::Dutch, "huizen", "huis"),
        (Algorithm::DutchPorter, "lichamelijk", "lichamen"),
        (Algorithm::EarlyModernEnglish, "knoweth", "knowing"),
        (Algorithm::English, "running", "runs"),
        (Algorithm::Esperanto, "amikojn", "amiko"),
        (Algorithm::Estonian, "majadesse", "maja"),
        (Algorithm::Finnish, "taloissamme", "talo"),
        (Algorithm::French, "continuellement", "continuelle"),
        (Algorithm::German, "künstlichen", "kunstlich"),
        (Algorithm::Greek, "ανθρώπων", "άνθρωπος"),
        (Algorithm::Hindi, "लड़कियों", "लड़की"),
        (Algorithm::Hungarian, "házakban", "ház"),
        (Algorithm::Indonesian, "pembelajaran", "belajar"),
        (Algorithm::Irish, "mBád", "bád"),
        (Algorithm::Italian, "velocemente", "veloce"),
        (Algorithm::Lithuanian, "namuose", "namas"),
        (Algorithm::Lovins, "sitting", "sits"),
        (Algorithm::Nepali, "किताबहरू", "किताब"),
        (Algorithm::Norwegian, "maskinene", "maskin"),
        (Algorithm::Persian, "کتاب‌ها", "کتاب"),
        (Algorithm::Polish, "czytaliśmy", "czytać"),
        (Algorithm::Porter, "generalizations", "generalize"),
        (Algorithm::Portuguese, "computadores", "computador"),
        (Algorithm::Romanian, "naţiune", "națiune"),
        (Algorithm::Russian, "книгами", "книга"),
        (Algorithm::Serbian, "градовима", "gradovi"),
        (Algorithm::Sesotho, "baruti", "moruti"),
        (Algorithm::Spanish, "computadoras", "computador"),
        (Algorithm::Swedish, "flickorna", "flicka"),
        (Algorithm::Tamil, "பள்ளிகளில்", "பள்ளி"),
        (Algorithm::Turkish, "evlerimizden", "ev"),
        (Algorithm::Ukrainian, "книжками", "книжка"),
        (Algorithm::Yiddish, "ביכער", "ביכ"),
    ];

    for raw in (Algorithm::None as i8..).take_while(|&raw| Algorithm::try_from(raw).is_ok()) {
        let algorithm = Algorithm::try_from(raw).unwrap();
        assert!(
            !algorithm.is_snowball() || pairs.iter().any(|(sample, _, _)| *sample == algorithm),
            "{algorithm} has no sample word"
        );
    }

    for (algorithm, form_a, form_b) in pairs {
        let a = texts(form_a, algorithm, false);
        let b = texts(form_b, algorithm, false);
        assert_eq!(a, b, "{algorithm}: {form_a} vs {form_b}");
        assert!(!a.is_empty(), "{algorithm} produced empty tokens");

        let with_emoji = format!("🦀 {form_a}!");
        let tokens = tokenize(&with_emoji, algorithm, false).unwrap();
        assert_eq!(tokens.len(), 1, "{algorithm} emoji token count");
        assert_eq!(tokens[0].start, 2, "{algorithm} emoji char start");
        assert_eq!(
            tokens[0].len,
            form_a.chars().count() as u32,
            "{algorithm} emoji char len"
        );
    }
}

#[test]
fn irish_mutations_are_equivalent_to_their_base_forms() {
    let equivalents = [
        ("mBád", "bád"),
        ("Mbád", "bád"),
        ("MBÁD", "bád"),
        ("bhád", "bád"),
        ("gCú", "cú"),
        ("chú", "cú"),
        ("nDún", "dún"),
        ("dhún", "dún"),
        ("bhFaca", "faca"),
        ("Bhfaca", "faca"),
        ("fhaca", "faca"),
        ("nGort", "gort"),
        ("ghort", "gort"),
        ("bPáirc", "páirc"),
        ("pháirc", "páirc"),
        ("tSráid", "sráid"),
        ("TSráid", "sráid"),
        ("shráid", "sráid"),
        ("dTír", "tír"),
        ("thír", "tír"),
        ("nAthair", "athair"),
        ("d'fhág", "fág"),
        ("d'ól", "ól"),
        ("m'athair", "athair"),
        ("b'é", "é"),
        ("an t-uisce", "an uisce"),
        ("an tUisce", "an uisce"),
        ("an T-Uisce", "an uisce"),
        ("an t\u{2010}uisce", "an uisce"),
        ("an t\u{2011}uisce", "an uisce"),
        ("na hÉireann", "na éireann"),
        ("na h-áite", "na áite"),
        ("a h-aon", "a aon"),
    ];

    for (mutated, base) in equivalents {
        assert_eq!(
            texts(mutated, Algorithm::Irish, false),
            texts(base, Algorithm::Irish, false),
            "{mutated} vs {base}"
        );
    }
}

#[test]
fn irish_mutated_words_keep_capitals() {
    assert_eq!(
        texts(
            "mBád gCú nDún bhFaca nGort bPáirc tSráid dTír nAthair",
            Algorithm::Irish,
            true
        ),
        ["Bád", "Cú", "Dún", "Faca", "Gort", "Páirc", "Sráid", "Tír", "Athair"]
    );
    assert_eq!(
        texts("d'Fhág D'fhág d'Ól D'ól m'Athair b'Fhearr", Algorithm::Irish, true),
        ["Fág", "fág", "Ól", "ól", "Athair", "Fhearr"]
    );
    assert_eq!(
        texts("an tUisce an T-Uisce na hÉireann", Algorithm::Irish, true),
        ["an", "Uisce", "an", "Uisce", "na", "Éireann"]
    );
}

#[test]
fn irish_non_mutations_keep_their_leading_letter() {
    // Non-mutations must keep their leading letter.
    assert_eq!(
        texts("t-shirt t-8 tús hata", Algorithm::Irish, false),
        ["t", "sirt", "t", "8", "tús", "hata"]
    );
}

#[test]
fn catalan_geminated_l() {
    assert_eq!(
        texts("col·legi col.legi COL·LEGI", Algorithm::Catalan, false),
        ["col.leg", "col.leg", "col.leg"]
    );
    assert_eq!(
        texts("Col·legi COL·LEGI", Algorithm::Catalan, true),
        ["Col.leg", "COL.LEG"]
    );
}

#[test]
fn russian_and_ukrainian_letter_variants() {
    assert_eq!(
        texts("ёлка елка всё все", Algorithm::Russian, false),
        ["елк", "елк", "все", "все"]
    );
    assert_eq!(
        texts("П'ять ОБ'ЄКТ З'їзд Їжак Ґанок", Algorithm::Ukrainian, true),
        ["П'ят", "ОБ'ЄКТ", "З'їзд", "Їжак", "Ґанк"]
    );
}

#[test]
fn emoji_zwj_and_multibyte_char_offsets_are_exact() {
    let haystack = tokenize("👨\u{200d}👩\u{200d}👧 hello, — «world»!", Algorithm::English, false).unwrap();
    let spans: Vec<_> = haystack.iter().map(|t| (t.text.as_str(), t.start, t.len)).collect();
    assert_eq!(spans, [("hello", 6, 5), ("world", 16, 5)]);

    let needle = tokenize("world", Algorithm::English, false).unwrap();
    assert_eq!(
        find_match(&haystack, &needle, Algorithm::English, MatchMode::Exact, false),
        Some(MatchResult::Exact { offset: 16, len: 5 })
    );
}

#[test]
fn algorithm_enum_categories_and_discriminants_are_consistent() {
    assert!(!Algorithm::None.is_snowball());
    assert!(!Algorithm::None.is_cjk());
    assert!(!Algorithm::None.is_southeast_asian());

    for raw in (Algorithm::None as i8..).take_while(|&raw| Algorithm::try_from(raw).is_ok()) {
        let alg = Algorithm::try_from(raw).unwrap();
        assert_eq!(i8::from(alg), raw);
        assert!(!alg.to_string().is_empty());

        let buckets = [alg.is_snowball(), alg.is_cjk(), alg.is_southeast_asian()]
            .into_iter()
            .filter(|&b| b)
            .count();
        assert_eq!(buckets, usize::from(alg != Algorithm::None), "{alg}");
    }

    assert!(Algorithm::try_from(Algorithm::None as i8 - 1).is_err());
    assert!(Algorithm::try_from(Algorithm::LAST_DISCRIMINANT + 1).is_err());
}

#[test]
fn normalized_characters_keep_their_own_positions() {
    // `a` and an acute accent compose into one letter, and the `ﬁ` ligature expands into two.
    let tokens = tokenize("a\u{301}3\u{02bc}ﬁ", Algorithm::English, false).unwrap();
    let spans: Vec<_> = tokens.iter().map(|t| (t.text.as_str(), t.start, t.len)).collect();
    assert_eq!(spans, [("á3", 0, 3), ("fi", 4, 1)]);
}

#[test]
fn persian_standalone_kashida_produces_no_tokens() {
    assert!(tokenize("\u{640}", Algorithm::Persian, false).unwrap().is_empty());
}

#[test]
fn esperanto_all_caps_elisions_and_quoted_stas_keep_expected_text() {
    // Known limitation: a lone `L'` stays title case (`La`) even among all-caps words, because the all-caps elision rule
    // needs two or more uppercase letters in the word itself and does not look at its neighbours.
    assert_eq!(
        texts("UN' ANK' L'AMO L' MONDO", Algorithm::Esperanto, true),
        ["UNU", "ANKAŬ", "LA", "AM", "La", "MOND"]
    );
    assert_eq!(
        texts("'stas' kaj 'estas'", Algorithm::Esperanto, false),
        ["stas", "kaj", "est"]
    );
}

#[test]
fn serbian_digraphs_and_turkish_dotted_capital_restore_their_capitals() {
    assert_eq!(texts("љубав", Algorithm::Serbian, false), ["ljubav"]);
    assert_eq!(texts("İstanbul", Algorithm::Turkish, true), ["İstanbul"]);
}

#[test]
fn german_umlaut_spellings_restore_without_a_stray_e() {
    assert_eq!(texts("Haeuser", Algorithm::German, true), ["Haus"]);
    assert_eq!(texts("Häuser", Algorithm::German, true), ["Haus"]);
}

#[test]
fn esperanto_elisions_keep_their_positions_and_capitals() {
    let tokens = tokenize("l'hundo", Algorithm::Esperanto, false).unwrap();
    let spans: Vec<_> = tokens.iter().map(|t| (t.text.as_str(), t.start, t.len)).collect();
    assert_eq!(spans, [("la", 0, 1), ("hund", 2, 5)]);

    let tokens = tokenize("L'HUNDO", Algorithm::Esperanto, true).unwrap();
    let spans: Vec<_> = tokens.iter().map(|t| (t.text.as_str(), t.start, t.len)).collect();
    assert_eq!(spans, [("LA", 0, 1), ("HUND", 2, 5)]);

    assert_eq!(
        texts("Mi l' vidas", Algorithm::Esperanto, false),
        texts("Mi la vidas", Algorithm::Esperanto, false)
    );
    let tokens = tokenize("Mi l' vidas", Algorithm::Esperanto, false).unwrap();
    assert_eq!((tokens[1].start, tokens[1].len), (3, 1));

    let tokens = tokenize("'stas bela", Algorithm::Esperanto, false).unwrap();
    let positions: Vec<_> = tokens.iter().map(|t| (t.start, t.len)).collect();
    assert_eq!(positions, [(1, 4), (6, 4)]);

    let tokens = tokenize("famili' granda", Algorithm::Esperanto, false).unwrap();
    let positions: Vec<_> = tokens.iter().map(|t| (t.start, t.len)).collect();
    assert_eq!(positions, [(0, 6), (8, 6)]);

    // An all-caps elision keeps its capitals in uppercase.
    let caps = texts("FAMILI' GRANDA", Algorithm::Esperanto, true);
    assert_eq!(caps, texts("FAMILIO GRANDA", Algorithm::Esperanto, true));
    assert!(!caps[0].chars().any(char::is_lowercase), "{caps:?}");
}

#[test]
fn irish_hyphenated_mutation_prefixes_are_dropped_with_their_positions() {
    assert_eq!(
        texts("n-athair", Algorithm::Irish, false),
        texts("athair", Algorithm::Irish, false)
    );
    let tokens = tokenize("n-athair", Algorithm::Irish, false).unwrap();
    let positions: Vec<_> = tokens.iter().map(|t| (t.start, t.len)).collect();
    assert_eq!(positions, [(2, 6)]);

    assert_eq!(
        texts("h-Éire", Algorithm::Irish, false),
        texts("Éire", Algorithm::Irish, false)
    );
    let tokens = tokenize("h-Éire", Algorithm::Irish, false).unwrap();
    let positions: Vec<_> = tokens.iter().map(|t| (t.start, t.len)).collect();
    assert_eq!(positions, [(2, 4)]);
}

#[test]
fn russian_io_and_i_variants_fold_to_plain_letters() {
    for (variant, expected) in [("Ѐ", "е"), ("ѐ", "е"), ("Ѝ", "и"), ("ѝ", "и")] {
        assert_eq!(texts(variant, Algorithm::Russian, false), [expected], "{variant}");
    }
}

#[test]
fn elided_words_are_tokens_of_their_own() {
    let spans = |text: &str, algorithm| -> Vec<(String, u32, u32)> {
        tokenize(text, algorithm, false)
            .unwrap()
            .into_iter()
            .map(|t| (t.text, t.start, t.len))
            .collect()
    };
    assert_eq!(
        spans("l'homme", Algorithm::French),
        [("l".into(), 0, 1), ("homm".into(), 2, 5)]
    );
    assert_eq!(
        spans("nell\u{2019}Italia", Algorithm::Italian),
        [("nell".into(), 0, 4), ("ital".into(), 5, 6)]
    );

    let not_found = |haystack: &str, needle: &str, algorithm| {
        let haystack = tokenize(haystack, algorithm, false).unwrap();
        let needle = tokenize(needle, algorithm, false).unwrap();
        find_match(&haystack, &needle, algorithm, MatchMode::Exact, false).is_none()
    };
    assert!(not_found("Il habite à Paris", "jusqu'à", Algorithm::French));
    assert!(not_found("Antonio Rossi", "Sant'Antonio", Algorithm::Italian));
    assert!(not_found("È un altro", "tutt'altro", Algorithm::Italian));
    assert!(!not_found("È tutto altro", "tutt'altro", Algorithm::Italian));
}

#[test]
fn italian_and_portuguese_elisions_match_their_full_words() {
    let cases = [
        (Algorithm::Italian, "mezz'ora", "mezza ora"),
        (Algorithm::Italian, "quest'anno", "questo anno"),
        (Algorithm::Italian, "nessun'altra", "nessuna altra"),
        (Algorithm::Italian, "ciascun'altra", "ciascuna altra"),
        (Algorithm::Italian, "grand'uomo", "grande uomo"),
        (Algorithm::Italian, "dev'essere", "deve essere"),
        (Algorithm::Italian, "cos'è", "cosa è"),
        (Algorithm::Italian, "E' vero", "È vero"),
        (Algorithm::Italian, "e' vero", "è vero"),
        (Algorithm::Portuguese, "copo d'água", "copo de água"),
    ];

    for (algorithm, elided, full) in cases {
        let elided_tokens = texts(elided, algorithm, false);
        let full_tokens = texts(full, algorithm, false);
        // The Portuguese `de` stems on its own, so only the words after it are compared.
        assert_eq!(elided_tokens.last(), full_tokens.last(), "{elided} vs {full}");
        assert_eq!(elided_tokens.len(), full_tokens.len(), "{elided} vs {full}");
    }

    // `e` alone means "and", so only an apostrophe turns it into `è`.
    assert_ne!(
        texts("e vero", Algorithm::Italian, false),
        texts("è vero", Algorithm::Italian, false)
    );
    assert_eq!(
        texts("E' vero", Algorithm::Italian, true),
        texts("È vero", Algorithm::Italian, true)
    );
}

#[test]
fn dotted_capital_i_lowercases_to_plain_i_outside_turkish() {
    for algorithm in [Algorithm::English, Algorithm::Greek, Algorithm::Armenian] {
        assert_eq!(texts("İstanbul ISTANBUL", algorithm, false), ["istanbul", "istanbul"]);
    }

    for algorithm in [Algorithm::German, Algorithm::Greek, Algorithm::Armenian] {
        let haystack = tokenize("İstanbul", algorithm, true).unwrap();
        let needle = tokenize("Istanbul", algorithm, true).unwrap();
        assert!(find_match(&haystack, &needle, algorithm, MatchMode::Exact, true).is_some());
    }
}

#[test]
fn compatibility_forms_are_folded_before_segmenting() {
    let spans = |text: &str| -> Vec<(String, u32, u32)> {
        tokenize(text, Algorithm::English, false)
            .unwrap()
            .into_iter()
            .map(|t| (t.text, t.start, t.len))
            .collect()
    };
    assert_eq!(spans("CO₂ m²"), [("co2".into(), 0, 3), ("m2".into(), 4, 2)]);
    assert_eq!(texts("CO2 m2", Algorithm::English, false), ["co2", "m2"]);
    assert_eq!(spans("Ｈ₂Ｏ ℃"), [("h2o".into(), 0, 3), ("c".into(), 4, 1)]);
}

#[test]
fn catalan_bullet_and_hyphenation_point_join_geminated_l() {
    assert_eq!(
        texts(
            "col•legi COL•LEGI col\u{2027}legi el•la•vació",
            Algorithm::Catalan,
            false
        ),
        texts("col·legi COL·LEGI col·legi el·la•vació", Algorithm::Catalan, false)
    );
    // A bullet outside of `l•l` still separates words.
    assert_eq!(texts("a•b", Algorithm::Catalan, false), ["a", "b"]);
}

#[test]
fn combining_marks_after_a_space_are_words_without_the_space() {
    let spans = |text, algorithm| {
        tokenize(text, algorithm, false)
            .unwrap()
            .into_iter()
            .map(|token| (token.text, token.start, token.len))
            .collect::<Vec<_>>()
    };

    // UAX #29 attaches the mark to the space before it.
    assert_eq!(
        spans("hello \u{345}world", Algorithm::English),
        [("hello".into(), 0, 5), ("\u{345}".into(), 6, 1), ("world".into(), 7, 5)]
    );
    // The Arabic stemmer would strip a lone mark, which then stays as it is.
    assert_eq!(
        spans("كتاب \u{64b}", Algorithm::Arabic),
        [("كتاب".into(), 0, 4), ("\u{64b}".into(), 5, 1)]
    );
}

#[test]
fn stems_and_elided_parts_without_a_letter_are_not_tokens() {
    // The Arabic stemmer strips the kashida, leaving a bare mark.
    assert_eq!(texts("ـ\u{300}", Algorithm::Arabic, false), ["ـ\u{300}"]);
    // `՞` is no word to split off `L'`.
    assert_eq!(texts("L'\u{55e}", Algorithm::Catalan, false), ["l'\u{55e}"]);
    assert_eq!(texts("l'\u{55e}", Algorithm::Esperanto, false), ["l'\u{55e}"]);
}
