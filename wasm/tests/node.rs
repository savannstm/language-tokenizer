#![cfg(target_arch = "wasm32")]

use js_sys::{Array, Object, Reflect};
use language_tokenizer_wasm::{
    WasmAlgorithm, WasmHaystack, WasmJapaneseDictionaryKind, WasmMatchMode, WasmMatchModeKind, algorithm_from_name,
    find_all_matches, find_match, set_dictionary_bundle, set_japanese_embedded_dictionary, tokenize,
};
use wasm_bindgen::{JsCast, JsError, JsValue};
use wasm_bindgen_test::wasm_bindgen_test;

#[wasm_bindgen_test]
fn exact_match_takes_arrays_from_tokenize() {
    let algorithm = WasmAlgorithm::English;
    let haystack = tokenize("These cats run", algorithm, false).unwrap();
    let needle = tokenize("cat", algorithm, false).unwrap();
    let mode = WasmMatchMode::exact();

    let result = find_match(&haystack, &needle, algorithm, &mode, false).unwrap();
    assert_eq!(field(&result, "kind").as_string().unwrap(), "exact");
    assert_eq!(field(&result, "offset").as_f64().unwrap(), 6.0);
    assert_eq!(field(&result, "len").as_f64().unwrap(), 4.0);
}

fn value<T>(result: Result<T, JsError>) -> T {
    match result {
        Ok(value) => value,
        Err(err) => panic!("{}", error_message(err)),
    }
}

fn error_message(err: JsError) -> String {
    let value: JsValue = err.into();
    field(&value, "message").as_string().unwrap()
}

fn field(object: &JsValue, key: &str) -> JsValue {
    Reflect::get(object, &JsValue::from_str(key)).unwrap()
}

fn js_object(fields: &[(&str, JsValue)]) -> JsValue {
    let obj = Object::new();
    for (key, value) in fields {
        Reflect::set(&obj, &JsValue::from_str(key), value).unwrap();
    }
    obj.into()
}

fn js_token(text: &str, start: f64, len: f64) -> JsValue {
    js_object(&[
        ("text", JsValue::from_str(text)),
        ("start", JsValue::from_f64(start)),
        ("len", JsValue::from_f64(len)),
    ])
}

#[wasm_bindgen_test]
fn malformed_token_fields_are_reported_by_index_and_label() {
    let mode = WasmMatchMode::exact();
    let valid = Array::of1(&js_token("cat", 0.0, 3.0));
    let cases: [(_, &[&str]); 8] = [
        (JsValue::from_f64(1.0), &["haystack[0]"]),
        (JsValue::NULL, &["haystack[0]"]),
        (
            js_object(&[("start", JsValue::from_f64(0.0)), ("len", JsValue::from_f64(3.0))]),
            &["haystack[0]", ".text"],
        ),
        (
            js_object(&[
                ("text", JsValue::from_f64(5.0)),
                ("start", JsValue::from_f64(0.0)),
                ("len", JsValue::from_f64(3.0)),
            ]),
            &["haystack[0]", ".text"],
        ),
        (
            js_object(&[("text", JsValue::from_str("cat")), ("len", JsValue::from_f64(3.0))]),
            &["haystack[0]", ".start"],
        ),
        (js_token("cat", -1.0, 3.0), &["haystack[0]", ".start"]),
        (js_token("cat", 0.0, 1.5), &["haystack[0]", ".len"]),
        (js_token("cat", 4_294_967_296.0, 3.0), &["haystack[0]", ".start"]),
    ];

    for (item, expected) in cases {
        let haystack = Array::of1(&item);
        let Err(err) = find_match(&haystack, &valid, WasmAlgorithm::English, &mode, false) else {
            panic!("malformed haystack accepted: {expected:?}");
        };
        let msg = error_message(err);
        for part in expected {
            assert!(msg.contains(part), "expected {part:?} in {msg:?}");
        }
    }
}

