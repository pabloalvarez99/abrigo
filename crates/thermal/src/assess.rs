//! A house, a winter and a list of measures: what changes.
//!
//! Every figure marked "assumed" below is ours, not a measurement. Results are
//! ranges: three runs spanning airtightness, insulation quality and how warm
//! the household keeps the house.

use crate::VALIDATED;
use crate::model::{Building, Element, Layer, Leakage, Mixing, Outside, Surface, Zone};
use crate::moisture;
use crate::optics::{Glazing, Pane};
use crate::safety::{
    self, Answer, Combustion, Flames, MIN_HEALTHY_C, Measure, Reason, Review, Todays, Warning,
};
use crate::scalar::Scalar;
use crate::sim::{
    AIR_HEAT_CAPACITY, Hour, HourResult, Incident, Options, Tune, ZoneHour, simulate,
};
use abrigo_catalog::{Climate, Fuel, Heater, HouseSpec, Material, materials};
use abrigo_solar::{Irradiance, Plane, Sun, Utc, perez, sun_position};
use std::f64::consts::PI;

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Range {
    pub lo: f64,
    pub mid: f64,
    pub hi: f64,
}

impl Range {
    fn of(values: [f64; 3]) -> Self {
        Self {
            lo: values[0].min(values[1]).min(values[2]),
            mid: values[1],
            hi: values[0].max(values[1]).max(values[2]),
        }
    }
}

/// How long the household keeps the heating on (assumed): nobody knows, and it
/// is what still moves the bill when the heater runs flat out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Habit {
    /// 07-08 and 18-22.
    Short,
    /// 07-09 and 18-23.
    Usual,
    /// 07-09 and 17-24.
    Long,
    /// 07-23: a stove that is not let go out. Not part of the prior.
    AllDay,
}

impl Habit {
    fn windows(self) -> [(u32, u32); 2] {
        match self {
            Habit::Short => [(7, 8), (18, 22)],
            Habit::Usual => [(7, 9), (18, 23)],
            Habit::Long => [(7, 9), (17, 24)],
            Habit::AllDay => [(7, 23), (7, 23)],
        }
    }
}

/// One guess at what nobody knows about a house, as multipliers on the
/// description. Calibration narrows these from bills.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Variant {
    /// On air leakage.
    pub leakage: f64,
    /// On conduction through walls, ceiling, floor and windows.
    pub conduction: f64,
    /// Added to the thermostat, K.
    pub setpoint_offset: f64,
    pub habit: Habit,
    /// Share of the sun that reaches the windows.
    pub sun: f64,
    /// On the efficiency of today's heater, when its kind is not sure.
    pub efficiency: f64,
}

impl Variant {
    /// The same guesses once the household has said when it heats: what it
    /// knows replaces what was assumed and the range narrows
    /// (`examples/questions.rs` ranks the questions).
    pub fn heating_at(variants: [Variant; 3], habit: Habit) -> [Variant; 3] {
        variants.map(|v| Variant { habit, ..v })
    }

    /// Tight and well built, as described, leaky and badly built: what is
    /// assumed before any bill.
    pub fn prior(spec: &HouseSpec) -> [Variant; 3] {
        let at = |ach50: f64, conduction, setpoint_offset, habit, sun| Variant {
            leakage: ach50 / spec.ach50,
            conduction,
            setpoint_offset,
            habit,
            sun,
            efficiency: 1.0,
        };
        // A flat between others lives on the sun through its one facade, and in
        // a dense block something often stands in front. The costly end assumes
        // half of it is lost; the factor is ours, not measured.
        let shaded = if !spec.roof_exposed && !spec.floor_exposed {
            FLAT_SHADE
        } else {
            1.0
        };
        [
            at(spec.ach50_range.0, 0.87, -1.0, Habit::Short, 1.0),
            at(spec.ach50, 1.0, 0.0, Habit::Usual, 1.0),
            at(spec.ach50_range.1, 1.25, 1.0, Habit::Long, shaded),
        ]
    }

    fn tune(self) -> Tune<f64> {
        Tune {
            leakage: self.leakage,
            conduction: [self.conduction; 4],
            setpoint: self.setpoint_offset,
        }
    }
}

/// Mean heat escaping the house on the reference night, W.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Loss {
    pub roof: Range,
    /// Doors included.
    pub walls: Range,
    pub windows: Range,
    pub floor: Range,
    pub air: Range,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, PartialOrd, Ord)]
pub enum MouldRisk {
    Low,
    Medium,
    High,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Humidity {
    pub mould_risk: MouldRisk,
    /// Indoor relative humidity on July nights, %.
    pub indoor_rh: Range,
}

/// Whether the heating gets the heated rooms to the thermostat.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Reach {
    Yes,
    Sometimes,
    /// Say it: with this heater the house does not get there.
    No,
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Comfort {
    /// What the central estimate's thermostat asks for, °C.
    pub setpoint_c: f64,
    /// Mean air of the heated rooms while the heating is on in July, °C.
    pub heating_c: Range,
    pub reaches: Reach,
}

/// What to tell this household first.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Benefit {
    /// The house is too cold: degrees gained, then money.
    Warmth,
    Money,
}

