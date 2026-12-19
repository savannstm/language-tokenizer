#!/usr/bin/env bash
# Fetches the real text that the ignored tests read from $LT_CORPUS_DIR, and the seeds that fuzz/fuzz.sh can add. The files
# are for testing only, not for the repo.
#
# - <algorithm>.txt, one sentence per line, from Tatoeba (CC BY 2.0 FR, https://tatoeba.org). The whole file is kept,
#   because the tests take their lines from all of it.
# - <algorithm>.web.txt, one paragraph per line, from the start of the CC-100 web text of the language (Common Crawl terms
#   of use, https://data.statmt.org/cc-100). Unlike Tatoeba, it has the mess of the web: markup, other scripts, stray
#   marks. There is none for Sesotho.
#   Both are read by `real_text_gives_valid_tokens` in tests/fuzz.rs.
# - <name>.conllu, the test set of a Universal Dependencies treebank (CC BY-SA, mostly), and <name>.gold, lines of
#   `text TAB words`, from other corpora, whose words `segmentation_matches_gold_words` compares with:
#   - Burmese: the Asian Language Treebank (CC BY 4.0, NICT), whose words are separated by spaces. The text is
#     those words without the spaces.
#   - Khmer: khPOS (CC BY-NC-SA 4.0), the same way, with `~` joining the parts of a compound.
#   - Lao: HVULao_NLP (no license stated), whose sentences are written with spaces between phrases.
# - unicode/, the conformance files of Unicode, for `unicode_conformance_strings_give_valid_tokens`.
# - snowball-data/, the word lists and expected stems of Snowball, at the commit that matches 3rdparty/snowball, for
#   `snowball_data_words_keep_valid_tokens_and_stem_like_snowball`.
# - algorithms, the names of the algorithms in the order of their numbers, which fuzz/fuzz.sh reads to tell what language
#   a file is in.
#
#   bash tests/corpora.sh <dir> [max Tatoeba sentences per language, default all of them] [MB of CC-100 archive per
#       language, default 4]
#   LT_CORPUS_DIR=<dir> cargo test --release --test fuzz --features snowball,southeast-asian,japanese-icu,chinese-icu \
#       -- --ignored
set -euo pipefail

dir=${1:?usage: corpora.sh <dir> [max sentences] [web MB]}
max=${2:-0}
web_bytes=$((${3:-4} * 1000000))
mkdir -p "$dir/unicode"
trap 'rm -f "$dir"/.*.bz2 "$dir"/.cc-* "$dir/.alt.zip"' EXIT
names=()

# Algorithm name (as `Algorithm::name()`, lowercase) and the ISO 639-3 code of its Tatoeba language. The Snowball
# algorithms for English and Dutch share one language, and Early Modern English has none of its own.
while read -r name code; do
    [[ -f $dir/.$code.bz2 ]] || curl -sSfL -o "$dir/.$code.bz2" "https://downloads.tatoeba.org/exports/per_language/$code/${code}_sentences.tsv.bz2"
    # `head` closing the pipe makes the rest fail with SIGPIPE, which is expected.
    { bzcat "$dir/.$code.bz2" | cut -f3 | if ((max > 0)); then head -n "$max"; else cat; fi > "$dir/$name.txt"; } 2> /dev/null || true
    echo "$name: $(wc -l < "$dir/$name.txt") sentences"
    names+=("$name")
done << 'LANGUAGES'
arabic ara
armenian hye
basque eus
catalan cat
czech ces
danish dan
dutch nld
dutchporter nld
earlymodernenglish eng
english eng
esperanto epo
estonian est
finnish fin
french fra
german deu
greek ell
hindi hin
hungarian hun
indonesian ind
irish gle
italian ita
lithuanian lit
lovins eng
nepali npi
norwegian nob
persian pes
polish pol
porter eng
portuguese por
romanian ron
russian rus
serbian srp
sesotho sot
spanish spa
swedish swe
tamil tam
turkish tur
ukrainian ukr
yiddish yid
japanese jpn
chinese cmn
korean kor
thai tha
burmese mya
lao lao
khmer khm
LANGUAGES
printf '%s\n' "${names[@]}" > "$dir/algorithms"

# Algorithm name and the code of its CC-100 language. The start of the archive is read, and cut after the last whole line.
while read -r name code; do
    [[ -f $dir/.cc-$code.txt ]] || {
        # The archive is cut in the middle, so xz reports an error after the text it could read. A blank line ends a document.
        { curl -sSfL -r "0-$((web_bytes - 1))" "https://data.statmt.org/cc-100/$code.txt.xz" | xz -dc 2> /dev/null |
            awk 'NF { if (previous != "") print previous; previous = $0 }' > "$dir/.cc-$code.txt"; } || true
    }
    if [[ -s $dir/.cc-$code.txt ]]; then
        cp "$dir/.cc-$code.txt" "$dir/$name.web.txt"
        echo "$name: $(wc -l < "$dir/$name.web.txt") web paragraphs"
    else
        echo "$name: no web text" >&2
        rm -f "$dir/.cc-$code.txt"
    fi
done << 'WEB'
arabic ar
armenian hy
basque eu
catalan ca
czech cs
danish da
dutch nl
dutchporter nl
earlymodernenglish en
english en
esperanto eo
estonian et
finnish fi
french fr
german de
greek el
hindi hi
hungarian hu
indonesian id
irish ga
italian it
lithuanian lt
lovins en
nepali ne
norwegian no
persian fa
polish pl
porter en
portuguese pt
romanian ro
russian ru
serbian sr
spanish es
swedish sv
tamil ta
turkish tr
ukrainian uk
yiddish yi
japanese ja
chinese zh-Hans
korean ko
thai th
burmese my
lao lo
khmer km
WEB

