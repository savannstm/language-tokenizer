//! Names the segmenter backends the enabled features actually use, so `lib.rs` doesn't repeat these conditions,
//! and compiles the upstream Snowball C stemmers when the `snowball` feature is enabled.

fn main() {
    let enabled = |feature: &str| std::env::var_os(format!("CARGO_FEATURE_{feature}")).is_some();

    println!("cargo::rerun-if-changed=build.rs");
    println!("cargo::rustc-check-cfg=cfg(snowball_backend, system_snowball, lindera_backend, icu_backend)");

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

    let has_bundled_snowball = enabled("SNOWBALL");
    let has_system_snowball = enabled("SYSTEM_SNOWBALL");

    if has_bundled_snowball || has_system_snowball {
        println!("cargo::rustc-cfg=snowball_backend");
    }

    if has_system_snowball && !has_bundled_snowball {
        println!("cargo::rustc-cfg=system_snowball");
        #[cfg(feature = "system-snowball")]
        link_system_snowball();
    }

    #[cfg(feature = "snowball")]
    if !has_system_snowball {
        build_snowball();
    }
}

#[cfg(feature = "system-snowball")]
fn link_system_snowball() {
    println!("cargo::rerun-if-env-changed=SNOWBALL_LIB_DIR");
    println!("cargo::rerun-if-env-changed=SNOWBALL_STATIC");
    println!("cargo::rerun-if-env-changed=PKG_CONFIG_PATH");

    let force_static = matches!(
        std::env::var("SNOWBALL_STATIC").as_deref(),
        Ok("1" | "true" | "TRUE" | "yes" | "YES")
    );

    if let Some(dir) = std::env::var_os("SNOWBALL_LIB_DIR") {
        let dir = std::path::Path::new(&dir);
        println!("cargo::rustc-link-search=native={}", dir.display());
        emit_stemmer_link(force_static);
        return;
    }

    let mut cfg = pkg_config::Config::new();
    cfg.statik(force_static);
    if cfg.probe("libstemmer").is_ok() || cfg.probe("snowball").is_ok() {
        return;
    }

    emit_stemmer_link(force_static);
}

#[cfg(feature = "system-snowball")]
fn emit_stemmer_link(force_static: bool) {
    if force_static {
        println!("cargo::rustc-link-lib=static=stemmer");
    } else {
        println!("cargo::rustc-link-lib=stemmer");
    }
}