#[derive(Clone, Debug, PartialEq)]
pub struct Assessment {
    /// Lowest outdoor temperature of the reference night, °C.
    pub outdoor_c: f64,
    /// Mean indoor air temperature that night, °C.
    pub indoor_c: Range,
    /// The same for the house as it is.
    pub indoor_before_c: Range,
    /// The coldest hour of that night, with the measures and without, °C.
    pub indoor_coldest_c: Range,
    pub indoor_coldest_before_c: Range,
    pub comfort: Comfort,
    pub lead: Benefit,
    pub loss_w: Loss,
    /// Fuel or electricity bought for heating in July, kWh.
    pub monthly_kwh: Range,
    /// `None` when there is no price or the engine is not validated.
    pub monthly_clp: Option<Range>,
    /// Against the house as it is, at the same comfort.
    pub saving_clp: Option<Range>,
    /// Against the house as it is, spending the same money on heating. With the
    /// same fuel that is the same amount of it; with another, whatever today's
    /// spend buys of the new one. Zero when the fuel changes and either price
    /// is unknown.
    pub warmer_c: Range,
    pub humidity: Humidity,
    /// The house as it is, central estimate.
    pub humidity_before: Humidity,
    /// The measures that were applied, in the order to carry them out.
    pub applied: Vec<Measure>,
    pub blocked: Vec<(Measure, Reason)>,
    pub warnings: Vec<Warning>,
}

/// Chile's standard time, used for the household's clock.
const UTC_OFFSET_H: i64 = -4;
/// Thermostat of the central run, °C (assumed).
const SETPOINT: f64 = 19.0;
const FLAT_SHADE: f64 = 0.5;
/// Extra air changes per hour of the ventilation measure (assumed).
const VENTILATION_ACH: f64 = 0.2;
/// Leakage left if works are done with no thought for air: insulating closes
/// gaps too (assumed).
const UNVENTED_LEAKAGE: f64 = 0.85;
/// How much damper counts as damper: points of night humidity, and share of
/// July with a mouldy corner (assumed).
const DAMPER_RH: f64 = 2.0;
const DAMPER_MOULD: f64 = 0.03;
/// Indoor walls, furniture and contents per floor area, J/(K·m²) (assumed).
const CONTENTS: f64 = 40_000.0;
/// Air swapped between the heated and unheated rooms through the door between
/// them, m³/s each way (assumed: mostly closed).
const DOOR_FLOW: f64 = 0.03;
/// The unheated rooms, when the house is only partly heated.
const COLD: usize = 2;
/// Soil under the floor, m²K/W (assumed).
const SOIL_R: f64 = 1.5;
/// Added window resistance of closed curtains, m²K/W (assumed).
const CURTAIN_R: f64 = 0.1;
/// Body heat per occupant at home, W, and appliances per floor area, W/m².
const PERSON_W: f64 = 70.0;
const APPLIANCE_W_M2: f64 = 3.0;
/// Vapour from breathing, cooking, washing and drying, kg per person per hour
/// (assumed).
const PERSON_VAPOUR: f64 = 0.06;

const JULY: std::ops::Range<usize> = 181 * 24..212 * 24;
const MONTH_DAYS: [u8; 12] = [31, 28, 31, 30, 31, 30, 31, 31, 30, 31, 30, 31];
const JULY_FIRST_DAY: usize = 181;
const JULY_DAYS: usize = 31;
const WARMUP_DAYS: usize = 14;

fn date(day_of_year: usize) -> (u8, u8) {
    let mut left = day_of_year;
    for (month, &days) in MONTH_DAYS.iter().enumerate() {
        if left < usize::from(days) {
            return (month as u8 + 1, left as u8 + 1);
        }
        left -= usize::from(days);
    }
    (12, 31)
}

fn local_hour(row: usize) -> u32 {
    (row as i64 + UTC_OFFSET_H).rem_euclid(24) as u32
}

fn heating_on(habit: Habit, row: usize) -> bool {
    let h = local_hour(row);
    habit.windows().iter().any(|&(a, b)| h >= a && h < b)
}

/// The rows of the night that starts in the evening of `day`: 19:00 to 07:00.
fn night(day: usize) -> std::ops::Range<usize> {
    let start = (day * 24) as i64 + 19 - UTC_OFFSET_H;
    start as usize..start as usize + 12
}

/// A cold night, not the worst: the tenth percentile of July's minima.
fn reference_night(climate: &Climate) -> (usize, f64) {
    let mut nights: Vec<(usize, f64)> = (JULY_FIRST_DAY..JULY_FIRST_DAY + JULY_DAYS - 1)
        .map(|day| {
            let low = climate.hours[night(day)]
                .iter()
                .map(|h| h.temp_c)
                .fold(f64::INFINITY, f64::min);
            (day, low)
        })
        .collect();
    nights.sort_by(|a, b| a.1.total_cmp(&b.1).then(a.0.cmp(&b.0)));
    nights[nights.len() / 10]
}

fn layer(material: Material, thickness: f64) -> Layer {
    Layer {
        thickness,
        conductivity: material.conductivity,
        density: material.density,
        specific_heat: material.specific_heat,
    }
}

fn layers(spec: &[abrigo_catalog::Layer]) -> Vec<Layer> {
    spec.iter()
        .map(|l| layer(l.material, l.thickness_m))
        .collect()
}

/// Glass with the rated solar heat gain coefficient of the whole window.
fn glazing(u: f64, shgc: f64) -> Glazing {
    let mut glass = Glazing {
        pane: Pane {
            extinction: 19.6,
            thickness: 0.004,
        },
        double: u < 4.0,
        scale: 1.0,
    };
    let normal = glass.split(1.0);
    // Share of each pane's absorbed heat that ends up indoors.
    let (outer, inner) = if glass.double {
        (u / 21.0, 1.0 - u / 8.29)
    } else {
        (u / 21.0, 0.0)
    };
    let rated = normal.transmitted + normal.absorbed_outer * outer + normal.absorbed_inner * inner;
    glass.scale = shgc / rated;
    glass
}

