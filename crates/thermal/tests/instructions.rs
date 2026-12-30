//! What no warning, refusal or step may stop saying, in either language.
//!
//! Every sentence of every text must hold a phrase of the table, and every
//! phrase of the table must be in its text: cutting an instruction, adding a
//! sentence or adding a text without writing it down here fails. The tables are
//! matches without a wildcard, so a new warning or reason does not compile
//! until it has its row.

use abrigo_catalog::Fuel;
use abrigo_thermal::safety::{
    Answer, Flames, Measure, Reason, Step, Warning, first_steps, home_steps, room_steps,
};

/// What a phrase asks for.
#[derive(Clone, Copy, Debug)]
enum Say {
    NoSleepWithHeater,
    GetOut,
    /// The alarm alone is reason to leave, with nobody ill.
    AlarmIsEnough,
    StayOut,
    Call131,
    Call132,
    /// What gave off the gas stays off until somebody has seen it.
    RelightChecked,
    NoBrazierIndoors,
    Ventilate,
    NoExtractor,
    CheckFlue,
    SweepFlue,
    CoAlarm,
    OpenWindow,
    MoveWaterHeater,
    NoFlameInBedroomOrBath,
    NoHeatingWithCooker,
    NeverSealKitchen,
    ParaffinOutside,
    WatchFlame,
    Service,
    Electric,
    Damp,
    ColdIsUnhealthy,
    BeforeSubsidy,
    StopAndReplace,
    /// Why, or what to answer: no instruction of its own.
    Explains,
}

