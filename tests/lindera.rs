#![cfg(any(
    feature = "japanese-lindera",
    feature = "chinese-lindera",
    feature = "korean-lindera"
))]

use language_tokenizer::{Algorithm, Error, tokenize};

/// Runs each Lindera test case in its own subprocess so process-global `OnceLock` dictionary state is isolated.
fn run_isolated(case: &str, body: fn()) {
    const CHILD_ENV: &str = "LT_LINDERA_ISOLATED_CASE";
    if std::env::var_os(CHILD_ENV).as_deref() == Some(std::ffi::OsStr::new(case)) {
        body();
        return;
    }

    let exe = std::env::current_exe().expect("failed to locate test executable");
    let output = std::process::Command::new(exe)
        .env(CHILD_ENV, case)
        .args(["--exact", case, "--include-ignored", "--nocapture"])
        .output()
        .expect("failed to spawn isolated Lindera test subprocess");

    assert!(
        output.status.success(),
        "isolated test `{case}` failed ({}):\n{}\n{}",
        output.status,
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

fn assert_tokens(text: &str, algorithm: Algorithm, case_sensitive: bool, expected: &[(&str, u32, u32)]) {
    let tokens = tokenize(text, algorithm, case_sensitive).unwrap();
    let actual: Vec<_> = tokens.iter().map(|t| (t.text.as_str(), t.start, t.len)).collect();
    assert_eq!(actual, expected);
}

/// The error must name the exact directory that was set.
#[cfg(feature = "japanese-lindera")]
fn assert_loads_from(algorithm: Algorithm, text: &str, path: &str) {
    let result = tokenize(text, algorithm, false);

    assert!(
        matches!(&result, Err(Error::NoDictionary(failed, cause)) if *failed == algorithm && cause.contains(path)),
        "{result:?}"
    );
}

#[cfg(feature = "japanese-lindera")]
#[test]
fn missing_japanese_path_is_no_dictionary() {
    run_isolated("missing_japanese_path_is_no_dictionary", || {
        use language_tokenizer::set_dictionary_path;
        use std::path::PathBuf;

        let path = "/nonexistent/a#b";

        // The last path wins while no dictionary has loaded, even after a failed load.
        assert!(set_dictionary_path(Algorithm::Japanese, Some(PathBuf::from("/other"))));
        assert_loads_from(Algorithm::Japanese, "日本語", "/other");
        assert!(set_dictionary_path(Algorithm::Japanese, Some(PathBuf::from(path))));

        assert_loads_from(Algorithm::Japanese, "日本語", path);
    });
}

#[cfg(all(feature = "japanese-lindera", feature = "chinese-lindera"))]
#[test]
fn relative_chinese_path_is_kept() {
    run_isolated("relative_chinese_path_is_kept", || {
        use language_tokenizer::set_dictionary_path;
        use std::path::PathBuf;

        let path = "nonexistent-relative/dictionary";
        set_dictionary_path(Algorithm::Chinese, Some(PathBuf::from(path)));

        assert_loads_from(Algorithm::Chinese, "中文", path);
    });
}

#[cfg(all(feature = "japanese-lindera", feature = "korean-lindera"))]
#[test]
fn percent_in_korean_path_is_kept() {
    run_isolated("percent_in_korean_path_is_kept", || {
        use language_tokenizer::set_dictionary_path;
        use std::path::PathBuf;

        let path = "/nonexistent/a%41";
        set_dictionary_path(Algorithm::Korean, Some(PathBuf::from(path)));

        assert_loads_from(Algorithm::Korean, "한국어", path);
    });
}

#[cfg(all(feature = "japanese-lindera", any(feature = "snowball", feature = "system-snowball")))]
#[test]
fn path_for_non_lindera_algorithm_is_ignored() {
    run_isolated("path_for_non_lindera_algorithm_is_ignored", || {
        use language_tokenizer::set_dictionary_path;
        use std::path::PathBuf;

        let missing = PathBuf::from("/nonexistent/language-tokenizer-dictionary");
        assert!(!set_dictionary_path(Algorithm::English, Some(missing)));

        assert_eq!(tokenize("cats", Algorithm::English, false).unwrap()[0].text, "cat");
    });
}

#[cfg(feature = "japanese-lindera-embed-ipadic")]
#[test]
fn settings_are_refused_once_the_shared_tokenizer_is_built() {
    run_isolated("settings_are_refused_once_the_shared_tokenizer_is_built", || {
        use language_tokenizer::{JapaneseDictionaryKind, set_dictionary_path, set_japanese_embedded_dictionary};
        use std::{path::PathBuf, thread};

        assert!(set_japanese_embedded_dictionary(JapaneseDictionaryKind::Ipadic));
        let tokens = tokenize("日本語 です", Algorithm::Japanese, false).unwrap();

        assert!(!set_dictionary_path(
            Algorithm::Japanese,
            Some(PathBuf::from("/nonexistent"))
        ));
        assert!(!set_japanese_embedded_dictionary(JapaneseDictionaryKind::Ipadic));

        for token in &tokens {
            let original: String = "日本語 です"
                .chars()
                .skip(token.start as usize)
                .take(token.len as usize)
                .collect();
            assert_eq!(token.text, original);
        }

        thread::scope(|scope| {
            scope.spawn(|| assert_eq!(tokenize("日本語 です", Algorithm::Japanese, false).unwrap(), tokens));
            assert_eq!(tokenize("日本語 です", Algorithm::Japanese, false).unwrap(), tokens);
        });
    });
}

#[cfg(all(
    feature = "japanese-lindera",
    not(feature = "japanese-lindera-embed-ipadic-neologd"),
    any(feature = "japanese-lindera-embed-ipadic", feature = "japanese-lindera-embed-unidic"),
))]
#[test]
fn neologd_selection_without_neologd_feature_is_no_dictionary() {
    run_isolated("neologd_selection_without_neologd_feature_is_no_dictionary", || {
        use language_tokenizer::{JapaneseDictionaryKind, set_japanese_embedded_dictionary};

        set_japanese_embedded_dictionary(JapaneseDictionaryKind::IpadicNeologd);

        assert!(matches!(
            tokenize("日本語", Algorithm::Japanese, false),
            Err(Error::NoDictionary(Algorithm::Japanese, _))
        ));
    });
}