/// The house as the solver sees it: the heated rooms (zone 0), a ventilated
/// attic (zone 1) between ceiling and roof and, if the household heats only
/// part of the floor, the other rooms (zone 2) behind a partition.
fn building(
    spec: &HouseSpec,
    plan: &[Measure],
    leakage_factor: f64,
    climate: &Climate,
) -> Building {
    let has = |m| plan.contains(&m);
    let storeys = f64::from(spec.storeys.max(1));
    let volume = spec.floor_area_m2 * spec.ceiling_height_m;
    // What roof and ground floor each cover.
    let area = spec.floor_area_m2 / storeys;
    let depth = area / spec.width_m;
    let height = spec.ceiling_height_m * storeys;

    let walls_of = |side: usize| {
        let mut walls = layers(spec.side_walls[side].as_ref().unwrap_or(&spec.walls));
        if has(Measure::WallInsulation) {
            walls.insert(0, layer(materials::EPS, 0.05));
        }
        walls
    };
    let mut ceiling = layers(&spec.ceiling);
    if has(Measure::CeilingInsulation) {
        ceiling.insert(0, layer(materials::MINERAL_WOOL, 0.12));
    }
    let mut floor = vec![Layer::resistance(SOIL_R)];
    if has(Measure::FloorInsulation) {
        floor.push(layer(materials::EPS, 0.05));
    }
    floor.extend(layers(&spec.floor));

    let (mut u, mut shgc) = (spec.glazing.u, spec.glazing.shgc);
    if has(Measure::DoubleGlazing) && u > 2.8 {
        (u, shgc) = (2.8, shgc.min(0.7));
    }
    if has(Measure::NightCurtains) {
        u = 1.0 / (1.0 / u + CURTAIN_R);
    }

    let mut surfaces = Vec::new();
    let sides = [spec.width_m, depth, spec.width_m, depth];
    for (side, length) in sides.into_iter().enumerate() {
        let azimuth = (spec.front_azimuth_deg + 90.0 * side as f64).to_radians();
        let gross = length * height;
        let door = if side == 0 { spec.door_area_m2 } else { 0.0 };
        let window = spec.window_area_m2[side].min(gross - door);
        let mut wall = Surface::opaque(
            Element::Wall,
            (gross - window - door).max(0.1),
            walls_of(side),
        );
        wall.azimuth = azimuth;
        let shared = spec.shared_sides[side];
        if shared {
            // The neighbour is as warm as this home: nothing crosses.
            wall.outside = Outside::Adiabatic;
        }
        surfaces.push(wall);
        if window > 0.0 && !shared {
            let mut s = Surface::window(window, u, glazing(u, shgc));
            s.azimuth = azimuth;
            surfaces.push(s);
        }
        if door > 0.0 {
            let mut s = Surface::opaque(Element::Door, door, vec![layer(materials::TIMBER, 0.04)]);
            s.azimuth = azimuth;
            surfaces.push(s);
        }
    }

    let mut upper = Surface::opaque(Element::Roof, area, ceiling);
    upper.outside = if spec.roof_exposed {
        Outside::Zone(1)
    } else {
        Outside::Adiabatic
    };
    surfaces.push(upper);
    let mut roof = Surface::opaque(Element::Interior, area, layers(&spec.roof));
    roof.zone = 1;
    roof.tilt = 0.0;
    surfaces.push(roof);
    let mut ground = Surface::opaque(Element::Floor, area, floor);
    let mean = climate.hours.iter().map(|h| h.temp_c).sum::<f64>() / climate.hours.len() as f64;
    ground.outside = if spec.floor_exposed {
        Outside::Fixed(mean)
    } else {
        Outside::Adiabatic
    };
    ground.tilt = PI;
    surfaces.push(ground);

    let leakage = match Leakage::from_ach50(spec.ach50, volume) {
        Leakage::Ela { ela_cm2, cs, cw } => Leakage::Ela {
            ela_cm2: ela_cm2 * leakage_factor,
            cs,
            cw,
        },
        other => other,
    };
    let rooms = |share: f64| Zone {
        volume: volume * share,
        furniture: CONTENTS * area * share,
        leakage: match leakage {
            Leakage::Ela { ela_cm2, cs, cw } => Leakage::Ela {
                ela_cm2: ela_cm2 * share,
                cs,
                cw,
            },
            other => other,
        },
        buffer: false,
    };
    let attic = Zone {
        volume: 0.6 * area,
        furniture: 0.0,
        leakage: Leakage::Constant(3.0),
        buffer: true,
    };
    let heated = spec.heated_fraction.clamp(0.1, 1.0);
    let mut zones = vec![rooms(heated), attic];
    let mut mixing = Vec::new();
    if heated < 0.999 {
        zones.push(rooms(1.0 - heated));
        // Each room keeps its share of every face of the house.
        let mut others = Vec::new();
        for s in surfaces.iter_mut().filter(|s| s.zone == 0) {
            let mut other = s.clone();
            other.zone = COLD;
            other.area *= 1.0 - heated;
            s.area *= heated;
            others.push(other);
        }
        surfaces.append(&mut others);
        let mut partition = Surface::opaque(
            Element::Interior,
            depth * height,
            vec![
                layer(materials::GYPSUM_BOARD, 0.0125),
                layer(materials::AIR_GAP, 0.07),
                layer(materials::GYPSUM_BOARD, 0.0125),
            ],
        );
        partition.outside = Outside::Zone(COLD);
        surfaces.push(partition);
        mixing.push(Mixing {
            zones: (0, COLD),
            flow: DOOR_FLOW,
        });
    }
    Building {
        zones,
        surfaces,
        elevation: climate.site.elevation_m,
        mixing,
    }
}

fn heater_after(heater: Heater, plan: &[Measure]) -> Heater {
    let mut h = heater;
    for m in plan {
        h = match m {
            Measure::ElectricHeater => Heater {
                fuel: Fuel::Electricity,
                flued: false,
                efficiency: 1.0,
                max_w: heater.max_w,
            },
            // Seasonal performance of an air-to-air unit in a mild winter (assumed).
            Measure::HeatPump => Heater {
                fuel: Fuel::Electricity,
                flued: false,
                efficiency: 3.0,
                max_w: heater.max_w.max(3000.0),
            },
            Measure::FluedHeater => Heater {
                fuel: Fuel::Lpg,
                flued: true,
                efficiency: 0.85,
                max_w: heater.max_w,
            },
            _ => h,
        };
    }
    h
}

