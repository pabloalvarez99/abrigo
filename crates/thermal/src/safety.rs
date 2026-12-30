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
//! planned ventilation is part of the plan and, if a flued fire remains, so is
//! a CO alarm. With a gas cooker, planning them is not enough: the household
//! must say the vents and the alarm are already there.
//!
//! [`review`] is the only way to build a [`SafePlan`], and a `SafePlan` is the
//! only thing that may be recommended.

use abrigo_catalog::{Fuel, HouseSpec};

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

/// The fires in the house besides the main heater, and what already protects
/// it. The default knows nothing, so assumes every fire and no protection.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Flames {
    pub brazier: Answer,
    /// Another stove or heater that burns something, pellets included.
    pub other_stove: Answer,
    /// A gas cooker or oven indoors.
    pub gas_cooker: Answer,
    /// A gas water heater (calefont) indoors.
    pub water_heater: Answer,
    /// Permanent air vents already in place. Only "yes" counts.
    pub vents: Answer,
    /// A carbon monoxide alarm already fitted. Only "yes" counts.
    pub co_alarm: Answer,
    /// Today's flued heater and its flue have been checked. Only "yes" counts.
    pub flue_checked: Answer,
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
            Measure::RemoveBrazier => {
                "Sacar el brasero de la casa antes de cualquier otra obra, solo si no hay alarma, síntomas ni sospecha de monóxido y solo si está apagado y frío: si está encendido, tiene brasas o no lo sabes, salgan todos, llamen al 132 y sáquenlo solo cuando Bomberos lo autorice"
            }
            Measure::RemoveSecondStove => "Dejar de usar adentro la otra estufa",
            Measure::WaterHeaterOutside => {
                "Sacar el calefón afuera, apagado y frío (con instalador autorizado)"
            }
            Measure::ElectricHeater => "Cambiar a estufa eléctrica",
            Measure::HeatPump => {
                "Cambiar la estufa por aire acondicionado que calienta (bomba de calor)"
            }
            Measure::FluedHeater => "Cambiar a una estufa con cañón hacia afuera",
            Measure::CoAlarm => "Poner un detector de monóxido de carbono",
            Measure::Ventilation => "Dejar rejillas de ventilación permanentes (no extractor)",
            Measure::NightCurtains => {
                "Cerrar cortinas y postigos al oscurecer, sin tapar rejillas ni entradas de aire"
            }
            Measure::LowerThermostat => "Calefaccionar a un grado menos",
            Measure::CeilingInsulation => "Aislar el techo",
            Measure::WallInsulation => "Aislar los muros",
            Measure::FloorInsulation => "Aislar el piso",
            Measure::DoubleGlazing => {
                "Cambiar a ventanas de doble vidrio, menos en la cocina y donde haya un calefón"
            }
            Measure::Draughtproofing => {
                "Sellar rendijas de puertas y ventanas, menos en la cocina y donde haya un calefón"
            }
        }
    }

    pub fn name_en(self) -> &'static str {
        match self {
            Measure::RemoveBrazier => {
                "Take the brazier out of the house before any other work, only if there is no alarm, no symptoms and no suspicion of monoxide, and only if it is dead and cold: if it is lit, has embers or you do not know, everyone get out, call 132 and remove it only once the fire brigade says you may"
            }
            Measure::RemoveSecondStove => "Stop using the other stove indoors",
            Measure::WaterHeaterOutside => {
                "Move the gas water heater outside, off and cold (licensed installer)"
            }
            Measure::ElectricHeater => "Switch to an electric heater",
            Measure::HeatPump => "Replace the heater with a heat pump",
            Measure::FluedHeater => "Switch to a heater with a flue to outdoors",
            Measure::CoAlarm => "Fit a carbon monoxide alarm",
            Measure::Ventilation => "Fit permanent air vents (not an extractor fan)",
            Measure::NightCurtains => {
                "Close curtains and shutters at dusk, without covering vents or air inlets"
            }
            Measure::LowerThermostat => "Heat to one degree less",
            Measure::CeilingInsulation => "Insulate the ceiling",
            Measure::WallInsulation => "Insulate the walls",
            Measure::FloorInsulation => "Insulate the floor",
            Measure::DoubleGlazing => {
                "Fit double-glazed windows, except in the kitchen or where there is a water heater"
            }
            Measure::Draughtproofing => {
                "Seal gaps around doors and windows, except in the kitchen or where there is a water heater"
            }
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

macro_rules! not_alone_es {
    () => {
        "Eso solo no basta: también hacen falta rejillas de ventilación permanentes, un detector de monóxido y resolver cualquier otro fuego de la casa."
    };
}
macro_rules! not_alone_en {
    () => {
        "That alone is not enough: permanent air vents and a carbon monoxide alarm are needed too, and any other flame in the house has to be dealt with."
    };
}

/// What every refusal that names a fire says right after what it asks for:
/// doing it does not clear the house of the others. Spanish, then English.
pub const NOT_ALONE: [&str; 2] = [not_alone_es!(), not_alone_en!()];

/// Why a measure was refused.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reason {
    /// The main heater burns into the room.
    BurnsIndoors,
    /// Nobody knows what the main heater is: it counts as one that does.
    UnknownHeater,
    /// A wood stove that can send smoke back, or an unidentified one.
    OpenStove,
    /// Nobody has said that today's flued heater and its flue were checked.
    FlueUnchecked,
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
            Reason::FlueUnchecked => {
                concat!(
                    "Antes de sellar o aislar, un instalador tiene que revisar tu estufa y su cañón: uno tapado o mal puesto devuelve monóxido a la casa.",
                    " ",
                    not_alone_es!(),
                    " Si no sabes si se revisó, cuenta como que no."
                )
            }
            Reason::OpenStove => {
                "Una salamandra, una estufa hechiza o una chimenea abierta puede devolver humo y monóxido a una casa cerrada. Si no sabes qué estufa es, dilo eligiendo su dibujo; hasta entonces no se sella ni se aísla."
            }
            Reason::BurnsIndoors => {
                concat!(
                    "Las estufas a parafina y a gas sin cañón botan los gases dentro de la casa. En una casa sellada o aislada, el monóxido de carbono se puede acumular y matar. Antes de sellar o aislar hay que cambiar esa estufa.",
                    " ",
                    not_alone_es!()
                )
            }
            Reason::UnknownHeater => {
                concat!(
                    "No sabes qué estufa tienes, y así cuenta como una que bota los gases dentro de la casa. En una casa sellada o aislada el monóxido de carbono se puede acumular y matar. Antes de sellar o aislar, un instalador tiene que decirte cuál es.",
                    " ",
                    not_alone_es!()
                )
            }
            Reason::Brazier => {
                concat!(
                    "Un brasero adentro puede matar, más aún en una casa sellada o recién aislada. Si está encendido o con brasas, salgan todos sin tocarlo, aunque nadie se sienta mal, llamen al 132 y no vuelvan hasta que Bomberos lo autorice.\nSi ya estaba apagado y frío, sácalo solo si no hay alarma, síntomas ni sospecha de monóxido.",
                    " ",
                    not_alone_es!(),
                    " Si no tienes brasero, respóndelo."
                )
            }
            Reason::SecondStove => {
                concat!(
                    "Hay, o puede haber, otra estufa que quema algo adentro, con cañón o sin él. Primero deja de usarla.",
                    " ",
                    not_alone_es!(),
                    " Si no tienes otra estufa, respóndelo."
                )
            }
            Reason::WaterHeater => {
                concat!(
                    "Hay, o puede haber, un calefón dentro de la casa. Antes de sellar o aislar, un instalador autorizado debe sacarlo afuera, apagado y frío.",
                    " ",
                    not_alone_es!(),
                    " Si no tienes calefón, respóndelo."
                )
            }
            Reason::NoVentilation => {
                "No se puede sellar ni aislar sin rejillas de ventilación permanentes (no extractor): sin ellas se juntan humedad, hongos y gases. Con cocina a gas tienen que estar puestas antes; si no sabes, cuenta como que no."
            }
            Reason::NoCoAlarm => {
                "Con cocina a gas o una estufa a combustión, no se puede sellar ni aislar sin un detector de monóxido de carbono. Si no sabes si tienes, cuenta como que no."
            }
            Reason::NotThisHouse => "No corresponde a tu vivienda: arriba o abajo hay otra casa.",
            Reason::TooCold => {
                "No te recomendamos bajar la calefacción: en la hora más fría de la noche tu casa no llega a 18 °C y pasar frío enferma."
            }
            Reason::OtherHeaterChosen => "Ya elegiste otro reemplazo para la estufa.",
        }
    }

    pub fn text_en(self) -> &'static str {
        match self {
            Reason::FlueUnchecked => {
                concat!(
                    "Before sealing or insulating, have an installer check your stove and its flue: a blocked or badly fitted one sends carbon monoxide back indoors.",
                    " ",
                    not_alone_en!(),
                    " Not knowing whether it was checked counts as no."
                )
            }
            Reason::OpenStove => {
                "A salamander, a home-made stove or an open fireplace can send smoke and carbon monoxide back into a closed house. If you do not know which stove yours is, pick its drawing; until then nothing is sealed or insulated."
            }
            Reason::BurnsIndoors => {
                concat!(
                    "Paraffin heaters and unflued gas heaters vent their gases into the house. In a sealed or insulated house, carbon monoxide can build up and kill. Before sealing or insulating, that heater has to be replaced.",
                    " ",
                    not_alone_en!()
                )
            }
            Reason::UnknownHeater => {
                concat!(
                    "You do not know which heater you have, so it counts as one that vents its gases into the house. In a sealed or insulated house, carbon monoxide can build up and kill. Before sealing or insulating, an installer has to tell you which one it is.",
                    " ",
                    not_alone_en!()
                )
            }
            Reason::Brazier => {
                concat!(
                    "A brazier indoors can kill, all the more in a sealed or newly insulated house. If it is lit or has embers, everyone get out without touching it, even if nobody feels ill, call 132 and do not go back until the fire brigade says you may.\nIf it was already dead and cold, take it out only if there is no alarm, no symptoms and no suspicion of monoxide.",
                    " ",
                    not_alone_en!(),
                    " If you have no brazier, say so."
                )
            }
            Reason::SecondStove => {
                concat!(
                    "There is, or may be, another stove burning something indoors, with a flue or without. Stop using it first.",
                    " ",
                    not_alone_en!(),
                    " If you have no other stove, say so."
                )
            }
            Reason::WaterHeater => {
                concat!(
                    "There is, or may be, a gas water heater indoors. Before sealing or insulating, a licensed installer must move it outside, off and cold.",
                    " ",
                    not_alone_en!(),
                    " If you have no water heater, say so."
                )
            }
            Reason::NoVentilation => {
                "No sealing or insulating without permanent air vents (not an extractor fan): without them damp, mould and gases build up. With a gas cooker they must already be in place; not knowing counts as no."
            }
            Reason::NoCoAlarm => {
                "With a gas cooker or a combustion heater, no sealing or insulating without a carbon monoxide alarm. Not knowing counts as no."
            }
            Reason::NotThisHouse => "Not for your home: there is another home above or below.",
            Reason::TooCold => {
                "We will not suggest turning the heating down: in the coldest hour of the night your home does not reach 18 °C and cold harms health."
            }
            Reason::OtherHeaterChosen => "Another heater replacement is already chosen.",
        }
    }
}

