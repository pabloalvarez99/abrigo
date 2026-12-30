//! Summer: how long the house is hot, and what helps without spending or with
//! very little, with nothing left in place when winter comes.
//!
//! The house runs free on December to February of the typical year. Shade and
//! open windows are habits, undone in autumn, so they are not [`Measure`]s:
//! the winter figures never see them. A painted roof does stay, so what it
//! costs in July is given. Nothing here closes a house: a [`Relief`] is not a
//! measure and none takes air away.
//!
//! [`Measure`]: crate::safety::Measure

use abrigo_catalog::{Climate, HouseSpec};

use crate::assess::{Range, Summering, Variant, free_summer, july_heating_left};

/// Above this the room is hot (the threshold the project set).
pub const HOT_C: f64 = 27.0;

/// What a household can do about the heat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Relief {
    /// Curtains or blinds closed while the sun is on the window.
    CurtainsByDay,
    /// Cloth, reed or a shutter outside the window.
    OutsideShade,
    /// Windows open at night while it is cooler outside than in.
    NightAir,
    /// Roof painted a light colour.
    LightRoof,
}

impl Relief {
    pub const ALL: [Relief; 4] = [
        Relief::CurtainsByDay,
        Relief::OutsideShade,
        Relief::NightAir,
        Relief::LightRoof,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Relief::CurtainsByDay => "curtains-by-day",
            Relief::OutsideShade => "outside-shade",
            Relief::NightAir => "night-air",
            Relief::LightRoof => "light-roof",
        }
    }

    pub fn name_es(self) -> &'static str {
        match self {
            Relief::CurtainsByDay => "Cerrar cortinas cuando pega el sol",
            Relief::OutsideShade => "Poner sombra por fuera de las ventanas",
            Relief::NightAir => {
                "Solo si no hay alarma, síntomas ni sospecha de monóxido, abrir ventanas de noche, cuando afuera está más fresco y no hay humo"
            }
            Relief::LightRoof => "Pintar el techo de un color claro",
        }
    }

    pub fn name_en(self) -> &'static str {
        match self {
            Relief::CurtainsByDay => "Close the curtains while the sun is on them",
            Relief::OutsideShade => "Shade the windows from outside",
            Relief::NightAir => {
                "Only if there is no alarm, no symptoms and no suspicion of monoxide, open windows at night, when it is cooler outside and there is no smoke"
            }
            Relief::LightRoof => "Paint the roof a light colour",
        }
    }

    /// What to say beside it, and where it comes from.
    pub fn caution_es(self) -> Option<(&'static str, Option<&'static str>)> {
        match self {
            Relief::LightRoof => Some((
                "Es trabajo en altura: si no hay forma segura de subir, no subas. Un techo de \
                 planchas puesto antes de 2001 puede tener asbesto: no lo lijes, cortes, \
                 perfores ni laves a presión.",
                Some("https://www.bcn.cl/leychile/navegar?idNorma=180143"),
            )),
            _ => None,
        }
    }
}

/// How strongly each habit works in the weak, central and strong case. These
/// are assumptions, not measurements: the share of sunlight still getting in,
/// and air changes per hour through open windows.
const CURTAIN_PASS: [f64; 3] = [0.85, 0.75, 0.65];
const SHADE_PASS: [f64; 3] = [0.5, 0.3, 0.2];
const WINDOW_ACH: [f64; 3] = [1.5, 3.0, 5.0];
/// Sun a painted roof still takes in, against 0.6 assumed today; weathered
/// paint is the weak case. A roof that is already light gains nothing.
const ROOF_ABSORPTANCE: [f64; 3] = [0.45, 0.35, 0.25];

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Heat {
    /// Hours above [`HOT_C`] in December, January and February.
    pub hot_hours: Range,
    /// The hottest hour indoors, °C.
    pub peak_c: Range,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Summer {
    /// Windows shut and nothing shaded: the worst the house does by itself.
    pub shut: Heat,
    /// Each thing alone, then the free ones together, then all three.
    pub relief: Vec<(Vec<Relief>, Heat)>,
    /// Extra share of July heating if outside shade is left up in winter.
    pub shade_left_up: f64,
    /// Extra share of July heating a painted roof costs every winter; `None`
    /// with no roof of its own to paint.
    pub light_roof_winter: Option<f64>,
}

/// `strength` indexes the tables above.
fn summering(actions: &[Relief], strength: usize) -> Summering {
    let mut s = Summering::default();
    for a in actions {
        match a {
            Relief::CurtainsByDay => s.sun_pass *= CURTAIN_PASS[strength],
            Relief::OutsideShade => s.sun_pass *= SHADE_PASS[strength],
            Relief::NightAir => s.window_ach = WINDOW_ACH[strength],
            Relief::LightRoof => s.roof_absorptance = Some(ROOF_ABSORPTANCE[strength]),
        }
    }
    s
}

fn spread(mut v: [f64; 3]) -> Range {
    v.sort_by(f64::total_cmp);
    Range {
        lo: v[0],
        mid: v[1],
        hi: v[2],
    }
}

fn heat(climate: &Climate, spec: &HouseSpec, actions: &[Relief]) -> Heat {
    let variants = Variant::prior(spec);
    let runs: [(f64, f64); 3] = std::array::from_fn(|i| {
        let rooms = free_summer(climate, spec, variants[i], summering(actions, i));
        let hot = rooms.iter().filter(|&&t| t > HOT_C).count();
        let peak = rooms.iter().copied().fold(f64::MIN, f64::max);
        (hot as f64, peak)
    });
    Heat {
        hot_hours: spread(runs.map(|r| r.0)),
        peak_c: spread(runs.map(|r| r.1)),
    }
}

/// `None` for a home between others, with neither roof nor floor of its own:
/// with windows shut all summer the model has it hot every hour, which says
/// more about that assumption than about the home.
///
/// # Panics
/// If the climate does not hold a full year.
pub fn summer(climate: &Climate, spec: &HouseSpec) -> Option<Summer> {
    if !spec.roof_exposed && !spec.floor_exposed {
        return None;
    }
    use Relief::{CurtainsByDay, LightRoof, NightAir, OutsideShade};
    let tried: [&[Relief]; 6] = [
        &[CurtainsByDay],
        &[OutsideShade],
        &[NightAir],
        &[LightRoof],
        &[CurtainsByDay, NightAir],
        &[OutsideShade, NightAir],
    ];
    let bare = july_heating_left(climate, spec, Summering::default());
    let extra = |a: &[Relief]| {
        let left = july_heating_left(climate, spec, summering(a, 1));
        if bare > 0.0 { left / bare - 1.0 } else { 0.0 }
    };
    Some(Summer {
        shut: heat(climate, spec, &[]),
        relief: tried
            .into_iter()
            .filter(|a| spec.roof_exposed || !a.contains(&LightRoof))
            .map(|a| (a.to_vec(), heat(climate, spec, a)))
            .collect(),
        shade_left_up: extra(&[OutsideShade]),
        light_roof_winter: spec.roof_exposed.then(|| extra(&[LightRoof])),
    })
}
