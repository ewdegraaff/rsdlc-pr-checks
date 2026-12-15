# Contract: --chars prints the character count (card 1)

Build with `cargo build` in the project root; `tally` below means the built `target/debug/tally`, by absolute path. Run each row in an empty temporary directory, after making these files there:

- `h.txt`: `printf 'h\303\251llo' > h.txt` (the text héllo, 6 bytes, no newline)
- `u.txt`: `printf 'a\303\251 \360\237\230\200\n' > u.txt` (a, é, space, emoji, newline; 9 bytes)
- `a.txt`: `printf 'h\303\251llo\n' > a.txt`
- `b.txt`: `printf 'one two\n' > b.txt`

A character is one Unicode code point. "stdout is" means the whole of stdout, each line ending in a newline.

| id | kind | criterion | how to observe | pass when |
|----|------|-----------|----------------|-----------|
| C1 | new | With --chars, stdin's character count is a fourth number after the bytes and before the name | scenario: `tally --chars < h.txt` | exit 0 and stdout is `0 1 6 5 -` |
| C2 | new | Every Unicode character counts as one, whatever its byte length, and spaces and newlines count too | scenario: `tally --chars < u.txt` | exit 0 and stdout is `1 2 9 5 -` |
| C3 | new | With several FILE arguments, each input's line carries its own character count | scenario: `tally --chars a.txt b.txt` | exit 0 and stdout is the two lines `1 1 7 6 a.txt` then `1 2 8 8 b.txt` |
| C4 | new | The help lists the new flag | scenario: `tally --help` | exit 0 and stdout contains `--chars` |
| C5 | keep | Without --chars the column output is unchanged, for stdin and for files | scenario: `tally < h.txt` and then `tally a.txt b.txt` | both exit 0; the first stdout is `0 1 6 -`; the second is the two lines `1 1 7 a.txt` then `1 2 8 b.txt` |
| C6 | keep | Without --chars the JSON output is unchanged | scenario: `tally --json < h.txt` | exit 0 and stdout is `{"file":"-","lines":0,"words":1,"bytes":6}` |
| C7 | keep | The baseline behaviour holds and every flag the help lists is described in the README | test (guard): `cargo test --test e2e_baseline` and `cargo test --test flags_documented`, in the project root | both commands exit 0 and each runs at least one test |