/// What still burns once the plan is done.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    /// A wood stove that can send smoke back, or an unidentified one.
    OpenStove,
    /// The main heater vents into the room.
    BurnsIndoors,
    /// Nobody knows what it is, so it counts as one that does.
    UnknownHeater,
    Brazier,
    SecondStove,
    WaterHeater,
    GasCooker,
    /// Nobody knows what the heater is, and it may be one that needs an alarm.
    FitCoAlarm,
    /// A flued main heater: keep the flue clean and air coming in.
    FluedFire,
    /// The same beside an open or unidentified stove, where an installer's
    /// check is not enough and is not offered as if it were.
    FluedFireOpen,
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
    /// The state retrofit subsidy requires an extractor, and something burns.
    SubsidyExtractor,
    /// The same, where all that burns is the gas cooker.
    SubsidyExtractorCooker,
}

impl Warning {
    pub fn code(self) -> &'static str {
        match self {
            Warning::BurnsIndoors | Warning::UnknownHeater | Warning::OpenStove => "co-indoors",
            Warning::Brazier => "co-brazier",
            Warning::SecondStove => "co-second-stove",
            Warning::WaterHeater => "co-water-heater",
            Warning::GasCooker => "gas-cooker",
            Warning::FitCoAlarm => "co-alarm",
            Warning::FluedFire | Warning::FluedFireOpen => "flued-fire",
            Warning::NoExtractorFlue => "no-extractor-flue",
            Warning::NoExtractor => "no-extractor",
            Warning::ColdHome => "cold-home",
            Warning::MoreDamp => "more-damp",
            Warning::DampIfUnvented => "damp-if-unvented",
            Warning::CurtainsDamp => "curtains-damp",
            Warning::SubsidyExtractor => "subsidy-extractor",
            Warning::SubsidyExtractorCooker => "subsidy-extractor-cooker",
        }
    }

    /// The official page behind the warning (read 2026-12-28): safe heating
    /// (SEC and Ministry of Energy, Chile) or backdrafting (US EPA, archived).
    pub fn source_url(self) -> &'static str {
        match self {
            Warning::OpenStove
            | Warning::NoExtractorFlue
            | Warning::NoExtractor
            | Warning::SubsidyExtractor
            | Warning::SubsidyExtractorCooker => {
                "https://webarchive.library.unt.edu/web/20121007172004/http://www.epa.gov/iaq/homes/hip-backdrafting.html"
            }
            Warning::ColdHome => "https://www.ncbi.nlm.nih.gov/books/NBK535294/",
            Warning::MoreDamp | Warning::DampIfUnvented | Warning::CurtainsDamp => {
                "https://www.who.int/publications/i/item/9789289041683"
            }
            // SENAPRED, winter advice (page updated 2026-12-21, read 2026-12-29).
            Warning::Brazier => "https://www.senapred.gob.cl/invierno/",
            _ => "https://energia.gob.cl/node/22743",
        }
    }

    pub fn is_danger(self) -> bool {
        !matches!(
            self,
            Warning::GasCooker | Warning::FluedFire | Warning::FluedFireOpen | Warning::NoExtractor
        )
    }

    pub fn text_es(self) -> &'static str {
        match self {
            Warning::OpenStove => {
                "Una salamandra, una estufa hechiza o una chimenea abierta puede devolver humo y monóxido a la pieza. No duermas con ella encendida. Si no has dicho qué estufa es, cuéntala como una de estas. Si suena el detector de monóxido, o si alguien no despierta, se desmaya o tiene dolor de cabeza, mareos, náuseas, confusión o debilidad, o si sospechas que hay monóxido aunque nadie se sienta mal: salgan todos al aire libre y llamen al 131. Quien no pueda salir, que llame al 132 desde donde está. No se queden a apagar ni a ventilar. No vuelvan a entrar hasta que los equipos de emergencia lo autoricen, ni enciendan el aparato hasta que un técnico lo revise."
            }
            Warning::BurnsIndoors => {
                "Las estufas a parafina y a gas sin cañón botan los gases dentro de la casa. No duermas con una encendida. Si no hay alarma, síntomas ni sospecha de monóxido, deja una ventana un poco abierta mientras la uses. Si suena el detector de monóxido, o si alguien no despierta, se desmaya o tiene dolor de cabeza, mareos, náuseas, confusión o debilidad, o si sospechas que hay monóxido aunque nadie se sienta mal: salgan todos al aire libre y llamen al 131. Quien no pueda salir, que llame al 132 desde donde está. No se queden a apagar ni a ventilar. No vuelvan a entrar hasta que los equipos de emergencia lo autoricen, ni enciendan el aparato hasta que un técnico lo revise."
            }
            Warning::UnknownHeater => {
                "Si no sabes qué estufa tienes, cuéntala como una que bota los gases adentro: no duermas con ella encendida. Si suena el detector de monóxido, o si alguien no despierta, se desmaya o tiene dolor de cabeza, mareos, náuseas, confusión o debilidad, o si sospechas que hay monóxido aunque nadie se sienta mal: salgan todos al aire libre y llamen al 131. Quien no pueda salir, que llame al 132 desde donde está. No se queden a apagar ni a ventilar. No vuelvan a entrar hasta que los equipos de emergencia lo autoricen, ni enciendan el aparato hasta que un técnico lo revise."
            }
            Warning::Brazier => {
                "Si suena el detector de monóxido, o si alguien no despierta, se desmaya o tiene dolor de cabeza, mareos, náuseas, confusión o debilidad, o si sospechas que hay monóxido aunque nadie se sienta mal: salgan todos al aire libre y llamen al 131. Quien no pueda salir, que llame al 132 desde donde está. No se queden a apagar ni a ventilar. No vuelvan a entrar hasta que los equipos de emergencia lo autoricen, ni enciendan el aparato hasta que un técnico lo revise. Si hay un brasero encendido o con brasas adentro, salgan todos aunque nadie se sienta mal y llamen a Bomberos (132): no entres a sacarlo, ni vuelvas cuando se enfríe, hasta que Bomberos lo autorice. Si ya estaba apagado y frío, sácalo solo si no hay alarma, síntomas ni sospecha de monóxido. No lo uses más adentro. SENAPRED: «No uses braseros en lugares cerrados, los gases de la combustión podrían ser fatales»."
            }
            Warning::SecondStove => {
                "Si suena el detector de monóxido, o si alguien no despierta, se desmaya o tiene dolor de cabeza, mareos, náuseas, confusión o debilidad, o si sospechas que hay monóxido aunque nadie se sienta mal: salgan todos al aire libre y llamen al 131. Quien no pueda salir, que llame al 132 desde donde está. No se queden a apagar ni a ventilar. No vuelvan a entrar hasta que los equipos de emergencia lo autoricen, ni enciendan el aparato hasta que un técnico lo revise. Si no hay alarma, síntomas ni sospecha de monóxido y usas otra estufa a gas, parafina, leña o pellet adentro: no la dejes encendida al dormir y ventila mientras esté encendida."
            }
            Warning::WaterHeater => {
                "Si tienes un calefón dentro de la casa, pide que un instalador autorizado lo revise y lo saque afuera, apagado y frío. Nunca en baño ni dormitorio."
            }
            Warning::GasCooker => {
                "No calefacciones con la cocina ni el horno. Al cocinar, ventila abriendo una ventana solo si no hay alarma, síntomas ni sospecha de monóxido. Si además hay una estufa, una chimenea, un calefón o cualquier otro fuego encendido, no uses la campana ni un extractor, porque pueden devolver sus gases a la casa. La cocina nunca se sella: no tapes sus rejillas ni sus rendijas."
            }
            Warning::FitCoAlarm => "Pon un detector de monóxido de carbono.",
            Warning::FluedFire => {
                "Limpia el cañón cada año y deja entrar aire. Pon un detector de monóxido de carbono. Antes de sellar o aislar, un instalador debe revisar la estufa y el cañón."
            }
            Warning::FluedFireOpen => {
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
            Warning::SubsidyExtractor => {
                "El subsidio térmico exige extractor en cocina y baño. Con algo quemando adentro, un extractor puede devolver los gases a la casa. Antes de postular, y solo si está apagado y frío y no hay alarma, síntomas ni sospecha de monóxido, saca o resuelve lo que quema y díselo a la Entidad Patrocinante."
            }
            Warning::SubsidyExtractorCooker => {
                "El subsidio térmico exige extractor en cocina y baño. Dile a la Entidad Patrocinante que cocinas con gas: el extractor necesita una entrada de aire permanente para no devolver gases a la casa."
            }
            Warning::ColdHome => {
                "Tu casa está bajo los 18 °C que la OMS propone como mínimo sano. Lo primero es abrigarla, no gastar menos. Con niños, personas mayores o enfermas puede hacer falta más."
            }
        }
    }

    pub fn text_en(self) -> &'static str {
        match self {
            Warning::OpenStove => {
                "A salamander, a home-made stove or an open fireplace can send smoke and carbon monoxide back into the room. Do not sleep with it on. If you have not said which stove yours is, count it as one of these. If the carbon monoxide alarm sounds, or if anyone will not wake up, passes out or has a headache, dizziness, nausea, confusion or weakness, or if you suspect carbon monoxide even though nobody feels ill: everyone get out into the open air and call 131. Anyone who cannot get out: call 132 from where you are. Do not stay to put anything out or to air the place. Do not go back in until the emergency services say you may, and do not light the appliance until a technician has checked it."
            }
            Warning::BurnsIndoors => {
                "Paraffin heaters and unflued gas heaters vent their gases into the house. Do not sleep with one on. If there is no alarm, no symptoms and no suspicion of monoxide, keep a window slightly open while you use it. If the carbon monoxide alarm sounds, or if anyone will not wake up, passes out or has a headache, dizziness, nausea, confusion or weakness, or if you suspect carbon monoxide even though nobody feels ill: everyone get out into the open air and call 131. Anyone who cannot get out: call 132 from where you are. Do not stay to put anything out or to air the place. Do not go back in until the emergency services say you may, and do not light the appliance until a technician has checked it."
            }
            Warning::UnknownHeater => {
                "If you do not know which heater you have, count it as one that vents its gases indoors: do not sleep with it on. If the carbon monoxide alarm sounds, or if anyone will not wake up, passes out or has a headache, dizziness, nausea, confusion or weakness, or if you suspect carbon monoxide even though nobody feels ill: everyone get out into the open air and call 131. Anyone who cannot get out: call 132 from where you are. Do not stay to put anything out or to air the place. Do not go back in until the emergency services say you may, and do not light the appliance until a technician has checked it."
            }
            Warning::Brazier => {
                "If the carbon monoxide alarm sounds, or if anyone will not wake up, passes out or has a headache, dizziness, nausea, confusion or weakness, or if you suspect carbon monoxide even though nobody feels ill: everyone get out into the open air and call 131. Anyone who cannot get out: call 132 from where you are. Do not stay to put anything out or to air the place. Do not go back in until the emergency services say you may, and do not light the appliance until a technician has checked it. If a brazier is lit or has embers indoors, everyone get out even if nobody feels ill and call the fire brigade (132): do not go in to move it, nor go back once it has cooled, until the fire brigade says you may. If already dead and cold, take it out only with no alarm, symptoms or suspicion of monoxide. Use it indoors no more. SENAPRED, Chile's disaster agency: do not use braziers in closed places, the combustion gases can be fatal."
            }
            Warning::SecondStove => {
                "If the carbon monoxide alarm sounds, or if anyone will not wake up, passes out or has a headache, dizziness, nausea, confusion or weakness, or if you suspect carbon monoxide even though nobody feels ill: everyone get out into the open air and call 131. Anyone who cannot get out: call 132 from where you are. Do not stay to put anything out or to air the place. Do not go back in until the emergency services say you may, and do not light the appliance until a technician has checked it. If there is no alarm, no symptoms and no suspicion of monoxide and you use another gas, paraffin, wood or pellet stove indoors: never leave it on while asleep, and air the room while it is on."
            }
            Warning::WaterHeater => {
                "If you have a gas water heater indoors, have a licensed installer check it and move it outside, off and cold. Never in a bathroom or bedroom."
            }
            Warning::GasCooker => {
                "Never heat the house with the cooker or oven. When cooking, air it by opening a window only if there is no alarm, no symptoms and no suspicion of monoxide. If a stove, a fireplace, a water heater or any other fire is also lit, do not use the cooker hood or an extractor fan, because they can pull its gases back into the house. Never seal the kitchen: leave its vents and gaps open."
            }
            Warning::FitCoAlarm => "Fit a carbon monoxide alarm.",
            Warning::FluedFire => {
                "Sweep the flue every year and let air in. Fit a carbon monoxide alarm. Before sealing or insulating, have an installer check the stove and its flue."
            }
            Warning::FluedFireOpen => {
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
            Warning::SubsidyExtractor => {
                "The thermal subsidy requires extractor fans in kitchen and bathroom. With something burning indoors an extractor can pull its gases into the house. Before applying, and only if it is dead and cold and there is no alarm, no symptoms and no suspicion of monoxide, remove or solve what burns and tell the sponsoring entity."
            }
            Warning::SubsidyExtractorCooker => {
                "The thermal subsidy requires extractor fans in kitchen and bathroom. Tell the sponsoring entity you cook with gas: the fan needs a permanent air inlet so that it pulls no gases into the house."
            }
            Warning::ColdHome => {
                "Your home is below the 18 °C the WHO proposes as a healthy minimum. Warming it comes before spending less. Children, older or ill people may need more."
            }
        }
    }
}