#[cfg(feature = "snowball")]
#[allow(
    clippy::too_many_lines,
    reason = "Keep the complete format operation or test scenario together."
)]
fn build_snowball() {
    use std::fmt::Write as _;
    use std::path::{Path, PathBuf};

    // Must stay in exact lockstep with the Snowball variants of `Algorithm` (`0..39`).
    const ALGORITHMS: [&str; 39] = [
        "arabic",
        "armenian",
        "basque",
        "catalan",
        "czech",
        "danish",
        "dutch",
        "dutch_porter",
        "earlymodernenglish",
        "english",
        "esperanto",
        "estonian",
        "finnish",
        "french",
        "german",
        "greek",
        "hindi",
        "hungarian",
        "indonesian",
        "irish",
        "italian",
        "lithuanian",
        "lovins",
        "nepali",
        "norwegian",
        "persian",
        "polish",
        "porter",
        "portuguese",
        "romanian",
        "russian",
        "serbian",
        "sesotho",
        "spanish",
        "swedish",
        "tamil",
        "turkish",
        "ukrainian",
        "yiddish",
    ];

    const COMPILER_FILES: [&str; 6] = [
        "3rdparty/snowball/compiler/analyser.c",
        "3rdparty/snowball/compiler/driver.c",
        "3rdparty/snowball/compiler/generator.c",
        "3rdparty/snowball/compiler/generator_c.c",
        "3rdparty/snowball/compiler/space.c",
        "3rdparty/snowball/compiler/tokeniser.c",
    ];

    for path in [
        "3rdparty/snowball/compiler/header.h",
        "3rdparty/snowball/compiler/tokens.h",
        "3rdparty/snowball/runtime/api.c",
        "3rdparty/snowball/runtime/api.h",
        "3rdparty/snowball/runtime/snowball_runtime.c",
        "3rdparty/snowball/runtime/snowball_runtime.h",
    ]
    .into_iter()
    .chain(COMPILER_FILES)
    {
        println!("cargo::rerun-if-changed={path}");
    }

    for name in ALGORITHMS {
        println!("cargo::rerun-if-changed=3rdparty/snowball/algorithms/{name}.sbl");
    }

    let out_dir = PathBuf::from(std::env::var_os("OUT_DIR").expect("OUT_DIR is set by Cargo"));
    let host = std::env::var("HOST").expect("HOST is set by Cargo");

    // Stage 1: compile Snowball's C-only `.sbl` compiler for the host machine.
    let snowball_bin = out_dir.join(format!("snowball{}", std::env::consts::EXE_SUFFIX));
    let host_cc = cc::Build::new()
        .target(&host)
        .host(&host)
        .opt_level(1)
        .warnings(false)
        .define("TARGET_C_ONLY", None)
        .get_compiler();

    let mut cmd = host_cc.to_command();
    if host_cc.is_like_msvc() {
        let obj_dir = out_dir.join("snowball_host_obj");
        std::fs::create_dir_all(&obj_dir).expect("failed to create host object dir");
        cmd.arg("/nologo");
        cmd.args(COMPILER_FILES);
        cmd.arg(format!("/Fo{}\\", obj_dir.display()));
        cmd.arg(format!("/Fe:{}", snowball_bin.display()));
    } else {
        cmd.args(COMPILER_FILES);
        cmd.arg("-o").arg(&snowball_bin);
    }

    let status = cmd.status().expect("failed to invoke host C compiler for snowball");
    assert!(status.success(), "compiling host snowball executable failed: {status}");

    // Stage 2: generate UTF-8 C stemmers in parallel, plus the indexed FFI shim.
    let children: Vec<_> = ALGORITHMS
        .into_iter()
        .map(|name| {
            let sbl = format!("3rdparty/snowball/algorithms/{name}.sbl");
            let out_base = out_dir.join(format!("stem_UTF_8_{name}"));
            let prefix = format!("{name}_UTF_8_");
            let child = std::process::Command::new(&snowball_bin)
                .args([
                    Path::new(&sbl),
                    Path::new("-o"),
                    &out_base,
                    Path::new("-eprefix"),
                    Path::new(&prefix),
                    Path::new("-u"),
                ])
                .spawn()
                .unwrap_or_else(|err| panic!("failed to spawn snowball compiler for {name}: {err}"));
            (name, child)
        })
        .collect();

    for (name, mut child) in children {
        let status = child.wait().expect("failed waiting on snowball compiler");
        assert!(status.success(), "snowball codegen failed for {name}: {status}");
    }

    let mut shim = String::with_capacity(4096);
    shim.push_str("#include <stdbool.h>\n#include <stddef.h>\n#include \"api.h\"\n");
    for name in ALGORITHMS {
        let _ = writeln!(shim, "#include \"stem_UTF_8_{name}.h\"");
    }
    shim.push_str(
        "\nstruct lt_module {\n    struct SN_env * (*create)(void);\n    void (*close)(struct SN_env *);\n    int \
         (*stem)(struct SN_env *);\n};\n\nstatic const struct lt_module MODULES[] = {\n",
    );
    for name in ALGORITHMS {
        let _ = writeln!(
            shim,
            "    {{ {name}_UTF_8_create_env, {name}_UTF_8_close_env, {name}_UTF_8_stem }},"
        );
    }
    shim.push_str(
        "};\n\nstruct SN_env * lt_snowball_new(int index) {\n    return MODULES[index].create();\n}\n\nvoid \
         lt_snowball_delete(int index, struct SN_env * env) {\n    MODULES[index].close(env);\n}\n\nbool \
         lt_snowball_stem(\n    int index,\n    struct SN_env * env,\n    const unsigned char * word,\n    int \
         size,\n    const unsigned char ** out_ptr,\n    size_t * out_len\n) {\n    if (SN_set_current(env, size, \
         word) || MODULES[index].stem(env) < 0) {\n        return false;\n    }\n    *out_ptr = env->p;\n    *out_len \
         = (size_t)env->l;\n    return true;\n}\n",
    );

    let shim_path = out_dir.join("snowball_shim.c");
    std::fs::write(&shim_path, shim).expect("failed to write snowball_shim.c");

    // Stage 3: compile the runtime, generated stemmers, and FFI shim for the target.
    let mut build = cc::Build::new();
    build
        .warnings(false)
        .include("3rdparty/snowball/runtime")
        .include(&out_dir)
        .file("3rdparty/snowball/runtime/api.c")
        .file("3rdparty/snowball/runtime/snowball_runtime.c")
        .file(&shim_path);

    if std::env::var("TARGET").as_deref() == Ok("wasm32-unknown-unknown") {
        let wasm_shim_dir = out_dir.join("wasm_shim");
        std::fs::create_dir_all(&wasm_shim_dir).expect("failed to create wasm_shim dir");
        write_wasm_libc_headers(&wasm_shim_dir);
        build.include(&wasm_shim_dir);
    }

    for name in ALGORITHMS {
        build.file(out_dir.join(format!("stem_UTF_8_{name}.c")));
    }

    build.compile("stemmer");
}

