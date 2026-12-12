#![cfg(target_arch = "wasm32")]

use js_sys::Reflect;
use language_tokenizer_wasm::{WasmAlgorithm, tokenize};
use wasm_bindgen::JsValue;
use wasm_bindgen_test::{wasm_bindgen_test, wasm_bindgen_test_configure};

wasm_bindgen_test_configure!(run_in_browser);

#[wasm_bindgen_test]
fn token_has_a_character_offset_after_an_emoji() {
    let tokens = tokenize("🙂 cats", WasmAlgorithm::English, false).unwrap();
    let start = Reflect::get(&tokens.get(0), &JsValue::from_str("start")).unwrap();

    assert_eq!(start.as_f64(), Some(2.0));
}