/// Something to do today against a danger, free or nearly, with the official
/// page that says it. Shown before anything that has to be bought.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Step {
    pub id: &'static str,
    pub text_es: &'static str,
    pub text_en: &'static str,
    pub source_url: &'static str,
}

/// The alarm alone is reason to leave, and nobody goes back in until told: CPSC,
/// <https://www.cpsc.gov/safety-education/safety-guides/carbon-monoxide/carbon-monoxide-fact-sheet>
/// (read 2026-12-30).
///
/// SEC heating advice (read 2026-12-29).
const SEC_HEATING: &str = "https://www.sec.cl/consejos-calefaccion/";
/// SEC gas and paraffin appliances (read 2026-12-29).
const SEC_FUELS: &str = "https://www.sec.cl/gas-y-parafina/";
/// Ministry of Energy and SEC (read 2026-12-29).
const ENERGY: &str = "https://energia.gob.cl/node/22743";

const PARAFFIN_OUTSIDE: Step = Step {
    id: "paraffin-light-outside",
    text_es: "Si suena el detector, alguien se siente mal o sospechas que hay monóxido, no te quedes a sacarla: salgan todos y llamen al 131. Enciende y apaga la estufa a parafina fuera de la casa (salvo que tenga sistema automático según su manual).",
    text_en: "If the alarm sounds, anyone feels ill or you suspect carbon monoxide, do not stay to carry it out: everyone get out and call 131. Light and put out the paraffin heater outside (unless its manual says it has an automatic system).",
    source_url: ENERGY,
};
const OTHER_PARAFFIN: Step = Step {
    id: "other-paraffin-outside",
    text_es: "Si suena el detector, alguien se siente mal o sospechas que hay monóxido, no te quedes a sacarla: salgan todos y llamen al 131. Si usas una estufa a parafina: enciéndela, apágala y cárgala fuera de la casa.",
    text_en: "If the alarm sounds, anyone feels ill or you suspect carbon monoxide, do not stay to carry it out: everyone get out and call 131. If you use a paraffin heater: light, put out and refill it outside.",
    source_url: ENERGY,
};
const PARAFFIN_REFILL: Step = Step {
    id: "paraffin-refill-outside",
    text_es: "Cárgala afuera, con calma, y nunca encendida.",
    text_en: "Refill it outside, slowly, and never while lit.",
    source_url: SEC_FUELS,
};
const NO_BEDROOM: Step = Step {
    id: "no-bedroom",
    text_es: "No uses la estufa en el dormitorio, el baño ni en piezas cerradas.",
    text_en: "Do not use the heater in a bedroom, bathroom or closed room.",
    source_url: SEC_HEATING,
};
const AIR_WHILE_ON: Step = Step {
    id: "air-while-on",
    text_es: "Si no hay alarma, síntomas ni sospecha de monóxido, deja que entre aire mientras la estufa esté encendida.",
    text_en: "If there is no alarm, no symptoms and no suspicion of monoxide, let air in while the heater is on.",
    source_url: ENERGY,
};
const BLUE_FLAME: Step = Step {
    id: "blue-flame",
    text_es: "Si suena el detector, alguien se siente mal o sospechas que hay monóxido, salgan todos sin apagarla y llamen al 131. Solo si no pasa nada de eso, mira la llama: si no es azul o parpadea, apágala y no la uses hasta que la revisen.",
    text_en: "If the alarm sounds, anyone feels ill or you suspect carbon monoxide, everyone get out without putting it out and call 131. Only if none of that is so, watch the flame: if it is not blue or it flickers, put it out until it has been checked.",
    source_url: SEC_HEATING,
};
const YEARLY_SERVICE: Step = Step {
    id: "yearly-service",
    text_es: "Haz la mantención una vez al año en un servicio técnico autorizado.",
    text_en: "Have it serviced once a year by an authorised technician.",
    source_url: SEC_HEATING,
};
const WATER_HEATER_ROOM: Step = Step {
    id: "water-heater-room",
    text_es: "Un calefón nunca va en un dormitorio ni en un baño.",
    text_en: "A gas water heater never goes in a bedroom or bathroom.",
    source_url: SEC_FUELS,
};

