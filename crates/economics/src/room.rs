//! For a home with no money to heat it all: how to get one room to a healthy
//! temperature, safely and for the least.
//!
//! What comes first is not a choice: nothing burns unvented in the room. Then
//! the options are ordered by what one winter costs, works included. A water
//! heater elsewhere in the house is warned about, and has to go out only for
//! the options that seal or insulate.

use abrigo_catalog::{Climate, Fuel, HouseSpec, measure_cost};
use abrigo_thermal::safety::{Answer, Flames, MIN_HEALTHY_C, Measure, Reason, Step, room_steps};
use abrigo_thermal::{Assessment, MouldRisk, ONE_ROOM, Range, assess_one_room};

/// Months of July-like heating in a winter (assumed, and on the high side).
pub const WINTER_MONTHS: f64 = 4.0;

#[derive(Clone, Debug, PartialEq)]
pub struct RoomOption {
    /// Everything to do, safety first, in the order to do it.
    pub measures: Vec<Measure>,
    /// Mean air of the room while the heating is on, °C.
    pub heating_c: Range,
    /// Coldest hour of the reference night, °C.
    pub coldest_c: Range,
    /// To buy and install, for one room.
    pub upfront_clp: Range,
    pub monthly_clp: Option<Range>,
    /// `upfront_clp` plus [`WINTER_MONTHS`] of running it.
    pub winter_clp: Option<Range>,
    /// Mould in the coldest room, the unheated ones included.
    pub mould_risk: MouldRisk,
    /// The central estimate keeps at least [`MIN_HEALTHY_C`] while heating.
    pub healthy: bool,
}

#[derive(Clone, Debug, PartialEq)]
pub struct RoomPlan {
    /// What to do and watch for, each with its official page.
    pub steps: Vec<Step>,
    /// What has to go before heating the room, whatever else is chosen.
    pub first: Vec<Measure>,
    /// Healthy ones first, then by the cost of a winter.
    pub options: Vec<RoomOption>,
    /// The same room with no heating at all, curtains closed: °C by night.
    pub unheated_c: Range,
}

/// The fires that must go before anyone shuts themselves in a room.
fn obligatory(spec: &HouseSpec, flames: Flames) -> Vec<Measure> {
    let burns = |a: Answer| a != Answer::No;
    let mut first = Vec::new();
    if burns(flames.brazier) {
        first.push(Measure::RemoveBrazier);
    }
    if burns(flames.other_stove) || spec.other_indoor_flame {
        first.push(Measure::RemoveSecondStove);
    }
    first
}

/// The room alone, for pricing works on it.
fn room_of(spec: &HouseSpec) -> HouseSpec {
    let mut room = spec.clone();
    room.floor_area_m2 *= ONE_ROOM;
    room.storeys = 1;
    room.width_m *= ONE_ROOM.sqrt();
    room.window_area_m2 = room.window_area_m2.map(|w| w * ONE_ROOM);
    room
}

fn add(a: Range, b: Range) -> Range {
    Range {
        lo: a.lo + b.lo,
        mid: a.mid + b.mid,
        hi: a.hi + b.hi,
    }
}

/// Runs one set of extras, adding whatever the life rule asks for.
fn with(
    climate: &Climate,
    spec: &HouseSpec,
    flames: Flames,
    mut plan: Vec<Measure>,
    price: &dyn Fn(Fuel) -> Option<f64>,
) -> (Vec<Measure>, Assessment) {
    loop {
        let out = assess_one_room(climate, spec, flames, &plan, price);
        let missing = out.blocked.iter().find_map(|&(_, r)| match r {
            Reason::WaterHeater => Some(Measure::WaterHeaterOutside),
            Reason::NoVentilation => Some(Measure::Ventilation),
            Reason::NoCoAlarm => Some(Measure::CoAlarm),
            _ => None,
        });
        match missing {
            Some(m) if !plan.contains(&m) => plan.push(m),
            _ => return (out.applied.clone(), out),
        }
    }
}

/// The plan for one warm room.
///
/// # Panics
/// As [`assess_one_room`].
pub fn warm_one_room(
    climate: &Climate,
    spec: &HouseSpec,
    flames: Flames,
    price: &dyn Fn(Fuel) -> Option<f64>,
) -> RoomPlan {
    use Measure::{
        CeilingInsulation, Draughtproofing, ElectricHeater, FluedHeater, HeatPump, NightCurtains,
    };
    let first = obligatory(spec, flames);
    let room = room_of(spec);
    // A heater that vents into the room has to be replaced by one that does not.
    let heaters: &[Option<Measure>] = if spec.heater.vents_indoors() || spec.open_stove {
        &[Some(ElectricHeater), Some(FluedHeater), Some(HeatPump)]
    } else {
        &[None, Some(HeatPump)]
    };
    let extras: [&[Measure]; 5] = [
        &[],
        &[NightCurtains],
        &[NightCurtains, Draughtproofing],
        &[NightCurtains, CeilingInsulation],
        &[NightCurtains, Draughtproofing, CeilingInsulation],
    ];
    let mut options: Vec<RoomOption> = heaters
        .iter()
        .flat_map(|heater| extras.iter().map(move |extra| (heater, extra)))
        .map(|(heater, extra)| {
            let mut wanted: Vec<Measure> = first
                .iter()
                .chain(heater.iter())
                .chain(*extra)
                .copied()
                .collect();
            // Where something burns in the home of a sleeper, an alarm, asked
            // for by the rule or not.
            let burns = match heater {
                Some(m) => *m == FluedHeater,
                None => spec.heater.fuel.is_combustion(),
            };
            if burns && flames.co_alarm != Answer::Yes {
                wanted.push(Measure::CoAlarm);
            }
            let (measures, out) = with(climate, spec, flames, wanted, price);
            let upfront = measures
                .iter()
                .filter_map(|m| measure_cost(m.id(), &room))
                .fold(
                    Range {
                        lo: 0.0,
                        mid: 0.0,
                        hi: 0.0,
                    },
                    |sum, c| {
                        add(
                            sum,
                            Range {
                                lo: c.lo,
                                mid: c.mid,
                                hi: c.hi,
                            },
                        )
                    },
                );
            let winter = out.monthly_clp.map(|m| {
                add(
                    upfront,
                    Range {
                        lo: WINTER_MONTHS * m.lo,
                        mid: WINTER_MONTHS * m.mid,
                        hi: WINTER_MONTHS * m.hi,
                    },
                )
            });
            RoomOption {
                measures,
                heating_c: out.comfort.heating_c,
                coldest_c: out.indoor_coldest_c,
                upfront_clp: upfront,
                monthly_clp: out.monthly_clp,
                winter_clp: winter,
                mould_risk: out.humidity.mould_risk,
                healthy: out.comfort.heating_c.mid >= MIN_HEALTHY_C,
            }
        })
        .collect();
    options.sort_by(|a, b| {
        let cost = |o: &RoomOption| o.winter_clp.map_or(f64::INFINITY, |r| r.mid);
        b.healthy.cmp(&a.healthy).then(cost(a).total_cmp(&cost(b)))
    });
    let mut cold = spec.clone();
    cold.heater.max_w = 0.0;
    let mut wanted = first.clone();
    wanted.push(NightCurtains);
    let unheated_c = assess_one_room(climate, &cold, flames, &wanted, price).indoor_c;
    RoomPlan {
        steps: room_steps(spec.heater.fuel, spec.heater.vents_indoors(), flames),
        first,
        options,
        unheated_c,
    }
}
