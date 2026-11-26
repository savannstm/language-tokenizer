//! Names the segmenter backends the enabled features actually use, so `lib.rs` doesn't repeat these conditions.

fn main() {
    let enabled = |feature: &str| std::env::var_os(format!("CARGO_FEATURE_{feature}")).is_some();

    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rustc-check-cfg=cfg(lindera_backend, icu_backend)");

    if ["JAPANESE_LINDERA", "CHINESE_LINDERA", "KOREAN_LINDERA"]
        .into_iter()
        .any(enabled)
    {
        println!("cargo::rustc-cfg=lindera_backend");
    }

    // Lindera takes precedence over ICU for the same language.
    if enabled("SOUTHEAST_ASIAN")
        || (enabled("JAPANESE_ICU") && !enabled("JAPANESE_LINDERA"))
        || (enabled("CHINESE_ICU") && !enabled("CHINESE_LINDERA"))
    {
        println!("cargo::rustc-cfg=icu_backend");
    }
}