/// SENAPRED winter advice (read 2026-12-29).
const SENAPRED: &str = "https://www.senapred.gob.cl/invierno/";
/// MINVU home ventilation guide (read 2026-12-29).
const VENTILATION_GUIDE: &str =
    "https://www.minvu.gob.cl/wp-content/uploads/2020/09/Guia-ventilacion.pdf";
/// MINVU, DITEC, condensation in homes (read 2026-12-29).
const CONDENSATION: &str =
    "https://www.minvu.gob.cl/wp-content/uploads/2025/11/Condensacion_DITEC.pdf";

const ROOM_NO_BRAZIER: Step = Step {
    id: "room-no-brazier",
    text_es: "Nunca un brasero en una pieza cerrada: sus gases pueden matar.",
    text_en: "Never a brazier in a closed room: its gases can kill.",
    source_url: SENAPRED,
};
const ROOM_SYMPTOMS: Step = Step {
    id: "room-symptoms",
    text_es: "Si suena el detector de monóxido, o si alguien no despierta, se desmaya o tiene dolor de cabeza, mareos, náuseas, confusión o debilidad, o si sospechas que hay monóxido aunque nadie se sienta mal: salgan todos al aire libre y llamen al 131. Quien no pueda salir, que llame al 132 desde donde está. No se queden a apagar ni a ventilar. No vuelvan a entrar hasta que los equipos de emergencia lo autoricen, ni enciendan el aparato hasta que un técnico lo revise.",
    text_en: "If the carbon monoxide alarm sounds, or if anyone will not wake up, passes out or has a headache, dizziness, nausea, confusion or weakness, or if you suspect carbon monoxide even though nobody feels ill: everyone get out into the open air and call 131. Anyone who cannot get out: call 132 from where you are. Do not stay to put anything out or to air the place. Do not go back in until the emergency services say you may, and do not light the appliance until a technician has checked it.",
    source_url: SEC_HEATING,
};
const ROOM_ELECTRIC: Step = Step {
    id: "room-electric",
    text_es: "Estufa eléctrica: con sello SEC, sin sobrecargar alargadores ni zapatillas, y nunca en el baño.",
    text_en: "Electric heater: with the SEC seal, never on overloaded extension leads or power strips, never in a bathroom.",
    source_url: ENERGY,
};
const ROOM_NO_DRYING: Step = Step {
    id: "room-no-drying",
    text_es: "No seques ropa dentro de la casa; si no hay otra, que sea con buena ventilación.",
    text_en: "Do not dry clothes indoors; if there is no other way, with good ventilation.",
    source_url: VENTILATION_GUIDE,
};
const ROOM_AIR_OTHERS: Step = Step {
    id: "room-air-others",
    text_es: "Ventila toda la casa mañana, tarde y noche, también las piezas sin calefacción; con frío, a la hora más templada de cada una.",
    text_en: "Air the whole home morning, afternoon and night, unheated rooms too; in cold weather, at the mildest hour of each.",
    source_url: VENTILATION_GUIDE,
};
const ROOM_MOULD: Step = Step {
    id: "room-mould",
    text_es: "Las piezas frías juntan condensación, y con ella moho y hongos: míralas, sobre todo esquinas y detrás de los muebles.",
    text_en: "Cold rooms collect condensation, and with it mould: look, above all at corners and behind furniture.",
    source_url: CONDENSATION,
};