fn combustion(h: &Heater) -> Combustion {
    if !h.fuel.is_combustion() {
        Combustion::None
    } else if h.flued {
        Combustion::Flued
    } else {
        Combustion::Indoors
    }
}

fn radiant_share(fuel: Fuel) -> f64 {
    match fuel {
        Fuel::Electricity => 0.2,
        Fuel::Lpg | Fuel::Kerosene => 0.35,
        Fuel::Firewood | Fuel::Pellet | Fuel::Charcoal => 0.45,
    }
}

/// The stretch of the typical year a run covers, including its warm-up.
#[derive(Clone, Copy)]
struct Span {
    first: usize,
    hours: usize,
}

impl Span {
    fn days(first_day: usize, days: usize) -> Self {
        Self {
            first: (first_day + 365 - WARMUP_DAYS) % 365 * 24,
            hours: (WARMUP_DAYS + days) * 24,
        }
    }

    /// Row of the climate file for simulation hour `i`.
    fn row(self, i: usize) -> usize {
        (self.first + i) % 8760
    }
}

fn july() -> Span {
    Span::days(JULY_FIRST_DAY, JULY_DAYS)
}

fn sun_at(climate: &Climate, row: usize) -> Sun {
    let (month, day) = date(row / 24);
    sun_position(
        climate.site,
        Utc {
            year: 2025,
            month,
            day,
            hour: (row % 24) as f64,
        },
    )
}

#[derive(Clone, Copy)]
enum Heating<'a> {
    Thermostat(f64),
    /// Heat given to the room in every hour, W, with no thermostat.
    Fixed(&'a [f64]),
}

/// How the household lives in the house during a run.
#[derive(Clone, Copy)]
struct Use<'a> {
    heater: Heater,
    heating: Heating<'a>,
    occupants: f64,
    ventilation: f64,
    habit: Habit,
    summer: Summering,
    /// All storeys, m².
    floor_area: f64,
}

/// Summer habits: the share of the sun still getting through the windows, and
/// the air changes through windows opened at night.
#[derive(Clone, Copy, Debug)]
pub(crate) struct Summering {
    pub(crate) sun_pass: f64,
    pub(crate) window_ach: f64,
    /// Share of the sun the roof takes in, if it was painted.
    pub roof_absorptance: Option<f64>,
}

impl Summering {
    /// No summer habits, `sun_pass` of the sun getting in.
    fn sun(sun_pass: f64) -> Self {
        Self {
            sun_pass,
            ..Self::default()
        }
    }
}

impl Default for Summering {
    fn default() -> Self {
        Self {
            sun_pass: 1.0,
            roof_absorptance: None,
            window_ach: 0.0,
        }
    }
}

/// Nobody cools a room below this by opening a window.
const WINDOW_ABOVE_C: f64 = 22.0;

/// The roof outside, painted if `absorptance` says so.
fn painted(mut b: Building, absorptance: Option<f64>) -> Building {
    if let Some(a) = absorptance {
        // The only outside face of the attic.
        for s in &mut b.surfaces {
            if s.zone == 1 && s.outside == Outside::Air {
                s.absorptance_out = a;
            }
        }
    }
    b
}

/// Air temperature of the lived-in room through December, January and
/// February with the heating off.
pub(crate) fn free_summer(
    climate: &Climate,
    spec: &HouseSpec,
    variant: Variant,
    habits: Summering,
) -> Vec<f64> {
    assert_eq!(climate.hours.len(), 8760);
    let b = painted(building(spec, &[], 1.0, climate), habits.roof_absorptance);
    let tune = Tune {
        leakage: variant.leakage,
        conduction: [variant.conduction; 4],
        setpoint: 0.0,
    };
    // 1 December to 28 February, across the new year.
    let span = Span::days(334, 90);
    let none = vec![0.0; span.hours];
    let live = Use {
        heater: spec.heater,
        heating: Heating::Fixed(&none),
        occupants: spec.occupants,
        floor_area: spec.floor_area_m2,
        ventilation: 0.0,
        habit: variant.habit,
        summer: habits,
    };
    let out = run(&b, climate, span, &suns(climate, span), live, &tune);
    out[WARMUP_DAYS * 24..].iter().map(|h| h.air_c[0]).collect()
}

/// July's heat for a house as described with `summer` left as it was: shade up,
/// roof painted.
pub(crate) fn july_heating_left(climate: &Climate, spec: &HouseSpec, summer: Summering) -> f64 {
    let b = painted(building(spec, &[], 1.0, climate), summer.roof_absorptance);
    // A heater with room to spare: one already flat out would hide the cost.
    let heater = Heater {
        max_w: 1e5,
        ..spec.heater
    };
    let live = Use {
        heater,
        heating: Heating::Thermostat(SETPOINT),
        occupants: spec.occupants,
        floor_area: spec.floor_area_m2,
        ventilation: 0.0,
        habit: Habit::Usual,
        summer: Summering {
            window_ach: 0.0,
            ..summer
        },
    };
    let span = july();
    let out = run(
        &b,
        climate,
        span,
        &suns(climate, span),
        live,
        &Tune::<f64>::default(),
    );
    out[WARMUP_DAYS * 24..].iter().map(|h| h.heating_w).sum()
}

fn suns(climate: &Climate, span: Span) -> Vec<Sun> {
    (0..span.hours)
        .map(|i| sun_at(climate, span.row(i)))
        .collect()
}

