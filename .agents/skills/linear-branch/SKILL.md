---
name: linear-branch
description: Prepare a change as a straight line of commits on top of main. Use before opening a pull request, or when main has moved under your branch.
---

# A linear branch

Goal: the commit that passed the checks is the commit that lands on `main`.

## Steps

1. `git fetch origin && git rebase origin/main`. Rebase, do not merge `main`
   into your branch.
2. One subject per branch. Split unrelated work.
3. `git log --oneline origin/main..HEAD`: only your commits.
   `git log --merges origin/main..HEAD`: nothing.
4. `git diff --stat origin/main`: no `target/`, `dist/`, `.cache/` or generated
   files (`.gitignore`).
5. Added a dependency or a data file? Run `./scripts/third_party.py`, and give
   a data file its row in `DATA.md`.
6. Open the pull request and wait for the `gate` check on the last commit.
7. If you rebase again, the commit changes: wait for `gate` again.

## Watch for

- A change to `.github/`, `ci.sh`, `scripts/gate.py`, `gate-*.json`,
  `gate-parts.txt`, `crates/thermal/src/safety.rs`, `web/src/life.ts`,
  `crates/thermal/tests/instructions.rs` or `web/scripts/protective-texts.mjs`
  changes what counts as safe or as tested.
  Say so in the pull request and keep it on its own.
- `gate.py`, `test_gate.py` and `web/scripts/gate.mjs` are shared with other
  repositories that compare them byte for byte (top of `scripts/gate.py`).

## Backed by

- `.github/workflows/gate.yml`: `gate` is the one check `main` asks for, and it
  runs on pull requests.
- `.gitignore`, `DATA.md`, `scripts/third_party.py`.

The rebase-only rule is a convention stated in `CONTRIBUTING.md`; no file
enforces it, and older history does contain merges.