/// For keeping only the room one sleeps in warm: what to do against the fires,
/// then against the damp of the rooms left cold. The 131 is SAMU.
#[must_use]
pub fn room_steps(fuel: Fuel, unflued: bool, flames: Flames) -> Vec<Step> {
    let mut steps = first_steps(fuel, unflued, flames);
    steps.retain(|&s| s != ROOM_NO_BRAZIER);
    steps.extend([
        ROOM_NO_BRAZIER,
        ROOM_SYMPTOMS,
        ROOM_ELECTRIC,
        ROOM_NO_DRYING,
        ROOM_AIR_OTHERS,
        ROOM_MOULD,
    ]);
    steps
}

/// What to do at once against the fires, in order, for a house with this main
/// heater. `unflued`: it releases its fumes inside. A question not answered
/// counts as «I do not know», and that counts as yes: a brazier, another stove,
/// a water heater and a flue nobody has checked are all taken to be there.
pub fn first_steps(fuel: Fuel, unflued: bool, flames: Flames) -> Vec<Step> {
    let paraffin = unflued && fuel == Fuel::Kerosene;
    let gas = unflued && fuel == Fuel::Lpg;
    let flue_unchecked = !unflued && fuel.is_combustion() && flames.flue_checked != Answer::Yes;
    let other = flames.other_stove.assumed();
    let stove = (unflued && fuel.is_combustion()) || flue_unchecked || other;
    [
        (
            fuel == Fuel::Charcoal || flames.brazier.assumed(),
            ROOM_NO_BRAZIER,
        ),
        (paraffin, PARAFFIN_OUTSIDE),
        (paraffin, PARAFFIN_REFILL),
        (!paraffin && other, OTHER_PARAFFIN),
        (stove, NO_BEDROOM),
        (stove, AIR_WHILE_ON),
        (gas, BLUE_FLAME),
        (stove, YEARLY_SERVICE),
        (flames.water_heater.assumed(), WATER_HEATER_ROOM),
    ]
    .into_iter()
    .filter_map(|(on, step)| on.then_some(step))
    .collect()
}