/// Where an instruction comes from.
enum Source {
    /// A page read on 2026-12-29, and the sentence in it that says it.
    Read(&'static str, &'static str),
    /// A page the engine already cites that could not be read again that day.
    Cited(&'static str),
    /// Ours: no page read says it. Why, or what comes closest.
    Own(&'static str),
}

fn source(say: Say) -> Source {
    use Source::{Cited, Own, Read};
    // The first two and the SEC pages are the State's; CITUC is the Universidad
    // Católica's toxicology centre.
    const SEC: &str = "https://www.sec.cl/consejos-calefaccion/";
    const SEC_GAS: &str = "https://www.sec.cl/gas-y-parafina/";
    const ENERGY: &str = "https://energia.gob.cl/node/22743";
    const SENAPRED: &str = "https://www.senapred.gob.cl/invierno/";
    const MINSAL: &str = "https://degreyd.minsal.cl/informacion-esencial/";
    const CITUC: &str = "https://cituc.uc.cl/wp-content/uploads/2022/09/Monoxido-4.0.pdf";
    const MINVU: &str = "https://www.minvu.gob.cl/wp-content/uploads/2020/09/Guia-ventilacion.pdf";
    const CPSC: &str = "https://www.cpsc.gov/safety-education/safety-guides/carbon-monoxide/carbon-monoxide-fact-sheet";
    match say {
        Say::AlarmIsEnough => Read(CPSC, "Immediately move outside to fresh air."),
        Say::StayOut => Read(
            CPSC,
            "DO NOT reenter the premises until the emergency services responders have given you permission.",
        ),
        Say::GetOut => Read(
            CITUC,
            "Salir rápidamente de la habitación contaminada hacia un lugar ventilado.",
        ),
        Say::Call131 => Read(
            MINSAL,
            "Servicio de Asistencia Médica de Urgencia (SAMU) : 131",
        ),
        Say::Call132 => Read(MINSAL, "Bomberos de Chile : 132"),
        Say::RelightChecked => Own("CPSC: have it checked before use; its page refuses our reader"),
        Say::NoBrazierIndoors => Read(
            SENAPRED,
            "No uses braseros en lugares cerrados, los gases de la combustión podrían ser fatales.",
        ),
        Say::Ventilate => Read(
            SENAPRED,
            "Si utilizas calefacción a parafina, leña, gas natural, gas licuado o gas de ciudad, mantén ventilado tu hogar.",
        ),
        Say::NoFlameInBedroomOrBath => Read(
            SEC_GAS,
            "Nunca instale artefactos calefones u otros artefactos de llama abierta en dormitorios o baños.",
        ),
        Say::ParaffinOutside => Read(
            ENERGY,
            "los artefactos a parafina deben ser encendidos y apagados fuera de casa",
        ),
        Say::Electric => Read(
            ENERGY,
            "estas deben contar con SELLO SEC, no sobrecargar alargadores –o “zapatillas”– y no deben utilizarse en baños.",
        ),
        Say::WatchFlame => Read(
            ENERGY,
            "verificar durante su uso que el color de esta sea azul",
        ),
        Say::Service => Read(SEC, "al menos una vez al año, a mantenciones preventivas"),
        Say::Damp => Read(
            MINVU,
            "ropa al interior del hogar; si es inevitable, hacerlo con una buena ventilación",
        ),
        Say::NoExtractor => Cited(
            "https://webarchive.library.unt.edu/web/20121007172004/http://www.epa.gov/iaq/homes/hip-backdrafting.html",
        ),
        Say::ColdIsUnhealthy => Cited("https://www.ncbi.nlm.nih.gov/books/NBK535294/"),
        Say::NoSleepWithHeater => {
            Own("SEC: no gas or paraffin heater in bedrooms or closed rooms; no page says «asleep»")
        }
        Say::CheckFlue => {
            Own("ENERGY: appliances are checked by authorised staff; nothing on the flue")
        }
        Say::CoAlarm => Own("no page read asks for an alarm, CITUC's included"),
        Say::SweepFlue => Own("no page read speaks of the flue"),
        Say::MoveWaterHeater => {
            Own("CITUC and SEC: none in a bathroom; neither says to move it outdoors")
        }
        Say::StopAndReplace => Own("our reading of the life rule"),
        Say::OpenWindow | Say::NoHeatingWithCooker | Say::NeverSealKitchen | Say::BeforeSubsidy => {
            Own("no page read says it")
        }
        Say::Explains => Own("not an instruction"),
    }
}

type Row = (Say, &'static str, &'static str);
use Say::*;

macro_rules! table {
    ($fn:ident, $all:ident, $ty:ty, $($variant:path => [$($row:expr),+ $(,)?]),+ $(,)?) => {
        const $all: &[$ty] = &[$($variant),+];
        fn $fn(item: $ty) -> &'static [Row] {
            match item {
                $($variant => &[$($row),+],)+
            }
        }
    };
}

table! { warning_rows, WARNINGS, Warning,
    Warning::OpenStove => [
        (Explains, "puede devolver humo y monóxido a la pieza", "can send smoke and carbon monoxide back into the room"),
        (NoSleepWithHeater, "No duermas con ella encendida", "Do not sleep with it on"),
        (Explains, "cuéntala como una de estas", "count it as one of these"),
        (AlarmIsEnough, "Si suena el detector de monóxido, o si alguien", "If the carbon monoxide alarm sounds, or if anyone"),
        (GetOut, "salgan todos al aire libre", "everyone get out into the open air"),
        (Call131, "llamen al 131", "call 131"),
        (Call132, "Quien no pueda salir, que llame al 132 desde donde está", "Anyone who cannot get out: call 132 from where you are"),
        (GetOut, "No se queden a apagar ni a ventilar", "Do not stay to put anything out or to air the place"),
        (StayOut, "No vuelvan a entrar hasta que los equipos de emergencia lo autoricen", "Do not go back in until the emergency services say you may"),
        (RelightChecked, "ni enciendan el aparato hasta que un técnico lo revise", "do not light the appliance until a technician has checked it"),
    ],
    Warning::BurnsIndoors => [
        (Explains, "Las estufas a parafina y a gas sin cañón", "Paraffin heaters and unflued gas heaters"),
        (Explains, "botan los gases dentro de la casa", "vent their gases into the house"),
        (NoSleepWithHeater, "No duermas con una encendida", "Do not sleep with one on"),
        (Explains, "Si no hay alarma, síntomas ni sospecha de monóxido", "If there is no alarm, no symptoms and no suspicion of monoxide"),
        (OpenWindow, "deja una ventana un poco abierta mientras la uses", "keep a window slightly open while you use it"),
        (AlarmIsEnough, "Si suena el detector de monóxido, o si alguien", "If the carbon monoxide alarm sounds, or if anyone"),
        (GetOut, "salgan todos al aire libre", "everyone get out into the open air"),
        (Call131, "llamen al 131", "call 131"),
        (Call132, "Quien no pueda salir, que llame al 132 desde donde está", "Anyone who cannot get out: call 132 from where you are"),
        (GetOut, "No se queden a apagar ni a ventilar", "Do not stay to put anything out or to air the place"),
        (StayOut, "No vuelvan a entrar hasta que los equipos de emergencia lo autoricen", "Do not go back in until the emergency services say you may"),
        (RelightChecked, "ni enciendan el aparato hasta que un técnico lo revise", "do not light the appliance until a technician has checked it"),
    ],
    Warning::UnknownHeater => [
        (Explains, "Si no sabes qué estufa tienes", "If you do not know which heater you have"),
        (Explains, "cuéntala como una que bota los gases adentro", "count it as one that vents its gases indoors"),
        (NoSleepWithHeater, "no duermas con ella encendida", "do not sleep with it on"),
        (AlarmIsEnough, "Si suena el detector de monóxido, o si alguien", "If the carbon monoxide alarm sounds, or if anyone"),
        (GetOut, "salgan todos al aire libre", "everyone get out into the open air"),
        (Call131, "llamen al 131", "call 131"),
        (Call132, "Quien no pueda salir, que llame al 132 desde donde está", "Anyone who cannot get out: call 132 from where you are"),
        (GetOut, "No se queden a apagar ni a ventilar", "Do not stay to put anything out or to air the place"),
        (StayOut, "No vuelvan a entrar hasta que los equipos de emergencia lo autoricen", "Do not go back in until the emergency services say you may"),
        (RelightChecked, "ni enciendan el aparato hasta que un técnico lo revise", "do not light the appliance until a technician has checked it"),
    ],
    Warning::Brazier => [
        (GetOut, "Si hay un brasero encendido o con brasas adentro, salgan todos aunque nadie se sienta mal", "If a brazier is lit or has embers indoors, everyone get out even if nobody feels ill"),
        (Call132, "llamen a Bomberos (132)", "call the fire brigade (132)"),
        (GetOut, "no entres a sacarlo", "do not go in to move it"),
        (StayOut, "ni vuelvas cuando se enfríe, hasta que Bomberos lo autorice", "nor go back once it has cooled, until the fire brigade says you may"),
        (NoBrazierIndoors, "Si ya estaba apagado y frío, sácalo solo si no hay alarma, síntomas ni sospecha de monóxido", "If already dead and cold, take it out only with no alarm, symptoms or suspicion of monoxide"),
        (NoBrazierIndoors, "No lo uses más adentro", "Use it indoors no more"),
        (NoBrazierIndoors, "No uses braseros en lugares cerrados", "do not use braziers in closed places"),
        (Explains, "podrían ser fatales", "can be fatal"),
        (AlarmIsEnough, "Si suena el detector de monóxido, o si alguien", "If the carbon monoxide alarm sounds, or if anyone"),
        (GetOut, "salgan todos al aire libre", "everyone get out into the open air"),
        (Call131, "llamen al 131", "call 131"),
        (Call132, "Quien no pueda salir, que llame al 132 desde donde está", "Anyone who cannot get out: call 132 from where you are"),
        (GetOut, "No se queden a apagar ni a ventilar", "Do not stay to put anything out or to air the place"),
        (StayOut, "No vuelvan a entrar hasta que los equipos de emergencia lo autoricen", "Do not go back in until the emergency services say you may"),
        (RelightChecked, "ni enciendan el aparato hasta que un técnico lo revise", "do not light the appliance until a technician has checked it"),
    ],
    Warning::SecondStove => [
        (NoSleepWithHeater, "no la dejes encendida al dormir", "never leave it on while asleep"),
        (AlarmIsEnough, "Si suena el detector de monóxido, o si alguien", "If the carbon monoxide alarm sounds, or if anyone"),
        (GetOut, "salgan todos al aire libre", "everyone get out into the open air"),
        (Call131, "llamen al 131", "call 131"),
        (Call132, "Quien no pueda salir, que llame al 132 desde donde está", "Anyone who cannot get out: call 132 from where you are"),
        (GetOut, "No se queden a apagar ni a ventilar", "Do not stay to put anything out or to air the place"),
        (StayOut, "No vuelvan a entrar hasta que los equipos de emergencia lo autoricen", "Do not go back in until the emergency services say you may"),
        (RelightChecked, "ni enciendan el aparato hasta que un técnico lo revise", "do not light the appliance until a technician has checked it"),
        (Explains, "Si no hay alarma, síntomas ni sospecha de monóxido y usas otra estufa a gas, parafina, leña o pellet", "If there is no alarm, no symptoms and no suspicion of monoxide and you use another gas, paraffin, wood or pellet stove"),
        (Ventilate, "ventila mientras esté encendida", "air the room while it is on"),
    ],
    Warning::WaterHeater => [
        (MoveWaterHeater, "un instalador autorizado lo revise y lo saque afuera", "have a licensed installer check it and move it outside"),
        (NoFlameInBedroomOrBath, "Nunca en baño ni dormitorio", "Never in a bathroom or bedroom"),
    ],
    Warning::GasCooker => [
        (NoHeatingWithCooker, "No calefacciones con la cocina ni el horno", "Never heat the house with the cooker or oven"),
        (Ventilate, "Al cocinar, ventila abriendo una ventana", "When cooking, air it by opening a window"),
        (NoExtractor, "no uses la campana ni un extractor", "do not use the cooker hood or an extractor fan"),
        (NeverSealKitchen, "La cocina nunca se sella", "Never seal the kitchen"),
        (NeverSealKitchen, "no tapes sus rejillas ni sus rendijas", "leave its vents and gaps open"),
    ],
    Warning::FitCoAlarm => [
        (CoAlarm, "Pon un detector de monóxido de carbono", "Fit a carbon monoxide alarm"),
    ],
    Warning::FluedFire => [
        (SweepFlue, "Limpia el cañón cada año", "Sweep the flue every year"),
        (Ventilate, "deja entrar aire", "let air in"),
        (CoAlarm, "Pon un detector de monóxido de carbono", "Fit a carbon monoxide alarm"),
        (CheckFlue, "un instalador debe revisar la estufa y el cañón", "have an installer check the stove and its flue"),
    ],
    Warning::FluedFireOpen => [
        (SweepFlue, "Limpia el cañón cada año", "Sweep the flue every year"),
        (Ventilate, "deja entrar aire", "let air in"),
        (CoAlarm, "Pon un detector de monóxido de carbono", "Fit a carbon monoxide alarm"),
    ],
    Warning::NoExtractorFlue => [
        (NoExtractor, "No uses extractor de aire ni campana de cocina mientras algo esté quemando", "Do not run an extractor fan or cooker hood while anything is burning"),
        (Ventilate, "Ventila con rejillas permanentes", "Ventilate with permanent vents"),
    ],
    Warning::NoExtractor => [
        (NoExtractor, "rejillas permanentes, no extractor", "permanent vents, not an extractor fan"),
        (Explains, "no reemplaza la entrada de aire", "does not replace an air inlet"),
    ],
    Warning::MoreDamp => [
        (Damp, "la casa queda más húmeda que hoy", "the house ends up damper than today"),
        (Ventilate, "Ventila cada día", "Air it daily"),
        (Damp, "seca lo que se moje", "dry what gets wet"),
    ],
    Warning::DampIfUnvented => [
        (Damp, "sin poner rejillas", "without vents"),
    ],
    Warning::CurtainsDamp => [
        (Damp, "el vidrio queda más frío y se moja", "the glass gets colder and wetter"),
        (Damp, "Ábrelas en la mañana y seca el vidrio", "Open them in the morning and dry the glass"),
    ],
    Warning::SubsidyExtractor => [
        (Explains, "exige extractor en cocina y baño", "requires extractor fans in kitchen and bathroom"),
        (NoExtractor, "un extractor puede devolver los gases a la casa", "an extractor can pull its gases into the house"),
        (BeforeSubsidy, "saca o resuelve lo que quema y díselo a la Entidad Patrocinante", "remove or solve what burns and tell the sponsoring entity"),
    ],
    Warning::SubsidyExtractorCooker => [
        (Explains, "exige extractor en cocina y baño", "requires extractor fans in kitchen and bathroom"),
        (BeforeSubsidy, "Dile a la Entidad Patrocinante que cocinas con gas", "Tell the sponsoring entity you cook with gas"),
        (NoExtractor, "una entrada de aire permanente", "a permanent air inlet"),
    ],
    Warning::ColdHome => [
        (ColdIsUnhealthy, "bajo los 18 °C", "below the 18 °C"),
        (ColdIsUnhealthy, "Lo primero es abrigarla", "Warming it comes before spending less"),
        (ColdIsUnhealthy, "puede hacer falta más", "may need more"),
    ],
}

table! { reason_rows, REASONS, Reason,
    Reason::BurnsIndoors => [
        (Explains, "Las estufas a parafina y a gas sin cañón", "Paraffin heaters and unflued gas heaters"),
        (Explains, "botan los gases dentro de la casa", "vent their gases into the house"),
        (Explains, "se puede acumular y matar", "can build up and kill"),
        (StopAndReplace, "hay que cambiar esa estufa", "that heater has to be replaced"),
        (Ventilate, "Eso solo no basta: también hacen falta rejillas de ventilación permanentes", "That alone is not enough: permanent air vents"),
        (CoAlarm, "permanentes, un detector de monóxido y resolver", "and a carbon monoxide alarm are needed too"),
    ],
    Reason::UnknownHeater => [
        (Explains, "No sabes qué estufa tienes", "You do not know which heater you have"),
        (Explains, "En una casa sellada o aislada", "In a sealed or insulated house"),
        (StopAndReplace, "un instalador tiene que decirte cuál es", "an installer has to tell you which one it is"),
        (Ventilate, "Eso solo no basta: también hacen falta rejillas de ventilación permanentes", "That alone is not enough: permanent air vents"),
        (CoAlarm, "permanentes, un detector de monóxido y resolver", "and a carbon monoxide alarm are needed too"),
    ],
    Reason::OpenStove => [
        (Explains, "monóxido a una casa cerrada", "carbon monoxide back into a closed house"),
        (Explains, "eligiendo su dibujo", "pick its drawing"),
        (Explains, "no se sella ni se aísla", "nothing is sealed or insulated"),
    ],
    Reason::FlueUnchecked => [
        (CheckFlue, "un instalador tiene que revisar tu estufa y su cañón", "have an installer check your stove and its flue"),
        (Explains, "cuenta como que no", "counts as no"),
        (Ventilate, "Eso solo no basta: también hacen falta rejillas de ventilación permanentes", "That alone is not enough: permanent air vents"),
        (CoAlarm, "permanentes, un detector de monóxido y resolver", "and a carbon monoxide alarm are needed too"),
    ],
    Reason::Brazier => [
        (Explains, "Un brasero adentro puede matar", "A brazier indoors can kill"),
        (GetOut, "salgan todos sin tocarlo, aunque nadie se sienta mal", "everyone get out without touching it, even if nobody feels ill"),
        (Call132, "llamen al 132", "call 132"),
        (StayOut, "no vuelvan hasta que Bomberos lo autorice", "do not go back until the fire brigade says you may"),
        (NoBrazierIndoors, "Si ya estaba apagado y frío, sácalo solo si no hay alarma, síntomas ni sospecha de monóxido", "If it was already dead and cold, take it out only if there is no alarm, no symptoms and no suspicion of monoxide"),
        (Explains, "Si no tienes brasero, respóndelo", "If you have no brazier, say so"),
        (Ventilate, "Eso solo no basta: también hacen falta rejillas de ventilación permanentes", "That alone is not enough: permanent air vents"),
        (CoAlarm, "permanentes, un detector de monóxido y resolver", "and a carbon monoxide alarm are needed too"),
    ],
    Reason::SecondStove => [
        (Explains, "otra estufa que quema algo adentro, con cañón o sin él", "another stove burning something indoors, with a flue or without"),
        (StopAndReplace, "Primero deja de usarla", "Stop using it first"),
        (Explains, "Si no tienes otra estufa, respóndelo", "If you have no other stove, say so"),
        (Ventilate, "Eso solo no basta: también hacen falta rejillas de ventilación permanentes", "That alone is not enough: permanent air vents"),
        (CoAlarm, "permanentes, un detector de monóxido y resolver", "and a carbon monoxide alarm are needed too"),
    ],
    Reason::WaterHeater => [
        (Explains, "un calefón dentro de la casa", "a gas water heater indoors"),
        (MoveWaterHeater, "un instalador autorizado debe sacarlo afuera", "a licensed installer must move it outside"),
        (Explains, "Si no tienes calefón, respóndelo", "If you have no water heater, say so"),
        (Ventilate, "Eso solo no basta: también hacen falta rejillas de ventilación permanentes", "That alone is not enough: permanent air vents"),
        (CoAlarm, "permanentes, un detector de monóxido y resolver", "and a carbon monoxide alarm are needed too"),
    ],
    Reason::NoVentilation => [
        (Ventilate, "sin rejillas de ventilación permanentes (no extractor)", "without permanent air vents (not an extractor fan)"),
        (Ventilate, "tienen que estar puestas antes", "must already be in place"),
    ],
    Reason::NoCoAlarm => [
        (CoAlarm, "sin un detector de monóxido de carbono", "without a carbon monoxide alarm"),
        (Explains, "cuenta como que no", "Not knowing counts as no"),
    ],
    Reason::OtherHeaterChosen => [
        (Explains, "otro reemplazo para la estufa", "Another heater replacement"),
    ],
    Reason::NotThisHouse => [
        (Explains, "hay otra casa", "there is another home"),
    ],
    Reason::TooCold => [
        (ColdIsUnhealthy, "no llega a 18 °C", "does not reach 18 °C"),
    ],
}

/// The rows of a free step, by id. `None`: a step nobody wrote down.
fn step_rows(id: &str) -> Option<&'static [Row]> {
    Some(match id {
        "paraffin-light-outside" => &[
            (
                ParaffinOutside,
                "Enciende y apaga la estufa a parafina fuera de la casa",
                "Light and put out the paraffin heater outside",
            ),
            (
                GetOut,
                "sospechas que hay monóxido, no te quedes a sacarla: salgan todos",
                "you suspect carbon monoxide, do not stay to carry it out: everyone get out",
            ),
            (Call131, "llamen al 131", "call 131"),
        ],
        "other-paraffin-outside" => &[
            (
                ParaffinOutside,
                "enciéndela, apágala y cárgala fuera de la casa",
                "light, put out and refill it outside",
            ),
            (
                AlarmIsEnough,
                "Si suena el detector, alguien se siente mal",
                "If the alarm sounds, anyone feels ill",
            ),
            (
                GetOut,
                "sospechas que hay monóxido, no te quedes a sacarla: salgan todos",
                "you suspect carbon monoxide, do not stay to carry it out: everyone get out",
            ),
            (Call131, "llamen al 131", "call 131"),
        ],
        "paraffin-refill-outside" => &[(
            ParaffinOutside,
            "Cárgala afuera, con calma, y nunca encendida",
            "Refill it outside, slowly, and never while lit",
        )],
        "no-bedroom" => &[(
            NoFlameInBedroomOrBath,
            "en el dormitorio, el baño ni en piezas cerradas",
            "in a bedroom, bathroom or closed room",
        )],
        "air-while-on" => &[(
            Ventilate,
            "Si no hay alarma, síntomas ni sospecha de monóxido, deja que entre aire mientras la estufa esté encendida",
            "If there is no alarm, no symptoms and no suspicion of monoxide, let air in while the heater is on",
        )],
        "blue-flame" => &[
            (
                GetOut,
                "Si suena el detector, alguien se siente mal o sospechas que hay monóxido, salgan todos sin apagarla",
                "If the alarm sounds, anyone feels ill or you suspect carbon monoxide, everyone get out without putting it out",
            ),
            (Call131, "llamen al 131", "call 131"),
            (
                WatchFlame,
                "Solo si no pasa nada de eso, mira la llama: si no es azul o parpadea, apágala y no la uses",
                "Only if none of that is so, watch the flame: if it is not blue or it flickers, put it out",
            ),
        ],
        "yearly-service" => &[(
            Service,
            "mantención una vez al año en un servicio técnico autorizado",
            "serviced once a year by an authorised technician",
        )],
        "water-heater-room" => &[(
            NoFlameInBedroomOrBath,
            "nunca va en un dormitorio ni en un baño",
            "never goes in a bedroom or bathroom",
        )],
        "room-no-brazier" => &[(
            NoBrazierIndoors,
            "Nunca un brasero en una pieza cerrada",
            "Never a brazier in a closed room",
        )],
        "room-symptoms" => &[
            (
                AlarmIsEnough,
                "Si suena el detector de monóxido, o si alguien",
                "If the carbon monoxide alarm sounds, or if anyone",
            ),
            (
                GetOut,
                "salgan todos al aire libre",
                "everyone get out into the open air",
            ),
            (Call131, "llamen al 131", "call 131"),
            (
                Call132,
                "Quien no pueda salir, que llame al 132 desde donde está",
                "Anyone who cannot get out: call 132 from where you are",
            ),
            (
                GetOut,
                "No se queden a apagar ni a ventilar",
                "Do not stay to put anything out or to air the place",
            ),
            (
                StayOut,
                "No vuelvan a entrar hasta que los equipos de emergencia lo autoricen",
                "Do not go back in until the emergency services say you may",
            ),
        ],
        "room-electric" => &[(
            Electric,
            "con sello SEC, sin sobrecargar alargadores ni zapatillas, y nunca en el baño",
            "with the SEC seal, never on overloaded extension leads or power strips, never in a bathroom",
        )],
        "room-no-drying" => &[(
            Damp,
            "No seques ropa dentro de la casa",
            "Do not dry clothes indoors",
        )],
        "room-air-others" => &[(
            Ventilate,
            "Ventila toda la casa mañana, tarde y noche",
            "Air the whole home morning, afternoon and night",
        )],
        "room-mould" => &[(
            Damp,
            "Las piezas frías juntan condensación",
            "Cold rooms collect condensation",
        )],
        _ => return None,
    })
}

