use super::*;

#[test]
fn u32_parse_rejects_out_of_range_values() {
    assert_eq!(parse_u32_f64(0.0), Some(0));
    assert_eq!(parse_u32_f64(f64::from(u32::MAX)), Some(u32::MAX));
    assert_eq!(parse_u32_f64(-1.0), None);
    assert_eq!(parse_u32_f64(1.5), None);
    assert_eq!(parse_u32_f64(f64::from(u32::MAX) + 1.0), None);
    assert_eq!(parse_u32_f64(f64::NAN), None);
}

#[test]
fn algorithm_conversions_cover_all_discriminants() {
    for raw in (Algorithm::None as i8..).take_while(|&raw| Algorithm::try_from(raw).is_ok()) {
        let wasm_alg: WasmAlgorithm = unsafe { std::mem::transmute(raw) };
        let name = algorithm_name(wasm_alg);
        assert_eq!(algorithm_from_name(&name.to_ascii_lowercase()).unwrap(), wasm_alg);
        assert_eq!(format!("{wasm_alg:?}"), name);
        let rust_alg = to_algorithm(wasm_alg);
        assert_eq!(is_snowball_algorithm(wasm_alg), rust_alg.is_snowball());
        assert_eq!(is_cjk_algorithm(wasm_alg), rust_alg.is_cjk());
        assert_eq!(is_southeast_asian_algorithm(wasm_alg), rust_alg.is_southeast_asian());
    }
}
