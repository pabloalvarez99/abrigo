//! A house, a winter and a list of measures: what changes.
//!
//! Every figure marked "assumed" below is ours, not a measurement. Results are
//! ranges: three runs spanning airtightness, insulation quality and how warm
//! the household keeps the house.

use crate::VALIDATED;
use crate::model::{Building, Element, Layer, Leakage, Outside, Surface, Zone};
use crate::moisture;
use crate::optics::{Glazing, Pane};
use crate::safety::{Combustion, Measure, Reason, Warning, review};
use crate::sim::{Hour, HourResult, Incident, Options, Tune, ZoneHour, simulate};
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

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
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

#[derive(Clone, Debug, PartialEq)]
pub struct Assessment {
    /// Lowest outdoor temperature of the reference night, °C.
    pub outdoor_c: f64,
    /// Mean indoor air temperature that night, °C.
    pub indoor_c: Range,
    pub loss_w: Loss,
    /// Fuel or electricity bought for heating in July, kWh.
    pub monthly_kwh: Range,
    /// `None` when there is no price or the engine is not validated.
    pub monthly_clp: Option<Range>,
    /// Against the house as it is, at the same comfort.
    pub saving_clp: Option<Range>,
    /// Against the house as it is, burning the same fuel.
    pub warmer_c: Range,
    pub humidity: Humidity,
    /// The measures that were applied, in the order to carry them out.
    pub applied: Vec<Measure>,
    pub blocked: Vec<(Measure, Reason)>,
    pub warnings: Vec<Warning>,
}

/// Chile's standard time, used for the household's clock.
const UTC_OFFSET_H: i64 = -4;
/// Heating hours, local time (assumed: mornings and evenings).
const HEATING: [(u32, u32); 2] = [(7, 9), (18, 23)];
/// Thermostat of the central run, °C (assumed).
const SETPOINT: f64 = 19.0;
/// Extra air changes per hour of the ventilation measure (assumed).
const VENTILATION_ACH: f64 = 0.2;
/// Indoor walls, furniture and contents per floor area, J/(K·m²) (assumed).
const CONTENTS: f64 = 40_000.0;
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
/// June to August.
const WINTER_FIRST_DAY: usize = 151;
const WINTER_DAYS: usize = 92;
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

fn heating_on(row: usize) -> bool {
    let h = local_hour(row);
    HEATING.iter().any(|&(a, b)| h >= a && h < b)
}

/// The rows of the night that starts in the evening of `day`: 19:00 to 07:00.
fn night(day: usize) -> std::ops::Range<usize> {
    let start = (day * 24) as i64 + 19 - UTC_OFFSET_H;
    start as usize..start as usize + 12
}

