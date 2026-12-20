#!/usr/bin/env bash
# Coverage-guided fuzzing with AFL++. Linux only; on Windows run it in WSL.
#
#   bash fuzz/fuzz.sh setup                one time: cargo-afl and AFL++ (needs cargo-binstall)
#   bash fuzz/fuzz.sh <target> [seconds]   without seconds, runs until Ctrl-C
#
# Targets are the bins in fuzz/Cargo.toml; a target with a feature of its own name (lindera, bundle) is built with it.
# Each target uses fuzz/dict/<target>.dict, or fuzz/dict/text.dict if it has none. A seed is a raw input, so to keep a crash as a regression
# test, copy it into fuzz/seeds/. A seed named *.txt is plain text instead, which is tried under every algorithm. The corpus maintains itself (CI carries it between runs). Everything generated goes to $FUZZ_WORK (default ~/.cache/fuzz/<repo>).
#
# With FUZZ_CORPORA set to a directory that tests/corpora.sh filled, the seeds also have FUZZ_SEED_LINES (default 25) lines of
# each language's sentences and web text, and FUZZ_SEED_LINES lists of its Snowball words, each as input for its own
# algorithm. Real words and sentences are what gets the fuzzer into the stemmers' rules and the segmenters' dictionaries.
#
# Reported: crashes, hangs (over 5 s), memory errors, leaks, and runaway allocations (MEMORY_MB, default 2048).
#
# A run under 10 minutes is a smoke run: no AddressSanitizer build, instance or leak check, so it starts in half the time.
# Findings are kept in $FUZZ_WORK/known and fail every later run until they pass, then are dropped.
set -euo pipefail
shopt -s nullglob

fuzz=$(cd "$(dirname "$0")" && pwd)
work=${FUZZ_WORK:-$HOME/.cache/fuzz/$(basename "$(dirname "$fuzz")")}
version=$(sed -n '/^name = "afl"$/{n;s/^version = "\(.*\)"\r\?$/\1/p}' "$fuzz/../Cargo.lock")
# Pinned AFL++ commit, so the build never changes on its own. Bump it with the CI nightly.
aflpp=d798677805de81b50aa8f45beb0342ae1617b9d8
afl_rs=${XDG_DATA_HOME:-$HOME/.local/share}/afl.rs
rustc_id=$(rustc -vV | awk '/^release:/ {r = $2} /^commit-hash:/ {h = substr($2, 1, 7)} END {print "rustc-" r "-" h}')
afl=$afl_rs/$rustc_id/afl.rs-$version/afl

warn() {
    if [[ -n ${GITHUB_ACTIONS:-} ]]; then echo "::warning::$*"; else echo "warning: $*" >&2; fi
}