#[cfg(feature = "snowball")]
fn write_wasm_libc_headers(dir: &std::path::Path) {
    let stdlib_h = "\
#ifndef LT_WASM_STDLIB_H
#define LT_WASM_STDLIB_H
#include <stddef.h>
void *lt_wasm_malloc(size_t size);
void *lt_wasm_realloc(void *ptr, size_t size);
void lt_wasm_free(void *ptr);
#define malloc lt_wasm_malloc
#define realloc lt_wasm_realloc
#define free lt_wasm_free
#define abort() __builtin_trap()
#endif
";
    let string_h = "\
#ifndef LT_WASM_STRING_H
#define LT_WASM_STRING_H
#include <stddef.h>
int lt_wasm_memcmp(const void *lhs, const void *rhs, size_t count);
void *lt_wasm_memcpy(void *dst, const void *src, size_t count);
void *lt_wasm_memmove(void *dst, const void *src, size_t count);
void *lt_wasm_memset(void *dst, int value, size_t count);
#define memcmp lt_wasm_memcmp
#define memcpy lt_wasm_memcpy
#define memmove lt_wasm_memmove
#define memset lt_wasm_memset
#endif
";
    let stdio_h = "\
#ifndef LT_WASM_STDIO_H
#define LT_WASM_STDIO_H
typedef struct lt_wasm_file lt_wasm_file;
#define FILE lt_wasm_file
#define stderr ((lt_wasm_file *)0)
#define stdout ((lt_wasm_file *)0)
static inline int lt_wasm_noop_printf(const char *fmt, ...) { (void)fmt; return 0; }
static inline int lt_wasm_noop_fprintf(lt_wasm_file *stream, const char *fmt, ...) { (void)stream; (void)fmt; return \
                   0; }
static inline int lt_wasm_noop_putc(int ch, lt_wasm_file *stream) { (void)ch; (void)stream; return 0; }
#define printf lt_wasm_noop_printf
#define fprintf lt_wasm_noop_fprintf
#define putc lt_wasm_noop_putc
#endif
";
    let assert_h = "\
#ifndef LT_WASM_ASSERT_H
#define LT_WASM_ASSERT_H
#define assert(cond) ((cond) ? (void)0 : __builtin_trap())
#endif
";

    for (name, content) in [
        ("stdlib.h", stdlib_h),
        ("string.h", string_h),
        ("stdio.h", stdio_h),
        ("assert.h", assert_h),
    ] {
        std::fs::write(dir.join(name), content).unwrap_or_else(|err| panic!("failed to write wasm_shim/{name}: {err}"));
    }
}
