#!/bin/sh
# dict-view <english-concept> — what the dictionary carries for a concept.
#
# For every entry whose lexical surface matches the concept, print three facts:
#   <spelling> be word dictionary def          the entry's Pyac spelling (key)
#   ... be translation unique ya               its unique translation
#   ... index num N be definition ya           its definition(s)
#
# This is a presentation filter over the normative Rust tooling
# (pyac-dictionary search-dictionaryEntry). All dictionary lookup, decoding, and
# grounding logic stays in Rust; this script only selects which rendered lines to
# show, so a student sees the candidate unique translations and definitions
# without the full record's noise (plain translations, source links, offsets).
#
# Usage:  scripts/dict-view.sh section
set -eu

[ "$#" -eq 1 ] || { echo "usage: $0 <english-concept>" >&2; exit 2; }

export PATH="$HOME/.cargo/bin:$PATH"
cd "$(dirname "$0")/.." || exit 1

cargo run --release -q --bin pyac-dictionary -- \
    search-dictionaryEntry kwon/reference.pyac en "$1" 2>/dev/null \
  | jq -r '.matches[].text' \
  | grep -E 'def|unique'