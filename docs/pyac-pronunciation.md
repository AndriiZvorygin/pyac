# Pyac spelling and pronunciation

The canonical dictionary spelling is ASCII. Each alphabetic glyph has a
phonemic correspondence that can be written with IPA. IPA is a pronunciation
rendering of the same glyph sequence; it does not name a different dictionary
entry.

For example:

| ASCII | IPA | pronunciation cue |
|---|---|---|
| `a` | /ä/ | central open vowel, like the `a` in *arm* |
| `c` | /ʃ/ | “sh” in *shout* |
| `e` | /e̞/ | mid front vowel, like the `e` in *enter* |
| `j` | /ʒ/ | the middle consonant in *garage* |
| `o` | /o̞/ | mid back rounded vowel, like the `o` in *robot* |
| `q` | /ŋ/ | “ng” in *English* |
| `r` | /r/ | an alveolar trill |
| `x` | /x/ | the consonant in Scottish *loch* |
| `y` | /j/ | “y” in *you* |

`word_code::decode_ipa` returns raw IPA without slash delimiters, and
`word_code::encode_ipa` parses that same form back into an HNUC. For example,
`tyo2t` decodes as `tjo̞˨t` (conventionally `/tjo̞˨t/`) and that IPA parses to the
same identity. Input must match the decoder's exact canonical transcription;
slash delimiters and sequences that collapse to another canonical spelling are
rejected. IPA input converts one word at a time; dictionary source keys remain
ASCII.

A separate `word_code::decode_tone_approximation` reading aid renders `tyo2t` as
`tyout` and `tyo7t` as `tyoit`. That mode replaces the low/high tone marks with
`u`/`i`; it is an approximation, not IPA or a canonical spelling.

The complete alphabetic correspondence is:

| ASCII | IPA | ASCII | IPA | ASCII | IPA |
|---|---|---|---|---|---|
| `a` | /ä/ | `j` | /ʒ/ | `s` | /s/ |
| `b` | /b/ | `k` | /k/ | `t` | /t/ |
| `c` | /ʃ/ | `l` | /l/ | `u` | /u/ |
| `d` | /d/ | `m` | /m/ | `v` | /v/ |
| `e` | /e̞/ | `n` | /n/ | `w` | /w/ |
| `f` | /f/ | `o` | /o̞/ | `x` | /x/ |
| `g` | /g/ | `p` | /p/ | `y` | /j/ |
| `h` | /ʰ/ | `q` | /ŋ/ | `z` | /z/ |
| `i` | /i/ | `r` | /r/ |  |  |

This makes the ASCII form a compact, web-safe spelling of the phoneme sequence.
The HNUC word codec is a separate positional packing: it maps glyph codes into
the 16-bit identity and decodes those fields back, without a word-by-word
pronunciation lookup. The dictionary continues to use canonical ASCII Pyac
spellings as keys.

The historical language specification also describes an IPA script. The Rust
core implements both IPA decoding and its exact inverse for word-level HNUC
conversion. It is not a second input spelling for dictionary source keys.

Tone and extended glyphs follow their HNUC positions: `2` is low tone /˨/, `7`
is high tone /˦/, `6` is /ə/, `1` and `3` are vowel values /ɪ/ and /æ/, and `4`
and `8` are click consonants /ǀ/ and /ǁ/. These position-specific assignments
are why the IPA conversion decodes the HNUC first instead of replacing bytes
blindly. Reserved/error glyphs without a phonemic value are rejected.
