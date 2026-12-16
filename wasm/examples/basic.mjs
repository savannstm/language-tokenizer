// Stem English text, find the first and every match of a query, match across capitalisation, then segment
// Japanese and Thai with ICU.
import assert from "node:assert/strict";
import api from "../pkg-node/language_tokenizer_wasm.js";

const { Algorithm, MatchMode, findAllMatches, findMatch, tokenize } = api;
const english = Algorithm.English;

// 1. Stemmed matching. Offsets count characters of the input.
const text = "The quick brown foxes are jumping quickly over lazy dogs.";
const haystack = tokenize(text, english, false);
console.log("English tokens:", haystack.map((token) => token.text));
const hit = findMatch(haystack, tokenize("jump quick", english, false), english, MatchMode.both(0.75), false);
assert.ok(hit);
console.log("Matched", Array.from(text).slice(hit.offset, hit.offset + hit.len).join(""));

const cased = tokenize("Running Foxes", english, true);
const lower = tokenize("running foxes", english, true);
assert.equal(findMatch(cased, lower, english, MatchMode.exact(), false), undefined);
console.log("Permissive case match:", findMatch(cased, lower, english, MatchMode.exact(), true));

// 2. Every match, with a fuzzy fallback.
const many = tokenize("color colour colr", english, false);
const target = tokenize("color", english, false);
console.log("All matches:", findAllMatches(many, target, english, MatchMode.both(0.8), false));

// 3. `Algorithm.None` has no tokenizer.
assert.throws(() => tokenize("hello", Algorithm.None, false));

// 4. ICU segmentation of Japanese and Thai.
console.log("Japanese tokens:", tokenize("東京駅で新しい本を買いました。", Algorithm.Japanese, false).map((t) => t.text));
console.log("Thai tokens:", tokenize("ภาษาไทยใช้งานได้ดี", Algorithm.Thai, false).map((t) => t.text));
