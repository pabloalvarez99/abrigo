//! The life rule.
//!
//! A house heated by a flame that vents into the room survives partly because
//! it leaks. Sealing it can kill with carbon monoxide. So a plan may only lower
//! air leakage when nothing burning vents indoors, planned ventilation is part
//! of the plan and, if something still burns behind a flue, so is a CO alarm.
//!
//! [`review`] is the only way to build a [`SafePlan`], and a `SafePlan` is the
//! only thing that may be recommended.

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

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum Measure {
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

impl Measure {
    /// In the order they should be carried out: combustion, then air, then the
    /// rest, sealing last.
    pub const ALL: [Measure; 12] = [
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
            Measure::ElectricHeater => "Cambiar a estufa eléctrica",
            Measure::HeatPump => "Poner aire acondicionado que calienta (bomba de calor)",
            Measure::FluedHeater => "Cambiar a una estufa con cañón hacia afuera",
            Measure::CoAlarm => "Poner un detector de monóxido de carbono",
            Measure::Ventilation => "Dejar ventilación segura (rejillas o extractor)",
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
            Measure::ElectricHeater => "Switch to an electric heater",
            Measure::HeatPump => "Install a heat pump",
            Measure::FluedHeater => "Switch to a heater with a flue to outdoors",
            Measure::CoAlarm => "Fit a carbon monoxide alarm",
            Measure::Ventilation => "Provide safe ventilation (vents or extractor)",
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
        matches!(self, Measure::NightCurtains | Measure::LowerThermostat)
    }

    /// Factor on the air leakage of the house. Below 1 means it seals.
    ///
    /// Insulation is deliberately credited with no airtightness, so it never
    /// counts as sealing and its savings are not inflated. The two values below
    /// 1 are assumptions, not measurements.
    pub fn leakage_factor(self) -> f64 {
        match self {
            Measure::Draughtproofing => 0.7,
            Measure::DoubleGlazing => 0.85,
            _ => 1.0,
        }
    }

    pub fn seals(self) -> bool {
        self.leakage_factor() < 1.0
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
    /// Something burns into the room.
    BurnsIndoors,
    /// The plan seals without providing ventilation.
    NoVentilation,
    /// The plan seals around a flued fire without a CO alarm.
    NoCoAlarm,
    /// Another measure in the plan already replaces the heater.
    OtherHeaterChosen,
}

impl Reason {
    pub fn text_es(self) -> &'static str {
        match self {
            Reason::BurnsIndoors => {
                "Hay una llama que bota sus gases dentro de la casa. Si la sellas, el monóxido de carbono se acumula y puede matar. Primero cambia esa estufa o sácala."
            }
            Reason::NoVentilation => {
                "Antes de sellar hay que dejar una entrada de aire segura: sin ella se juntan humedad, hongos y gases."
            }
            Reason::NoCoAlarm => {
                "Con una estufa a combustión, antes de sellar pon un detector de monóxido de carbono."
            }
            Reason::OtherHeaterChosen => "Ya elegiste otro reemplazo para la estufa.",
        }
    }

    pub fn text_en(self) -> &'static str {
        match self {
            Reason::BurnsIndoors => {
                "Something burns into the room. Sealing the house lets carbon monoxide build up and it can kill. Replace or remove that heater first."
            }
            Reason::NoVentilation => {
                "Before sealing, provide a safe air inlet: without it damp, mould and gases build up."
            }
            Reason::NoCoAlarm => {
                "With a fire in the house, fit a carbon monoxide alarm before sealing."
            }
            Reason::OtherHeaterChosen => "Another heater replacement is already chosen.",
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Warning {
    /// A flame vents into the room: danger whatever else is done.
    BurnsIndoors,
    /// A flued fire: keep the flue clean and air coming in.
    FluedFire,
}

impl Warning {
    pub fn code(self) -> &'static str {
        match self {
            Warning::BurnsIndoors => "co-indoors",
            Warning::FluedFire => "flued-fire",
        }
    }

    /// Official guidance on safe heating (SEC and Ministry of Energy, Chile;
    /// read 2026-12-28).
    pub fn source_url(self) -> &'static str {
        "https://energia.gob.cl/node/22743"
    }

    pub fn is_danger(self) -> bool {
        self == Warning::BurnsIndoors
    }

    pub fn text_es(self) -> &'static str {
        match self {
            Warning::BurnsIndoors => {
                "Tu estufa bota los gases dentro de la casa. No duermas con ella encendida, deja una ventana un poco abierta y no uses nunca brasero adentro. Ante dolor de cabeza, mareo o náuseas: sal al aire libre y llama al 131."
            }
            Warning::FluedFire => {
                "Limpia el cañón cada año y deja entrar aire. Pon un detector de monóxido de carbono."
            }
        }
    }

    pub fn text_en(self) -> &'static str {
        match self {
            Warning::BurnsIndoors => {
                "Your heater vents its gases into the house. Do not sleep with it on, keep a window slightly open and never use a brazier indoors. If you get a headache, dizziness or nausea: get outside and call emergency services (131 in Chile)."
            }
            Warning::FluedFire => {
                "Sweep the flue every year and let air in. Fit a carbon monoxide alarm."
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
    worst: Combustion,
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
    /// something burns indoors.
    pub fn leakage_factor(&self) -> f64 {
        self.measures.iter().map(|m| m.leakage_factor()).product()
    }

    pub fn warnings(&self) -> Vec<Warning> {
        match self.worst {
            Combustion::Indoors => vec![Warning::BurnsIndoors],
            Combustion::Flued => vec![Warning::FluedFire],
            Combustion::None => Vec::new(),
        }
    }
}

#[derive(Clone, Debug, PartialEq)]
pub struct Review {
    pub plan: SafePlan,
    pub blocked: Vec<(Measure, Reason)>,
}

/// Splits the wanted measures into a safe plan and refusals.
///
/// `main` is the main heater; `others` are any further appliances (a second
/// stove, a brazier), which no measure removes.
pub fn review(main: Combustion, others: &[Combustion], wanted: &[Measure]) -> Review {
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
    let main = after.unwrap_or(main);
    let all = others.iter().copied().chain([main]);
    let worst = if all.clone().any(|c| c == Combustion::Indoors) {
        Combustion::Indoors
    } else if all.clone().any(|c| c == Combustion::Flued) {
        Combustion::Flued
    } else {
        Combustion::None
    };

    let refusal = if worst == Combustion::Indoors {
        Some(Reason::BurnsIndoors)
    } else if !chosen.contains(&Measure::Ventilation) {
        Some(Reason::NoVentilation)
    } else if worst == Combustion::Flued && !chosen.contains(&Measure::CoAlarm) {
        Some(Reason::NoCoAlarm)
    } else {
        None
    };
    if let Some(reason) = refusal {
        chosen.retain(|&m| {
            if m.seals() {
                blocked.push((m, reason));
            }
            !m.seals()
        });
    }

    Review {
        plan: SafePlan {
            measures: chosen,
            main,
            worst,
        },
        blocked,
    }
}