fn run<S: Scalar>(
    b: &Building,
    climate: &Climate,
    span: Span,
    suns: &[Sun],
    live: Use,
    tune: &Tune<S>,
) -> Vec<HourResult<S>> {
    let planes: Vec<Plane> = b
        .surfaces
        .iter()
        .map(|s| Plane {
            tilt: s.tilt,
            azimuth: s.azimuth,
        })
        .collect();
    let heated_share = b.zones[0].volume
        / b.zones
            .iter()
            .filter(|z| !z.buffer)
            .map(|z| z.volume)
            .sum::<f64>();
    let options = Options {
        substeps: 2,
        warmup_days: 0,
        ..Options::default()
    };
    simulate(b, tune, options, span.hours, |i, hour: &mut Hour| {
        let r = span.row(i);
        let w = climate.hours[r];
        hour.outdoor_c = w.temp_c;
        hour.wind_ms = w.wind_ms;
        hour.sky_ir = w.sky_ir;
        let light = Irradiance {
            ghi: w.ghi,
            dni: w.dni,
            dhi: w.dhi,
        };
        for ((slot, plane), surface) in hour.incident.iter_mut().zip(&planes).zip(&b.surfaces) {
            let on = perez(suns[i], light, *plane, 0.2);
            let pass = if surface.element == Element::Window {
                live.summer.sun_pass
            } else {
                1.0
            };
            *slot = Incident {
                beam: on.beam * pass,
                diffuse: (on.sky_diffuse + on.ground) * pass,
                cos_incidence: on.cos_incidence,
            };
        }
        let h = local_hour(r);
        let at_home = if (8..18).contains(&h) { 0.4 } else { 1.0 };
        let appliances = APPLIANCE_W_M2 * live.floor_area;
        // People gather where it is warm.
        let gains = live.occupants * at_home * PERSON_W + appliances * heated_share;
        let mut room = ZoneHour {
            convective_w: 0.5 * gains,
            radiant_w: 0.5 * gains,
            heat_radiant_fraction: radiant_share(live.heater.fuel),
            ventilation_ach: live.ventilation,
            window_above_c: WINDOW_ABOVE_C,
            window_ach: if (8..21).contains(&h) {
                0.0
            } else {
                live.summer.window_ach
            },
            ..ZoneHour::default()
        };
        let windows = (room.window_ach, room.window_above_c);
        match live.heating {
            Heating::Thermostat(set) => {
                room.heat_setpoint = heating_on(live.habit, r).then_some(set);
                room.heat_max_w = live.heater.max_w;
            }
            Heating::Fixed(watts) => room.heat_fixed_w = watts[i],
        }
        hour.zones[0] = room;
        hour.zones[1] = ZoneHour::default();
        if let Some(cold) = hour.zones.get_mut(COLD) {
            let rest = appliances * (1.0 - heated_share);
            *cold = ZoneHour {
                convective_w: 0.5 * rest,
                radiant_w: 0.5 * rest,
                ventilation_ach: live.ventilation,
                window_ach: windows.0,
                window_above_c: windows.1,
                ..ZoneHour::default()
            };
        }
    })
}

/// Fuel or electricity bought for heating in one month (1-12) of the typical
/// year, kWh, for the house as described and adjusted by `tune`. Generic over
/// the number type so calibration gets exact derivatives.
///
/// # Panics
/// If the climate does not hold a full year or `month` is not 1-12.
pub fn monthly_heating_kwh<S: Scalar>(
    climate: &Climate,
    spec: &HouseSpec,
    tune: &Tune<S>,
    month: u8,
) -> S {
    monthly_heating_kwh_with(climate, spec, tune, Habit::Usual, month)
}

/// [`monthly_heating_kwh`] with the hours the heating is on.
///
/// # Panics
/// As [`monthly_heating_kwh`].
pub fn monthly_heating_kwh_with<S: Scalar>(
    climate: &Climate,
    spec: &HouseSpec,
    tune: &Tune<S>,
    habit: Habit,
    month: u8,
) -> S {
    assert_eq!(climate.hours.len(), 8760);
    let index = usize::from(month - 1);
    let first: usize = MONTH_DAYS[..index].iter().map(|&d| usize::from(d)).sum();
    let days = usize::from(MONTH_DAYS[index]);
    let b = building(spec, &[], 1.0, climate);
    let live = Use {
        heater: spec.heater,
        heating: Heating::Thermostat(SETPOINT),
        occupants: spec.occupants,
        floor_area: spec.floor_area_m2,
        ventilation: 0.0,
        habit,
        summer: Summering::default(),
    };
    let span = Span::days(first, days);
    let out = run(&b, climate, span, &suns(climate, span), live, tune);
    let heat = out[WARMUP_DAYS * 24..]
        .iter()
        .fold(S::zero(), |sum, h| sum + h.heating_w);
    heat / S::from_f64(spec.heater.efficiency * 1000.0)
}

/// July's figures from one run, and the reference night's.
struct Figures {
    kwh: f64,
    indoor_c: f64,
    coldest_c: f64,
    loss: [f64; 5],
    rh: f64,
    mouldy_share: f64,
    heating_c: f64,
    /// Share of heating hours that end short of the thermostat.
    short: f64,
}

