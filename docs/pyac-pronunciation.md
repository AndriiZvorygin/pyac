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

The historical language specification also describes an IPA script. In this
Rust extraction, `pyac-vliw-core::word_code` currently encodes and decodes the
ASCII spelling and HNUC identity; it does not accept IPA strings as dictionary
keys. The correspondence above records how the spelling is pronounced, not an
additional source form.
