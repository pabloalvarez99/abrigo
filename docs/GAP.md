# Why the whole-home simulation gives 0.87 of the survey in Santiago and 0.64 in Puerto Montt

## Expected, written before the run (29-12-2026)

Not blind for four of the five: `examples/gap.rs` had already been run with rooms,
hours, thermostat and a stove 25 % worse (see `VALIDATION.md`). What is new here
is the stove efficiencies the survey itself uses, and wood moisture.

| one cause | expected Santiago | expected Puerto Montt | would explain it if |
|---|---|---|---|
| rooms heated (all / 20 %) | moves a lot (1.26 / 0.47) | hardly upward (0.66 / 0.20) | the true share is known and closes the gap |
| hours (5 h / 07-23) | 0.6-1.25 | 0.5-0.9 | households heat longer than assumed |
| thermostat (16 / 21 °C) | 0.4-1.3 | 0.35-0.85 | homes are kept warmer than 19 °C |
| wet wood (heat of the extra water only) | none (paraffin) | 0.67-0.75 | |
| stove efficiency as the survey's: 0.60, 0.45, 0.32 | none (unflued, 1.0) | 0.69, 0.92, 1.30 | the usual stove is single chamber |

The stove row is arithmetic (fuel goes as 1 / efficiency), so it is the one with
the most to say; which stoves Puerto Montt homes own decides it.
