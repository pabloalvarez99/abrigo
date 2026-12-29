---
name: test-on-github
description: Where to run the checks. Use when deciding what to run locally, or when a check is green on your machine and red on GitHub.
---

# Test on GitHub

The answer that counts is the `gate` check on your exact commit. You do not
need to run everything on your own machine.

## Locally: only what you are changing

| Changed | Run |
|---|---|
| Rust | `cargo test --locked -p <crate>` |
| Engine | `./ci.sh engine` (downloads the weather files) |
| Web logic | `./ci.sh web` |
| One protective view | `./ci.sh "protective phone es"` |
| Gate scripts | `python3 -B -m unittest discover -s scripts -p 'test_*.py'` |

Browser checks need Chrome or Chromium; set `CHROME` to its path
(`web/scripts/cdp.mjs`).

## Everything: open a pull request

A draft is fine. `gate.yml` runs the parts side by side and then `gate`.
GitHub may hold a first contribution's run until a maintainer approves it.

## When it is red

1. Open the failed job and read its first `FAIL` line.
2. A red `gate` with green parts means a count, a file or a part is missing:
   see the `add-a-test` skill.
3. Reproduce just that part, fix, push once. A newer push cancels the older run
   of the same branch (`concurrency` in `gate.yml`), so do not push to "retry".
4. Green locally, red there: compare versions (`rust-toolchain.toml`, Node 22)
   and fonts. A narrow system font can hide an overflow
   (`web/scripts/large-text.mjs`).

## Watch for

- `./ci.sh <part>` empties `target/gate-report.txt` first, so
  `./scripts/gate.py check` only makes sense after a whole `./ci.sh`.
- Never make a check pass by skipping it. A skipped test is red unless
  `gate-exceptions.json` names it with a reason.

## Backed by

`ci.sh`, `.github/workflows/gate.yml`, `scripts/gate.py`,
`gate-exceptions.json`, `rust-toolchain.toml`.
