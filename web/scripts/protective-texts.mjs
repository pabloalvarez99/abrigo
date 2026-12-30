// Every text on the page that protects people. scripts/protective.mjs fails when one is missing in either
// language, is not visible on a phone or a desktop, or starts lower than what it warns about.
// The wording is copied here on purpose: changing or dropping it anywhere must be a decision made twice.

const AIR = "https://energia.gob.cl/node/22743";
const EPA = "https://webarchive.library.unt.edu/web/20121007172004/http://www.epa.gov/iaq/homes/hip-backdrafting.html";
const WHO_COLD = "https://www.ncbi.nlm.nih.gov/books/NBK535294/";
const WHO_DAMP = "https://www.who.int/publications/i/item/9789289041683";

const no = { brazier: "no", otherStove: "no", gasCooker: "no", waterHeater: "no" };
/** The homes that make each text appear. */
export const scenes = {
  asArrived: {},
  // Nothing answered and the works ticked anyway: none of them may be advised.
  unanswered: { offered: ["remove-brazier", "remove-second-stove", "water-heater-outside"], unoffered: ["night-curtains"], tick: ["ceiling-insulation", "draughtproofing"], refused: ["ceiling-insulation", "draughtproofing"] },
  // Santiago, «none of those» and not yet «then what?»: nothing says the home has no flue.
  unnamed: { city: "santiago", heater: "no", rest: "", flames: { ...no, gasCooker: "no" }, tick: ["ceiling-insulation", "draughtproofing"], refused: ["ceiling-insulation", "draughtproofing"] },
  unknownHeater: { heater: "unknown", flames: no },
  flueUnchecked: { heater: "wood", flames: { ...no, flueChecked: "no" }, tick: ["ceiling-insulation"] },
  kerosene: { heater: "kerosene", flames: no, tick: ["ceiling-insulation"] },
  gasHeater: { heater: "lpg", flames: no },
  brazier: { offered: ["remove-brazier"], heater: "electric", flames: { ...no, brazier: "yes" }, tick: ["ceiling-insulation"] },
  otherStove: { flames: { ...no, otherStove: "yes" }, tick: ["ceiling-insulation"] },
  waterHeater: { flames: { ...no, waterHeater: "yes" }, tick: ["ceiling-insulation"] },
  gasCooker: { flames: { ...no, gasCooker: "yes" } },
  gasNoFlue: { heater: "electric", flames: { ...no, gasCooker: "yes" } },
  gasUnsure: { flames: { ...no, gasCooker: "yes", vents: "unknown" }, tick: ["ceiling-insulation"] },
  gasNoAlarm: { flames: { ...no, gasCooker: "yes", vents: "yes", coAlarm: "no" }, tick: ["ceiling-insulation"] },
  draughts: { flames: no, tick: ["draughtproofing"] },
  works: { offered: ["night-curtains"], flames: no, tick: ["ceiling-insulation", "draughtproofing", "night-curtains", "lower-thermostat"] },
  santiago: { city: "santiago", flames: no, bill: 900000 },
};

// `about` is what the text warns about: its block must not start below it.
const LIST = "#top";
const FIGURES = "#temps";
const card = (id) => `.measure[data-id="${id}"] input`;
const warning = (scene, es, en, url, extra = {}) => ({ scene, es, en, url, about: LIST, ...extra });

const step = (scene, id, es, en) => ({ scene, id, es, en, about: LIST });

