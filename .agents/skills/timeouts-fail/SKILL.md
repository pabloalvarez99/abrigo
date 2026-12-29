---
name: timeouts-fail
description: Write waits that fail instead of passing or hanging. Use when a check waits for a browser, a server, a page state or a job.
---

# A wait that runs out is a failure

"It did not happen in time" is never "it is fine".

*Origin (`1b694ad`):* every wait in the browser checks was capped and a timeout
made a failure that names the scene.

## Watch for

- **`waiter` returns `false`, it does not throw** (`web/scripts/scene.mjs`).
  Check what it returns, or assert the state right after. Otherwise a check can
  look at a half-loaded page and find nothing wrong.
- A loop or helper of your own that ignores its result has the same hole.
- A fixed `sleep` passes or fails by the speed of the machine. Wait for a
  condition.
- Wait for something only the finished page has: a title is there from the
  start.

## When one times out

Find out what it was waiting for before raising the limit. Do not rerun until
it passes: a check that answers differently on the same commit is a defect to
report.