/// The list the page shows before anything is bought: [`first_steps`], then
/// what helps in any home. `unnamed`: nobody has said what heats it, so it may
/// be a paraffin or a gas stove, whatever the figures assume meanwhile.
#[must_use]
pub fn home_steps(fuel: Fuel, unflued: bool, unnamed: bool, flames: Flames) -> Vec<Step> {
    let mut steps = if unnamed {
        // Electricity burns nothing: what is left is what a stove of no known
        // kind asks for.
        let mut any = first_steps(Fuel::Electricity, false, flames);
        any.retain(|s| {
            ![
                OTHER_PARAFFIN,
                NO_BEDROOM,
                AIR_WHILE_ON,
                YEARLY_SERVICE,
                WATER_HEATER_ROOM,
            ]
            .contains(s)
        });
        any.extend([
            OTHER_PARAFFIN,
            NO_BEDROOM,
            AIR_WHILE_ON,
            BLUE_FLAME,
            YEARLY_SERVICE,
        ]);
        if flames.water_heater.assumed() {
            any.push(WATER_HEATER_ROOM);
        }
        any
    } else {
        first_steps(fuel, unflued, flames)
    };
    steps.extend([ROOM_AIR_OTHERS, ROOM_NO_DRYING]);
    steps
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

/// Whether to warn about the extractors the state subsidy requires: whenever
/// anything burns, or may, inside the house as it is. A cooker alone gets its
/// own wording, since nobody takes the cooker out.
pub fn subsidy_caution(main: Combustion, flames: Flames) -> Option<Warning> {
    let fire = main != Combustion::None
        || [flames.brazier, flames.other_stove, flames.water_heater]
            .into_iter()
            .any(Answer::assumed);
    if fire {
        Some(Warning::SubsidyExtractor)
    } else {
        flames
            .gas_cooker
            .assumed()
            .then_some(Warning::SubsidyExtractorCooker)
    }
}

/// Refuses whatever is left of a review that would close the house: for a wood
/// stove that is open or unidentified. It runs after [`review`] so that the
/// house keeps its own warnings and its other reasons for refusing.
#[must_use]
pub fn around_open_stove(mut reviewed: Review) -> Review {
    // A plan that replaces the stove is judged on what replaces it, and keeps
    // asking for that installation to be checked.
    let replaced = reviewed
        .plan
        .measures
        .iter()
        .any(|m| m.replaces_heater_with().is_some());
    if !replaced {
        for warning in &mut reviewed.plan.warnings {
            if *warning == Warning::FluedFire {
                *warning = Warning::FluedFireOpen;
            }
        }
        // The stove itself is graver than its unchecked flue, the vents or
        // the alarm.
        for (_, reason) in &mut reviewed.blocked {
            if matches!(
                reason,
                Reason::FlueUnchecked | Reason::NoVentilation | Reason::NoCoAlarm
            ) {
                *reason = Reason::OpenStove;
            }
        }
        reviewed.plan.warnings.insert(0, Warning::OpenStove);
        reviewed.plan.measures.retain(|&m| {
            if m.may_seal() {
                reviewed.blocked.push((m, Reason::OpenStove));
            }
            !m.may_seal()
        });
    }
    reviewed
}

/// What is known of today's heater beyond what it burns into.
#[derive(Clone, Copy, Debug, Default)]
pub struct Todays {
    pub brazier: bool,
    /// The person said they do not know which heater they have.
    pub unknown: bool,
    /// A salamander, a home-made stove, an open fireplace or an unnamed wood
    /// stove.
    pub open_stove: bool,
    /// Nobody has named that stove, so nobody can say what a new heater replaces.
    pub unnamed_stove: bool,
    /// The heater named has no flue, yet one nobody has cleared may be there.
    pub doubtful_flue: bool,
}

/// [`review`], with every refusal and warning naming the heater the person has.
#[must_use]
pub fn judge(
    main: Combustion,
    heater: Todays,
    flames: Flames,
    indoor_c: Option<f64>,
    wanted: &[Measure],
) -> Review {
    let mut reviewed = review(main, flames, indoor_c, wanted);
    // Paraffin and gas are not what a brazier or an unknown heater is.
    let named = if heater.brazier {
        Some((Reason::Brazier, Warning::Brazier))
    } else if heater.unknown {
        Some((Reason::UnknownHeater, Warning::UnknownHeater))
    } else {
        None
    };
    if let Some((why, warned)) = named {
        for (_, reason) in &mut reviewed.blocked {
            if *reason == Reason::BurnsIndoors {
                *reason = why;
            }
        }
        let warnings = &mut reviewed.plan.warnings;
        if warnings.contains(&Warning::BurnsIndoors) {
            warnings.retain(|&w| w != warned);
            for warning in warnings {
                if *warning == Warning::BurnsIndoors {
                    *warning = warned;
                }
            }
        }
    }
    if heater.unknown {
        // It may be a brazier, and it may give off monoxide: both are said,
        // in the order the other warnings have.
        let warnings = &mut reviewed.plan.warnings;
        if !warnings.contains(&Warning::Brazier) {
            let after = warnings
                .iter()
                .position(|&w| w == Warning::UnknownHeater)
                .map_or(0, |i| i + 1);
            warnings.insert(after, Warning::Brazier);
        }
        let extractor = warnings
            .iter()
            .position(|w| matches!(w, Warning::NoExtractor | Warning::NoExtractorFlue))
            .unwrap_or(warnings.len());
        warnings.insert(extractor, Warning::FitCoAlarm);
    }
    if heater.open_stove {
        reviewed = around_open_stove(reviewed);
    }
    if heater.doubtful_flue {
        for (_, reason) in &mut reviewed.blocked {
            if matches!(reason, Reason::NoVentilation | Reason::NoCoAlarm) {
                *reason = Reason::FlueUnchecked;
            }
        }
        reviewed = close_nothing(reviewed, Reason::FlueUnchecked);
    }
    // Not even beside a new heater: nobody can say what would be left.
    if heater.unnamed_stove {
        for (_, reason) in &mut reviewed.blocked {
            if matches!(reason, Reason::NoVentilation | Reason::NoCoAlarm) {
                *reason = Reason::OpenStove;
            }
        }
        reviewed = close_nothing(reviewed, Reason::OpenStove);
    }
    if heater.unknown {
        for (_, reason) in &mut reviewed.blocked {
            if matches!(reason, Reason::NoVentilation | Reason::NoCoAlarm) {
                *reason = Reason::UnknownHeater;
            }
        }
        reviewed = close_nothing(reviewed, Reason::UnknownHeater);
    }
    reviewed
}

/// Refuses whatever is left of a review that would close the house, whatever
/// heater the plan installs: for an answer that contradicts itself.
#[must_use]
pub fn close_nothing(mut reviewed: Review, why: Reason) -> Review {
    reviewed.plan.measures.retain(|&m| {
        if m.may_seal() {
            reviewed.blocked.push((m, why));
        }
        !m.may_seal()
    });
    reviewed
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
    let vented = flames.vents == Answer::Yes;
    let alarmed = flames.co_alarm == Answer::Yes;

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

    // Fires first, gravest first, then what protects against them: a refusal
    // about vents or an alarm must not sound as if fitting one were enough.
    let refusal = [
        (main == Combustion::Indoors, Reason::BurnsIndoors),
        (brazier, Reason::Brazier),
        (second, Reason::SecondStove),
        (water, Reason::WaterHeater),
        // A heater the plan itself installs is not today's.
        (
            after.is_none() && main == Combustion::Flued && flames.flue_checked != Answer::Yes,
            Reason::FlueUnchecked,
        ),
        (
            !(vented || (!cooker && has(Measure::Ventilation))),
            Reason::NoVentilation,
        ),
        (
            !alarmed && (cooker || (main == Combustion::Flued && !has(Measure::CoAlarm))),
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

    // Turning down is judged with the works done, so it is the last step: a
    // list followed in order must not lower the heating before what makes that
    // safe.
    chosen.sort_by_key(|&m| m == Measure::LowerThermostat);

    Review {
        plan: SafePlan {
            measures: chosen,
            main,
            warnings,
        },
        blocked,
    }
}