#[cfg(all(
    feature = "japanese-lindera",
    not(feature = "japanese-lindera-embed-unidic"),
    any(
        feature = "japanese-lindera-embed-ipadic",
        feature = "japanese-lindera-embed-ipadic-neologd"
    ),
))]
#[test]
fn unidic_selection_without_unidic_feature_is_no_dictionary() {
    run_isolated("unidic_selection_without_unidic_feature_is_no_dictionary", || {
        use language_tokenizer::{JapaneseDictionaryKind, set_japanese_embedded_dictionary};

        set_japanese_embedded_dictionary(JapaneseDictionaryKind::Unidic);

        assert!(matches!(
            tokenize("日本語", Algorithm::Japanese, false),
            Err(Error::NoDictionary(Algorithm::Japanese, _))
        ));
    });
}

#[cfg(feature = "japanese-lindera-embed-ipadic")]
#[test]
fn japanese_recovers_from_a_wrong_path_and_drops_punctuation() {
    run_isolated("japanese_recovers_from_a_wrong_path_and_drops_punctuation", || {
        use language_tokenizer::{JapaneseDictionaryKind, set_dictionary_path, set_japanese_embedded_dictionary};

        assert!(set_dictionary_path(Algorithm::Japanese, Some("/nonexistent".into())));
        assert!(matches!(
            tokenize("東京", Algorithm::Japanese, false),
            Err(Error::NoDictionary(Algorithm::Japanese, _))
        ));
        assert!(set_dictionary_path(Algorithm::Japanese, None));
        assert!(set_japanese_embedded_dictionary(JapaneseDictionaryKind::Ipadic));

        assert_tokens(
            "東京、大阪。\r\n\u{3000}ＡＢＣ ｶﾞｽ！",
            Algorithm::Japanese,
            false,
            &[("東京", 0, 2), ("大阪", 3, 2), ("abc", 9, 3), ("ガス", 13, 3)],
        );
        // Inflected words take their base form and keep their own positions.
        assert_tokens(
            "飲んだ。高かった",
            Algorithm::Japanese,
            false,
            &[("飲む", 0, 2), ("だ", 2, 1), ("高い", 4, 3), ("た", 7, 1)],
        );
        // Punctuation splitting, compatibility ligature, ZWJ emoji offsets, and case sensitivity.
        assert_tokens(
            "👨\u{200d}👩\u{200d}👧don't 3.14 ㍿東京 飲みました",
            Algorithm::Japanese,
            false,
            &[
                ("don", 5, 3),
                ("t", 9, 1),
                ("3", 11, 1),
                ("14", 13, 2),
                ("株式会社", 16, 1),
                ("東京", 17, 2),
                ("飲む", 20, 2),
                ("ます", 22, 2),
                ("た", 24, 1),
            ],
        );
        assert_tokens(
            "RustとTypeScriptで開発",
            Algorithm::Japanese,
            true,
            &[
                ("Rust", 0, 4),
                ("と", 4, 1),
                ("TypeScript", 5, 10),
                ("で", 15, 1),
                ("開発", 16, 2),
            ],
        );
    });
}