fn sentences(text: &str) -> impl Iterator<Item = &str> {
    text.split_inclusive(['.', '!', '?'])
        .map(str::trim)
        .filter(|s| s.chars().any(char::is_alphabetic))
}

fn hold(name: &str, es: &str, en: &str, rows: &[Row], wrong: &mut Vec<String>) {
    for &(say, phrase_es, phrase_en) in rows {
        for (lang, text, phrase) in [("es", es, phrase_es), ("en", en, phrase_en)] {
            if !text.contains(phrase) {
                wrong.push(format!("{name} {lang}: no longer says {say:?}: «{phrase}»"));
            }
        }
        match source(say) {
            Source::Read(url, quote) => assert!(url.starts_with("https://") && !quote.is_empty()),
            Source::Cited(url) => assert!(url.starts_with("https://"), "{say:?}"),
            Source::Own(why) => assert!(!why.is_empty(), "{say:?}"),
        }
    }
    // A sentence nobody wrote down could be cut tomorrow without this noticing.
    for (lang, text, at) in [("es", es, 1), ("en", en, 2)] {
        for sentence in sentences(text) {
            let known = rows
                .iter()
                .any(|r| sentence.contains(if at == 1 { r.1 } else { r.2 }));
            if !known {
                wrong.push(format!(
                    "{name} {lang}: sentence not in the table: «{sentence}»"
                ));
            }
        }
    }
}

