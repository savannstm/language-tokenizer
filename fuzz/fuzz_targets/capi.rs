//! Drives the C API and compares it with the Rust API.
//! Input: algorithm byte, options byte, threshold byte, then `haystack [NUL needle]`, not necessarily UTF-8.

use core::ptr;
use std::ffi::{CStr, CString, c_char};

use language_tokenizer::Algorithm;
use lt_capi::{
    LT_NO_MATCH, LT_NUL_TERMINATED, LtErrorCode, LtMatchKind, LtMatchMode, LtMatchResult, LtToken, LtTokenList,
    lt_algorithm_from_name, lt_algorithm_is_cjk, lt_algorithm_is_snowball, lt_algorithm_is_southeast_asian,
    lt_algorithm_name, lt_clear_error, lt_find_all_matches, lt_find_match, lt_last_error_code, lt_last_error_message,
    lt_matches_data, lt_matches_free, lt_matches_len, lt_tokenize, lt_tokens_data, lt_tokens_free, lt_tokens_len,
};

fn main() {
    afl::fuzz!(|data: &[u8]| run(data));
}

fn run(data: &[u8]) {
    let [selector, options, threshold, input @ ..] = data else {
        return;
    };
    // Every valid ID plus one invalid ID on each side.
    let algorithm = (selector % (Algorithm::LAST_DISCRIMINANT as u8 + 4)) as i8 - 2;
    let case_sensitive = options & 1 != 0;
    let permissive = options & 2 != 0;
    let nul_terminated = options & 4 != 0;
    let mut parts = input.split(|&byte| byte == 0);
    let haystack_bytes = parts.next().unwrap_or_default();
    let needle_bytes = parts.next().unwrap_or(haystack_bytes);

    names(algorithm, haystack_bytes, nul_terminated);

    let haystack = tokens(haystack_bytes, algorithm, case_sensitive, nul_terminated);
    let needle = tokens(needle_bytes, algorithm, case_sensitive, nul_terminated);
    if let (Some(haystack), Some(needle)) = (&haystack, &needle) {
        // Kind 3 is invalid. Fuzzy matching is quadratic, so long inputs are matched exactly.
        let small = |list: &TokenList| list.items().len() <= 32 && list.items().iter().all(|t| t.text_len <= 128);
        let kind = (options >> 3) % 4;
        let mode = LtMatchMode {
            kind: if small(haystack) && small(needle) { kind } else { 0 },
            threshold: f64::from(*threshold) / 200.0,
        };
        matching(haystack.items(), needle.items(), algorithm, mode, permissive);
    }

    // SAFETY: the message is always a NUL-terminated string.
    let _ = unsafe { CStr::from_ptr(lt_last_error_message()) }.to_bytes();
    lt_clear_error();
    assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
}

struct TokenList(*mut LtTokenList);

impl TokenList {
    fn items(&self) -> &[LtToken] {
        // SAFETY: the list is live until `self` drops.
        unsafe {
            let len = lt_tokens_len(self.0);
            let data = lt_tokens_data(self.0);
            assert_eq!(data.is_null(), len == 0);
            if len == 0 {
                &[]
            } else {
                core::slice::from_raw_parts(data, len)
            }
        }
    }
}

impl Drop for TokenList {
    fn drop(&mut self) {
        // SAFETY: the list came from `lt_tokenize` and is freed once.
        unsafe { lt_tokens_free(self.0) };
    }
}