#[cfg(feature = "chinese-lindera-embed")]
#[test]
fn chinese_drops_punctuation_and_keeps_char_positions() {
    run_isolated("chinese_drops_punctuation_and_keeps_char_positions", || {
        assert_tokens(
            "北京，天安门。\r\n\u{3000}ＡＢＣ",
            Algorithm::Chinese,
            false,
            &[("北京", 0, 2), ("天安门", 3, 3), ("abc", 10, 3)],
        );
        assert_tokens(
            "don't 3.14 二〇〇〇年 🦀北京",
            Algorithm::Chinese,
            false,
            &[
                ("don", 0, 3),
                ("t", 4, 1),
                ("3", 6, 1),
                ("14", 8, 2),
                ("二", 11, 1),
                ("〇", 12, 1),
                ("〇", 13, 1),
                ("〇", 14, 1),
                ("年", 15, 1),
                ("北京", 18, 2),
            ],
        );
        // The dictionary glues the line break to the mark after it, which belong to no word together.
        assert_tokens("\r\u{308}א", Algorithm::Chinese, false, &[("\u{308}א", 1, 2)]);
        assert_tokens(
            "北京 \u{e33}",
            Algorithm::Chinese,
            false,
            &[("北京", 0, 2), ("\u{e4d}า", 3, 1)],
        );
        let cased: Vec<_> = tokenize("我在2026年学习Rust编程！", Algorithm::Chinese, true)
            .unwrap()
            .into_iter()
            .map(|t| t.text)
            .collect();
        assert_eq!(cased, ["我", "在", "2026", "年", "学习", "Rust", "编程"]);
    });
}

#[cfg(feature = "korean-lindera-embed")]
#[test]
fn korean_drops_punctuation_and_composes_jamo() {
    run_isolated("korean_drops_punctuation_and_composes_jamo", || {
        // The second `한국` is written as six separate jamo, followed by half-width `가` and standalone `ㅋㅋ`.
        assert_tokens(
            "학교에, 갔다.\r\n\u{1112}\u{1161}\u{11ab}\u{1100}\u{116e}\u{11a8} \u{ffa1}\u{ffc2} \u{314b}\u{314b}",
            Algorithm::Korean,
            false,
            &[
                ("학교", 0, 2),
                ("에", 2, 1),
                ("갔", 5, 1),
                ("다", 6, 1),
                ("한국", 10, 6),
                ("가", 17, 2),
                ("ㅋㅋ", 20, 2),
            ],
        );
        assert_tokens(
            "don't 3.14 🦀한국",
            Algorithm::Korean,
            false,
            &[("don", 0, 3), ("t", 4, 1), ("3", 6, 1), ("14", 8, 2), ("한국", 12, 2)],
        );
        let cased: Vec<_> = tokenize("Rust와 TypeScript로 개발 ㅋㅋㅋ ㅎㅎ", Algorithm::Korean, true)
            .unwrap()
            .into_iter()
            .map(|t| t.text)
            .collect();
        assert_eq!(cased, ["Rust", "와", "TypeScript", "로", "개발", "ㅋㅋㅋ", "ㅎㅎ"]);
    });
}

#[cfg(feature = "japanese-lindera-embed-ipadic-neologd")]
#[test]
fn neologd_is_default_and_segments_neologisms_and_base_forms() {
    run_isolated("neologd_is_default_and_segments_neologisms_and_base_forms", || {
        // Plain IPADIC splits `東京スカイツリー` into `東京` + `スカイ` + `ツリー`; NEologd keeps it as one entry.
        assert_tokens(
            "東京スカイツリーで飲んだ",
            Algorithm::Japanese,
            false,
            &[("東京スカイツリー", 0, 8), ("で", 8, 1), ("飲む", 9, 2), ("だ", 11, 1)],
        );
    });
}