#[wasm_bindgen_test]
fn needle_errors_use_the_needle_label() {
    let haystack = Array::of1(&js_token("cat", 0.0, 3.0));
    let needle = Array::of1(&JsValue::from_f64(1.0));
    let Err(err) = find_all_matches(
        &haystack,
        &needle,
        WasmAlgorithm::English,
        &WasmMatchMode::exact(),
        false,
    ) else {
        panic!("malformed needle accepted");
    };
    let msg = error_message(err);
    assert!(msg.contains("needle[0]"), "unexpected error: {msg}");
}

#[wasm_bindgen_test]
fn match_modes_report_their_kind_and_threshold() {
    let exact = WasmMatchMode::exact();
    assert_eq!(exact.kind(), WasmMatchModeKind::Exact);

    let Ok(fuzzy) = WasmMatchMode::fuzzy(0.8) else {
        panic!("valid fuzzy threshold rejected");
    };
    assert_eq!((fuzzy.kind(), fuzzy.threshold()), (WasmMatchModeKind::Fuzzy, 0.8));

    let Ok(both) = WasmMatchMode::both(0.5) else {
        panic!("valid both threshold rejected");
    };
    assert_eq!((both.kind(), both.threshold()), (WasmMatchModeKind::Both, 0.5));
}

#[wasm_bindgen_test]
#[allow(clippy::similar_names)]
fn exact_and_fuzzy_results_are_objects_with_their_fields() {
    let haystack = Array::of2(&js_token("dog", 0.0, 3.0), &js_token("cat", 4.0, 3.0));
    let needle = Array::of1(&js_token("cat", 0.0, 3.0));
    let exact = value(find_match(
        &haystack,
        &needle,
        WasmAlgorithm::English,
        &WasmMatchMode::exact(),
        false,
    ));
    assert_eq!(field(&exact, "kind").as_string().as_deref(), Some("exact"));
    assert_eq!(field(&exact, "offset").as_f64(), Some(4.0));
    assert_eq!(field(&exact, "len").as_f64(), Some(3.0));

    let Ok(fuzzy_mode) = WasmMatchMode::fuzzy(0.8) else {
        panic!("valid fuzzy threshold rejected");
    };
    let colour = Array::of1(&js_token("colour", 0.0, 6.0));
    let color = Array::of1(&js_token("color", 0.0, 5.0));
    let fuzzy = value(find_match(&colour, &color, WasmAlgorithm::English, &fuzzy_mode, false));
    assert_eq!(field(&fuzzy, "kind").as_string().as_deref(), Some("fuzzy"));
    assert!(field(&fuzzy, "score").as_f64().unwrap() >= 0.8);
}

#[wasm_bindgen_test]
fn find_all_matches_returns_every_match_in_order() {
    let haystack = Array::of3(
        &js_token("cat", 0.0, 3.0),
        &js_token("dog", 4.0, 3.0),
        &js_token("cat", 8.0, 3.0),
    );
    let needle = Array::of1(&js_token("cat", 0.0, 3.0));
    let matches = value(find_all_matches(
        &haystack,
        &needle,
        WasmAlgorithm::English,
        &WasmMatchMode::exact(),
        false,
    ));

    assert_eq!(matches.length(), 2);
    assert_eq!(field(&matches.get(0), "offset").as_f64(), Some(0.0));
    assert_eq!(field(&matches.get(1), "offset").as_f64(), Some(8.0));
}

#[wasm_bindgen_test]
fn tokens_are_objects_with_text_start_and_length() {
    let tokens = value(tokenize("🙂 cats", WasmAlgorithm::English, false));
    let first = tokens.get(0);

    assert_eq!(field(&first, "text").as_string().as_deref(), Some("cat"));
    assert_eq!(field(&first, "start").as_f64(), Some(2.0));
    assert_eq!(field(&first, "len").as_f64(), Some(4.0));
}

