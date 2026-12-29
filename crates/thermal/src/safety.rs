//! The life rule.
//!
//! A house with a flame in it survives partly because it leaks. Sealing it can
//! kill with carbon monoxide. Every fire in the house counts, not only the main
//! heater: a brazier, a second stove, the gas cooker, a gas water heater. What
//! the household does not know is assumed to be there.
//!
//! Insulating counts as much as sealing here: work on ceiling, walls or floor
//! can close gaps too, and a house's fires can be affected by building work
//! whether or not air sealing is part of it (`docs/SAFETY.md`, with sources).
//! A plan may only seal or insulate when nothing burns unvented or unchecked
//! into the house (main heater, brazier, second stove, indoor water heater),
//! planned ventilation is part of the plan and, if a gas cooker or a flued fire
//! remains, so is a CO alarm.
//!
//! [`review`] is the only way to build a [`SafePlan`], and a `SafePlan` is the
//! only thing that may be recommended.

use abrigo_catalog::HouseSpec;

/// Where an appliance's combustion products go.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Combustion {
    /// Electric: nothing burns.
    None,
    /// Burns behind a flue to outdoors (wood or pellet stove, fireplace,
    /// flued or balanced-flue gas and kerosene heaters).
    Flued,
    /// Burns into the room (portable gas and kerosene heaters, braziers).
    /// Anything unknown belongs here.
    Indoors,
}

/// A yes-or-no question the household may not be able to answer. Anything not
/// answered "no" is treated as "yes".
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub enum Answer {
    No,
    Yes,
    #[default]
    Unknown,
}

impl Answer {
    fn assumed(self) -> bool {
        self != Answer::No
    }
}

/// The fires in the house besides the main heater. The default knows nothing,
/// so assumes all of them.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flames {
    pub brazier: Answer,
    /// Another stove or heater that burns something.
    pub other_stove: Answer,
    /// A gas cooker or oven indoors.
    pub gas_cooker: Answer,
    /// A gas water heater (calefont) indoors.
    pub water_heater: Answer,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Measure {
    RemoveBrazier,
    RemoveSecondStove,
    WaterHeaterOutside,
    ElectricHeater,
    HeatPump,
    FluedHeater,
    CoAlarm,
    Ventilation,
    NightCurtains,
    LowerThermostat,
    CeilingInsulation,
    WallInsulation,
    FloorInsulation,
    DoubleGlazing,
    Draughtproofing,
}

/// What a measure is for. Say it from here: it is not to be guessed from what
/// the measure yields.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Kind {
    /// Removes a danger or is what makes other works safe. Never ranked by
    /// what it saves.
    Safety,
    /// Spends less or keeps warmer.
    Saving,
}

impl Kind {
    pub fn id(self) -> &'static str {
        match self {
            Kind::Safety => "seguridad",
            Kind::Saving => "ahorro",
        }
    }
}

impl Measure {
    /// Whether the home has the face this measure works on.
    pub fn applies_to(self, spec: &HouseSpec) -> bool {
        match self {
            Measure::CeilingInsulation => spec.roof_exposed,
            Measure::FloorInsulation => spec.floor_exposed,
            _ => true,
        }
    }

    /// `vents_indoors`: the house's main heater releases its fumes inside.
    /// Replacing such a heater is a matter of safety; replacing any other is not.
    pub fn kind(self, vents_indoors: bool) -> Kind {
        match self {
            Measure::RemoveBrazier
            | Measure::RemoveSecondStove
            | Measure::WaterHeaterOutside
            | Measure::CoAlarm
            | Measure::Ventilation => Kind::Safety,
            Measure::ElectricHeater | Measure::HeatPump | Measure::FluedHeater => {
                if vents_indoors {
                    Kind::Safety
                } else {
                    Kind::Saving
                }
            }
            Measure::NightCurtains
            | Measure::LowerThermostat
            | Measure::CeilingInsulation
            | Measure::WallInsulation
            | Measure::FloorInsulation
            | Measure::DoubleGlazing
            | Measure::Draughtproofing => Kind::Saving,
        }
    }