fn tokens(bytes: &[u8], algorithm: i8, case_sensitive: bool, nul_terminated: bool) -> Option<TokenList> {
    // `bytes` holds no NUL: it is one piece of the input split on NUL.
    let terminated = nul_terminated.then(|| CString::new(bytes).expect("no NUL"));
    let (text, len): (*const c_char, usize) = terminated.as_ref().map_or_else(
        || (bytes.as_ptr().cast(), bytes.len()),
        |string| (string.as_ptr(), LT_NUL_TERMINATED),
    );
    let mut output = ptr::null_mut();
    // SAFETY: `text` is live for the call, and the output pointer is writable.
    let success = unsafe { lt_tokenize(text, len, algorithm, case_sensitive, &raw mut output) };
    assert_eq!(success, !output.is_null());
    assert_eq!(success, lt_last_error_code() == LtErrorCode::Ok);
    let list = success.then(|| TokenList(output));

    let expected = Algorithm::try_from(algorithm).ok().and_then(|algorithm| {
        let text = core::str::from_utf8(bytes).ok()?;
        language_tokenizer::tokenize(text, algorithm, case_sensitive).ok()
    });
    assert_eq!(list.is_some(), expected.is_some());
    if let (Some(list), Some(expected)) = (&list, expected) {
        assert_eq!(list.items().len(), expected.len());
        for (item, token) in list.items().iter().zip(expected) {
            // SAFETY: token text is `text_len` bytes followed by a NUL.
            let text = unsafe { core::slice::from_raw_parts(item.text.cast::<u8>(), item.text_len + 1) };
            assert_eq!(text.split_last(), Some((&0, token.text.as_bytes())));
            assert_eq!((item.start, item.len), (token.start, token.len));
        }
    }
    list
}

fn matching(haystack: &[LtToken], needle: &[LtToken], algorithm: i8, mode: LtMatchMode, permissive: bool) {
    let mut first = LtMatchResult {
        kind: LtMatchKind::Exact,
        offset: 0,
        len: 0,
        score: 0.0,
    };
    let mut all = ptr::null_mut();
    // SAFETY: both slices and their strings are live, and both outputs are writable.
    unsafe {
        let found = lt_find_match(
            haystack.as_ptr(),
            haystack.len(),
            needle.as_ptr(),
            needle.len(),
            algorithm,
            mode,
            permissive,
            &raw mut first,
        );
        let listed = lt_find_all_matches(
            haystack.as_ptr(),
            haystack.len(),
            needle.as_ptr(),
            needle.len(),
            algorithm,
            mode,
            permissive,
            &raw mut all,
        );
        assert_eq!(found, listed);
        assert_eq!(listed, !all.is_null());
        if !listed {
            assert_eq!(lt_last_error_code(), LtErrorCode::InvalidArgument);
            return;
        }
        assert_eq!(lt_last_error_code(), LtErrorCode::Ok);
        let len = lt_matches_len(all);
        let data = lt_matches_data(all);
        assert_eq!(data.is_null(), len == 0);
        let matches = if len == 0 {
            &[]
        } else {
            core::slice::from_raw_parts(data, len)
        };
        if matches.is_empty() {
            assert_eq!(first.offset, LT_NO_MATCH);
        } else if mode.kind != 2 {
            // Mode 2 (both) prefers a later exact match over an earlier fuzzy one.
            let head = &matches[0];
            assert_eq!(
                (head.kind, head.offset, head.len, head.score.to_bits()),
                (first.kind, first.offset, first.len, first.score.to_bits())
            );
        }
        lt_matches_free(all);
    }
}

fn names(algorithm: i8, input: &[u8], nul_terminated: bool) {
    let _ = (
        lt_algorithm_is_snowball(algorithm),
        lt_algorithm_is_cjk(algorithm),
        lt_algorithm_is_southeast_asian(algorithm),
    );
    let mut parsed = 0;
    let terminated = nul_terminated.then(|| CString::new(input).expect("no NUL"));
    let (ptr, len): (*const c_char, usize) = terminated.as_ref().map_or_else(
        || (input.as_ptr().cast(), input.len()),
        |string| (string.as_ptr(), LT_NUL_TERMINATED),
    );
    // SAFETY: `ptr` is live for the call, and the output pointer is writable.
    unsafe { lt_algorithm_from_name(ptr, len, &raw mut parsed) };

    let (mut name, mut len) = (ptr::null(), 0);
    // SAFETY: both output pointers are writable.
    if unsafe { lt_algorithm_name(algorithm, &raw mut name, &raw mut len) } {
        // SAFETY: a returned name is NUL-terminated and `len` bytes long.
        assert!(unsafe { lt_algorithm_from_name(name, len, &raw mut parsed) });
        assert_eq!(parsed, algorithm);
    }
}