#[cfg(feature = "japanese-lindera-embed-unidic")]
#[test]
fn unidic_uses_orthographic_base_form() {
    run_isolated("unidic_uses_orthographic_base_form", || {
        use language_tokenizer::{JapaneseDictionaryKind, set_japanese_embedded_dictionary};

        assert!(set_japanese_embedded_dictionary(JapaneseDictionaryKind::Unidic));

        assert_tokens(
            "飲んだ。コーヒーを飲む。㍿東京",
            Algorithm::Japanese,
            false,
            &[
                ("飲む", 0, 2),
                ("だ", 2, 1),
                ("コーヒー", 4, 4),
                ("を", 8, 1),
                ("飲む", 9, 2),
                ("株式", 12, 1),
                ("会社", 12, 1),
                ("東京", 13, 2),
            ],
        );
    });
}

#[cfg(feature = "japanese-lindera")]
#[test]
#[ignore = "needs LT_NEOLOGD_DICT_DIR"]
fn runtime_neologd_tokenizes_neologisms_inflections_punctuation_and_emoji() {
    run_isolated(
        "runtime_neologd_tokenizes_neologisms_inflections_punctuation_and_emoji",
        || {
            use language_tokenizer::set_dictionary_path;
            use std::path::PathBuf;

            let Some(dir) = std::env::var_os("LT_NEOLOGD_DICT_DIR") else {
                return;
            };

            assert!(set_dictionary_path(Algorithm::Japanese, Some(PathBuf::from(dir))));

            assert_tokens(
                "東京スカイツリーで飲んだ",
                Algorithm::Japanese,
                false,
                &[("東京スカイツリー", 0, 8), ("で", 8, 1), ("飲む", 9, 2), ("だ", 11, 1)],
            );
            assert_tokens(
                "東京、大阪。\r\n\u{3000}ＡＢＣ ｶﾞｽ！",
                Algorithm::Japanese,
                false,
                &[("東京", 0, 2), ("大阪", 3, 2), ("abc", 9, 3), ("ガス", 13, 3)],
            );
            assert_tokens(
                "👨\u{200d}👩\u{200d}👧don't 3.14 2.71 ㍿東京 飲みました",
                Algorithm::Japanese,
                false,
                &[
                    ("don", 5, 3),
                    ("t", 9, 1),
                    ("3.14", 11, 4),
                    ("2", 16, 1),
                    ("71", 18, 2),
                    ("株式会社", 21, 1),
                    ("東京", 22, 2),
                    ("飲む", 25, 2),
                    ("ます", 27, 2),
                    ("た", 29, 1),
                ],
            );
            assert_tokens(
                "RustとTypeScriptで開発",
                Algorithm::Japanese,
                true,
                &[
                    ("Rust", 0, 4),
                    ("と", 4, 1),
                    ("TypeScript", 5, 10),
                    ("で", 15, 1),
                    ("開発", 16, 2),
                ],
            );
            assert!(
                tokenize("、。「」！？ \u{3000}", Algorithm::Japanese, false)
                    .unwrap()
                    .is_empty()
            );
        },
    );
}

#[cfg(feature = "japanese-lindera")]
#[test]
#[ignore = "needs LT_UNIDIC_DICT_DIR"]
fn runtime_unidic_tokenizes_orthographic_base_forms_punctuation_and_emoji() {
    run_isolated(
        "runtime_unidic_tokenizes_orthographic_base_forms_punctuation_and_emoji",
        || {
            use language_tokenizer::set_dictionary_path;
            use std::path::PathBuf;

            let Some(dir) = std::env::var_os("LT_UNIDIC_DICT_DIR") else {
                return;
            };

            assert!(set_dictionary_path(Algorithm::Japanese, Some(PathBuf::from(dir))));

            assert_tokens(
                "飲んだ。コーヒーを飲む。㍿東京",
                Algorithm::Japanese,
                false,
                &[
                    ("飲む", 0, 2),
                    ("だ", 2, 1),
                    ("コーヒー", 4, 4),
                    ("を", 8, 1),
                    ("飲む", 9, 2),
                    ("株式", 12, 1),
                    ("会社", 12, 1),
                    ("東京", 13, 2),
                ],
            );
            assert_tokens(
                "👨\u{200d}👩\u{200d}👧ＡＢＣ ｶﾞｽ！",
                Algorithm::Japanese,
                false,
                &[("abc", 5, 3), ("ガス", 9, 3)],
            );
            assert_tokens(
                "don't 3.14 飲みました",
                Algorithm::Japanese,
                false,
                &[
                    ("d", 0, 1),
                    ("o", 1, 1),
                    ("n", 2, 1),
                    ("t", 4, 1),
                    ("3", 6, 1),
                    ("1", 8, 1),
                    ("4", 9, 1),
                    ("飲む", 11, 2),
                    ("ます", 13, 2),
                    ("た", 15, 1),
                ],
            );
            assert_tokens(
                "RustとTypeScriptで開発",
                Algorithm::Japanese,
                true,
                &[
                    ("R", 0, 1),
                    ("u", 1, 1),
                    ("s", 2, 1),
                    ("t", 3, 1),
                    ("と", 4, 1),
                    ("TypeScript", 5, 10),
                    ("で", 15, 1),
                    ("開発", 16, 2),
                ],
            );
            assert!(
                tokenize("、。「」！？ \u{3000}", Algorithm::Japanese, false)
                    .unwrap()
                    .is_empty()
            );
        },
    );
}