    /// In the order they should be carried out: combustion, then air, then the
    /// rest, sealing last.
    pub const ALL: [Measure; 15] = [
        Measure::RemoveBrazier,
        Measure::RemoveSecondStove,
        Measure::WaterHeaterOutside,
        Measure::ElectricHeater,
        Measure::HeatPump,
        Measure::FluedHeater,
        Measure::CoAlarm,
        Measure::Ventilation,
        Measure::NightCurtains,
        Measure::LowerThermostat,
        Measure::CeilingInsulation,
        Measure::WallInsulation,
        Measure::FloorInsulation,
        Measure::DoubleGlazing,
        Measure::Draughtproofing,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Measure::RemoveBrazier => "remove-brazier",
            Measure::RemoveSecondStove => "remove-second-stove",
            Measure::WaterHeaterOutside => "water-heater-outside",
            Measure::ElectricHeater => "electric-heater",
            Measure::HeatPump => "heat-pump",
            Measure::FluedHeater => "flued-heater",
            Measure::CoAlarm => "co-alarm",
            Measure::Ventilation => "ventilation",
            Measure::NightCurtains => "night-curtains",
            Measure::LowerThermostat => "lower-thermostat",
            Measure::CeilingInsulation => "ceiling-insulation",
            Measure::WallInsulation => "wall-insulation",
            Measure::FloorInsulation => "floor-insulation",
            Measure::DoubleGlazing => "double-glazing",
            Measure::Draughtproofing => "draughtproofing",
        }
    }

    pub fn from_id(id: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|m| m.id() == id)
    }

    pub fn name_es(self) -> &'static str {
        match self {
            Measure::RemoveBrazier => "Sacar el brasero de la casa",
            Measure::RemoveSecondStove => "Dejar de usar adentro la otra estufa",
            Measure::WaterHeaterOutside => "Sacar el calefón afuera (con instalador autorizado)",
            Measure::ElectricHeater => "Cambiar a estufa eléctrica",
            Measure::HeatPump => "Poner aire acondicionado que calienta (bomba de calor)",
            Measure::FluedHeater => "Cambiar a una estufa con cañón hacia afuera",
            Measure::CoAlarm => "Poner un detector de monóxido de carbono",
            Measure::Ventilation => "Dejar rejillas de ventilación permanentes (no extractor)",
            Measure::NightCurtains => "Cerrar cortinas y postigos al oscurecer",
            Measure::LowerThermostat => "Calefaccionar a un grado menos",
            Measure::CeilingInsulation => "Aislar el techo",
            Measure::WallInsulation => "Aislar los muros",
            Measure::FloorInsulation => "Aislar el piso",
            Measure::DoubleGlazing => "Cambiar a ventanas de doble vidrio",
            Measure::Draughtproofing => "Sellar rendijas de puertas y ventanas",
        }
    }

    pub fn name_en(self) -> &'static str {
        match self {
            Measure::RemoveBrazier => "Take the brazier out of the house",
            Measure::RemoveSecondStove => "Stop using the other stove indoors",
            Measure::WaterHeaterOutside => "Move the gas water heater outside (licensed installer)",
            Measure::ElectricHeater => "Switch to an electric heater",
            Measure::HeatPump => "Install a heat pump",
            Measure::FluedHeater => "Switch to a heater with a flue to outdoors",
            Measure::CoAlarm => "Fit a carbon monoxide alarm",
            Measure::Ventilation => "Fit permanent air vents (not an extractor fan)",
            Measure::NightCurtains => "Close curtains and shutters at dusk",
            Measure::LowerThermostat => "Heat to one degree less",
            Measure::CeilingInsulation => "Insulate the ceiling",
            Measure::WallInsulation => "Insulate the walls",
            Measure::FloorInsulation => "Insulate the floor",
            Measure::DoubleGlazing => "Fit double-glazed windows",
            Measure::Draughtproofing => "Seal gaps around doors and windows",
        }
    }

    /// Costs no money.
    pub fn is_free(self) -> bool {
        matches!(
            self,
            Measure::RemoveBrazier
                | Measure::RemoveSecondStove
                | Measure::NightCurtains
                | Measure::LowerThermostat
        )
    }

    /// Factor on the air leakage of the house, used for savings only. The life
    /// rule asks [`Measure::may_seal`] instead.
    ///
    /// Insulation is deliberately credited with no airtightness, so its savings
    /// are not inflated. The two values below 1 are assumptions, not
    /// measurements.
    pub fn leakage_factor(self) -> f64 {
        match self {
            Measure::Draughtproofing => 0.7,
            Measure::DoubleGlazing => 0.85,
            _ => 1.0,
        }
    }

    /// Whether it might cut the air getting in: the prudent assumption for the
    /// life rule, the opposite of the one for savings.
    pub fn may_seal(self) -> bool {
        self.leakage_factor() < 1.0
            || matches!(
                self,
                Measure::CeilingInsulation | Measure::WallInsulation | Measure::FloorInsulation
            )
    }

    /// What the main heater burns into after this measure, if it replaces it.
    pub fn replaces_heater_with(self) -> Option<Combustion> {
        match self {
            Measure::ElectricHeater | Measure::HeatPump => Some(Combustion::None),
            Measure::FluedHeater => Some(Combustion::Flued),
            _ => None,
        }
    }
}

