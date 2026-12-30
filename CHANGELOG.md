# Changelog

## Unreleased

No version has been released. This is what `main` holds, taken from its history.

### Page
- A page in Spanish and English that simulates a described house on a winter night, ranks what to fix first and prints a sheet for the builder. It works offline after the first load.
- Cities: Santiago, Concepción, Temuco, Puerto Montt and Coyhaique. Homes: detached, semi-detached, two-storey and flats, including adobe and concrete.
- Bills can narrow the estimate. A range that cannot explain what was paid says so.

### Safety
- No plan seals or insulates around a fire until the life rule in `docs/SAFETY.md` is met. An unanswered question counts as danger.
- Warnings for unflued heaters, braziers, gas cookers and water heaters, with first steps linked to official pages.
- Opening windows at night is advised only when there is no smoke.

### Engine and data
- Multi-zone thermal solver, checked against closed-form solutions and BESTEST (see `docs/VALIDATION.md`). Native and WebAssembly builds give the same bits.
- Solar position, irradiance, roof panel output and terrain shading.
- Typical weather years from ERA5, the DS27 thermal subsidy and homes by wall and heating fuel from the 2024 Census, with their sources in `DATA.md`.