# The conformance files of Unicode. Their newest versions only add characters, which the tests don't need to know.
for file in NormalizationTest.txt auxiliary/WordBreakTest.txt auxiliary/GraphemeBreakTest.txt auxiliary/SentenceBreakTest.txt; do
    curl -sSfL -o "$dir/unicode/${file##*/}" "https://www.unicode.org/Public/UCD/latest/ucd/$file"
done

# The commit whose expected stems come from the Snowball in 3rdparty/snowball. Move it with the submodule.
if [[ ! -f $dir/snowball-data/english/voc.txt ]]; then
    git init -q "$dir/snowball-data"
    git -C "$dir/snowball-data" fetch -q --depth 1 https://github.com/snowballstem/snowball-data.git 74c375e4a163fdbf88c2482ca91c7c440e5b5ba6
    git -C "$dir/snowball-data" checkout -q FETCH_HEAD
    find "$dir/snowball-data" -name '*.txt.gz' -exec gunzip -f {} +
fi

# Algorithm name, the repository of its treebank and the file in it, at a fixed release.
while read -r name repo file; do
    curl -sSfL -o "$dir/$name.conllu" "https://raw.githubusercontent.com/UniversalDependencies/UD_$repo/r2.19/$file"
done << 'TREEBANKS'
japanese Japanese-GSD ja_gsd-ud-test.conllu
korean Korean-Kaist ko_kaist-ud-test.conllu
chinese Chinese-GSD zh_gsd-ud-test.conllu
chinese-simplified Chinese-GSDSimp zh_gsdsimp-ud-test.conllu
thai Thai-PUD th_pud-ud-test.conllu
arabic Arabic-PADT ar_padt-ud-test.conllu
armenian Armenian-ArmTDP hy_armtdp-ud-test.conllu
basque Basque-BDT eu_bdt-ud-test.conllu
catalan Catalan-AnCora ca_ancora-ud-test.conllu
czech Czech-PDT cs_pdtc-ud-test.conllu
danish Danish-DDT da_ddt-ud-test.conllu
dutch Dutch-Alpino nl_alpino-ud-test.conllu
english English-EWT en_ewt-ud-test.conllu
estonian Estonian-EDT et_edt-ud-test.conllu
finnish Finnish-TDT fi_tdt-ud-test.conllu
french French-GSD fr_gsd-ud-test.conllu
german German-GSD de_gsd-ud-test.conllu
greek Greek-GDT el_gdt-ud-test.conllu
hindi Hindi-HDTB hi_hdtb-ud-test.conllu
hungarian Hungarian-Szeged hu_szeged-ud-test.conllu
indonesian Indonesian-GSD id_gsd-ud-test.conllu
irish Irish-IDT ga_idt-ud-test.conllu
italian Italian-ISDT it_isdt-ud-test.conllu
lithuanian Lithuanian-ALKSNIS lt_alksnis-ud-test.conllu
norwegian Norwegian-Bokmaal no_bokmaal-ud-test.conllu
persian Persian-Seraji fa_seraji-ud-test.conllu
polish Polish-PDB pl_pdb-ud-test.conllu
portuguese Portuguese-Bosque pt_bosque-ud-test.conllu
romanian Romanian-RRT ro_rrt-ud-test.conllu
russian Russian-GSD ru_gsd-ud-test.conllu
serbian Serbian-SET sr_set-ud-test.conllu
spanish Spanish-GSD es_gsd-ud-test.conllu
swedish Swedish-Talbanken sv_talbanken-ud-test.conllu
tamil Tamil-TTB ta_ttb-ud-test.conllu
turkish Turkish-IMST tr_imst-ud-test.conllu
ukrainian Ukrainian-IU uk_iu-ud-test.conllu
yiddish Yiddish-YiTB yi_yitb-ud-test.conllu
TREEBANKS

# The Burmese words of the Asian Language Treebank.
curl -sSfL -o "$dir/.alt.zip" https://www2.nict.go.jp/astrec-att/member/mutiyama/ALT/ALT-Parallel-Corpus-20191206.zip
unzip -p "$dir/.alt.zip" ALT-Parallel-Corpus-20191206/data_my.txt | tr -d '\r' |
    awk -F '\t' 'NF >= 2 && $2 != "" { text = $2; gsub(/ /, "", text); print text "\t" $2 }' > "$dir/burmese.gold"

# The Khmer words of khPOS.
curl -sSfL https://raw.githubusercontent.com/ye-kyaw-thu/khPOS/master/corpus-draft-ver-1.0/data/OPEN-TEST.word | tr -d '\r' |
    awk '{ gsub(/~/, ""); text = $0; gsub(/ /, "", text); print text "\t" $0 }' > "$dir/khmer.gold"

# The Lao sentences of HVULao_NLP, and the same ones with their words separated.
lao=https://raw.githubusercontent.com/HaHVU/HVULao_NLP/main/Datatest1k
paste <(curl -sSfL "$lao/testorgin1000.txt" | tr -d '\r') <(curl -sSfL "$lao/testsegsent_1000.txt" | tr -d '\r') > "$dir/lao.gold"