fn figures(
    out: &[HourResult<f64>],
    climate: &Climate,
    b: &Building,
    heater: Heater,
    occupants: f64,
    day: usize,
    // The heating hours and the temperature they aim at.
    (habit, setpoint): (Habit, f64),
) -> Figures {
    let offset = july().first;
    let (mut heating_c, mut short, mut on) = (0.0, 0.0, 0.0);
    for r in JULY.filter(|&r| heating_on(habit, r)) {
        let air = out[r - offset].air_c[0];
        heating_c += air;
        short += f64::from(u8::from(air < setpoint - 0.5));
        on += 1.0;
    }
    let kwh = out[JULY.start - offset..JULY.end - offset]
        .iter()
        .map(|h| h.heating_w)
        .sum::<f64>()
        / heater.efficiency
        / 1000.0;

    let span = night(day);
    let nights = &out[span.start - offset..span.end - offset];
    let n = nights.len() as f64;
    let mean = |f: &dyn Fn(&HourResult<f64>) -> f64| nights.iter().map(f).sum::<f64>() / n;
    let loss = [
        mean(&|h| h.loss_w[1]),
        mean(&|h| h.loss_w[0] + h.loss_w[4]),
        mean(&|h| h.loss_w[3]),
        mean(&|h| h.loss_w[2]),
        mean(&|h| h.air_loss_w),
    ];
    let indoor_c = mean(&|h| h.air_c[0]);
    let coldest_c = nights
        .iter()
        .map(|h| h.air_c[0])
        .fold(f64::INFINITY, f64::min);

    // One body of damp air for the whole house, judged against its coldest
    // room. With every room heated that is simply the house.
    let cold = if b.zones.len() > COLD { COLD } else { 0 };
    let volume: f64 = b.zones.iter().filter(|z| !z.buffer).map(|z| z.volume).sum();
    let air_mass = volume * b.air_density();
    let outdoor_w = |r: usize| {
        let w = climate.hours[r];
        moisture::humidity_ratio(w.temp_c, w.rh_pct / 100.0, w.pressure_pa)
    };
    let mut w = outdoor_w(offset);
    let (mut rh, mut rh_hours, mut mouldy) = (0.0, 0.0, 0.0);
    for (i, hour) in out.iter().enumerate() {
        let r = july().row(i);
        let weather = climate.hours[r];
        let mut release = occupants * PERSON_VAPOUR;
        if heater.fuel.is_combustion() && !heater.flued {
            release += hour.heating_w / heater.efficiency / 1000.0 * heater.fuel.water_kg_per_kwh();
        }
        w = moisture::step(
            w,
            outdoor_w(r),
            hour.air_flow_kg_s[0]
                + if cold == 0 {
                    0.0
                } else {
                    hour.air_flow_kg_s[cold]
                },
            release / 3600.0,
            air_mass,
            3600.0,
            (hour.glass_w_per_k[cold] > 0.0).then(|| moisture::ColdFace {
                saturation_w: moisture::humidity_ratio(
                    hour.glass_c[cold],
                    1.0,
                    weather.pressure_pa,
                ),
                // Every window of the house, at the temperature of the coldest.
                exchange_kg_s: (hour.glass_w_per_k[0]
                    + if cold == 0 {
                        0.0
                    } else {
                        hour.glass_w_per_k[cold]
                    })
                    / AIR_HEAT_CAPACITY,
            }),
        );
        // Vapour beyond saturation condenses on the walls and windows.
        w = w.min(moisture::humidity_ratio(
            hour.air_c[cold],
            1.0,
            weather.pressure_pa,
        ));
        if JULY.contains(&r) {
            let corner =
                moisture::corner_humidity(w, hour.air_c[cold], weather.temp_c, weather.pressure_pa);
            if corner > 0.8 {
                mouldy += 1.0;
            }
            let h = local_hour(r);
            if !(7..19).contains(&h) {
                rh += moisture::relative_humidity(w, hour.air_c[0], weather.pressure_pa);
                rh_hours += 1.0;
            }
        }
    }
    Figures {
        kwh,
        indoor_c,
        coldest_c,
        loss,
        heating_c: heating_c / on,
        short: short / on,
        rh: 100.0 * rh / rh_hours,
        mouldy_share: mouldy / JULY.len() as f64,
    }
}

/// Fuel or electricity bought for heating in the whole typical year, kWh, for
/// the house as it is. The unit of work when simulating many houses.
///
/// # Panics
/// If the climate does not hold a full year.
pub fn annual_heating_kwh(climate: &Climate, spec: &HouseSpec) -> f64 {
    assert_eq!(climate.hours.len(), 8760);
    let b = building(spec, &[], 1.0, climate);
    let live = Use {
        heater: spec.heater,
        heating: Heating::Thermostat(SETPOINT),
        occupants: spec.occupants,
        floor_area: spec.floor_area_m2,
        ventilation: 0.0,
        habit: Habit::Usual,
        summer: Summering::default(),
    };
    let span = Span::days(0, 365);
    let out = run::<f64>(
        &b,
        climate,
        span,
        &suns(climate, span),
        live,
        &Tune::<f64>::default(),
    );
    out[WARMUP_DAYS * 24..]
        .iter()
        .map(|h| h.heating_w)
        .sum::<f64>()
        / spec.heater.efficiency
        / 1000.0
}

/// What the measures would do to this house in this climate, knowing nothing
/// beyond its description.
///
/// `price` gives CLP per kWh of each fuel, where known.
///
/// # Panics
/// If the climate does not hold a full year.
pub fn assess(
    climate: &Climate,
    spec: &HouseSpec,
    flames: Flames,
    measures: &[Measure],
    price: &dyn Fn(Fuel) -> Option<f64>,
) -> Assessment {
    assess_with(climate, spec, flames, measures, price, Variant::prior(spec))
}

/// Share of the floor that "one room" means (assumed: about 11 m² of the
/// reference house).
pub const ONE_ROOM: f64 = 0.2;

/// [`assess`] for a household that can keep only one room warm: that room is
/// [`ONE_ROOM`] of the floor behind a closed door, and works are done to it
/// alone.
///
/// # Panics
/// As [`assess`].
pub fn assess_one_room(
    climate: &Climate,
    spec: &HouseSpec,
    flames: Flames,
    measures: &[Measure],
    price: &dyn Fn(Fuel) -> Option<f64>,
) -> Assessment {
    let mut spec = spec.clone();
    spec.heated_fraction = ONE_ROOM;
    let variants = Variant::prior(&spec);
    assess_in(climate, &spec, flames, measures, price, variants, true)
}

