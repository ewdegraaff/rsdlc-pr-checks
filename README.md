# tally

Counts lines, words and bytes, like a small `wc`.

## Flags

| Flag | What it does |
|---|---|
| `--json` | One JSON object per input instead of the plain columns |
| `--chars` | Adds the character count (Unicode code points) after the bytes in the plain columns |
| `--longest` | Adds the length of the longest line (Unicode code points, newline excluded) before the name in the plain columns |
| `--version` | Prints the version line and exits |
| `--help` | Prints the flags and exits |

With no FILE, tally reads stdin.
