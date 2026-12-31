# abrigo

Where your home loses its heat, and what to fix first.

Early development.

## How far to trust it

- **BESTEST 1995** (NREL), cases 600 and 900: the 14 figures fall inside the
  published ranges. In an approximation of the newer version (ASHRAE 140), 11
  of 14 are within the reference programs' example results; outside are annual
  heating of case 600 (0.5 % above) and of case 900 (2.7 % above) and the
  coldest hour of 900FF (0.13 K below). The examples are not a pass criterion;
  the four annual loads that have one are within it.
  [docs/VALIDATION.md](docs/VALIDATION.md).
- **Blind check against consumption:** the range was fixed before the measured
  figures were seen, and 4 of 5 fell inside. That proves little: the ranges are
  wide (the top is 2 to 3 times the bottom), the five figures are survey means
  and not houses, and the middle runs low for wood.
- Summer heat and damp have not been compared with any measurement.

Figures, scripts and limits: [docs/VALIDATION.md](docs/VALIDATION.md). The rule
that stops unsafe advice: [docs/SAFETY.md](docs/SAFETY.md).

## License

The code is MIT. Data keeps its own licence, as listed in [DATA.md](DATA.md).
The census counts are CC BY-SA 4.0.
