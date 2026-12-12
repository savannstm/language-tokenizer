#!/usr/bin/env bash
# Coverage-guided fuzzing with AFL++. Linux only; on Windows run it in WSL.
#
#   bash fuzz/fuzz.sh setup                one time: cargo-afl and AFL++ (needs cargo-binstall)
#   bash fuzz/fuzz.sh <target> [seconds]   without seconds, runs until Ctrl-C
#
# Targets are the bins in fuzz/Cargo.toml; a target with a feature of its own name (lindera, bundle) is built with it.
# Each target uses fuzz/dict/<target>.dict, or fuzz/dict/text.dict if it has none. Any file is a valid seed: to keep a crash as a regression
# test, copy it into fuzz/seeds/. The corpus maintains itself (fuzz/corpus.tar.gz, if there is one,
# is a head start for an empty corpus). Everything generated goes to $FUZZ_WORK (default ~/.cache/fuzz/<repo>).
#
# Reported: crashes, hangs (over 5 s), memory errors, leaks, and runaway allocations (MEMORY_MB, default 2048).
set -euo pipefail
shopt -s nullglob

fuzz=$(cd "$(dirname "$0")" && pwd)
work=${FUZZ_WORK:-$HOME/.cache/fuzz/$(basename "$(dirname "$fuzz")")}
version=$(sed -n '/^name = "afl"$/{n;s/^version = "\(.*\)"\r\?$/\1/p}' "$fuzz/../Cargo.lock")

if [[ ${1:-} == setup ]]; then
    if [[ $(cargo afl --version 2> /dev/null) != "cargo-afl $version"* ]]; then
        cargo binstall -y --force --disable-strategies compile "cargo-afl@$version"
    fi
    [[ $(cargo afl --version) != *"with plugins"* ]] || exit 0
    # The CmpLog plugins must be built against the same LLVM major version as rustc.
    llvm=$(rustc -vV | sed -n 's/^LLVM version: \([0-9]*\).*/\1/p')
    if ! command -v "llvm-config-$llvm" > /dev/null; then
        curl -sSfL https://apt.llvm.org/llvm.sh | sudo bash -s "$llvm"
        sudo apt-get install -y "llvm-$llvm-dev"
    fi
    # A prebuilt cargo-afl carries no AFL++ sources; --update makes it clone them.
    cargo afl config --build --plugins --update
    exit
fi

target=${1:?usage: fuzz.sh setup | fuzz.sh <target> [seconds]}
seconds=${2:-}
jobs=${JOBS:-$(nproc)}
triple=x86_64-unknown-linux-gnu
corpus=$work/corpus/$target
out=$work/out/$target
findings=$work/findings/$target
memory=${MEMORY_MB:-2048}
features=()
! grep -q "^$target = " "$fuzz/Cargo.toml" || features=(--features "$target")
dict=$fuzz/dict/$target.dict
[[ -f $dict ]] || dict=$fuzz/dict/text.dict

# Inputs stay within 4 KiB, which keeps fuzzing fast. If a seed is larger, one instance may grow them to its size.
max_len=$(find "$fuzz/seeds" -type f ! -name '.*' -printf '%s\n' 2> /dev/null | sort -n | tail -n 1)
max_len=$((${max_len:-0} < 4096 ? 4096 : max_len > 1048576 ? 1048576 : max_len))

# This repository's C code gets the same instrumentation as the Rust code. Other C code stays plain: build scripts
# aren't linked with the AFL or ASan runtime, and Lindera's compile aws-lc for their dictionary downloads.
rustc_id=$(rustc -vV | awk '/^release:/ {r = $2} /^commit-hash:/ {h = substr($2, 1, 7)} END {print "rustc-" r "-" h}')
mkdir -p "$work"
cat > "$work/cc" << EOF
#!/bin/sh
case \$CARGO_MANIFEST_DIR in
    $(cd "$fuzz/.." && pwd -P)*) exec "${XDG_DATA_HOME:-$HOME/.local/share}/afl.rs/$rustc_id/afl.rs-$version/afl/bin/afl-clang-fast" "\$@" ;;
esac
exec cc "\$@"
EOF
chmod +x "$work/cc"
export CC=$work/cc

build() {
    cargo afl build --locked --release --manifest-path "$fuzz/Cargo.toml" --target $triple --target-dir "$work/$1" --bin "$target" "${features[@]}"
}
build fast
AFL_USE_ASAN=1 RUSTFLAGS=-Zsanitizer=address ASAN_OPTIONS=detect_leaks=0 build asan
fast=$work/fast/$triple/release/$target
asan=$work/asan/$triple/release/$target

# Runs every file in a directory through the ASan binary with leak detection, which fuzzing itself can't do, and
# prints the files that fail.
replay() {
    find "$1" -type f ! -name '.*' -print0 |
        ASAN_OPTIONS=detect_leaks=1:abort_on_error=1:max_allocation_size_mb=$memory BINARY=$asan \
            xargs -0 -r -P "$jobs" -n 1 sh -c 'timeout 60 "$BINARY" < "$1" > /dev/null 2>&1 || printf "%s\n" "$1"' sh
}

# afl-fuzz only skips a crashing seed, so regressions are checked here.
mkdir -p "$corpus"
if [[ -d $fuzz/seeds ]]; then
    broken=$(replay "$fuzz/seeds")
    if [[ -n $broken ]]; then
        first=${broken%%$'\n'*}
        ASAN_OPTIONS=detect_leaks=1:abort_on_error=1:max_allocation_size_mb=$memory timeout 60 "$asan" < "$first" || true
        printf 'seed fails: %s\n' "$broken" >&2
        echo "reproduce: $asan < $first" >&2
        exit 1
    fi
fi
if [[ -z $(ls -A "$corpus") && -f $fuzz/corpus.tar.gz ]]; then
    tar -xzf "$fuzz/corpus.tar.gz" -C "$corpus"
fi
find "$fuzz/seeds" -type f ! -name '.*' -exec cp -f -t "$corpus" {} + 2> /dev/null || true
[[ -n $(ls -A "$corpus") ]] || echo seed > "$corpus/seed"

rm -rf "$out" "$findings"
mkdir -p "$out" "$findings"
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
((jobs < 2)) || ASAN_OPTIONS=abort_on_error=1:symbolize=0:detect_leaks=0:detect_odr_violation=0:max_allocation_size_mb=$memory \
    start asan -S asan -m none -c - -- "$asan"
first_fast=2
if ((jobs > 2 && max_len > 4096)); then
    limit=$max_len start big -S big -m "$memory" -c - -- "$fast"
    first_fast=3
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
    # AFL's file names contain ':', which CI artifact uploads reject.
    cp "$file" "$findings/$(basename "$(dirname "$file")")-$((++count))"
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
while IFS= read -r file; do
    [[ -n $file ]] || continue
    cp "$file" "$findings/leak-$((++leaks))"
    ((++count))
done <<< "$(replay "$corpus")"
((leaks == 0)) || echo "$leaks inputs fail with leak detection on" >&2

if ((count)); then
    echo "$count findings in $findings" >&2
    echo "reproduce: $asan < $findings/<file>" >&2
    exit 1
fi