/// [`assess`] with the three guesses about the house given, as calibration does
/// after reading the bills. The middle one is the central estimate.
///
/// # Panics
/// If the climate does not hold a full year.
pub fn assess_with(
    climate: &Climate,
    spec: &HouseSpec,
    flames: Flames,
    measures: &[Measure],
    price: &dyn Fn(Fuel) -> Option<f64>,
    variants: [Variant; 3],
) -> Assessment {
    assess_in(climate, spec, flames, measures, price, variants, false)
}

/// The house with the plan carried out, on all of it or on the warm room only.
fn improved(
    spec: &HouseSpec,
    plan: &[Measure],
    leakage_factor: f64,
    climate: &Climate,
    room_only: bool,
) -> Building {
    let mut after = building(spec, plan, leakage_factor, climate);
    if room_only && after.zones.len() > COLD {
        let before = building(spec, &[], 1.0, climate);
        after.surfaces.retain(|s| s.zone != COLD);
        after
            .surfaces
            .extend(before.surfaces.into_iter().filter(|s| s.zone == COLD));
        after.zones[COLD] = before.zones[COLD];
    }
    after
}

fn assess_in(
    climate: &Climate,
    spec: &HouseSpec,
    mut flames: Flames,
    measures: &[Measure],
    price: &dyn Fn(Fuel) -> Option<f64>,
    variants: [Variant; 3],
    room_only: bool,
) -> Assessment {
    assert_eq!(climate.hours.len(), 8760);
    if spec.other_indoor_flame {
        flames.other_stove = Answer::Yes;
    }
    // What this home has no face to apply to is not offered.
    let (measures, not_here): (Vec<Measure>, Vec<Measure>) =
        measures.iter().partition(|m| m.applies_to(spec));
    let measures = measures.as_slice();
    let (day, outdoor_c) = reference_night(climate);
    let before = building(spec, &[], 1.0, climate);
    let suns = suns(climate, july());

    let today = |variant: Variant| Heater {
        efficiency: spec.heater.efficiency * variant.efficiency,
        ..spec.heater
    };
    // An electric heater may sit beside a stove drawn before it was named.
    let open = spec.open_stove && (spec.heater.fuel == Fuel::Firewood || spec.doubtful_flue);

    // The house as it is, today's heater and habits.
    let base = variants.map(|variant| {
        let live = Use {
            heater: today(variant),
            heating: Heating::Thermostat(SETPOINT),
            occupants: spec.occupants,
            floor_area: spec.floor_area_m2,
            ventilation: 0.0,
            habit: variant.habit,
            summer: Summering::sun(variant.sun),
        };
        let out = run(&before, climate, july(), &suns, live, &variant.tune());
        let set = SETPOINT + variant.setpoint_offset;
        let figures = figures(
            &out,
            climate,
            &before,
            today(variant),
            spec.occupants,
            day,
            (variant.habit, set),
        );
        (out, figures)
    });

    // Units of the new fuel bought with what one unit of today's costs.
    let same_money = |fuel: Fuel| {
        if fuel == spec.heater.fuel {
            Some(1.0)
        } else {
            price(spec.heater.fuel)
                .zip(price(fuel))
                .map(|(old, new)| old / new)
        }
    };

    let changed_by = |reviewed: &Review| {
        let plan = reviewed.plan.measures();
        let replaced = heater_after(spec.heater, plan);
        debug_assert!(combustion(&replaced) == reviewed.plan.main_heater());
        let after = improved(
            spec,
            plan,
            reviewed.plan.leakage_factor(),
            climate,
            room_only,
        );
        let ventilation = if plan.contains(&Measure::Ventilation) {
            VENTILATION_ACH
        } else {
            0.0
        };
        let lowered = if plan.contains(&Measure::LowerThermostat) {
            1.0
        } else {
            0.0
        };
        [0, 1, 2].map(|i| {
            let variant = variants[i];
            let tune = variant.tune();
            let heater = if replaced == spec.heater {
                today(variant)
            } else {
                replaced
            };
            let new_use = Use {
                heater,
                heating: Heating::Thermostat(SETPOINT - lowered),
                occupants: spec.occupants,
                floor_area: spec.floor_area_m2,
                ventilation,
                habit: variant.habit,
                summer: Summering::sun(variant.sun),
            };
            let changed = run(&after, climate, july(), &suns, new_use, &tune);
            // Today's spend, through the new appliance.
            let ratio = same_money(heater.fuel);
            let spent: Vec<f64> = base[i]
                .0
                .iter()
                .map(|h| {
                    h.heating_w / today(variant).efficiency
                        * ratio.unwrap_or(0.0)
                        * heater.efficiency
                })
                .collect();
            let fixed_use = Use {
                heating: Heating::Fixed(&spent),
                ..new_use
            };
            let warmed = run(&after, climate, july(), &suns, fixed_use, &tune);
            let set = SETPOINT - lowered + variant.setpoint_offset;
            let of = |out: &[HourResult<f64>]| {
                figures(
                    out,
                    climate,
                    &after,
                    heater,
                    spec.occupants,
                    day,
                    (variant.habit, set),
                )
            };
            let warmed = if same_money(heater.fuel).is_some() {
                of(&warmed)
            } else {
                // Unknown prices: claim no warmth either way.
                Figures {
                    indoor_c: base[i].1.indoor_c,
                    ..of(&warmed)
                }
            };
            (of(&changed), warmed)
        })
    };

    // First as if the home were warm enough, then judged by what it would be.
    let main = combustion(&spec.heater);
    let todays = Todays {
        brazier: spec.heater.fuel == Fuel::Charcoal,
        unknown: spec.unknown_heater,
        open_stove: open,
        unnamed_stove: open && spec.unnamed_stove,
        doubtful_flue: spec.doubtful_flue,
    };
    let judge = |indoor_c| safety::judge(main, todays, flames, indoor_c, measures);
    let mut reviewed = judge(Some(MIN_HEALTHY_C));
    let mut after = changed_by(&reviewed);
    // The coldest hour of the night, not its average, in the least favourable case.
    let coldest = after
        .iter()
        .map(|r| r.0.coldest_c)
        .fold(f64::INFINITY, f64::min);
    let judged = judge(Some(coldest));
    if judged.plan.measures() != reviewed.plan.measures() {
        after = changed_by(&judged);
    }
    reviewed = judged;
    let plan = reviewed.plan.measures();
    let heater = heater_after(spec.heater, plan);
    let lowered = if plan.contains(&Measure::LowerThermostat) {
        1.0
    } else {
        0.0
    };

    let results: [(&Figures, &Figures, &Figures); 3] =
        [0, 1, 2].map(|i| (&base[i].1, &after[i].0, &after[i].1));

    let range = |f: &dyn Fn(&(&Figures, &Figures, &Figures)) -> f64| {
        Range::of([f(&results[0]), f(&results[1]), f(&results[2])])
    };
    let now = price(heater.fuel).filter(|_| VALIDATED);
    let was = price(spec.heater.fuel).filter(|_| VALIDATED);
    let humidity_of = |f: &dyn Fn(usize) -> (f64, f64)| {
        let rh = Range::of([f(0).0, f(1).0, f(2).0]);
        let mouldy = f(1).1;
        Humidity {
            mould_risk: if mouldy < 0.1 {
                MouldRisk::Low
            } else if mouldy < 0.35 {
                MouldRisk::Medium
            } else {
                MouldRisk::High
            },
            indoor_rh: rh,
        }
    };
    let damper = |now: &Figures, then: &Figures| {
        then.rh > now.rh + DAMPER_RH || then.mouldy_share > now.mouldy_share + DAMPER_MOULD
    };
    let indoor_before_c = range(&|r| r.0.indoor_c);
    let short = range(&|r| r.1.short);
    let mut warnings = reviewed.plan.warnings();
    // A brazier that is the main heater is a brazier in the house too, whatever
    // was answered about another one.
    let kept = !plan.iter().any(|m| m.replaces_heater_with().is_some());
    if spec.heater.fuel == Fuel::Charcoal && kept && !warnings.contains(&Warning::Brazier) {
        warnings.push(Warning::Brazier);
    }
    if indoor_before_c.mid < MIN_HEALTHY_C {
        warnings.push(Warning::ColdHome);
    }
    if damper(results[1].0, results[1].1) {
        warnings.push(Warning::MoreDamp);
    }
    if plan.contains(&Measure::NightCurtains) {
        warnings.push(Warning::CurtainsDamp);
    }
    // What would happen if the works asked for were done without the vents,
    // refused here or not.
    let works: Vec<Measure> = measures.iter().copied().filter(|m| m.may_seal()).collect();
    if !works.is_empty() && flames.vents != Answer::Yes {
        let leakage = works
            .iter()
            .map(|m| m.leakage_factor())
            .product::<f64>()
            .min(UNVENTED_LEAKAGE);
        let house = building(spec, &works, leakage, climate);
        let variant = variants[1];
        let live = Use {
            heater: today(variant),
            heating: Heating::Thermostat(SETPOINT),
            occupants: spec.occupants,
            floor_area: spec.floor_area_m2,
            ventilation: 0.0,
            habit: variant.habit,
            summer: Summering::sun(variant.sun),
        };
        let out = run(&house, climate, july(), &suns, live, &variant.tune());
        let then = figures(
            &out,
            climate,
            &house,
            today(variant),
            spec.occupants,
            day,
            (variant.habit, SETPOINT + variant.setpoint_offset),
        );
        if damper(results[1].0, &then) {
            warnings.push(Warning::DampIfUnvented);
        }
    }

    Assessment {
        outdoor_c,
        indoor_c: range(&|r| r.1.indoor_c),
        indoor_before_c,
        indoor_coldest_c: range(&|r| r.1.coldest_c),
        indoor_coldest_before_c: range(&|r| r.0.coldest_c),
        comfort: Comfort {
            setpoint_c: SETPOINT - lowered,
            heating_c: range(&|r| r.1.heating_c),
            reaches: if short.lo > 0.5 {
                Reach::No
            } else if short.hi < 0.1 {
                Reach::Yes
            } else {
                Reach::Sometimes
            },
        },
        lead: if indoor_before_c.mid < MIN_HEALTHY_C {
            Benefit::Warmth
        } else {
            Benefit::Money
        },
        loss_w: Loss {
            roof: range(&|r| r.1.loss[0]),
            walls: range(&|r| r.1.loss[1]),
            windows: range(&|r| r.1.loss[2]),
            floor: range(&|r| r.1.loss[3]),
            air: range(&|r| r.1.loss[4]),
        },
        monthly_kwh: range(&|r| r.1.kwh),
        monthly_clp: now.map(|p| range(&|r| r.1.kwh * p)),
        saving_clp: now
            .zip(was)
            .map(|(p, q)| range(&|r| r.0.kwh * q - r.1.kwh * p)),
        warmer_c: range(&|r| r.2.indoor_c - r.0.indoor_c),
        humidity: humidity_of(&|i| (results[i].1.rh, results[i].1.mouldy_share)),
        humidity_before: humidity_of(&|i| (results[i].0.rh, results[i].0.mouldy_share)),
        applied: plan.to_vec(),
        blocked: reviewed
            .blocked
            .into_iter()
            .chain(not_here.into_iter().map(|m| (m, Reason::NotThisHouse)))
            .collect(),
        warnings,
    }
}
