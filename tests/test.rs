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
            "amico arte amica",
        ),
        (Algorithm::Catalan, "l'home d\u{2019}aigua", "home aigua"),
        (
            Algorithm::English,
            "co\u{ad}operation e\u{2060}mail",
            "cooperation email",
        ),
        (Algorithm::English, "don\u{2bc}t \u{2bc}tis", "don't tis"),
        (Algorithm::Russian, "мо\u{301}ре", "море"),
        (Algorithm::Russian, "бо\u{300}льшой ше\u{300}сть", "большой шесть"),
        (
            Algorithm::Armenian,
            "Ի\u{55e}նչ ասա\u{55b} ապրե\u{55c}ս",
            "ինչ ասա ապրես",
        ),
        (Algorithm::Armenian, "և տերևները", "ԵՎ ՏԵՐԵՎՆԵՐԸ"),
        (
            Algorithm::Hindi,
            "क\u{94d}\u{200d}ष क\u{94d}\u{200c}ष",
            "क\u{94d}ष क\u{94d}ष",
        ),
        (
            Algorithm::Italian,
            "anch'io tutt'altro senz'altro nient'altro quand'ero",
            "io altro altro altro ero",
        ),
        (
            Algorithm::French,
            "jusqu'aux lorsqu'elle puisqu'on quoiqu'il",
            "aux elle on il",
        ),
        (Algorithm::Esperanto, "l' L\u{2019} l\u{2bc}", "la la la"),
        (
            Algorithm::Irish,
            "an t-uisce ár n\u{2010}athair",
            "AN tUISCE ár nAthair",
        ),
        (Algorithm::Irish, "AN T-UISCE", "an uisce"),
    ];

    for (algorithm, text, plain) in cases {
        assert_eq!(
            texts(text, algorithm, false),
            texts(plain, algorithm, false),
            "{algorithm:?} {text}"
        );
    }

    // A hyphenated `t` before a consonant is a word of its own, and `l'` is only dropped where it is elided.
    assert_eq!(texts("t-bone", Algorithm::Irish, false).len(), 2);
    assert_eq!(texts("L'Amico", Algorithm::Italian, true), ["Amic"]);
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
    assert_eq!(texts("DiJakarta", Algorithm::Indonesian, true), ["Jakarta"]);
    assert_eq!(texts("geWERKT", Algorithm::Dutch, true), ["WERK"]);
}

#[test]
fn greek_final_sigma_matches_permissively() {
    let haystack = tokenize("ΚΩΣ", Algorithm::Greek, true).unwrap();
    let needle = tokenize("κως", Algorithm::Greek, true).unwrap();

    assert!(find_match(&haystack, &needle, Algorithm::Greek, MatchMode::Exact, true).is_some());
}

#[test]
fn overlong_words_are_not_stemmed() {
    let word = "a".repeat(2000) + "ing";

    assert_eq!(texts(&word, Algorithm::English, false), [word.as_str()]);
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
        (Algorithm::Danish, "husene", "hus"),
        (Algorithm::Dutch, "huizen", "huis"),
        (Algorithm::DutchPorter, "lichamelijk", "licham"),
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
        (Algorithm::Porter, "generalizations", "gener"),
        (Algorithm::Portuguese, "computadores", "comput"),
        (Algorithm::Romanian, "naţiune", "națiun"),
        (Algorithm::Russian, "искусственный", "искусствен"),
        (Algorithm::Serbian, "градовима", "gradov"),
        (Algorithm::Spanish, "computadoras", "comput"),
        (Algorithm::Swedish, "flickorna", "flick"),
        (Algorithm::Tamil, "பள்ளிகளில்", "பள\u{bcd}ளி"),
        (Algorithm::Turkish, "evlerimizden", "ev"),
        (Algorithm::Yiddish, "ביכער", "ביכ"),
    ];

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
    assert_eq!(
        texts("de l'mondo", Algorithm::Esperanto, false),
        texts("de la mondo", Algorithm::Esperanto, false)
    );
    assert_eq!(
        texts("L'Amo", Algorithm::Esperanto, true),
        texts("La Amo", Algorithm::Esperanto, true)
    );
    assert_eq!(
        texts("l\u{201b}école c\u{201a}est", Algorithm::French, false),
        texts("l'école c'est", Algorithm::French, false)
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
        texts("יי\u{5b4}דיש יידיש הא\u{5b8}ב איז קען", Algorithm::Yiddish, false)
    );
}
