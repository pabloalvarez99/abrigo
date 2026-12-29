---
name: advice-does-not-jump
description: Check a calculation that ends in advice (do this, this much, now or later). Use when adding or changing a threshold, a fit or a choice between two plans.
---

# Advice must not jump

A small change in an input must not turn the answer around. Nobody measures
their room to a quarter of a degree.

*Origin:* in riegocero, a sister project (on `b1f5889`), 0.25 °C more changed
"water for 20 h" into "2.9 h" while the shortfall barely moved (24.1 to
24.2 mm). The cause was one comparison, "does it all fit today?", that switched
between two plans.

## Look for

- An `if` that picks between two different amounts or two different answers.
- `min`, `max`, rounding or a category placed **before** the advice.
- "Unknown" replaced by an average: check that it does not warn later or less
  than the worst plausible value.

## Check

1. Pick each input near where the answer changes.
2. Move it in small steps, both directions, and print the advice.
3. The advice should move gradually, and in the direction a person would
   expect (colder never means less heat lost).
4. If it flips, make the plans meet at the threshold, or say both and why.
5. Keep the case as a test.

## When a flip is right

A safety refusal is meant to be a line: below `MIN_HEALTHY_C` nobody is told to
turn the heating down (`crates/thermal/src/safety.rs`). Keep such lines on the
safe side (unknown counts as too cold) and do not move them with a fit.
