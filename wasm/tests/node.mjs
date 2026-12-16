// Build first with:
//   wasm-pack build wasm --target nodejs --out-dir pkg-node

import assert from "node:assert/strict";
import wasm from "../pkg-node/language_tokenizer_wasm.js";

const {
    Algorithm,
    JapaneseDictionaryKind,
    MatchMode,
    tokenize,
    findMatch,
    findAllMatches,
    algorithmName,
    algorithmFromName,
    isSnowballAlgorithm,
    isCjkAlgorithm,
    isSoutheastAsianAlgorithm,
    setDictionaryBundle,
    setJapaneseEmbeddedDictionary,
} = wasm;

const english = algorithmFromName("english");
assert.equal(english, Algorithm.English);
assert.equal(algorithmName(english), "English");
assert.equal(isSnowballAlgorithm(english), true);
assert.equal(isCjkAlgorithm(Algorithm.Japanese), true);
assert.equal(isSoutheastAsianAlgorithm(Algorithm.Thai), true);
assert.throws(() => algorithmFromName("unknown-lang"), /unknown algorithm name/);
assert.throws(() => MatchMode.fuzzy(1.5), /threshold/);
assert.throws(() => MatchMode.both(Number.NaN), /threshold/);
assert.throws(() => findMatch({}, [], Algorithm.English, MatchMode.exact(), false), /must be an Array/);
assert.throws(
    () => findMatch(new Array(100_000_000), [{ text: "a", start: 0, len: 1 }], Algorithm.English, MatchMode.exact(), false),
    /haystack\[0\]/,
);
assert.throws(() => setJapaneseEmbeddedDictionary(JapaneseDictionaryKind.Ipadic), /japanese-lindera/);
assert.throws(() => setDictionaryBundle(Algorithm.Japanese, undefined), /lindera-bundle/);

const haystackText = "Running runners ran swiftly across beautiful gardens.";
const needleText = "ran swift";

const haystack = tokenize(haystackText, Algorithm.English, false);
const needle = tokenize(needleText, Algorithm.English, false);

console.log("English tokens:", haystack);

const matched = findMatch(haystack, needle, Algorithm.English, MatchMode.both(0.75), false);
console.log("Match for 'ran swift':", matched);
assert.ok(matched);
assert.equal(matched.kind, "exact");

// Permissive case matching: capitalized haystack matches lowercase needle under `caseSensitive = true`.
const casedHay = tokenize("Running Swiftly Across Gardens", Algorithm.English, true);
const lowerNdl = tokenize("running swiftly", Algorithm.English, true);
assert.equal(findMatch(casedHay, lowerNdl, Algorithm.English, MatchMode.exact(), false), undefined);
const permissiveMatch = findMatch(casedHay, lowerNdl, Algorithm.English, MatchMode.exact(), true);
console.log("Permissive case match:", permissiveMatch);
assert.ok(permissiveMatch);

const missing = findMatch(
    haystack,
    [{ text: "unmatched", start: 0, len: 9 }],
    Algorithm.English,
    MatchMode.exact(),
    false,
);
assert.equal(missing, undefined);

const multiHaystack = tokenize("cats and more cats!", Algorithm.English, false);
const catNeedle = tokenize("cat", Algorithm.English, false);
const allMatches = findAllMatches(multiHaystack, catNeedle, Algorithm.English, MatchMode.exact(), false);
console.log("All matches for 'cat':", allMatches);
assert.equal(allMatches.length, 2);

const japaneseTokens = tokenize("東京駅で新しい本を買いました。", Algorithm.Japanese, false);
console.log("Japanese ICU tokens:", japaneseTokens);
assert.ok(japaneseTokens.length > 0);

const thaiTokens = tokenize("ภาษาไทยใช้งานได้ดี", Algorithm.Thai, false);
console.log("Thai ICU tokens:", thaiTokens);
assert.ok(thaiTokens.length > 0);

// Halfwidth voicing mark after non-width kana folds cleanly in Southeast Asian mode.
const foldedKana = tokenize("か\uff9e", Algorithm.Thai, false);
assert.deepEqual(foldedKana, [{ text: "が", start: 0, len: 2 }]);

// Exercise > 31-byte Snowball words (`lt_wasm_realloc` path in the freestanding WASM libc shim).
const longWord = "supercalifragilisticexpialidocious".repeat(10);
const longTokens = tokenize(longWord, Algorithm.English, false);
assert.equal(longTokens.length, 1);
assert.equal(longTokens[0].len, longWord.length);

// Fuzzy matching and expected error handling.
const fuzzyHay = tokenize("colour", Algorithm.English, false);
const fuzzyNdl = tokenize("color", Algorithm.English, false);
const fuzzyMatch = findMatch(fuzzyHay, fuzzyNdl, Algorithm.English, MatchMode.fuzzy(0.75), false);
assert.ok(fuzzyMatch);
assert.equal(fuzzyMatch.kind, "fuzzy");
assert.throws(() => tokenize("hello", Algorithm.None, false), /No tokenizer/);

console.log("All WASM Node.js assertions passed.");