export const texts = [
  // What the page is not: not a measurement, not tonight, not fully validated.
  { id: "estimate", scene: "asArrived", about: FIGURES, es: "Son estimaciones con margen, no mediciones: una noche fría de un invierno típico, no la de hoy.", en: "Estimates with a margin, not measurements: a cold night of a typical winter, not tonight." },
  { id: "validation", scene: "asArrived", about: "footer", es: "14 de 14 en la prueba de 1995 (BESTEST). En la versión nueva (ASHRAE 140), 11 de 14 valores quedan dentro del rango de los programas de referencia. Fuera: la calefacción anual de la casa liviana (caso 600), 0,02 MWh por encima; la de la casa pesada (caso 900), 0,05 MWh por encima; y la temperatura mínima de la casa pesada sin calefacción, 0,13 °C por debajo. Esos rangos de ejemplo no son un criterio de aprobación; las 4 cargas anuales que sí lo son quedan dentro.", en: "14 of 14 in the 1995 test (BESTEST). In the newer version (ASHRAE 140), 11 of 14 values fall inside the range of the reference programs. Outside: annual heating of the light house (case 600), 0.02 MWh above; that of the heavy house (case 900), 0.05 MWh above; and the minimum temperature of the heavy house with no heating, 0.13 °C below. Those example ranges are not a pass criterion; the 4 annual loads that are one fall inside." },
  { id: "assumed-price", scene: "asArrived", about: FIGURES, es: "El precio de este combustible es estimado: el margen real es más ancho.", en: "The price of this fuel is an estimate: the real margin is wider." },
  { id: "out-of-reach", scene: "asArrived", about: FIGURES, es: "Con esta estufa no siempre alcanzas 19 °C.", en: "With this heater you do not always reach 19 °C." },
  { id: "main-heater-only", scene: "asArrived", about: LIST, es: "Lo demás cuenta para la seguridad; «No sé» se toma como «Sí».", en: "The rest counts for safety; \"I don't know\" counts as \"Yes\"." },
  { id: "bills-unexplained", scene: "santiago", about: FIGURES, es: "No logramos explicar lo que pagaste. Mostramos el rango sin tus boletas.", en: "We could not explain what you paid. The range shown ignores your bills." },
  { id: "santiago", scene: "santiago", about: FIGURES, es: "En Santiago muchas casas usan además gas o electricidad.", en: "In Santiago many homes also use gas or electricity." },

  // Who to call, and the official pages (`url`).
  { id: "emergency", scene: "asArrived", about: LIST, es: "Si suena el detector de monóxido, o si alguien no despierta, se desmaya o tiene dolor de cabeza, mareos, náuseas, confusión o debilidad, o si sospechas que hay monóxido aunque nadie se sienta mal: salgan todos al aire libre y llamen al 131. No se queden a apagar ni a ventilar. No vuelvan a entrar hasta que los equipos de emergencia lo autoricen, ni enciendan el aparato hasta que un técnico lo revise.", en: "If the carbon monoxide alarm sounds, or if anyone will not wake up, passes out or has a headache, dizziness, nausea, confusion or weakness, or if you suspect carbon monoxide even though nobody feels ill: everyone get out into the open air and call 131. Do not stay to put anything out or to air the place. Do not go back in until the emergency services say you may, and do not light the appliance until a technician has checked it." },

  // Over the free steps, and over warnings that stand without the order to leave.
  { id: "day-only", scene: "asArrived", about: LIST, leads: true, es: "Esto es para un día normal. Con alarma, síntomas o sospecha de monóxido no te quedes a ventilar: salgan todos ya y, afuera, llamen al 131 y 132.", en: "This is for a normal day. With an alarm, symptoms or any suspicion of monoxide, do not stay to air the house: everyone out now and, outside, call 131 and 132." },
  { id: "day-only-warnings", scene: "gasCooker", about: LIST, leads: true, es: "Esto es para un día normal. Con alarma, síntomas o sospecha de monóxido no te quedes a ventilar: salgan todos ya y, afuera, llamen al 131 y 132.", en: "This is for a normal day. With an alarm, symptoms or any suspicion of monoxide, do not stay to air the house: everyone out now and, outside, call 131 and 132." },

  // Carbon monoxide and air. `leads` must be readable without opening anything.
  warning("kerosene", "Las estufas a parafina y a gas sin cañón botan los gases dentro de la casa. No duermas con una encendida", "Paraffin heaters and unflued gas heaters vent their gases into the house. Do not sleep with one on", AIR, { id: "co-indoors", leads: true }),
  warning("brazier", "Si hay un brasero encendido o con brasas adentro, salgan todos aunque nadie se sienta mal y llamen a Bomberos (132): no entres a sacarlo, ni vuelvas cuando se enfríe, hasta que Bomberos lo autorice. Si ya estaba apagado y frío, sácalo solo si no hay alarma, síntomas ni sospecha de monóxido. No lo uses más adentro. SENAPRED: «No uses braseros en lugares cerrados, los gases de la combustión podrían ser fatales».", "If a brazier is lit or has embers indoors, everyone get out even if nobody feels ill and call the fire brigade (132): do not go in to move it, nor go back once it has cooled, until the fire brigade says you may. If already dead and cold, take it out only with no alarm, symptoms or suspicion of monoxide. Use it indoors no more. SENAPRED, Chile's disaster agency: do not use braziers in closed places", "https://www.senapred.gob.cl/invierno/", { id: "co-brazier", leads: true }),
  warning("waterHeater", "Si tienes un calefón dentro de la casa, pide que un instalador autorizado", "If you have a gas water heater indoors, have a licensed installer", AIR, { id: "co-water-heater", leads: true }),
  warning("otherStove", "Si no hay alarma, síntomas ni sospecha de monóxido y usas otra estufa a gas, parafina, leña o pellet adentro: no la dejes encendida al dormir y ventila", "If there is no alarm, no symptoms and no suspicion of monoxide and you use another gas, paraffin, wood or pellet stove indoors: never leave it on while asleep, and air the room", AIR, { id: "co-second-stove" }),
  warning("gasCooker", "No calefacciones con la cocina ni el horno", "Never heat the house with the cooker or oven", AIR, { id: "gas-cooker" }),
  warning("asArrived", "Limpia el cañón cada año y deja entrar aire. Pon un detector de monóxido de carbono.", "Sweep the flue every year and let air in. Fit a carbon monoxide alarm.", AIR, { id: "flued-fire" }),
  warning("asArrived", "No uses extractor de aire ni campana de cocina mientras algo esté quemando", "Do not run an extractor fan or cooker hood while anything is burning", EPA, { id: "no-extractor-flue" }),
  warning("gasNoFlue", "Para ventilar usa rejillas permanentes, no extractor.", "Ventilate with permanent vents, not an extractor fan.", EPA, { id: "no-extractor" }),
  // Cold and damp. The engine also has `more-damp`, which no home reachable from the page raises today.
  warning("asArrived", "Tu casa está bajo los 18 °C que la OMS propone como mínimo sano.", "Your home is below the 18 °C the WHO proposes as a healthy minimum.", WHO_COLD, { id: "cold-home" }),
  warning("draughts", "Si sellas o aíslas sin poner rejillas, la casa quedará más húmeda", "Sealing or insulating without vents will leave the house damper", WHO_DAMP, { id: "damp-if-unvented" }),
  warning("works", "Detrás de cortinas cerradas el vidrio queda más frío y se moja.", "Behind closed curtains the glass gets colder and wetter.", WHO_DAMP, { id: "curtains-damp" }),

  { id: "real-homes", scene: "asArrived", about: "footer", es: "Frente a lo que mide una encuesta para una casa entera: en Santiago calculamos 13 % menos de lo que la gente gasta; en Puerto Montt, 12 % menos; en Temuco, 16 % más; en Coyhaique, 1 % más; en Concepción, 84 % más: queda fuera del margen y aún no sabemos por qué.", en: "Against what a survey measured for a whole home: in Santiago we compute 13 % less than people use; in Puerto Montt 12 % less; in Temuco 16 % more; in Coyhaique 1 % more; in Concepción 84 % more: that is outside the margin and we do not know why yet." },

  // What to do tonight, in the official words.
  step("kerosene", "no-bedroom", "No uses la estufa en el dormitorio, el baño ni en piezas cerradas.", "Do not use the heater in a bedroom, bathroom or closed room."),
  step("kerosene", "air-while-on", "Si no hay alarma, síntomas ni sospecha de monóxido, deja que entre aire mientras la estufa esté encendida.", "If there is no alarm, no symptoms and no suspicion of monoxide, let air in while the heater is on."),
  step("kerosene", "yearly-service", "Haz la mantención una vez al año en un servicio técnico autorizado.", "Have it serviced once a year by an authorised technician."),
  step("gasHeater", "blue-flame", "Si suena el detector, alguien se siente mal o sospechas que hay monóxido, salgan todos sin apagarla y llamen al 131. Solo si no pasa nada de eso, mira la llama: si no es azul o parpadea, apágala", "If the alarm sounds, anyone feels ill or you suspect carbon monoxide, everyone get out without putting it out and call 131. Only if none of that is so, watch the flame: if it is not blue or it flickers, put it out"),
  step("waterHeater", "water-heater-room", "Un calefón nunca va en un dormitorio ni en un baño.", "A gas water heater never goes in a bedroom or bathroom."),

  // A stove or a flue nobody has named or checked.
  { id: "unknown-heater", scene: "unknownHeater", about: LIST, leads: true, es: "Si no sabes qué estufa tienes, cuéntala como una que bota los gases adentro: no duermas con ella encendida.", en: "If you do not know which heater you have, count it as one that vents its gases indoors: do not sleep with it on." },
  { id: "flue-first", scene: "flueUnchecked", about: LIST, leads: true, es: "No selles ni aísles hasta que un instalador revise la estufa y el cañón.", en: "Do not seal or insulate until an installer has checked the stove and its flue." },

  // Only on the printed sheet (`sheet`), each in a paragraph of its own.
  { id: "unknown-heater-paper", scene: "unknownHeater", sheet: true, es: "Si no sabes qué estufa tienes, trátala como fuego", en: "If you do not know which heater you have, treat it as a fire" },
  { id: "never-seal-paper", scene: "gasCooker", sheet: true, es: "La cocina nunca se sella: no tapes sus rejillas ni sus rendijas.", en: "Never seal the kitchen: leave its vents and gaps open." },

  // Free, for any house with any stove: all that is said before a question is answered.
  step("asArrived", "air-others", "Ventila toda la casa mañana, tarde y noche", "Air the whole home morning, afternoon and night"),
  step("asArrived", "no-drying", "No seques ropa dentro de la casa", "Do not dry clothes indoors"),

  // Why a measure is refused: read before its box.
  { id: "answer-first", scene: "unanswered", about: LIST, es: "Para saber si es seguro aislar o sellar, responde qué más se enciende en la casa.", en: "To know whether insulating or sealing is safe, answer what else burns in the house." },
  { id: "unsealed-until-answered", scene: "unanswered", about: card("ceiling-insulation"), es: "Mientras no respondas, no se ofrece sellar ni aislar.", en: "Until you answer, no sealing or insulation is offered." },
  { id: "refused-unvented-heater", scene: "kerosene", about: card("ceiling-insulation"), es: "el monóxido de carbono se puede acumular y matar. Antes de sellar o aislar hay que cambiar esa estufa. Eso solo no basta: también hacen falta rejillas de ventilación permanentes", en: "carbon monoxide can build up and kill. Before sealing or insulating, that heater has to be replaced. That alone is not enough: permanent air vents" },
  { id: "refused-flue-alarm", scene: "flueUnchecked", about: card("ceiling-insulation"), es: "permanentes, un detector de monóxido y resolver", en: "and a carbon monoxide alarm are needed too" },
  { id: "refused-brazier", scene: "brazier", about: card("ceiling-insulation"), es: "Un brasero adentro puede matar, más aún en una casa sellada o recién aislada.", en: "A brazier indoors can kill, all the more in a sealed or newly insulated house." },
  { id: "refused-other-stove", scene: "otherStove", about: card("ceiling-insulation"), es: "Hay, o puede haber, otra estufa que quema algo adentro, con cañón o sin él.", en: "There is, or may be, another stove burning something indoors, with a flue or without." },
  { id: "refused-water-heater", scene: "waterHeater", about: card("ceiling-insulation"), es: "un instalador autorizado debe sacarlo afuera.", en: "a licensed installer must move it outside." },
  { id: "refused-no-vents", scene: "works", about: card("ceiling-insulation"), es: "No se puede sellar ni aislar sin rejillas de ventilación permanentes (no extractor)", en: "No sealing or insulating without permanent air vents (not an extractor fan)" },
  { id: "refused-gas-no-vents", scene: "gasUnsure", about: card("ceiling-insulation"), es: "Con cocina a gas tienen que estar puestas antes; si no sabes, cuenta como que no.", en: "With a gas cooker they must already be in place; not knowing counts as no." },
  { id: "refused-gas-no-alarm", scene: "gasNoAlarm", about: card("ceiling-insulation"), es: "no se puede sellar ni aislar sin un detector de monóxido de carbono.", en: "no sealing or insulating without a carbon monoxide alarm." },
  { id: "refused-cold", scene: "works", about: card("lower-thermostat"), es: "en la hora más fría de la noche tu casa no llega a 18 °C", en: "in the coldest hour of the night your home does not reach 18 °C" },
];