/// A cold night, not the worst: the tenth percentile of June-August minima.
fn reference_night(climate: &Climate) -> (usize, f64) {
    let mut nights: Vec<(usize, f64)> = (WINTER_FIRST_DAY..WINTER_FIRST_DAY + WINTER_DAYS - 1)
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

/// The house as the solver sees it: the rooms (zone 0) and a ventilated attic
/// (zone 1) between ceiling and roof.
fn building(
    spec: &HouseSpec,
    plan: &[Measure],
    leakage_factor: f64,
    insulation_quality: f64,
    ach50: f64,
    climate: &Climate,
) -> Building {
    let has = |m| plan.contains(&m);
    let area = spec.floor_area_m2;
    let volume = area * spec.ceiling_height_m;
    let depth = area / spec.width_m;

    let mut walls = layers(&spec.walls);
    if has(Measure::WallInsulation) {
        walls.insert(0, layer(materials::EPS, 0.05));
    }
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
        let gross = length * spec.ceiling_height_m;
        let door = if side == 0 { spec.door_area_m2 } else { 0.0 };
        let window = spec.window_area_m2[side].min(gross - door);
        let mut wall = Surface::opaque(
            Element::Wall,
            (gross - window - door).max(0.1),
            walls.clone(),
        );
        wall.azimuth = azimuth;
        surfaces.push(wall);
        if window > 0.0 {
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
    upper.outside = Outside::Zone(1);
    surfaces.push(upper);
    let mut roof = Surface::opaque(Element::Interior, area, layers(&spec.roof));
    roof.zone = 1;
    roof.tilt = 0.0;
    surfaces.push(roof);
    let mut ground = Surface::opaque(Element::Floor, area, floor);
    let mean = climate.hours.iter().map(|h| h.temp_c).sum::<f64>() / climate.hours.len() as f64;
    ground.outside = Outside::Fixed(mean);
    ground.tilt = PI;
    surfaces.push(ground);

    // Better or worse built than described.
    for s in &mut surfaces {
        for l in &mut s.layers {
            l.conductivity /= insulation_quality;
        }
    }

    let leakage = match Leakage::from_ach50(ach50, volume) {
        Leakage::Ela { ela_cm2, cs, cw } => Leakage::Ela {
            ela_cm2: ela_cm2 * leakage_factor,
            cs,
            cw,
        },
        other => other,
    };
    Building {
        zones: vec![
            Zone {
                volume,
                furniture: CONTENTS * area,
                leakage,
                buffer: false,
            },
            Zone {
                volume: 0.6 * area,
                furniture: 0.0,
                leakage: Leakage::Constant(3.0),
                buffer: true,
            },
        ],
        surfaces,
        elevation: climate.site.elevation_m,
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

/// Water vapour released into the room per kWh of fuel, kg. Gas and kerosene
/// follow from their hydrogen content (C3-C4: 1.6 kg/kg at 12.8 kWh/kg;
/// kerosene 1.35 kg/kg at 12 kWh/kg); solids assume damp biomass.
fn vapour_per_kwh(fuel: Fuel) -> f64 {
    match fuel {
        Fuel::Lpg => 0.125,
        Fuel::Kerosene => 0.11,
        Fuel::Firewood | Fuel::Pellet => 0.12,
        Fuel::Charcoal => 0.05,
        Fuel::Electricity => 0.0,
    }
}

fn radiant_share(fuel: Fuel) -> f64 {
    match fuel {
        Fuel::Electricity => 0.2,
        Fuel::Lpg | Fuel::Kerosene => 0.35,
        Fuel::Firewood | Fuel::Pellet | Fuel::Charcoal => 0.45,
    }
}

/// Row of the climate file for simulation hour `i`.
fn row(i: usize) -> usize {
    (WINTER_FIRST_DAY - WARMUP_DAYS) * 24 + i
}

const RUN_HOURS: usize = (WARMUP_DAYS + WINTER_DAYS) * 24;

enum Heating<'a> {
    Thermostat(f64),
    /// Heat given to the room in every hour, W, with no thermostat.
    Fixed(&'a [f64]),
}

fn run(
    b: &Building,
    climate: &Climate,
    heater: Heater,
    heating: Heating,
    occupants: f64,
    ventilation: f64,
    suns: &[Sun],
) -> Vec<HourResult<f64>> {
    let planes: Vec<Plane> = b
        .surfaces
        .iter()
        .map(|s| Plane {
            tilt: s.tilt,
            azimuth: s.azimuth,
        })
        .collect();
    let floor_area = b
        .surfaces
        .iter()
        .find(|s| s.element == Element::Floor)
        .map_or(0.0, |s| s.area);
    let options = Options {
        substeps: 2,
        warmup_days: 0,
    };
    simulate(
        b,
        &Tune::default(),
        options,
        RUN_HOURS,
        |i, hour: &mut Hour| {
            let r = row(i);
            let w = climate.hours[r];
            hour.outdoor_c = w.temp_c;
            hour.wind_ms = w.wind_ms;
            hour.sky_ir = w.sky_ir;
            let light = Irradiance {
                ghi: w.ghi,
                dni: w.dni,
                dhi: w.dhi,
            };
            for (slot, plane) in hour.incident.iter_mut().zip(&planes) {
                let on = perez(suns[i], light, *plane, 0.2);
                *slot = Incident {
                    beam: on.beam,
                    diffuse: on.sky_diffuse + on.ground,
                    cos_incidence: on.cos_incidence,
                };
            }
            let h = local_hour(r);
            let at_home = if (8..18).contains(&h) { 0.4 } else { 1.0 };
            let gains = occupants * at_home * PERSON_W + APPLIANCE_W_M2 * floor_area;
            let mut room = ZoneHour {
                convective_w: 0.5 * gains,
                radiant_w: 0.5 * gains,
                heat_radiant_fraction: radiant_share(heater.fuel),
                ventilation_ach: ventilation,
                ..ZoneHour::default()
            };
            match heating {
                Heating::Thermostat(set) => {
                    room.heat_setpoint = heating_on(r).then_some(set);
                    room.heat_max_w = heater.max_w;
                }
                Heating::Fixed(watts) => room.heat_fixed_w = watts[i],
            }
            hour.zones[0] = room;
            hour.zones[1] = ZoneHour::default();
        },
    )
}

/// July's figures from one run, and the reference night's.
struct Figures {
    kwh: f64,
    indoor_c: f64,
    loss: [f64; 5],
    rh: f64,
    mouldy_share: f64,
}

fn figures(
    out: &[HourResult<f64>],
    climate: &Climate,
    b: &Building,
    heater: Heater,
    occupants: f64,
    day: usize,
) -> Figures {
    let offset = row(0);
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

    let air_mass = b.zones[0].volume * b.air_density();
    let outdoor_w = |r: usize| {
        let w = climate.hours[r];
        moisture::humidity_ratio(w.temp_c, w.rh_pct / 100.0, w.pressure_pa)
    };
    let mut w = outdoor_w(offset);
    let (mut rh, mut rh_hours, mut mouldy) = (0.0, 0.0, 0.0);
    for (i, hour) in out.iter().enumerate() {
        let r = row(i);
        let weather = climate.hours[r];
        let mut release = occupants * PERSON_VAPOUR;
        if heater.fuel.is_combustion() && !heater.flued {
            release += hour.heating_w / heater.efficiency / 1000.0 * vapour_per_kwh(heater.fuel);
        }
        w = moisture::step(
            w,
            outdoor_w(r),
            hour.air_flow_kg_s[0],
            release / 3600.0,
            air_mass,
            3600.0,
        );
        // Vapour beyond saturation condenses on the walls and windows.
        w = w.min(moisture::humidity_ratio(
            hour.air_c[0],
            1.0,
            weather.pressure_pa,
        ));
        if JULY.contains(&r) {
            let corner =
                moisture::corner_humidity(w, hour.air_c[0], weather.temp_c, weather.pressure_pa);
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
        loss,
        rh: 100.0 * rh / rh_hours,
        mouldy_share: mouldy / JULY.len() as f64,
    }
}

/// What the measures would do to this house in this climate.
///
/// `price` gives CLP per kWh of each fuel, where known.
///
/// # Panics
/// If the climate does not hold a full year.
pub fn assess(
    climate: &Climate,
    spec: &HouseSpec,
    measures: &[Measure],
    price: &dyn Fn(Fuel) -> Option<f64>,
) -> Assessment {
    assert_eq!(climate.hours.len(), 8760);
    let reviewed = review(combustion(&spec.heater), &[], measures);
    let plan = reviewed.plan.measures();
    let heater = heater_after(spec.heater, plan);
    debug_assert_eq!(combustion(&heater), reviewed.plan.main_heater());

    let suns: Vec<Sun> = (0..RUN_HOURS)
        .map(|i| {
            let r = row(i);
            let (month, day) = date(r / 24);
            sun_position(
                climate.site,
                Utc {
                    year: 2025,
                    month,
                    day,
                    hour: (r % 24) as f64,
                },
            )
        })
        .collect();
    let (day, outdoor_c) = reference_night(climate);

    // Tight and well built, as described, leaky and badly built.
    let variants = [
        (spec.ach50_range.0, 1.15, SETPOINT - 1.0),
        (spec.ach50, 1.0, SETPOINT),
        (spec.ach50_range.1, 0.8, SETPOINT + 1.0),
    ];
    let results = variants.map(|(ach50, quality, setpoint)| {
        let before = building(spec, &[], 1.0, quality, ach50, climate);
        let after = building(
            spec,
            plan,
            reviewed.plan.leakage_factor(),
            quality,
            ach50,
            climate,
        );
        let ventilation = if plan.contains(&Measure::Ventilation) {
            VENTILATION_ACH
        } else {
            0.0
        };
        let new_setpoint = if plan.contains(&Measure::LowerThermostat) {
            setpoint - 1.0
        } else {
            setpoint
        };
        let base = run(
            &before,
            climate,
            spec.heater,
            Heating::Thermostat(setpoint),
            spec.occupants,
            0.0,
            &suns,
        );
        let changed = run(
            &after,
            climate,
            heater,
            Heating::Thermostat(new_setpoint),
            spec.occupants,
            ventilation,
            &suns,
        );
        // The same fuel as today, through the new appliance.
        let same_fuel: Vec<f64> = base
            .iter()
            .map(|h| h.heating_w / spec.heater.efficiency * heater.efficiency)
            .collect();
        let warmed = run(
            &after,
            climate,
            heater,
            Heating::Fixed(&same_fuel),
            spec.occupants,
            ventilation,
            &suns,
        );
        let base_figures = figures(&base, climate, &before, spec.heater, spec.occupants, day);
        let changed_figures = figures(&changed, climate, &after, heater, spec.occupants, day);
        let warmed_figures = figures(&warmed, climate, &after, heater, spec.occupants, day);
        (base_figures, changed_figures, warmed_figures)
    });

    let range = |f: &dyn Fn(&(Figures, Figures, Figures)) -> f64| {
        Range::of([f(&results[0]), f(&results[1]), f(&results[2])])
    };
    let now = price(heater.fuel).filter(|_| VALIDATED);
    let was = price(spec.heater.fuel).filter(|_| VALIDATED);
    let mouldy = results[1].1.mouldy_share;

    Assessment {
        outdoor_c,
        indoor_c: range(&|r| r.1.indoor_c),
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
        humidity: Humidity {
            mould_risk: if mouldy < 0.1 {
                MouldRisk::Low
            } else if mouldy < 0.35 {
                MouldRisk::Medium
            } else {
                MouldRisk::High
            },
            indoor_rh: range(&|r| r.1.rh),
        },
        applied: plan.to_vec(),
        blocked: reviewed.blocked,
        warnings: reviewed.plan.warnings(),
    }
}