fn every_step() -> Vec<Step> {
    let none = Flames {
        brazier: Answer::No,
        other_stove: Answer::No,
        gas_cooker: Answer::No,
        water_heater: Answer::No,
        ..Flames::default()
    };
    let mut steps = Vec::new();
    for fuel in [
        Fuel::Kerosene,
        Fuel::Lpg,
        Fuel::Firewood,
        Fuel::Electricity,
        Fuel::Pellet,
        Fuel::Charcoal,
    ] {
        for unflued in [false, true] {
            for flames in [none, Flames::default()] {
                steps.extend(first_steps(fuel, unflued, flames));
                steps.extend(room_steps(fuel, unflued, flames));
                for unnamed in [false, true] {
                    steps.extend(home_steps(fuel, unflued, unnamed, flames));
                }
            }
        }
    }
    steps.sort_by_key(|s| s.id);
    steps.dedup_by_key(|s| s.id);
    steps
}

#[test]
fn no_instruction_can_disappear() {
    let mut wrong = Vec::new();
    for &w in WARNINGS {
        hold(
            &format!("{w:?}"),
            w.text_es(),
            w.text_en(),
            warning_rows(w),
            &mut wrong,
        );
    }
    for &r in REASONS {
        hold(
            &format!("{r:?}"),
            r.text_es(),
            r.text_en(),
            reason_rows(r),
            &mut wrong,
        );
    }
    let steps = every_step();
    // Fourteen today: one that stops being offered is noticed too.
    assert_eq!(
        steps.len(),
        14,
        "{:?}",
        steps.iter().map(|s| s.id).collect::<Vec<_>>()
    );
    for s in steps {
        match step_rows(s.id) {
            Some(rows) => hold(s.id, s.text_es, s.text_en, rows, &mut wrong),
            None => wrong.push(format!("step {} is not in the table", s.id)),
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}

/// The sheet names the first job. Read alone, it must not let a lit brazier be skipped or carried out.
#[test]
fn the_brazier_job_says_what_to_do_when_it_is_lit() {
    let (es, en) = (
        Measure::RemoveBrazier.name_es(),
        Measure::RemoveBrazier.name_en(),
    );
    assert!(es.contains("solo si está apagado y frío: si está encendido, tiene brasas o no lo sabes, salgan todos, llamen al 132"));
    assert!(en.contains("only if it is dead and cold: if it is lit, has embers or you do not know, everyone get out, call 132"));
    assert!(!es.contains("si ya estaba apagado"));
    assert!(!en.contains("if it was already"));
}