if [[ ${1:-} == setup ]]; then
    if [[ $(cargo afl --version 2> /dev/null) != "cargo-afl $version"* ]]; then
        cargo binstall -y --force --disable-strategies compile "cargo-afl@$version"
    fi
    # The CmpLog plugins and afl-clang-fast must match rustc's LLVM major version.
    llvm=$(rustc -vV | sed -n 's/^LLVM version: \([0-9]*\).*/\1/p')
    ensure_llvm() {
        command -v "llvm-config-$llvm" > /dev/null ||
            { curl -sSfL https://apt.llvm.org/llvm.sh | sudo bash -s "$llvm" && sudo apt-get install -y "llvm-$llvm-dev"; }
    }
    # Already built for this rustc from the pinned commit, as on a CI cache hit.
    if [[ -x $afl/bin/afl-fuzz && $(git -C "$afl_rs/AFLplusplus" rev-parse HEAD 2> /dev/null) == "$aflpp" ]]; then
        # Cached afl-clang-fast links against system LLVM, which is not in the CI cache.
        [[ ! -x $afl/bin/afl-clang-fast ]] || ensure_llvm || warn "LLVM $llvm unavailable; C instrumentation may fail"
        exit
    fi

    # A prebuilt cargo-afl carries no AFL++ sources; --update makes it clone them.
    if ensure_llvm && cargo afl config --build --plugins --update --force --tag "$aflpp"; then
        exit
    fi
    # A nightly can move to an LLVM that apt.llvm.org doesn't have yet. Fuzzing without CmpLog beats not fuzzing.
    warn "no AFL++ plugins for LLVM $llvm: fuzzing without CmpLog"
    cargo afl config --build --update --force --tag "$aflpp"
    exit
fi

target=${1:?usage: fuzz.sh setup | fuzz.sh <target> [seconds]}
seconds=${2:-}
smoke=$((${seconds:-0} > 0 && seconds < 600))
jobs=${JOBS:-$(nproc)}
triple=x86_64-unknown-linux-gnu
corpus=$work/corpus/$target
out=$work/out/$target
findings=$work/findings/$target
known=$work/known/$target
memory=${MEMORY_MB:-2048}
features=()
! grep -q "^$target = " "$fuzz/Cargo.toml" || features=(--features "$target")
dict=$fuzz/dict/$target.dict
[[ -f $dict ]] || dict=$fuzz/dict/text.dict

# Selectors of the algorithms, from the harness: `tokenize`, `count` and `lindera` take -1 (None) through the last one, `capi` also
# an invalid one on each side. Text seeds get them as their first bytes, then the options and threshold.
selectors=47
[[ $target != capi ]] || selectors=49
# Writes seeds of real text into $1, from the algorithms file of tests/corpora.sh, where the line number is the number of the
# algorithm. The selector byte of a harness is that number plus 1, or plus 2 for capi, which also takes an invalid one
# below the first.
add_corpus_seeds() {
    [[ -f ${FUZZ_CORPORA:-}/algorithms && $target != bundle ]] || return 0
    local name file line words index=0 selector lines=${FUZZ_SEED_LINES:-25} count first=1
    [[ $target != capi ]] || first=2
    while read -r name; do
        selector=$((index++ + first))
        for file in "$FUZZ_CORPORA/$name.txt" "$FUZZ_CORPORA/$name.web.txt"; do
            [[ -f $file ]] || continue
            count=0
            while IFS= read -r line; do
                {
                    printf "$(printf '\\x%02x\\x%02x\\xb4' "$selector" $((count % 2 * 7)))"
                    printf '%s' "$line"
                } > "$1/real-$(basename "$file")-$selector-$((count++))"
            done < <(awk 'length($0) > 0 && length($0) <= 400' "$file" | shuf -n "$lines")
        done
        # The word lists of Snowball are in directories named like the algorithm, with `dutch_porter`.
        words=$FUZZ_CORPORA/snowball-data/${name/dutchporter/dutch_porter}/voc.txt
        [[ -f $words ]] || continue
        for ((count = 0; count < lines; count++)); do
            {
                printf "$(printf '\\x%02x\\x%02x\\xb4' "$selector" 0)"
                shuf -n 30 "$words" | tr '\n' ' '
            } > "$1/words-$name-$count"
        done
    done < "$FUZZ_CORPORA/algorithms"
}

# Copies the seeds into $1: raw ones as they are, and each text seed once per algorithm, in exact and in permissive fuzzy mode.
add_seeds() {
    local seed selector options
    add_corpus_seeds "$1"
    find "$fuzz/seeds" -type f ! -name '.*' ! -name '*.txt' "${seed_filter[@]}" -exec cp -f -t "$1" {} + 2> /dev/null || true
    [[ $target != bundle ]] || return 0
    for seed in "$fuzz"/seeds/*.txt; do
        for ((selector = 0; selector < selectors; selector++)); do
            for options in 0 7; do
                {
                    printf "$(printf '\\x%02x\\x%02x\\xb4' "$selector" "$options")"
                    cat "$seed"
                } > "$1/$(basename "$seed" .txt)-$selector-$options"
            done
        done
    done
}

seed_filter=(! -name 'bundle-*')
[[ $target != bundle ]] || seed_filter=(-name 'bundle-*')

# Inputs stay within 4 KiB, which keeps fuzzing fast. If a seed is larger, one instance may grow them to its size.
max_len=$(find "$fuzz/seeds" -type f ! -name '.*' "${seed_filter[@]}" -printf '%s\n' 2> /dev/null | sort -n | tail -n 1)
max_len=$((${max_len:-0} < 4096 ? 4096 : max_len > 1048576 ? 1048576 : max_len))

# This repository's C code gets the same instrumentation as the Rust code. Other C code stays plain: build scripts
# aren't linked with the AFL or ASan runtime, and Lindera's compile aws-lc for their dictionary downloads.
mkdir -p "$work"
cat > "$work/cc" << EOF
#!/bin/sh
case \$CARGO_MANIFEST_DIR in
    "$(cd "$fuzz/.." && pwd -P)"*) exec "$afl/bin/afl-clang-fast" "\$@" ;;
esac
exec cc "\$@"
EOF
chmod +x "$work/cc"
[[ ! -x $afl/bin/afl-clang-fast ]] || export CC=$work/cc

build() {
    cargo afl build --locked --release --manifest-path "$fuzz/Cargo.toml" --target $triple --target-dir "$work/$1" --bin "$target" "${features[@]}"
}
build fast
fast=$work/fast/$triple/release/$target
if ((smoke)); then
    asan=$fast
else
    AFL_USE_ASAN=1 RUSTFLAGS="${RUSTFLAGS:-} -Zsanitizer=address" ASAN_OPTIONS=detect_leaks=0 build asan
    asan=$work/asan/$triple/release/$target
fi

# Runs every file in a directory through the ASan binary with leak detection, which fuzzing itself can't do, and
# prints the files that fail.
replay() {
    find "$1" -type f ! -name '.*' -print0 |
        ASAN_OPTIONS=detect_leaks=1:abort_on_error=1:max_allocation_size_mb=$memory BINARY=$asan \
            xargs -0 -r -P "$jobs" -n 1 sh -c 'timeout 60 "$BINARY" < "$1" > /dev/null 2>&1 || printf "%s\n" "$1"' sh
}

rm -rf "$out" "$findings"
mkdir -p "$corpus" "$out" "$findings" "$known"

# Stops with the inputs of directory $1 that still fail, kept in $findings.
check() {
    local broken first
    broken=$(replay "$1")
    [[ -n $broken ]] || return 0
    while IFS= read -r file; do
        cp "$file" "$findings/"
    done <<< "$broken"
    first=${broken%%$'\n'*}
    ASAN_OPTIONS=detect_leaks=1:abort_on_error=1:max_allocation_size_mb=$memory timeout 60 "$asan" < "$first" || true
    printf '%s fails: %s\n' "$2" "$broken" >&2
    echo "reproduce: $asan < $first" >&2
    exit 1
}

# afl-fuzz only skips a crashing seed, and doesn't keep its findings for the next run, so both are checked here.
if [[ -d $fuzz/seeds ]]; then
    target_seeds=$work/seeds/$target
    rm -rf "$target_seeds"
    mkdir -p "$target_seeds"
    add_seeds "$target_seeds"
    check "$target_seeds" seed
fi
# A smoke run has no ASan binary, so it can't tell whether an earlier finding is fixed.
if ((!smoke)); then
    fixed=$(comm -23 <(find "$known" -type f | sort) <(replay "$known" | sort))
    [[ -z $fixed ]] || xargs -d '\n' rm -f <<< "$fixed"
fi
check "$known" "earlier finding"
add_seeds "$corpus"
[[ -n $(ls -A "$corpus") ]] || echo seed > "$corpus/seed"

export AFL_NO_UI=1 AFL_NO_AFFINITY=1 AFL_SKIP_CPUFREQ=1 AFL_I_DONT_CARE_ABOUT_MISSING_CRASHES=1
# The corpus is resumed, so CmpLog skips it and calibration is short.
export AFL_CMPLOG_ONLY_NEW=1 AFL_FAST_CAL=1

pids=()
start() {
    local name=$1
    shift
    cargo afl fuzz -i "$corpus" -o "$out" -x "$dict" -t 5000 -G "${limit:-4096}" ${seconds:+-V "$seconds"} "$@" > "$out/$name.log" 2>&1 &
    pids+=($!)
}
# One main instance with CmpLog (solves magic bytes and comparisons; T also solves case-folded ones), one with
# AddressSanitizer, the rest at full speed with varied schedules, the last with the MOpt mutator.
# ASan reserves terabytes of address space, so its instance limits single allocations instead.
start main -M main -l 2AT -m "$memory" -- "$fast"
((jobs < 2 || smoke)) || ASAN_OPTIONS=abort_on_error=1:symbolize=0:detect_leaks=0:detect_odr_violation=0:max_allocation_size_mb=$memory \
    start asan -S asan -m none -c - -- "$asan"
first_fast=$((smoke ? 1 : 2))
if ((jobs > first_fast && max_len > 4096)); then
    limit=$max_len start big -S big -m "$memory" -c - -- "$fast"
    ((++first_fast))
fi
format=(-a text)
[[ $target != bundle ]] || format=(-a binary)
for ((i = first_fast; i < jobs; i++)); do
    schedule=(-p explore)
    ((i % 2)) || schedule=(-p exploit)
    ((i < jobs - 1 || jobs < 4)) || schedule+=(-L 0)
    start "fast$i" -S "fast$i" "${schedule[@]}" "${format[@]}" -m "$memory" -c - -- "$fast"
done
echo "fuzzing $target with $jobs instances; status: cargo afl whatsup $out"

interrupted=
trap 'interrupted=1' INT TERM
failed=
for pid in "${pids[@]}"; do
    wait "$pid" || failed=1
done
while [[ -n $(jobs -rp) ]]; do
    wait || true
done
trap - INT TERM

cargo afl whatsup -s -d "$out" || true

if [[ -n $failed && -z $interrupted ]]; then
    tail -n 20 "$out"/*.log
    echo "an afl-fuzz instance failed" >&2
    exit 1
fi

count=0
for file in "$out"/*/crashes/id* "$out"/*/hangs/id*; do
    kind=$(basename "$(dirname "$file")")
    # Shared machines stall, so a hang counts only if the fast build repeats it.
    [[ $file != */hangs/* ]] || ! timeout 10 "$fast" < "$file" > /dev/null 2>&1 || continue
    # AFL's file names contain ':', which CI artifact uploads reject.
    cp "$file" "$findings/$kind-$((++count))"
done

queues=()
for queue in "$out"/*/queue; do
    queues+=(-i "$queue")
done
rm -rf "$corpus.new"
if cargo afl cmin "${queues[@]}" -o "$corpus.new" -T all -m "$memory" -- "$fast" > "$work/cmin.log" 2>&1; then
    rm -rf "$corpus"
    mv "$corpus.new" "$corpus"
    echo "corpus: $(ls "$corpus" | wc -l) files"
else
    tail -n 20 "$work/cmin.log"
    echo "minimization failed, keeping the old corpus" >&2
fi

leaks=0
((smoke)) || while IFS= read -r file; do
    [[ -n $file ]] || continue
    cp "$file" "$findings/leak-$((++leaks))"
    ((++count))
done <<< "$(replay "$corpus")"
((leaks == 0)) || echo "$leaks inputs fail with leak detection on" >&2

if ((count)); then
    stamp=$(date +%s)
    for file in "$findings"/*; do
        cp "$file" "$known/$stamp-$(basename "$file")"
    done
    echo "$count findings in $findings" >&2
    echo "reproduce: $asan < $findings/<file>" >&2
    exit 1
fi
