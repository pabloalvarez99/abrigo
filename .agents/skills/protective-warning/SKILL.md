---
name: protective-warning
description: Add or change a text that protects people (carbon monoxide, fire, cold, damp, a refused measure, what to do tonight), a question about fire, or a default the page assumes.
---

# What protects people

The tests below enforce the wording and the combinations. This is what they
cannot decide for you, and where each rule came from.

## Protected phrases

`crates/thermal/tests/instructions.rs` holds, for every warning, refusal and
step, the phrases it may not stop saying, and where each comes from:
`Read` (a page and its sentence), `Cited` (not re-read that day) or `Own`.
`web/scripts/protective-texts.mjs` holds the texts the page must show.

- Fill the row by opening the page. If no sentence says it, it is `Own`; do not
  borrow a link that does not say it.
- Changing a row to get green is a second decision: explain it in the pull
  request, with the source.

## No guess protects less than "I don't know"

Whatever the page assumes while something is unanswered must leave the person at
least as protected as if they had said "I don't know".

*Origin (`1b694ad`):* "None of those" became an electric heater, so a house
with an unnamed flame could be told to seal. A blind review found it.

- New heater, stove, question or default: add it to the lists in
  `web/test/sweep.test.ts`. The sweep only tries what is listed.
- The figures may assume the city's usual heater while nobody has said; the
  safety rule may not. It takes an unchecked flue, or for "I don't know" an
  unvented flame (`forEngine` in `web/src/life.ts`).

## What saves a life is in the HTML

A warning, the emergency number and what to do tonight must be readable before
the script arrives, and if it never does. The page may then replace them.

*Origin:* here the HTML was empty: no warning and no emergency number without
the script (`1b694ad`). The same in cauce, a sister project (`da7e299`). In
another, bruma, a slow phone showed empty numbered steps for many seconds
(`567adbf`).

- A new life warning goes in `LIFE` (`web/src/life.ts`): the build writes it
  into the page (`web/vite.config.ts`) and `web/scripts/life.mjs` checks it.
- Anything else that saves a life is not covered automatically: write it into
  the HTML and add it to that check.

## Also

- Say what to do in words a person can follow tonight.
- Hide no warning to fix a layout. Fix the layout.