#[wasm_bindgen_test]
fn sparse_and_non_array_inputs_return_js_errors() {
    let mode = WasmMatchMode::exact();
    let valid = Array::of1(&js_token("cat", 0.0, 3.0));

    let sparse = Array::new_with_length(100_000_000);
    let Err(err) = find_match(&sparse, &valid, WasmAlgorithm::English, &mode, false) else {
        panic!("sparse array accepted");
    };
    assert!(error_message(err).contains("haystack[0]"));

    let non_array: Array = Object::new().unchecked_into();
    let Err(err) = find_match(&non_array, &valid, WasmAlgorithm::English, &mode, false) else {
        panic!("non-array accepted");
    };
    assert!(error_message(err).contains("haystack must be an Array"));
}

#[wasm_bindgen_test]
fn invalid_thresholds_and_names_error_and_disabled_dictionary_setters_refuse() {
    assert!(WasmMatchMode::fuzzy(-0.1).is_err());
    assert!(WasmMatchMode::fuzzy(f64::NAN).is_err());
    assert!(WasmMatchMode::both(1.1).is_err());

    let long_name = "x".repeat(200);
    let Err(err) = algorithm_from_name(&long_name) else {
        panic!("unknown algorithm accepted");
    };
    assert!(error_message(err).len() < 120);

    #[cfg(not(feature = "japanese-lindera"))]
    assert!(!set_japanese_embedded_dictionary(WasmJapaneseDictionaryKind::Ipadic));

    #[cfg(not(all(
        feature = "lindera-bundle",
        any(
            feature = "japanese-lindera",
            feature = "chinese-lindera",
            feature = "korean-lindera"
        )
    )))]
    assert!(matches!(
        set_dictionary_bundle(WasmAlgorithm::Japanese, None),
        Ok(false)
    ));
}

#[wasm_bindgen_test]
fn find_all_matches_handles_both_permissive_and_misses() {
    let haystack = Array::of2(&js_token("Colour", 0.0, 6.0), &js_token("Color", 7.0, 5.0));
    let needle = Array::of1(&js_token("color", 0.0, 5.0));
    let both = value(WasmMatchMode::both(0.75));

    let matches = value(find_all_matches(
        &haystack,
        &needle,
        WasmAlgorithm::English,
        &both,
        true,
    ));
    assert_eq!(matches.length(), 2);
    assert_eq!(field(&matches.get(0), "kind").as_string().as_deref(), Some("fuzzy"));
    assert_eq!(field(&matches.get(1), "kind").as_string().as_deref(), Some("exact"));

    let empty = Array::new();
    assert!(value(find_match(&haystack, &empty, WasmAlgorithm::English, &both, false)).is_undefined());
    assert_eq!(
        value(find_all_matches(
            &haystack,
            &empty,
            WasmAlgorithm::English,
            &both,
            false
        ))
        .length(),
        0
    );
}

#[wasm_bindgen_test]
fn haystack_answers_many_needles_like_the_free_functions() {
    let algorithm = WasmAlgorithm::English;
    let tokens = tokenize("cats and more cats", algorithm, false).unwrap();
    let haystack = WasmHaystack::new(&tokens).unwrap();
    let mode = WasmMatchMode::exact();

    for word in ["cat", "more", "dog"] {
        let needle = tokenize(word, algorithm, false).unwrap();
        let direct = find_match(&tokens, &needle, algorithm, &mode, false).unwrap();
        let held = haystack.find_match(&needle, algorithm, &mode, false).unwrap();
        assert_eq!(
            js_sys::JSON::stringify(&direct).unwrap(),
            js_sys::JSON::stringify(&held).unwrap()
        );
    }

    let needle = tokenize("cat", algorithm, false).unwrap();
    assert_eq!(
        haystack
            .find_all_matches(&needle, algorithm, &mode, false)
            .unwrap()
            .length(),
        2
    );
}