/// Why a measure was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The main heater burns into the room.
    BurnsIndoors,
    Brazier,
    SecondStove,
    WaterHeater,
    /// The plan seals without providing ventilation.
    NoVentilation,
    /// The plan seals around a gas cooker or a flued fire without a CO alarm.
    NoCoAlarm,
    /// Another measure in the plan already replaces the heater.
    OtherHeaterChosen,
    /// The home has no roof or floor of its own to work on.
    NotThisHouse,
    /// The home does not reach [`MIN_HEALTHY_C`], or nobody knows if it does.
    TooCold,
}

/// The indoor temperature below which nobody should be told to turn the heating
/// down: the safe lower limit proposed by the WHO Housing and health guidelines
/// (2018) for temperate and colder climates, °C. Higher may be needed for older
/// people, children and the chronically ill.
pub const MIN_HEALTHY_C: f64 = 18.0;

impl Reason {
    pub fn text_es(self) -> &'static str {
        match self {
            Reason::BurnsIndoors => {
                "Tu estufa bota los gases dentro de la casa. Si la sellas o la aíslas, el monóxido de carbono se puede acumular y matar. Primero cambia la estufa."
            }
            Reason::Brazier => {
                "Un brasero adentro puede matar, más aún en una casa sellada o recién aislada. Primero sácalo. Si no tienes, respóndelo."
            }
            Reason::SecondStove => {
                "Hay, o puede haber, otra estufa botando gases adentro. Primero deja de usarla. Si no tienes, respóndelo."
            }
            Reason::WaterHeater => {
                "Hay, o puede haber, un calefón dentro de la casa. Antes de sellar o aislar, un instalador autorizado debe sacarlo afuera. Si no tienes, respóndelo."
            }
            Reason::NoVentilation => {
                "Primero las rejillas de ventilación permanentes (no extractor), después sellar o aislar: sin ellas se juntan humedad, hongos y gases."
            }
            Reason::NoCoAlarm => {
                "Con cocina a gas o una estufa a combustión, primero instala un detector de monóxido de carbono; recién entonces se puede sellar o aislar."
            }
            Reason::NotThisHouse => "No corresponde a tu vivienda: arriba o abajo hay otra casa.",
            Reason::TooCold => {
                "No te recomendamos bajar la calefacción: tu casa no llega a 18 °C y pasar frío enferma."
            }
            Reason::OtherHeaterChosen => "Ya elegiste otro reemplazo para la estufa.",
        }
    }

    pub fn text_en(self) -> &'static str {
        match self {
            Reason::BurnsIndoors => {
                "Your heater vents its gases into the house. Sealed or insulated, carbon monoxide can build up and kill. Replace it first."
            }
            Reason::Brazier => {
                "A brazier indoors can kill, all the more in a sealed or newly insulated house. Take it out first. If you have none, say so."
            }
            Reason::SecondStove => {
                "There is, or may be, another stove venting indoors. Stop using it first. If you have none, say so."
            }
            Reason::WaterHeater => {
                "There is, or may be, a gas water heater indoors. Before sealing or insulating, a licensed installer must move it outside. If you have none, say so."
            }
            Reason::NoVentilation => {
                "First permanent air vents (not an extractor fan), only then seal or insulate: without them damp, mould and gases build up."
            }
            Reason::NoCoAlarm => {
                "With a gas cooker or a combustion heater, first fit a carbon monoxide alarm; only then can you seal or insulate."
            }
            Reason::NotThisHouse => "Not for your home: there is another home above or below.",
            Reason::TooCold => {
                "We will not suggest turning the heating down: your home does not reach 18 °C and cold harms health."
            }
            Reason::OtherHeaterChosen => "Another heater replacement is already chosen.",
        }
    }
}