/// Builds a tiny Lindera dictionary from inline seed files and returns it zipped under `lindera-mini/`.
/// `skip` leaves one archive entry out; `duplicate` adds a second `metadata.json` under `other/`.
#[cfg(all(
    feature = "lindera-bundle",
    any(
        feature = "japanese-lindera",
        feature = "chinese-lindera",
        feature = "korean-lindera"
    )
))]
fn mini_bundle_zip(skip: Option<&str>, duplicate: bool) -> Vec<u8> {
    use lindera::dictionary::{DictionaryBuilder, Metadata};
    use std::io::{Cursor, Write as _};
    use zip::{CompressionMethod, ZipWriter, write::SimpleFileOptions};

    let temp_root = std::env::temp_dir().join(format!("lt_bundle_test_{}", std::process::id()));
    let in_dir = temp_root.join("in");
    let out_dir = temp_root.join("out");
    std::fs::create_dir_all(&in_dir).unwrap();
    std::fs::create_dir_all(&out_dir).unwrap();

    std::fs::write(
        in_dir.join("char.def"),
        "DEFAULT 0 1 0\nSPACE 0 1 0\nKANJI 0 0 2\n0x0000..0xFFFF DEFAULT\n0x0020 SPACE\n",
    )
    .unwrap();
    std::fs::write(
        in_dir.join("unk.def"),
        concat!(
            "DEFAULT,0,0,5000,名詞,一般,*,*,*,*,*,*,*\n",
            "SPACE,0,0,5000,記号,空白,*,*,*,*,*,*,*\n",
            "KANJI,0,0,5000,名詞,一般,*,*,*,*,*,*,*\n",
        ),
    )
    .unwrap();
    std::fs::write(in_dir.join("matrix.def"), "1 1\n0 0 0\n").unwrap();
    std::fs::write(
        in_dir.join("lex.csv"),
        concat!(
            "東京,0,0,100,名詞,固有名詞,地域,一般,*,*,東京,トウキョウ,トーキョー\n",
            "飲んだ,0,0,100,動詞,自立,*,*,五段・マ行,連用タ接続,飲む,ノンダ,ノンダ\n",
        ),
    )
    .unwrap();

    DictionaryBuilder::new(Metadata::default())
        .build_dictionary(&in_dir, &out_dir)
        .unwrap();

    let mut buf = Cursor::new(Vec::new());
    let mut writer = ZipWriter::new(&mut buf);
    let opts = SimpleFileOptions::default().compression_method(CompressionMethod::Deflated);
    writer.start_file("__MACOSX/._metadata.json", opts).unwrap();
    writer.write_all(b"junk").unwrap();
    writer.start_file("lindera-mini/README.md", opts).unwrap();
    writer.write_all(b"readme").unwrap();

    for entry in std::fs::read_dir(&out_dir).unwrap() {
        let entry = entry.unwrap();
        let name = entry.file_name();
        let name = name.to_str().unwrap();
        if skip == Some(name) {
            continue;
        }
        let bytes = std::fs::read(entry.path()).unwrap();
        writer.start_file(format!("lindera-mini/{name}"), opts).unwrap();
        writer.write_all(&bytes).unwrap();
        if duplicate && name == "metadata.json" {
            writer.start_file("other/metadata.json", opts).unwrap();
            writer.write_all(&bytes).unwrap();
        }
    }
    writer.finish().unwrap();
    let _ = std::fs::remove_dir_all(&temp_root);
    buf.into_inner()
}

