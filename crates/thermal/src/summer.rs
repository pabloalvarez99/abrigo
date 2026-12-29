//! Summer: how long the house is hot, and what helps without spending or with
//! very little, with nothing left in place when winter comes.
//!
//! The house runs free on December to February of the typical year. Shade and
//! open windows are habits, undone in autumn, so they are not [`Measure`]s:
//! the winter figures never see them.
//!
//! [`Measure`]: crate::safety::Measure

use abrigo_catalog::{Climate, HouseSpec};

use crate::assess::{Range, Summering, Variant, free_summer, july_heating_shaded};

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
}

impl Relief {
    pub const ALL: [Relief; 3] = [
        Relief::CurtainsByDay,
        Relief::OutsideShade,
        Relief::NightAir,
    ];

    pub fn id(self) -> &'static str {
        match self {
            Relief::CurtainsByDay => "curtains-by-day",
            Relief::OutsideShade => "outside-shade",
            Relief::NightAir => "night-air",
        }
    }

    pub fn name_es(self) -> &'static str {
        match self {
            Relief::CurtainsByDay => "Cerrar cortinas cuando pega el sol",
            Relief::OutsideShade => "Poner sombra por fuera de las ventanas",
            Relief::NightAir => "Abrir ventanas de noche, cuando afuera está más fresco",
        }
    }
}

/// How strongly each habit works in the weak, central and strong case. These
/// are assumptions, not measurements: the share of sunlight still getting in,
/// and air changes per hour through open windows.
const CURTAIN_PASS: [f64; 3] = [0.85, 0.75, 0.65];
const SHADE_PASS: [f64; 3] = [0.5, 0.3, 0.2];
const WINDOW_ACH: [f64; 3] = [1.5, 3.0, 5.0];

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
}

/// `strength` indexes the tables above.
fn summering(actions: &[Relief], strength: usize) -> Summering {
    let mut s = Summering::default();
    for a in actions {
        match a {
            Relief::CurtainsByDay => s.sun_pass *= CURTAIN_PASS[strength],
            Relief::OutsideShade => s.sun_pass *= SHADE_PASS[strength],
            Relief::NightAir => s.window_ach = WINDOW_ACH[strength],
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
    use Relief::{CurtainsByDay, NightAir, OutsideShade};
    let tried: [&[Relief]; 5] = [
        &[CurtainsByDay],
        &[OutsideShade],
        &[NightAir],
        &[CurtainsByDay, NightAir],
        &[OutsideShade, NightAir],
    ];
    let bare = july_heating_shaded(climate, spec, 1.0);
    let shaded = july_heating_shaded(climate, spec, SHADE_PASS[1]);
    Some(Summer {
        shut: heat(climate, spec, &[]),
        relief: tried
            .into_iter()
            .map(|a| (a.to_vec(), heat(climate, spec, a)))
            .collect(),
        shade_left_up: if bare > 0.0 { shaded / bare - 1.0 } else { 0.0 },
    })
}