/// What still burns once the plan is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    /// The main heater vents into the room.
    BurnsIndoors,
    Brazier,
    SecondStove,
    WaterHeater,
    GasCooker,
    /// A flued main heater: keep the flue clean and air coming in.
    FluedFire,
    /// Something with a flue remains: an extractor can pull its gases back in.
    NoExtractorFlue,
    /// Something else burns: air the house through vents, not by extraction.
    NoExtractor,
    /// The home is colder than is healthy.
    ColdHome,
    /// The plan leaves the house damper than it is now.
    MoreDamp,
    /// The works asked for, done without vents, would leave it damper.
    DampIfUnvented,
    /// Closed curtains leave the glass behind them colder and wetter.
    CurtainsDamp,
}

impl Warning {
    pub fn code(self) -> &'static str {
        match self {
            Warning::BurnsIndoors => "co-indoors",
            Warning::Brazier => "co-brazier",
            Warning::SecondStove => "co-second-stove",
            Warning::WaterHeater => "co-water-heater",
            Warning::GasCooker => "gas-cooker",
            Warning::FluedFire => "flued-fire",
            Warning::NoExtractorFlue => "no-extractor-flue",
            Warning::NoExtractor => "no-extractor",
            Warning::ColdHome => "cold-home",
            Warning::MoreDamp => "more-damp",
            Warning::DampIfUnvented => "damp-if-unvented",
            Warning::CurtainsDamp => "curtains-damp",
        }
    }

    /// The official page behind the warning (read 2026-12-28): safe heating
    /// (SEC and Ministry of Energy, Chile) or backdrafting (US EPA, archived).
    pub fn source_url(self) -> &'static str {
        match self {
            Warning::NoExtractorFlue | Warning::NoExtractor => {
                "https://webarchive.library.unt.edu/web/20121007172004/http://www.epa.gov/iaq/homes/hip-backdrafting.html"
            }
            Warning::ColdHome => "https://www.ncbi.nlm.nih.gov/books/NBK535294/",
            Warning::MoreDamp | Warning::DampIfUnvented | Warning::CurtainsDamp => {
                "https://www.who.int/publications/i/item/9789289041683"
            }
            _ => "https://energia.gob.cl/node/22743",
        }
    }

    pub fn is_danger(self) -> bool {
        !matches!(
            self,
            Warning::GasCooker | Warning::FluedFire | Warning::NoExtractor
        )
    }

    pub fn text_es(self) -> &'static str {
        match self {
            Warning::BurnsIndoors => {
                "Tu estufa bota los gases dentro de la casa. No duermas con ella encendida y deja una ventana un poco abierta. Ante dolor de cabeza, mareo o náuseas: sal al aire libre y llama al 131."
            }
            Warning::Brazier => {
                "Si usas brasero adentro: sácalo. Puede matar mientras duermes. Ante dolor de cabeza o mareo: sal y llama al 131."
            }
            Warning::SecondStove => {
                "Si usas otra estufa a gas o parafina adentro, no la dejes encendida al dormir y ventila."
            }
            Warning::WaterHeater => {
                "Si tienes un calefón dentro de la casa, pide que un instalador autorizado lo revise y lo saque afuera. Nunca en baño ni dormitorio."
            }
            Warning::GasCooker => {
                "No calefacciones con la cocina ni el horno, y ventila al cocinar. La cocina nunca se sella: no tapes sus rejillas ni sus rendijas."
            }
            Warning::FluedFire => {
                "Limpia el cañón cada año y deja entrar aire. Pon un detector de monóxido de carbono."
            }
            Warning::NoExtractorFlue => {
                "No uses extractor de aire ni campana de cocina mientras algo esté quemando: pueden devolver los gases del cañón hacia adentro. Ventila con rejillas permanentes."
            }
            Warning::NoExtractor => {
                "Para ventilar usa rejillas permanentes, no extractor. La campana de cocina saca vapor, pero no reemplaza la entrada de aire."
            }
            Warning::MoreDamp => {
                "Ojo: con estos cambios la casa queda más húmeda que hoy, y la humedad trae hongos. Ventila cada día y seca lo que se moje."
            }
            Warning::DampIfUnvented => {
                "Si sellas o aíslas sin poner rejillas, la casa quedará más húmeda y pueden salir hongos."
            }
            Warning::CurtainsDamp => {
                "Detrás de cortinas cerradas el vidrio queda más frío y se moja. Ábrelas en la mañana y seca el vidrio."
            }
            Warning::ColdHome => {
                "Tu casa está bajo los 18 °C que la OMS propone como mínimo sano. Lo primero es abrigarla, no gastar menos. Con niños, personas mayores o enfermas puede hacer falta más."
            }
        }
    }

    pub fn text_en(self) -> &'static str {
        match self {
            Warning::BurnsIndoors => {
                "Your heater vents its gases into the house. Do not sleep with it on and keep a window slightly open. If you get a headache, dizziness or nausea: get outside and call emergency services (131 in Chile)."
            }
            Warning::Brazier => {
                "If you use a brazier indoors: take it out. It can kill while you sleep. Headache or dizziness: get out and call 131."
            }
            Warning::SecondStove => {
                "If you use another gas or paraffin stove indoors, never leave it on while asleep, and air the room."
            }
            Warning::WaterHeater => {
                "If you have a gas water heater indoors, have a licensed installer check it and move it outside. Never in a bathroom or bedroom."
            }
            Warning::GasCooker => {
                "Never heat the house with the cooker or oven, and air it when cooking. Never seal the kitchen: leave its vents and gaps open."
            }
            Warning::FluedFire => {
                "Sweep the flue every year and let air in. Fit a carbon monoxide alarm."
            }
            Warning::NoExtractorFlue => {
                "Do not run an extractor fan or cooker hood while anything is burning: it can pull flue gases back inside. Ventilate with permanent vents."
            }
            Warning::NoExtractor => {
                "Ventilate with permanent vents, not an extractor fan. A cooker hood removes steam but does not replace an air inlet."
            }
            Warning::MoreDamp => {
                "Careful: with these changes the house ends up damper than today, and damp brings mould. Air it daily and dry what gets wet."
            }
            Warning::DampIfUnvented => {
                "Sealing or insulating without vents will leave the house damper and mould can grow."
            }
            Warning::CurtainsDamp => {
                "Behind closed curtains the glass gets colder and wetter. Open them in the morning and dry the glass."
            }
            Warning::ColdHome => {
                "Your home is below the 18 °C the WHO proposes as a healthy minimum. Warming it comes before spending less. Children, older or ill people may need more."
            }
        }
    }
}

