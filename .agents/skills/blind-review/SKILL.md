---
name: blind-review
description: Review a change, or compare the model with measurements, without seeing what would bias you. Use before merging anything that changes a figure, a warning or the gate.
---

# Blind review

## Reviewing a change

1. Take only the task and the diff, in a clean checkout. No author, no branch
   name, no notes, no `Co-Authored-By` lines.
2. Do not review your own work, or your own tool's work.
3. Try to break it: missing input, "I don't know", zero tests run, a part that
   did not report, a wait that times out.
4. **A blocking finding comes with a repro**: a test or command that fails on
   that commit. For a text or a source, the exact quote plus the source or
   figure that contradicts it.
5. No repro: report it as a doubt, not a block.
6. The author turns each accepted finding into a test that stays.

## Comparing with measurements

1. Fix the rule and the predicted range first, and commit them.
2. Only then look at the measured figures.
3. Publish the result as it came, misses included, and say what it cannot show
   (wide ranges, survey means).

## Watch for

- Tuning after seeing the answer makes it no longer blind. Say so if you do.
- A passing test written after the fix may not have failed before it. Run it on
  the old commit.

## Backed by

- `crates/thermal/examples/blind.rs` (the fixed rule), `docs/blind/`,
  `docs/VALIDATION.md`; in the history, predictions (`84ac067`) precede the
  comparison (`d244d26`).
- `scripts/test_gate.py`; commit `7e90c62` closes holes a blind review found.

The code-review steps are a convention stated in `CONTRIBUTING.md`; no file
enforces them.
