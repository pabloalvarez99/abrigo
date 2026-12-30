# abrigo

**If an alarm sounds, someone feels unwell or you suspect carbon monoxide: everyone get out into the open air now and call 131 and 132. Anyone who cannot get out, call from where you are.**

**Con alarma, malestar o sospecha de monóxido: salgan todos ya al aire libre y llamen al 131 y 132. Quien no pueda salir, llame desde donde está.**

**In an emergency, call: 131 ambulance, 132 fire brigade (Bomberos), 133 police (Carabineros).** GitHub issues are for problems with the page; nobody reads them right away.

**Ante una emergencia, llama: 131 ambulancia, 132 Bomberos, 133 Carabineros.** Los issues de GitHub son para problemas de la página; nadie los lee al momento.

Where your home loses its heat, and what to fix first.

Early development. [En español](#en-español).

## What it does

A page, in Spanish and English, for homes in Santiago, Concepción, Temuco,
Puerto Montt and Coyhaique. You say what the house is like and how you heat it.
It shows free things to do today, then which works to do first, with the coldest
hour inside on a winter night, and a sheet to print for the builder. The
calculation runs in your browser and asks for no account.

## What it does not do

- It measures nothing in your home: not temperature and not carbon monoxide.
- Its figures are estimates with a margin for a cold night of a typical winter,
  not for tonight.
- It does not replace an installer or a quote from a builder.

## Run it

Needs [rustup](https://rustup.rs) (the version and the WebAssembly target come
from `rust-toolchain.toml`) and Node 22.

```sh
cd web
npm ci
npm run dev   # http://127.0.0.1:5173
```

`./ci.sh` is the local run of the gate; [CONTRIBUTING.md](CONTRIBUTING.md) says what it needs.

## How to help

[Open an issue](https://github.com/pabloalvarez99/abrigo/issues/new/choose): the “Peligro / Wrong or dangerous advice” form is for anything that could harm someone. Issues are for problems with the page, not for emergencies. If you write code: [contributing guide](CONTRIBUTING.md) and [code of conduct](CODE_OF_CONDUCT.md).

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

## En español

**Por dónde se le va el calor a tu casa y qué arreglar primero.** Es una página
para casas de Santiago, Concepción, Temuco, Puerto Montt y Coyhaique, en
desarrollo temprano. Dices cómo es la casa y con qué calientas; muestra qué hacer
gratis hoy, qué trabajos hacer primero y una hoja para el maestro. No mide nada
en tu casa, ni la temperatura ni el monóxido de carbono. Sus cifras son
estimaciones con margen para una noche fría de un invierno típico, no para esta
noche, y no reemplazan a un instalador. Cuánto creerle, en
inglés: [How far to trust it](#how-far-to-trust-it).

[Abre un issue](https://github.com/pabloalvarez99/abrigo/issues/new/choose): el formulario «Peligro» es para lo que puede dañar a alguien. Los issues son para problemas de la página, no para emergencias. Si programas: [guía para aportar](CONTRIBUTING.md) y [código de conducta](CODE_OF_CONDUCT.md).

## License

Code: [MIT](LICENSE). The [code of conduct](CODE_OF_CONDUCT.md) is adapted from the
Contributor Covenant 2.1, [CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