/// Measures that passed the life rule, in the order to carry them out. The
/// fields are private so nothing else can build one.
#[derive(Clone, Debug, PartialEq)]
pub struct SafePlan {
    measures: Vec<Measure>,
    main: Combustion,
    warnings: Vec<Warning>,
}

impl SafePlan {
    pub fn measures(&self) -> &[Measure] {
        &self.measures
    }

    /// What the main heater does with its gases once the plan is done.
    pub fn main_heater(&self) -> Combustion {
        self.main
    }

    /// Air leakage relative to the house as it is; never below 1 while
    /// something burns unvented.
    pub fn leakage_factor(&self) -> f64 {
        self.measures.iter().map(|m| m.leakage_factor()).product()
    }

    pub fn warnings(&self) -> Vec<Warning> {
        self.warnings.clone()
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Review {
    pub plan: SafePlan,
    pub blocked: Vec<(Measure, Reason)>,
}

/// Splits the wanted measures into a safe plan and refusals. `main` is the main
/// heater; `flames` everything else that burns.
///
/// `indoor_c` is the temperature the home keeps with the thermostat turned down;
/// unknown (`None` or not a number) counts as too cold.
pub fn review(
    main: Combustion,
    flames: Flames,
    indoor_c: Option<f64>,
    wanted: &[Measure],
) -> Review {
    let mut chosen = wanted.to_vec();
    chosen.sort_unstable();
    chosen.dedup();

    let mut blocked = Vec::new();
    let mut after = None;
    chosen.retain(|&m| match m.replaces_heater_with() {
        Some(new) if after.is_none() => {
            after = Some(new);
            true
        }
        Some(_) => {
            blocked.push((m, Reason::OtherHeaterChosen));
            false
        }
        None => true,
    });
    if !indoor_c.is_some_and(|t| t >= MIN_HEALTHY_C) {
        chosen.retain(|&m| {
            if m == Measure::LowerThermostat {
                blocked.push((m, Reason::TooCold));
            }
            m != Measure::LowerThermostat
        });
    }
    let main = after.unwrap_or(main);
    let has = |m| chosen.contains(&m);

    let brazier = flames.brazier.assumed() && !has(Measure::RemoveBrazier);
    let second = flames.other_stove.assumed() && !has(Measure::RemoveSecondStove);
    let water = flames.water_heater.assumed() && !has(Measure::WaterHeaterOutside);
    let cooker = flames.gas_cooker.assumed();

    let has_flue = main == Combustion::Flued || water;
    let burns = main != Combustion::None || brazier || second || water || cooker;
    let warnings: Vec<Warning> = [
        (main == Combustion::Indoors, Warning::BurnsIndoors),
        (brazier, Warning::Brazier),
        (second, Warning::SecondStove),
        (water, Warning::WaterHeater),
        (cooker, Warning::GasCooker),
        (main == Combustion::Flued, Warning::FluedFire),
        (has_flue, Warning::NoExtractorFlue),
        (burns && !has_flue, Warning::NoExtractor),
    ]
    .into_iter()
    .filter_map(|(on, warning)| on.then_some(warning))
    .collect();

    let refusal = [
        (main == Combustion::Indoors, Reason::BurnsIndoors),
        (brazier, Reason::Brazier),
        (second, Reason::SecondStove),
        (water, Reason::WaterHeater),
        (!has(Measure::Ventilation), Reason::NoVentilation),
        (
            (cooker || main == Combustion::Flued) && !has(Measure::CoAlarm),
            Reason::NoCoAlarm,
        ),
    ]
    .into_iter()
    .find_map(|(on, reason)| on.then_some(reason));
    if let Some(reason) = refusal {
        chosen.retain(|&m| {
            if m.may_seal() {
                blocked.push((m, reason));
            }
            !m.may_seal()
        });
    }

    Review {
        plan: SafePlan {
            measures: chosen,
            main,
            warnings,
        },
        blocked,
    }
}
