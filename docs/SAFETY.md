# The life rule

A leaky house with a flame in it can become deadly when it is made tighter. The
rule is code (`crates/thermal/src/safety.rs`), and a test walks every
combination of fires and measures (`crates/thermal/tests/life_rule.rs`).

No plan seals **or insulates** unless nothing burns unvented or unchecked into
the house, permanent air vents are part of the plan and, with a gas cooker or a
flued fire, a CO alarm too. An unanswered question counts as "yes, there is one".

Nothing seals or insulates around today's flued heater unless the household says
that it and its flue were checked (`flueChecked`; not knowing counts as no), nor
around a wood stove that is open or not named (`woodStove`). A plan that replaces
a named open stove is judged on what replaces it; one that replaces a stove
nobody has named still closes nothing.

With a gas cooker, planning vents and alarm is not enough: the household must
say both are already there. "No" or "I don't know" leaves the works refused, with
the reason. The cooker itself is never sealed.

## Steps before buying anything

`safety::first_steps` lists free actions, each with the official page it comes
from (read 2026-12-29):

- SEC, <https://www.sec.cl/consejos-calefaccion/>: not in bedrooms, bathrooms or
  closed rooms; yearly service; watch the flame.
- SEC, <https://www.sec.cl/gas-y-parafina/>: refill paraffin outside and never
  while lit; no water heater in a bedroom or bathroom.
- Ministry of Energy, <https://energia.gob.cl/node/22743>: light and put out
  paraffin outside; let air in while burning.

"Do not sleep with the heater on" is in our warning for unflued heaters as plain
prudence; we have not found an official page that says it, so it is not listed
as a sourced step.

## Why insulating is treated like sealing

The savings estimate gives insulation no airtightness credit, so as not to
inflate it. For safety the opposite assumption is the prudent one.

> Normal operation of combustion appliances can be affected by building
> alterations whether or not air infiltration control is included in the package
> of measures being applied.

L. Brand, *Measure Guideline: Combustion Safety for Natural Draft Appliances
Using Indoor Air*, US DOE Building America, April 2014.
<https://www1.eere.energy.gov/buildings/publications/pdfs/building_america/measure_guide_combustion_safety_indoor_air.pdf>
(read 2026-12-28)

## Why only permanent vents, never an extractor

> Sufficient depressurization can actually pull air and combustion products back
> down a chimney or any flue, such as that of a gas water heater, and into the
> house.

The same page names kitchen range hoods and bathroom fans among the causes. US
EPA, *Combustion Appliance Backdrafting*, archived copy of 2012-10-07.
<https://webarchive.library.unt.edu/web/20121007172004/http://www.epa.gov/iaq/homes/hip-backdrafting.html>
(read 2026-12-28)

## Safe heating in Chile

SEC and Ministry of Energy, <https://energia.gob.cl/node/22743> (read 2026-12-28).

## Limits

This is a screening rule, not an inspection. It does not replace a licensed gas
installer or a test of the flue's draught.