#[cfg(all(feature = "japanese-lindera", feature = "lindera-bundle"))]
#[test]
fn japanese_zip_bundle_loads_in_memory_and_validates_errors() {
    run_isolated("japanese_zip_bundle_loads_in_memory_and_validates_errors", || {
        use language_tokenizer::set_dictionary_bundle;

        let valid_zip = mini_bundle_zip(None, false);
        let missing_zip = mini_bundle_zip(Some("matrix.mtx"), false);
        let dup_zip = mini_bundle_zip(None, true);

        assert!(!set_dictionary_bundle(Algorithm::English, Some(&valid_zip)).unwrap());
        assert!(matches!(
            set_dictionary_bundle(Algorithm::Japanese, Some(b"not a zip")),
            Err(Error::NoDictionary(Algorithm::Japanese, _))
        ));
        assert!(matches!(
            set_dictionary_bundle(Algorithm::Japanese, Some(&missing_zip)),
            Err(Error::NoDictionary(Algorithm::Japanese, msg)) if msg.contains("matrix.mtx")
        ));
        assert!(matches!(
            set_dictionary_bundle(Algorithm::Japanese, Some(&dup_zip)),
            Err(Error::NoDictionary(Algorithm::Japanese, msg)) if msg.contains("duplicate")
        ));

        assert!(set_dictionary_bundle(Algorithm::Japanese, Some(&valid_zip)).unwrap());
        assert!(set_dictionary_bundle(Algorithm::Japanese, None).unwrap());
        assert!(set_dictionary_bundle(Algorithm::Japanese, Some(&valid_zip)).unwrap());

        assert_tokens(
            "東京 飲んだ",
            Algorithm::Japanese,
            false,
            &[("東京", 0, 2), ("飲む", 3, 3)],
        );
        assert!(!set_dictionary_bundle(Algorithm::Japanese, Some(&valid_zip)).unwrap());
    });
}

#[cfg(all(feature = "lindera-bundle", feature = "chinese-lindera", feature = "korean-lindera"))]
#[test]
fn chinese_and_korean_bundle_setters_clear_and_reject_bad_zip() {
    run_isolated("chinese_and_korean_bundle_setters_clear_and_reject_bad_zip", || {
        use language_tokenizer::set_dictionary_bundle;

        assert!(set_dictionary_bundle(Algorithm::Chinese, None).unwrap());
        assert!(set_dictionary_bundle(Algorithm::Korean, None).unwrap());
        assert!(!set_dictionary_bundle(Algorithm::English, None).unwrap());
        assert!(matches!(
            set_dictionary_bundle(Algorithm::Chinese, Some(b"not a zip")),
            Err(Error::NoDictionary(Algorithm::Chinese, _))
        ));
        assert!(matches!(
            set_dictionary_bundle(Algorithm::Korean, Some(b"not a zip")),
            Err(Error::NoDictionary(Algorithm::Korean, _))
        ));
    });
}

#[cfg(all(feature = "lindera-bundle", feature = "chinese-lindera", feature = "korean-lindera"))]
#[test]
fn chinese_and_korean_valid_bundle_applies_and_is_refused_after_load() {
    run_isolated(
        "chinese_and_korean_valid_bundle_applies_and_is_refused_after_load",
        || {
            use language_tokenizer::{set_dictionary_bundle, set_dictionary_path};

            let valid_zip = mini_bundle_zip(None, false);

            for algorithm in [Algorithm::Chinese, Algorithm::Korean] {
                assert!(set_dictionary_bundle(algorithm, Some(&valid_zip)).unwrap());
                assert!(set_dictionary_bundle(algorithm, None).unwrap());
                assert!(set_dictionary_bundle(algorithm, Some(&valid_zip)).unwrap());
                assert_tokens("東京 飲んだ", algorithm, false, &[("東京", 0, 2), ("飲んだ", 3, 3)]);
                // Second call hits the cached tokenizer fast path; post-load configuration is refused.
                assert_tokens("東京 飲んだ", algorithm, false, &[("東京", 0, 2), ("飲んだ", 3, 3)]);
                assert!(!set_dictionary_bundle(algorithm, Some(&valid_zip)).unwrap());
                assert!(!set_dictionary_path(algorithm, None));
            }
        },
    );
}

#[cfg(any(
    feature = "japanese-lindera",
    feature = "chinese-lindera",
    feature = "korean-lindera"
))]
#[test]
fn set_dictionary_path_non_cjk_returns_false() {
    assert!(!language_tokenizer::set_dictionary_path(Algorithm::English, None));
}
