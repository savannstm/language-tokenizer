use super::*;

#[test]
fn algorithm_name_validates_discriminants() {
    let mut name_ptr = ptr::null();
    let mut name_len = 0;
    assert!(unsafe { lt_algorithm_name(LT_ALGORITHM_ENGLISH, &raw mut name_ptr, &raw mut name_len) });
    assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
    let name = unsafe { std::str::from_utf8(slice::from_raw_parts(name_ptr.cast::<u8>(), name_len)) }.unwrap();
    assert_eq!(name, "English");

    let mut parsed = LT_ALGORITHM_NONE;
    assert!(unsafe { lt_algorithm_from_name(c"earlymodernenglish".as_ptr(), LT_NUL_TERMINATED, &raw mut parsed) });
    assert_eq!(parsed, LT_ALGORITHM_EARLY_MODERN_ENGLISH);

    assert!(!unsafe { lt_algorithm_name(99, &raw mut name_ptr, &raw mut name_len) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
    assert!(!lt_algorithm_is_snowball(99));
    assert!(!lt_algorithm_is_cjk(99));
    assert!(!lt_algorithm_is_southeast_asian(99));
}

#[test]
fn algorithm_from_name_validates_input() {
    let mut parsed = LT_ALGORITHM_NONE;
    assert!(!unsafe { lt_algorithm_from_name(c"bogus".as_ptr(), 5, &raw mut parsed) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
    assert!(!unsafe { lt_algorithm_from_name(c"english".as_ptr(), 7, ptr::null_mut()) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
    lt_clear_error();
    assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
    assert_eq!(unsafe { CStr::from_ptr(lt_last_error_message()) }.to_bytes(), b"");
}

#[test]
fn tokenize_validates_inputs() {
    let mut list = ptr::null_mut();
    assert!(!unsafe { lt_tokenize(c"hi".as_ptr(), 2, 99, false, &raw mut list) });
    assert!(list.is_null());
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    assert!(!unsafe { lt_tokenize(ptr::null(), 1, LT_ALGORITHM_ENGLISH, false, &raw mut list) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    let invalid_utf8 = [0xFFu8, 0xFE];
    assert!(!unsafe {
        lt_tokenize(
            invalid_utf8.as_ptr().cast::<c_char>(),
            invalid_utf8.len(),
            LT_ALGORITHM_ENGLISH,
            false,
            &raw mut list,
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);

    assert!(!unsafe { lt_tokenize(c"hi".as_ptr(), 2, LT_ALGORITHM_ENGLISH, false, ptr::null_mut()) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    assert!(!unsafe { lt_tokenize(ptr::null(), 0, LT_ALGORITHM_NONE, false, &raw mut list) });
    assert_eq!(lt_last_error_code(), LtErrorCode::NoTokenizer);
}

#[cfg(feature = "count")]
#[test]
fn count_validates_inputs_and_counts() {
    let mut counts = LtCounts::default();
    assert!(!unsafe { lt_count(c"hi".as_ptr(), 2, 99, LT_CJK_MODE_OFFICE, &raw mut counts) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
    assert!(!unsafe { lt_count(c"hi".as_ptr(), 2, LT_ALGORITHM_NONE, 7, &raw mut counts) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
    assert!(!unsafe {
        lt_count(
            c"hi".as_ptr(),
            2,
            LT_ALGORITHM_NONE,
            LT_CJK_MODE_OFFICE,
            ptr::null_mut(),
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    let text = c"Don't stop. It's l'homme!";
    assert!(unsafe {
        lt_count(
            text.as_ptr(),
            LT_NUL_TERMINATED,
            LT_ALGORITHM_NONE,
            LT_CJK_MODE_OFFICE,
            &raw mut counts,
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
    assert_eq!(
        (
            counts.words,
            counts.chars,
            counts.chars_no_spaces,
            counts.sentences,
            counts.paragraphs
        ),
        (4, 25, 22, 2, 1)
    );
}

#[test]
fn algorithm_constants_name_their_variants() {
    macro_rules! check {
        ($($constant:ident => $variant:ident,)*) => {
            assert_eq!([$($constant),*].len(), LT_ALGORITHM_COUNT);
            $(assert_eq!($constant, Algorithm::$variant as LtAlgorithm);)*
        };
    }
    check! {
        LT_ALGORITHM_NONE => None,
        LT_ALGORITHM_ARABIC => Arabic,
        LT_ALGORITHM_ARMENIAN => Armenian,
        LT_ALGORITHM_BASQUE => Basque,
        LT_ALGORITHM_CATALAN => Catalan,
        LT_ALGORITHM_CZECH => Czech,
        LT_ALGORITHM_DANISH => Danish,
        LT_ALGORITHM_DUTCH => Dutch,
        LT_ALGORITHM_DUTCH_PORTER => DutchPorter,
        LT_ALGORITHM_EARLY_MODERN_ENGLISH => EarlyModernEnglish,
        LT_ALGORITHM_ENGLISH => English,
        LT_ALGORITHM_ESPERANTO => Esperanto,
        LT_ALGORITHM_ESTONIAN => Estonian,
        LT_ALGORITHM_FINNISH => Finnish,
        LT_ALGORITHM_FRENCH => French,
        LT_ALGORITHM_GERMAN => German,
        LT_ALGORITHM_GREEK => Greek,
        LT_ALGORITHM_HINDI => Hindi,
        LT_ALGORITHM_HUNGARIAN => Hungarian,
        LT_ALGORITHM_INDONESIAN => Indonesian,
        LT_ALGORITHM_IRISH => Irish,
        LT_ALGORITHM_ITALIAN => Italian,
        LT_ALGORITHM_LITHUANIAN => Lithuanian,
        LT_ALGORITHM_LOVINS => Lovins,
        LT_ALGORITHM_NEPALI => Nepali,
        LT_ALGORITHM_NORWEGIAN => Norwegian,
        LT_ALGORITHM_PERSIAN => Persian,
        LT_ALGORITHM_POLISH => Polish,
        LT_ALGORITHM_PORTER => Porter,
        LT_ALGORITHM_PORTUGUESE => Portuguese,
        LT_ALGORITHM_ROMANIAN => Romanian,
        LT_ALGORITHM_RUSSIAN => Russian,
        LT_ALGORITHM_SERBIAN => Serbian,
        LT_ALGORITHM_SESOTHO => Sesotho,
        LT_ALGORITHM_SPANISH => Spanish,
        LT_ALGORITHM_SWEDISH => Swedish,
        LT_ALGORITHM_TAMIL => Tamil,
        LT_ALGORITHM_TURKISH => Turkish,
        LT_ALGORITHM_UKRAINIAN => Ukrainian,
        LT_ALGORITHM_YIDDISH => Yiddish,
        LT_ALGORITHM_JAPANESE => Japanese,
        LT_ALGORITHM_CHINESE => Chinese,
        LT_ALGORITHM_KOREAN => Korean,
        LT_ALGORITHM_THAI => Thai,
        LT_ALGORITHM_BURMESE => Burmese,
        LT_ALGORITHM_LAO => Lao,
        LT_ALGORITHM_KHMER => Khmer,
    }
}

#[test]
fn null_helpers_accept_null_pointers() {
    unsafe {
        lt_tokens_free(ptr::null_mut());
        lt_matches_free(ptr::null_mut());
    }
    assert_eq!(unsafe { lt_tokens_len(ptr::null()) }, 0);
    assert!(unsafe { lt_tokens_data(ptr::null()) }.is_null());
    assert_eq!(unsafe { lt_matches_len(ptr::null()) }, 0);
    assert!(unsafe { lt_matches_data(ptr::null()) }.is_null());
}

#[test]
fn dictionary_setters_validate_inputs() {
    let mut applied = true;
    assert!(!unsafe { lt_set_japanese_embedded_dictionary(99, &raw mut applied) });
    assert!(!applied);
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    applied = true;
    assert!(!unsafe { lt_set_dictionary_path(99, c"/tmp".as_ptr(), &raw mut applied) });
    assert!(!applied);
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    applied = true;
    let bad_path = [0xFFu8, 0];
    assert!(!unsafe {
        lt_set_dictionary_path(
            LT_ALGORITHM_JAPANESE,
            bad_path.as_ptr().cast::<c_char>(),
            &raw mut applied,
        )
    });
    assert!(!applied);
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);

    applied = true;
    assert!(!unsafe { lt_set_dictionary_bundle(99, ptr::null(), 0, &raw mut applied) });
    assert!(!applied);
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    applied = true;
    assert!(!unsafe { lt_set_dictionary_bundle(LT_ALGORITHM_JAPANESE, ptr::null(), 4, &raw mut applied) });
    assert!(!applied);
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    #[cfg(all(feature = "lindera-bundle", feature = "japanese-lindera"))]
    {
        applied = true;
        assert!(!unsafe { lt_set_dictionary_bundle(LT_ALGORITHM_JAPANESE, b"bad".as_ptr(), 3, &raw mut applied) });
        assert!(!applied);
        assert_eq!(lt_last_error_code(), LtErrorCode::NoDictionary);
        assert!(unsafe { lt_set_dictionary_bundle(LT_ALGORITHM_JAPANESE, ptr::null(), 0, &raw mut applied) });
        assert!(applied);
    }

    #[cfg(not(all(
        feature = "lindera-bundle",
        any(
            feature = "japanese-lindera",
            feature = "chinese-lindera",
            feature = "korean-lindera"
        )
    )))]
    {
        applied = true;
        assert!(unsafe { lt_set_dictionary_bundle(LT_ALGORITHM_JAPANESE, ptr::null(), 0, &raw mut applied) });
        assert!(!applied);
    }

    #[cfg(feature = "japanese-lindera")]
    {
        assert!(unsafe { lt_set_japanese_embedded_dictionary(LT_JAPANESE_DICTIONARY_KIND_IPADIC, &raw mut applied) });
        assert!(applied);
        assert!(unsafe { lt_set_dictionary_path(LT_ALGORITHM_JAPANESE, c"/tmp/dict".as_ptr(), &raw mut applied) });
        assert!(applied);
        assert!(unsafe { lt_set_dictionary_path(LT_ALGORITHM_JAPANESE, ptr::null(), &raw mut applied) });
        assert!(applied);
    }
}

#[test]
fn match_validates_inputs() {
    let tok = LtToken {
        text: c"cat".as_ptr(),
        text_len: 3,
        start: u32::MAX,
        len: 1,
    };
    let mut matched = LtMatchResult {
        kind: LtMatchKind::Exact,
        offset: 0,
        len: 0,
        score: 0.0,
    };
    assert!(!unsafe {
        lt_find_match(
            &raw const tok,
            1,
            &raw const tok,
            1,
            LT_ALGORITHM_ENGLISH,
            LtMatchMode {
                kind: 99,
                threshold: 0.5,
            },
            false,
            &raw mut matched,
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    for threshold in [f64::NAN, f64::INFINITY, -0.1, 1.5] {
        assert!(!unsafe {
            lt_find_match(
                &raw const tok,
                1,
                &raw const tok,
                1,
                LT_ALGORITHM_ENGLISH,
                LtMatchMode {
                    kind: LT_MATCH_MODE_KIND_FUZZY,
                    threshold,
                },
                false,
                &raw mut matched,
            )
        });
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
    }
}

#[test]
fn exact_match_saturates_u32_offsets() {
    let tok = LtToken {
        text: c"cat".as_ptr(),
        text_len: 3,
        start: u32::MAX,
        len: 1,
    };
    let mut matched = LtMatchResult {
        kind: LtMatchKind::Exact,
        offset: 0,
        len: 0,
        score: 0.0,
    };
    assert!(unsafe {
        lt_find_match(
            &raw const tok,
            1,
            &raw const tok,
            1,
            LT_ALGORITHM_ENGLISH,
            LtMatchMode {
                kind: LT_MATCH_MODE_KIND_EXACT,
                threshold: 0.0,
            },
            false,
            &raw mut matched,
        )
    });
    assert_eq!(matched.offset, u32::MAX);
    assert_eq!(matched.len, 0);
}

#[test]
fn match_validates_token_slices() {
    let tok = LtToken {
        text: c"cat".as_ptr(),
        text_len: 3,
        start: u32::MAX,
        len: 1,
    };
    let mut matched = LtMatchResult {
        kind: LtMatchKind::Exact,
        offset: 0,
        len: 0,
        score: 0.0,
    };
    assert!(!unsafe {
        lt_find_match(
            ptr::null(),
            1,
            &raw const tok,
            1,
            LT_ALGORITHM_ENGLISH,
            LtMatchMode {
                kind: LT_MATCH_MODE_KIND_EXACT,
                threshold: 0.0,
            },
            false,
            &raw mut matched,
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    let null_text_tok = LtToken {
        text: ptr::null(),
        text_len: 1,
        start: 0,
        len: 1,
    };
    assert!(!unsafe {
        lt_find_match(
            &raw const null_text_tok,
            1,
            &raw const tok,
            1,
            LT_ALGORITHM_ENGLISH,
            LtMatchMode {
                kind: LT_MATCH_MODE_KIND_EXACT,
                threshold: 0.0,
            },
            false,
            &raw mut matched,
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    let invalid_utf8 = [0xFFu8, 0xFE];
    let bad_utf8_tok = LtToken {
        text: invalid_utf8.as_ptr().cast::<c_char>(),
        text_len: invalid_utf8.len(),
        start: 0,
        len: 1,
    };
    let mut all_matches = ptr::null_mut();
    assert!(!unsafe {
        lt_find_all_matches(
            &raw const bad_utf8_tok,
            1,
            &raw const tok,
            1,
            LT_ALGORITHM_ENGLISH,
            LtMatchMode {
                kind: LT_MATCH_MODE_KIND_EXACT,
                threshold: 0.0,
            },
            false,
            &raw mut all_matches,
        )
    });
    assert!(all_matches.is_null());
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);

    assert!(unsafe {
        lt_find_match(
            ptr::null(),
            0,
            ptr::null(),
            0,
            LT_ALGORITHM_ENGLISH,
            LtMatchMode {
                kind: LT_MATCH_MODE_KIND_EXACT,
                threshold: 0.0,
            },
            false,
            &raw mut matched,
        )
    });
    assert_eq!(matched.offset, LT_NO_MATCH);
}

#[cfg(feature = "snowball")]
#[test]
fn find_match_covers_exact_fuzzy_both_and_permissive() {
    let mut hay = ptr::null_mut();
    let mut ndl = ptr::null_mut();
    assert!(unsafe {
        lt_tokenize(
            c"Running Foxes and colour".as_ptr(),
            LT_NUL_TERMINATED,
            LT_ALGORITHM_ENGLISH,
            true,
            &raw mut hay,
        )
    });
    assert!(unsafe {
        lt_tokenize(
            c"running foxes".as_ptr(),
            LT_NUL_TERMINATED,
            LT_ALGORITHM_ENGLISH,
            true,
            &raw mut ndl,
        )
    });

    let mut matched = LtMatchResult {
        kind: LtMatchKind::Exact,
        offset: 0,
        len: 0,
        score: 0.0,
    };
    let exact = LtMatchMode {
        kind: LT_MATCH_MODE_KIND_EXACT,
        threshold: 0.0,
    };
    assert!(unsafe {
        lt_find_match(
            lt_tokens_data(hay),
            lt_tokens_len(hay),
            lt_tokens_data(ndl),
            lt_tokens_len(ndl),
            LT_ALGORITHM_ENGLISH,
            exact,
            false,
            &raw mut matched,
        )
    });
    assert_eq!(matched.offset, LT_NO_MATCH);

    assert!(unsafe {
        lt_find_match(
            lt_tokens_data(hay),
            lt_tokens_len(hay),
            lt_tokens_data(ndl),
            lt_tokens_len(ndl),
            LT_ALGORITHM_ENGLISH,
            exact,
            true,
            &raw mut matched,
        )
    });
    assert_eq!(matched.kind, LtMatchKind::Exact);
    assert_eq!((matched.offset, matched.len), (0, 13));

    let color_tok = LtToken {
        text: c"color".as_ptr(),
        text_len: LT_NUL_TERMINATED,
        start: 0,
        len: 5,
    };
    let both = LtMatchMode {
        kind: LT_MATCH_MODE_KIND_BOTH,
        threshold: 0.8,
    };
    assert!(unsafe {
        lt_find_match(
            lt_tokens_data(hay),
            lt_tokens_len(hay),
            &raw const color_tok,
            1,
            LT_ALGORITHM_ENGLISH,
            both,
            false,
            &raw mut matched,
        )
    });
    assert_eq!(matched.kind, LtMatchKind::Fuzzy);
    assert_eq!((matched.offset, matched.len), (18, 6));
    assert!(matched.score >= 0.8);

    unsafe {
        lt_tokens_free(ndl);
        lt_tokens_free(hay);
    }
}

#[cfg(feature = "snowball")]
#[test]
fn tokenize_and_find_all_matches_round_trip() {
    let mut hay = ptr::null_mut();
    let mut ndl = ptr::null_mut();
    assert!(unsafe {
        lt_tokenize(
            c"a a a".as_ptr(),
            LT_NUL_TERMINATED,
            LT_ALGORITHM_ENGLISH,
            false,
            &raw mut hay,
        )
    });
    assert!(unsafe { lt_tokenize(c"a a".as_ptr(), 3, LT_ALGORITHM_ENGLISH, false, &raw mut ndl) });

    let mut matches = ptr::null_mut();
    assert!(unsafe {
        lt_find_all_matches(
            lt_tokens_data(hay),
            lt_tokens_len(hay),
            lt_tokens_data(ndl),
            lt_tokens_len(ndl),
            LT_ALGORITHM_ENGLISH,
            LtMatchMode {
                kind: LT_MATCH_MODE_KIND_EXACT,
                threshold: 0.0,
            },
            false,
            &raw mut matches,
        )
    });
    assert_eq!(unsafe { lt_matches_len(matches) }, 2);
    let slice = unsafe { slice::from_raw_parts(lt_matches_data(matches), lt_matches_len(matches)) };
    assert_eq!((slice[0].offset, slice[0].len), (0, 3));
    assert_eq!((slice[1].offset, slice[1].len), (2, 3));

    unsafe {
        lt_matches_free(matches);
        lt_tokens_free(ndl);
        lt_tokens_free(hay);
    }
}

#[test]
fn algorithm_name_accepts_either_null_output() {
    let mut name_len = 0;
    assert!(unsafe { lt_algorithm_name(LT_ALGORITHM_ENGLISH, ptr::null_mut(), &raw mut name_len) });
    assert_eq!(name_len, 7);

    let mut name_ptr = ptr::null();
    assert!(unsafe { lt_algorithm_name(LT_ALGORITHM_ENGLISH, &raw mut name_ptr, ptr::null_mut()) });
    assert_eq!(unsafe { CStr::from_ptr(name_ptr) }.to_bytes(), b"English");

    assert!(unsafe { lt_algorithm_name(LT_ALGORITHM_ENGLISH, ptr::null_mut(), ptr::null_mut()) });
    assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
}

#[test]
fn algorithm_from_name_rejects_invalid_utf8() {
    let mut parsed = LT_ALGORITHM_NONE;
    let invalid = [0xFFu8, 0];
    assert!(!unsafe { lt_algorithm_from_name(invalid.as_ptr().cast::<c_char>(), LT_NUL_TERMINATED, &raw mut parsed) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);

    assert!(!unsafe { lt_algorithm_from_name(invalid.as_ptr().cast::<c_char>(), 1, &raw mut parsed) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);
    assert_eq!(parsed, LT_ALGORITHM_NONE);
}

#[test]
fn last_error_message_names_the_failing_value() {
    assert!(!unsafe { lt_algorithm_name(99, ptr::null_mut(), ptr::null_mut()) });
    let message = unsafe { CStr::from_ptr(lt_last_error_message()) }.to_str().unwrap();
    assert!(message.contains("99"), "{message}");

    lt_clear_error();
    assert_eq!(unsafe { CStr::from_ptr(lt_last_error_message()) }.to_bytes(), b"");
}

#[cfg(feature = "japanese-lindera")]
#[test]
fn dictionary_setters_accept_null_out_applied() {
    assert!(unsafe { lt_set_dictionary_path(LT_ALGORITHM_JAPANESE, c"/tmp/dict".as_ptr(), ptr::null_mut()) });
    assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
    assert!(unsafe { lt_set_dictionary_path(LT_ALGORITHM_JAPANESE, ptr::null(), ptr::null_mut()) });

    assert!(unsafe { lt_set_japanese_embedded_dictionary(LT_JAPANESE_DICTIONARY_KIND_IPADIC, ptr::null_mut()) });
    assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
}

#[cfg(feature = "japanese-lindera")]
#[test]
fn japanese_embedded_dictionary_setter_accepts_each_kind() {
    let mut applied = false;
    for kind in [
        LT_JAPANESE_DICTIONARY_KIND_IPADIC_NEOLOGD,
        LT_JAPANESE_DICTIONARY_KIND_UNIDIC,
    ] {
        assert!(unsafe { lt_set_japanese_embedded_dictionary(kind, &raw mut applied) });
        assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
    }
}

#[cfg(all(feature = "japanese-lindera", feature = "lindera-bundle"))]
#[test]
fn dictionary_bundle_setter_accepts_null_out_applied_and_rejects_truncated_zip() {
    assert!(unsafe { lt_set_dictionary_bundle(LT_ALGORITHM_JAPANESE, ptr::null(), 0, ptr::null_mut()) });
    assert_eq!(lt_last_error_code(), LtErrorCode::Ok);

    let truncated = b"PK\x03\x04truncated";
    let mut applied = true;
    assert!(!unsafe {
        lt_set_dictionary_bundle(
            LT_ALGORITHM_JAPANESE,
            truncated.as_ptr(),
            truncated.len(),
            &raw mut applied,
        )
    });
    assert!(!applied);
    assert_eq!(lt_last_error_code(), LtErrorCode::NoDictionary);
}

#[cfg(feature = "snowball")]
#[test]
fn find_match_fuzzy_mode_reports_fuzzy_kind() {
    let mut hay = ptr::null_mut();
    assert!(unsafe {
        lt_tokenize(
            c"colour".as_ptr(),
            LT_NUL_TERMINATED,
            LT_ALGORITHM_ENGLISH,
            true,
            &raw mut hay,
        )
    });

    let color = LtToken {
        text: c"color".as_ptr(),
        text_len: LT_NUL_TERMINATED,
        start: 0,
        len: 5,
    };
    let mut matched = LtMatchResult {
        kind: LtMatchKind::Exact,
        offset: 0,
        len: 0,
        score: 0.0,
    };
    let fuzzy = LtMatchMode {
        kind: LT_MATCH_MODE_KIND_FUZZY,
        threshold: 0.8,
    };
    assert!(unsafe {
        lt_find_match(
            lt_tokens_data(hay),
            lt_tokens_len(hay),
            &raw const color,
            1,
            LT_ALGORITHM_ENGLISH,
            fuzzy,
            false,
            &raw mut matched,
        )
    });
    assert_eq!(matched.kind, LtMatchKind::Fuzzy);
    assert!(matched.score >= 0.8);

    unsafe { lt_tokens_free(hay) };
}

#[test]
fn find_calls_reject_bad_arguments_before_matching() {
    let tok = LtToken {
        text: c"cat".as_ptr(),
        text_len: 3,
        start: 0,
        len: 1,
    };
    let exact = LtMatchMode {
        kind: LT_MATCH_MODE_KIND_EXACT,
        threshold: 0.0,
    };
    let bad_kind = LtMatchMode {
        kind: 99,
        threshold: 0.0,
    };
    let mut matched = LtMatchResult {
        kind: LtMatchKind::Exact,
        offset: 0,
        len: 0,
        score: 0.0,
    };

    assert!(!unsafe {
        lt_find_match(
            &raw const tok,
            1,
            &raw const tok,
            1,
            LT_ALGORITHM_ENGLISH,
            exact,
            false,
            ptr::null_mut(),
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    assert!(!unsafe { lt_find_match(&raw const tok, 1, &raw const tok, 1, 99, exact, false, &raw mut matched) });
    assert_eq!(
        (lt_last_error_code(), matched.offset),
        (LtErrorCode::InvalidArgument, LT_NO_MATCH)
    );

    assert!(!unsafe {
        lt_find_match(
            &raw const tok,
            1,
            &raw const tok,
            1,
            LT_ALGORITHM_ENGLISH,
            bad_kind,
            false,
            &raw mut matched,
        )
    });
    assert_eq!(
        (lt_last_error_code(), matched.offset),
        (LtErrorCode::InvalidArgument, LT_NO_MATCH)
    );

    let mut all = ptr::null_mut();
    assert!(!unsafe {
        lt_find_all_matches(
            &raw const tok,
            1,
            &raw const tok,
            1,
            LT_ALGORITHM_ENGLISH,
            exact,
            false,
            ptr::null_mut(),
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    assert!(!unsafe { lt_find_all_matches(&raw const tok, 1, &raw const tok, 1, 99, exact, false, &raw mut all) });
    assert!(all.is_null());
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    assert!(!unsafe {
        lt_find_all_matches(
            &raw const tok,
            1,
            &raw const tok,
            1,
            LT_ALGORITHM_ENGLISH,
            bad_kind,
            false,
            &raw mut all,
        )
    });
    assert!(all.is_null());
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
}

#[cfg(feature = "snowball")]
#[test]
fn empty_results_have_zero_length_and_null_data() {
    let mut list = ptr::null_mut();
    assert!(unsafe { lt_tokenize(c"".as_ptr(), 0, LT_ALGORITHM_ENGLISH, false, &raw mut list) });
    assert!(!list.is_null());
    assert_eq!(unsafe { lt_tokens_len(list) }, 0);
    assert!(unsafe { lt_tokens_data(list) }.is_null());
    unsafe { lt_tokens_free(list) };

    let cat = LtToken {
        text: c"cat".as_ptr(),
        text_len: LT_NUL_TERMINATED,
        start: 0,
        len: 3,
    };
    let dog = LtToken {
        text: c"dog".as_ptr(),
        text_len: LT_NUL_TERMINATED,
        start: 0,
        len: 3,
    };
    let exact = LtMatchMode {
        kind: LT_MATCH_MODE_KIND_EXACT,
        threshold: 0.0,
    };
    let mut matches = ptr::null_mut();
    assert!(unsafe {
        lt_find_all_matches(
            &raw const cat,
            1,
            &raw const dog,
            1,
            LT_ALGORITHM_ENGLISH,
            exact,
            false,
            &raw mut matches,
        )
    });
    assert_eq!(unsafe { lt_matches_len(matches) }, 0);
    assert!(unsafe { lt_matches_data(matches) }.is_null());
    unsafe { lt_matches_free(matches) };
}

#[test]
fn rejects_oversized_lengths_null_nul_terminated_and_truncates_long_name_errors() {
    let mut list = ptr::null_mut();
    assert!(!unsafe {
        lt_tokenize(
            c"hello".as_ptr(),
            usize::MAX - 1,
            LT_ALGORITHM_ENGLISH,
            false,
            &raw mut list,
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    assert!(!unsafe {
        lt_tokenize(
            ptr::null(),
            LT_NUL_TERMINATED,
            LT_ALGORITHM_ENGLISH,
            false,
            &raw mut list,
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    let mut alg = LT_ALGORITHM_NONE;
    assert!(!unsafe { lt_algorithm_from_name(ptr::null(), LT_NUL_TERMINATED, &raw mut alg) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
    assert!(!unsafe { lt_algorithm_from_name(ptr::null(), 0, &raw mut alg) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    let long_name = "x".repeat(200);
    assert!(!unsafe { lt_algorithm_from_name(long_name.as_ptr().cast(), long_name.len(), &raw mut alg) });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
    let msg = unsafe { CStr::from_ptr(lt_last_error_message()) }.to_str().unwrap();
    assert!(msg.len() < 120, "error message should be truncated: {msg}");

    let tok = LtToken {
        text: c"a".as_ptr(),
        text_len: 1,
        start: 0,
        len: 1,
    };
    let exact = LtMatchMode {
        kind: LT_MATCH_MODE_KIND_EXACT,
        threshold: 0.0,
    };
    let mut out = LtMatchResult {
        kind: LtMatchKind::Exact,
        offset: 0,
        len: 0,
        score: 0.0,
    };
    assert!(!unsafe {
        lt_find_match(
            &raw const tok,
            LT_NUL_TERMINATED,
            &raw const tok,
            1,
            LT_ALGORITHM_ENGLISH,
            exact,
            false,
            &raw mut out,
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    let mut applied = false;
    let byte = 0u8;
    assert!(!unsafe {
        lt_set_dictionary_bundle(
            LT_ALGORITHM_JAPANESE,
            &raw const byte,
            LT_NUL_TERMINATED,
            &raw mut applied,
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    // Subsequent succeeding call clears the previous error state.
    assert!(unsafe { lt_algorithm_from_name(c"english".as_ptr(), LT_NUL_TERMINATED, &raw mut alg) });
    assert_eq!(alg, LT_ALGORITHM_ENGLISH);
    assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
}

#[cfg(not(feature = "japanese-lindera"))]
#[test]
fn dictionary_setters_do_not_apply_without_japanese_lindera() {
    let mut applied = true;
    assert!(unsafe { lt_set_dictionary_path(LT_ALGORITHM_JAPANESE, c"/tmp".as_ptr(), &raw mut applied) });
    assert!(!applied);

    applied = true;
    assert!(unsafe { lt_set_japanese_embedded_dictionary(LT_JAPANESE_DICTIONARY_KIND_IPADIC, &raw mut applied) });
    assert!(!applied);
}

#[test]
fn find_all_matches_handles_fuzzy_both_permissive_and_errors() {
    let hay = [
        LtToken {
            text: c"Colour".as_ptr(),
            text_len: LT_NUL_TERMINATED,
            start: 0,
            len: 6,
        },
        LtToken {
            text: c"Color".as_ptr(),
            text_len: LT_NUL_TERMINATED,
            start: 7,
            len: 5,
        },
    ];
    let ndl = [LtToken {
        text: c"color".as_ptr(),
        text_len: LT_NUL_TERMINATED,
        start: 0,
        len: 5,
    }];
    let mut matches = ptr::null_mut();

    let both = LtMatchMode {
        kind: LT_MATCH_MODE_KIND_BOTH,
        threshold: 0.75,
    };
    assert!(unsafe {
        lt_find_all_matches(
            hay.as_ptr(),
            hay.len(),
            ndl.as_ptr(),
            ndl.len(),
            LT_ALGORITHM_ENGLISH,
            both,
            true,
            &raw mut matches,
        )
    });
    assert_eq!(unsafe { lt_matches_len(matches) }, 2);
    let slice = unsafe { slice::from_raw_parts(lt_matches_data(matches), lt_matches_len(matches)) };
    assert_eq!(slice[0].kind, LtMatchKind::Fuzzy);
    assert_eq!(slice[0].offset, 0);
    assert_eq!(slice[1].kind, LtMatchKind::Exact);
    assert_eq!(slice[1].offset, 7);
    unsafe { lt_matches_free(matches) };

    let bad_threshold = LtMatchMode {
        kind: LT_MATCH_MODE_KIND_FUZZY,
        threshold: 1.5,
    };
    assert!(!unsafe {
        lt_find_all_matches(
            hay.as_ptr(),
            hay.len(),
            ndl.as_ptr(),
            ndl.len(),
            LT_ALGORITHM_ENGLISH,
            bad_threshold,
            false,
            &raw mut matches,
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);

    let bad_utf8 = [0xFFu8, 0xFEu8];
    let bad_tok = LtToken {
        text: bad_utf8.as_ptr().cast(),
        text_len: bad_utf8.len(),
        start: 0,
        len: 2,
    };
    assert!(!unsafe {
        lt_find_all_matches(
            hay.as_ptr(),
            hay.len(),
            &raw const bad_tok,
            1,
            LT_ALGORITHM_ENGLISH,
            both,
            false,
            &raw mut matches,
        )
    });
    assert_eq!(lt_last_error_code(), LtErrorCode::InvalidUtf8);
}

#[cfg(feature = "snowball")]
#[test]
fn find_in_a_token_list_matches_the_array_functions() {
    let mut haystack = ptr::null_mut();
    let mut needle = ptr::null_mut();
    unsafe {
        assert!(lt_tokenize(
            c"cats and more cats".as_ptr(),
            LT_NUL_TERMINATED,
            LT_ALGORITHM_ENGLISH,
            false,
            &raw mut haystack
        ));
        assert!(lt_tokenize(
            c"cat".as_ptr(),
            LT_NUL_TERMINATED,
            LT_ALGORITHM_ENGLISH,
            false,
            &raw mut needle
        ));
    }
    let mode = LtMatchMode {
        kind: LT_MATCH_MODE_KIND_EXACT,
        threshold: 0.0,
    };
    let mut first = MISS;
    let mut direct = MISS;
    let mut all = ptr::null_mut();
    unsafe {
        let (hay_items, hay_len) = (lt_tokens_data(haystack), lt_tokens_len(haystack));
        let (ndl_items, ndl_len) = (lt_tokens_data(needle), lt_tokens_len(needle));
        assert!(lt_find_match_in(
            haystack,
            ndl_items,
            ndl_len,
            LT_ALGORITHM_ENGLISH,
            mode,
            false,
            &raw mut first
        ));
        assert!(lt_find_match(
            hay_items,
            hay_len,
            ndl_items,
            ndl_len,
            LT_ALGORITHM_ENGLISH,
            mode,
            false,
            &raw mut direct
        ));
        assert_eq!((first.offset, first.len), (direct.offset, direct.len));
        assert_eq!((first.offset, first.len), (0, 4));

        assert!(lt_find_all_matches_in(
            haystack,
            ndl_items,
            ndl_len,
            LT_ALGORITHM_ENGLISH,
            mode,
            false,
            &raw mut all
        ));
        assert_eq!(lt_matches_len(all), 2);
        lt_matches_free(all);

        assert!(!lt_find_match_in(
            ptr::null(),
            ndl_items,
            ndl_len,
            LT_ALGORITHM_ENGLISH,
            mode,
            false,
            &raw mut first
        ));
        assert_eq!(first.offset, LT_NO_MATCH);
        assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
        assert!(!lt_find_all_matches_in(
            ptr::null(),
            ndl_items,
            ndl_len,
            LT_ALGORITHM_ENGLISH,
            mode,
            false,
            &raw mut all
        ));
        assert!(all.is_null());

        lt_tokens_free(haystack);
        lt_tokens_free(needle);
    }
}
