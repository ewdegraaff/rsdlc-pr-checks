# Contract: --longest prints the longest line's length (card 2)

Build with `cargo build` in the project root; `tally` below means the built `target/debug/tally`, by absolute path. Run each row in an empty temporary directory, after making these files there:

- `r.txt`: `printf 'ab\nabcd\n' > r.txt`
- `u.txt`: `printf 'h\303\251llo \360\237\230\200\nab\n' > u.txt` (the lines "héllo 😀" and "ab"; 15 bytes)
- `t.txt`: `printf 'x\na\tb\r' > t.txt` (the second line is a, tab, b, carriage return, with no final newline)
- `a.txt`: `printf 'abcdef\nx\n' > a.txt`
- `b.txt`: `printf 'hi\n' > b.txt`
- `e.txt`: `printf '' > e.txt` (empty)

A character is one Unicode code point. A line ends at a newline; a last line with no newline is still a line here. "stdout is" means the whole of stdout, each line ending in a newline.

| id | kind | criterion | how to observe | pass when |
|----|------|-----------|----------------|-----------|
| C1 | new | With --longest, the longest line's length, without its newline, is an extra number after the bytes and before the name | scenario: `tally --longest < r.txt` | exit 0 and stdout is `2 2 8 4 -` |
| C2 | new | The length is in characters, not bytes; only the newline is left out, so a tab and a carriage return each count as one; a last line with no newline counts | scenario: `tally --longest < u.txt` and then `tally --longest < t.txt` | both exit 0; the first stdout is `2 3 15 7 -`; the second is `1 3 6 4 -` |
| C3 | new | With several FILE arguments, each input's line carries its own longest length, and an empty input has 0 | scenario: `tally --longest a.txt e.txt b.txt` | exit 0 and stdout is the three lines `2 2 9 6 a.txt`, `0 0 0 0 e.txt`, `1 1 3 2 b.txt` |
| C4 | new | Next to the other output flags, the --chars count stays before the longest length whichever flag comes first, and the JSON output is not changed by --longest | scenario: `tally --chars --longest u.txt`, then `tally --longest --chars u.txt`, then `tally --json --longest u.txt` | all exit 0; the first two stdouts are each `2 3 15 11 7 u.txt`; the third is `{"file":"u.txt","lines":2,"words":3,"bytes":15}` |
| C5 | new | The help lists the new flag | scenario: `tally --help` | exit 0 and stdout contains `--longest` |
| C6 | keep | Without --longest the output is unchanged: plain columns, with --chars, and JSON | scenario: `tally < r.txt`, then `tally --chars u.txt`, then `tally --json < r.txt` | all exit 0; stdout is `2 2 8 -`, then `2 3 15 11 u.txt`, then `{"file":"-","lines":2,"words":2,"bytes":8}` |
| C7 | keep | The baseline behaviour holds and every flag the help lists is described in the README | test (guard): `cargo test --test e2e_baseline` and `cargo test --test flags_documented`, in the project root | both commands exit 0 and each runs at least one test |
