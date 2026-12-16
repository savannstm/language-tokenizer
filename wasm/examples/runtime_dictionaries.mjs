// Choose Lindera dictionaries at run time: a ZIP archive per language, or else the embedded Japanese one that
// LT_JP_EMBED picks (`ipadic`, `neologd` or `unidic`). Needs a package built with the `*-lindera` features and
// `lindera-bundle`.
import { readFile } from "node:fs/promises";
import api from "../pkg-node/language_tokenizer_wasm.js";

const { Algorithm, JapaneseDictionaryKind, setDictionaryBundle, setJapaneseEmbeddedDictionary, tokenize } = api;
const [japanese, chinese, korean] = process.argv.slice(2);

if (japanese) {
    console.log("Applied Japanese bundle:", setDictionaryBundle(Algorithm.Japanese, await readFile(japanese)));
} else {
    const kind = { neologd: "IpadicNeologd", unidic: "Unidic" }[process.env.LT_JP_EMBED] ?? "Ipadic";
    console.log(
        `Selected embedded Japanese dictionary ${kind}:`,
        setJapaneseEmbeddedDictionary(JapaneseDictionaryKind[kind]),
    );
}
if (chinese) console.log("Applied Chinese bundle:", setDictionaryBundle(Algorithm.Chinese, await readFile(chinese)));
if (korean) console.log("Applied Korean bundle:", setDictionaryBundle(Algorithm.Korean, await readFile(korean)));

for (const [label, text] of [
    ["Japanese", "東京都に住んでいます。"],
    ["Chinese", "我在北京学习中文。"],
    ["Korean", "서울역에서 기차를 탔습니다."],
]) {
    try {
        console.log(
            `${label} tokens:`,
            tokenize(text, Algorithm[label], false).map((token) => token.text),
        );
    } catch (error) {
        console.log(`${label} failed: ${error.message}`);
    }
}
