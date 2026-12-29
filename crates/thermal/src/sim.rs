//! The hourly solver.
//!
//! Each surface is a chain of finite-difference nodes. Conduction between two
//! nodes with heat capacity is advanced with Crank-Nicolson; every link that
//! touches a massless node, the air, the radiant exchange or outdoors is fully
//! implicit, so nothing oscillates. Each chain is solved with the Thomas
//! algorithm and folded into a small dense system for the zone air and radiant
//! temperatures, so a year costs milliseconds.

use crate::model::{Building, Element, Finish, Leakage, Outside, Surface};
use crate::optics::Split;
use crate::scalar::Scalar;

const STEFAN_BOLTZMANN: f64 = 5.670_374e-8;
/// J/(kg·K).
pub const AIR_HEAT_CAPACITY: f64 = 1005.0;
const KELVIN: f64 = 273.15;

/// Radiation arriving on one surface, W/m².
#[derive(Clone, Copy, Debug, Default, PartialEq)]
pub struct Incident {
    pub beam: f64,
    /// Sky diffuse plus ground reflected.
    pub diffuse: f64,
    /// Cosine of the beam's angle of incidence.
    pub cos_incidence: f64,
}

/// What happens in one zone during one hour.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct ZoneHour {
    /// Internal gains to the air and by radiation, W.
    pub convective_w: f64,
    pub radiant_w: f64,
    pub heat_setpoint: Option<f64>,
    pub cool_setpoint: Option<f64>,
    pub heat_max_w: f64,
    pub cool_max_w: f64,
    /// Share of heating output that leaves the heater as radiation.
    pub heat_radiant_fraction: f64,
    /// Heating output with no thermostat, W.
    pub heat_fixed_w: f64,
    /// Air changes per hour on top of the envelope leakage.
    pub ventilation_ach: f64,
    /// Air changes per hour through windows that are opened only while the
    /// room is above `window_above_c` and warmer than outdoors.
    pub window_ach: f64,
    pub window_above_c: f64,
}

impl Default for ZoneHour {
    fn default() -> Self {
        Self {
            convective_w: 0.0,
            radiant_w: 0.0,
            heat_setpoint: None,
            cool_setpoint: None,
            heat_max_w: 0.0,
            cool_max_w: 0.0,
            heat_radiant_fraction: 0.0,
            heat_fixed_w: 0.0,
            ventilation_ach: 0.0,
            window_ach: 0.0,
            window_above_c: 0.0,
        }
    }
}

/// Weather and use of the building during one hour.
#[derive(Clone, Debug, PartialEq)]
pub struct Hour {
    /// Outdoor air, °C.
    pub outdoor_c: f64,
    pub wind_ms: f64,
    /// Downwelling longwave radiation on a horizontal surface, W/m².
    pub sky_ir: f64,
    /// One entry per surface of the building.
    pub incident: Vec<Incident>,
    /// One entry per zone.
    pub zones: Vec<ZoneHour>,
}

/// Multipliers that calibration estimates; all ones (and a zero offset) leave
/// the building as described.
#[derive(Clone, Copy, Debug)]
pub struct Tune<S> {
    /// Conduction through walls, roof, floor and windows.
    pub conduction: [S; 4],
    pub leakage: S,
    /// Added to every heating setpoint, K.
    pub setpoint: S,
}

impl<S: Scalar> Default for Tune<S> {
    fn default() -> Self {
        let one = S::from_f64(1.0);
        Self {
            conduction: [one; 4],
            leakage: one,
            setpoint: S::zero(),
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Options {
    pub substeps: u32,
    /// Days simulated before the first hour, taken from the end of the series.
    pub warmup_days: usize,
    pub inside: Inside,
}

/// How heat passes between room air and a face.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Default)]
pub enum Inside {
    /// Fixed ASHRAE coefficients by direction of the heat flow.
    #[default]
    Fixed,
    /// Natural convection that grows with the temperature difference (the
    /// TARP algorithm, after Walton 1983).
    Natural,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            substeps: 4,
            warmup_days: 14,
            inside: Inside::Fixed,
        }
    }
}

/// Index into [`HourResult::loss_w`].
pub fn element_index(element: Element) -> usize {
    match element {
        Element::Wall => 0,
        Element::Roof => 1,
        Element::Floor => 2,
        Element::Window => 3,
        Element::Door => 4,
        Element::Interior => 5,
    }
}

/// Means over one hour.
#[derive(Clone, Debug, PartialEq)]
pub struct HourResult<S> {
    /// Air temperature of each zone, °C.
    pub air_c: Vec<S>,
    /// Coldest inner face of an opaque surface in each zone, °C.
    pub coldest_surface_c: Vec<f64>,
    /// Inner face of the glass in each zone, °C, and its convective
    /// conductance, W/K (zero without windows).
    pub glass_c: Vec<f64>,
    pub glass_w_per_k: Vec<f64>,
    pub heating_w: S,
    pub cooling_w: S,
    /// Heat flowing from the rooms into the inner face of each kind of
    /// element, W. Negative while stored heat comes back out.
    pub inner_w: [S; 6],
    /// Heat leaving each kind of element on its far side, to the outdoors, the
    /// ground or a buffer space, W.
    pub loss_w: [S; 6],
    /// Heat carried out by air leakage and ventilation, W.
    pub air_loss_w: S,
    /// Outdoor air entering each zone, kg/s.
    pub air_flow_kg_s: Vec<f64>,
    /// Sunlight entering through the windows, W.
    pub solar_w: f64,
    /// Energy not accounted for by the step balance, W. Rounding only.
    pub residual_w: f64,
}

struct Chain<S> {
    /// J/K per node, outer to inner.
    capacity: Vec<f64>,
    /// W/K between node `i` and `i + 1`.
    conductance: Vec<f64>,
    /// Implicitness of each of those links.
    theta: Vec<f64>,
    temperature: Vec<S>,
    /// Calibration multiplier on conduction for this surface, set every step.
    factor: S,
    // Scratch for the Thomas solve.
    diagonal: Vec<S>,
    rhs: [Vec<S>; 3],
}

/// Splits each layer finely enough for the step: about one diffusion length
/// per element.
fn chain<S: Scalar>(surface: &Surface, step: f64, start: f64) -> Chain<S> {
    let mut capacity = vec![0.0];
    let mut conductance = Vec::new();
    for layer in &surface.layers {
        let volumetric = layer.density * layer.specific_heat;
        let parts = if volumetric > 0.0 {
            let length = libm::sqrt(layer.conductivity / volumetric * step);
            libm::ceil(layer.thickness / length).clamp(1.0, 12.0) as usize
        } else {
            1
        };
        let dx = layer.thickness / parts as f64;
        for _ in 0..parts {
            let half = 0.5 * volumetric * dx * surface.area;
            *capacity.last_mut().expect("a chain starts with one node") += half;
            conductance.push(layer.conductivity / dx * surface.area);
            capacity.push(half);
        }
    }
    let n = capacity.len();
    let theta = capacity
        .windows(2)
        .map(|c| if c[0] > 0.0 && c[1] > 0.0 { 0.5 } else { 1.0 })
        .collect();
    Chain {
        theta,
        capacity,
        conductance,
        temperature: vec![S::from_f64(start); n],
        factor: S::from_f64(1.0),
        diagonal: vec![S::zero(); n],
        rhs: std::array::from_fn(|_| vec![S::zero(); n]),
    }
}

/// Gaussian elimination with partial pivoting on `a x = b`, row-major.
fn solve_dense<S: Scalar>(a: &mut [S], b: &mut [S]) {
    let n = b.len();
    for k in 0..n {
        let pivot = (k..n)
            .max_by(|&i, &j| {
                a[i * n + k]
                    .value()
                    .abs()
                    .total_cmp(&a[j * n + k].value().abs())
            })
            .expect("non-empty system");
        if pivot != k {
            for c in 0..n {
                a.swap(k * n + c, pivot * n + c);
            }
            b.swap(k, pivot);
        }
        for i in k + 1..n {
            let f = a[i * n + k] / a[k * n + k];
            for c in k..n {
                a[i * n + c] = a[i * n + c] - f * a[k * n + c];
            }
            b[i] = b[i] - f * b[k];
        }
    }
    for k in (0..n).rev() {
        let mut x = b[k];
        for c in k + 1..n {
            x = x - a[k * n + c] * b[c];
        }
        b[k] = x / a[k * n + k];
    }
}

/// How sunlight that entered a zone is shared among its faces.
struct SunShare {
    /// (surface index, fraction of the transmitted power it absorbs).
    shares: Vec<(usize, f64)>,
}

/// Sunlight hits the floor first; what the floor reflects spreads over every
/// face in proportion to area × absorptance. What lands on a window is lost.
fn sun_share(building: &Building, zone: usize, lost: &[f64]) -> SunShare {
    let faces: Vec<usize> = building
        .surfaces
        .iter()
        .enumerate()
        .filter(|(_, s)| s.zone == zone || s.outside == Outside::Zone(zone))
        .map(|(i, _)| i)
        .collect();
    let weight = |i: usize| {
        let s = &building.surfaces[i];
        let alpha = if s.glazing.is_some() {
            lost[i]
        } else {
            s.absorptance_in
        };
        s.area * alpha
    };
    let total: f64 = faces.iter().map(|&i| weight(i)).sum();
    let floor_area: f64 = faces
        .iter()
        .map(|&i| &building.surfaces[i])
        .filter(|s| s.element == Element::Floor)
        .map(|s| s.area)
        .sum();
    let floor_first: f64 = faces
        .iter()
        .map(|&i| &building.surfaces[i])
        .filter(|s| s.element == Element::Floor)
        .map(|s| s.area / floor_area * s.absorptance_in)
        .sum();
    let shares = faces
        .iter()
        .map(|&i| {
            let s = &building.surfaces[i];
            let mut share = (1.0 - floor_first) * weight(i) / total;
            if s.element == Element::Floor {
                share += s.area / floor_area * s.absorptance_in;
            }
            let absorbed = if s.glazing.is_some() { 0.0 } else { share };
            (i, absorbed)
        })
        .collect();
    SunShare { shares }
}

/// Convective coefficient between room air and a face, W/m²K: ASHRAE combined
/// values minus their 5.13 W/m²K radiative part, chosen by heat flow direction.
/// `up` is the vertical component of the face's normal pointing out of the room.
fn inside_convection(model: Inside, up: f64, air: f64, face: f64) -> f64 {
    if model == Inside::Natural {
        let third = libm::cbrt((air - face).abs());
        // Heat moving upward (warm air under a cold ceiling, a warm floor
        // under cool air) is buoyant and mixes; the other way it lies still.
        let upward = (up > 0.0) == (air > face);
        let h = if up.abs() < 0.5 {
            1.31 * third
        } else if upward {
            9.482 * third / (7.238 - up.abs())
        } else {
            1.810 * third / (1.382 + up.abs())
        };
        return h.max(0.1);
    }
    if up.abs() < 0.5 {
        return 3.16;
    }
    // Heat moves upward when air warms a ceiling or a floor warms the air.
    let upward = if up > 0.0 { air > face } else { face > air };
    if upward { 4.13 } else { 1.0 }
}

/// Convective coefficient outdoors, W/m²K: the ASHRAE 1981 combined
/// correlation minus its nominal radiative part.
fn outside_convection(finish: Finish, wind: f64) -> f64 {
    let (d, e, f) = match finish {
        Finish::Rough => (12.49, 4.065, 0.028),
        Finish::Glass => (8.23, 3.33, -0.036),
    };
    (d + e * wind + f * wind * wind - 4.63).max(3.0)
}

/// Faces exchange radiation through one radiant node per zone (MRT network,
/// linearised at 20 °C). Returns W/K.
fn radiant_conductance(area: f64, emissivity: f64, zone_area: f64) -> f64 {
    let h = 4.0 * STEFAN_BOLTZMANN * libm::pow(293.15, 3.0);
    area * h / ((1.0 - emissivity) / emissivity + 1.0 - area / zone_area)
}

struct Face {
    surface: usize,
    zone: usize,
    node: usize,
    /// Radiant conductance to the zone's radiant node.
    radiant: f64,
}

/// Simulates `count` hours. `weather` fills the hour with the given index.
pub fn simulate<S: Scalar>(
    building: &Building,
    tune: &Tune<S>,
    options: Options,
    count: usize,
    mut weather: impl FnMut(usize, &mut Hour),
) -> Vec<HourResult<S>> {
    let zones = building.zones.len();
    let surfaces = building.surfaces.len();
    let substeps = options.substeps.max(1);
    let dt = 3600.0 / f64::from(substeps);
    let density = building.air_density();
    let start = 15.0;

    let mut chains: Vec<Chain<S>> = building
        .surfaces
        .iter()
        .map(|s| chain(s, dt, start))
        .collect();
    let mut air = vec![S::from_f64(start); zones];

    let diffuse: Vec<Split> = building
        .surfaces
        .iter()
        .map(|s| s.glazing.map_or(Split::default(), |g| g.diffuse()))
        .collect();
    let lost: Vec<f64> = diffuse
        .iter()
        .map(|d| d.transmitted + d.absorbed_outer + d.absorbed_inner)
        .collect();
    let shares: Vec<SunShare> = (0..zones).map(|z| sun_share(building, z, &lost)).collect();

    // Every face that touches a room.
    let mut faces = Vec::new();
    for (i, s) in building.surfaces.iter().enumerate() {
        faces.push(Face {
            surface: i,
            zone: s.zone,
            node: chains[i].capacity.len() - 1,
            radiant: 0.0,
        });
        if let Outside::Zone(z) = s.outside {
            faces.push(Face {
                surface: i,
                zone: z,
                node: 0,
                radiant: 0.0,
            });
        }
    }
    let zone_area: Vec<f64> = (0..zones)
        .map(|z| {
            faces
                .iter()
                .filter(|f| f.zone == z)
                .map(|f| building.surfaces[f.surface].area)
                .sum()
        })
        .collect();
    for f in &mut faces {
        let s = &building.surfaces[f.surface];
        f.radiant = radiant_conductance(s.area, s.emissivity_in, zone_area[f.zone]);
    }

    // Faces of each surface, the cosine of each face's tilt and each
    // surface's view of the sky.
    let faces_of: Vec<Vec<usize>> = (0..surfaces)
        .map(|i| {
            (0..faces.len())
                .filter(|&f| faces[f].surface == i)
                .collect()
        })
        .collect();
    let face_up: Vec<f64> = faces
        .iter()
        .map(|f| {
            let tilt = building.surfaces[f.surface].tilt;
            libm::cos(if f.node == 0 {
                std::f64::consts::PI - tilt
            } else {
                tilt
            })
        })
        .collect();
    let sky_view: Vec<f64> = building
        .surfaces
        .iter()
        .map(|s| 0.5 * (1.0 + libm::cos(s.tilt)))
        .collect();
    // Outdoor conductance and sky exchange of each exposed surface.
    let mut exterior = vec![(0.0, 0.0); surfaces];

    // A zone without surfaces has no equation for its radiant node.
    for z in 0..zones {
        assert!(
            building.surfaces.iter().any(|s| s.zone == z),
            "zone {z} has no surface"
        );
    }

    let mut hour = Hour {
        outdoor_c: 0.0,
        wind_ms: 0.0,
        sky_ir: 0.0,
        incident: vec![Incident::default(); surfaces],
        zones: vec![ZoneHour::default(); zones],
    };
    let mut results = Vec::with_capacity(count);
    let warmup = (options.warmup_days * 24).min(count);
    let order = (count - warmup..count)
        .map(|i| (i, false))
        .chain((0..count).map(|i| (i, true)));

    let n = 2 * zones;
    let mut matrix = vec![S::zero(); n * n];
    let mut rhs = vec![S::zero(); n];
    // Heating (positive) or cooling (negative) power per zone.
    let mut power = vec![S::zero(); zones];
    // Per face: convective conductance used in this step.
    let mut convection = vec![0.0; faces.len()];

    for (index, keep) in order {
        weather(index, &mut hour);
        let mut result = HourResult {
            air_c: vec![S::zero(); zones],
            coldest_surface_c: vec![f64::INFINITY; zones],
            glass_c: vec![0.0; zones],
            glass_w_per_k: vec![0.0; zones],
            heating_w: S::zero(),
            cooling_w: S::zero(),
            inner_w: [S::zero(); 6],
            loss_w: [S::zero(); 6],
            air_loss_w: S::zero(),
            air_flow_kg_s: vec![0.0; zones],
            solar_w: 0.0,
            residual_w: 0.0,
        };
        let outdoor = hour.outdoor_c;
        let outdoor_k = outdoor + KELVIN;
        let cube = outdoor_k * outdoor_k * outdoor_k;
        let black = STEFAN_BOLTZMANN * cube * outdoor_k;
        for (i, s) in building.surfaces.iter().enumerate() {
            let convective = outside_convection(s.finish, hour.wind_ms);
            let radiative = s.emissivity_out * 4.0 * STEFAN_BOLTZMANN * cube;
            exterior[i] = (
                (convective + radiative) * s.area,
                s.emissivity_out * s.area * sky_view[i] * (hour.sky_ir - black),
            );
        }

        // Sunlight, constant over the hour.
        let mut absorbed_out = vec![0.0; surfaces];
        let mut absorbed_in = vec![0.0; surfaces];
        let mut entering = vec![0.0; zones];
        for (i, s) in building.surfaces.iter().enumerate() {
            let light = hour.incident[i];
            if s.outside != Outside::Air {
                continue;
            }
            match s.glazing {
                None => {
                    absorbed_out[i] += s.absorptance_out * s.area * (light.beam + light.diffuse);
                }
                Some(g) => {
                    let beam = g.split(light.cos_incidence);
                    let d = diffuse[i];
                    let on = |b: f64, f: f64| (light.beam * b + light.diffuse * f) * s.area;
                    absorbed_out[i] += on(beam.absorbed_outer, d.absorbed_outer);
                    absorbed_in[i] += on(beam.absorbed_inner, d.absorbed_inner);
                    entering[s.zone] += on(beam.transmitted, d.transmitted);
                }
            }
        }
        for (z, share) in shares.iter().enumerate() {
            for &(i, fraction) in &share.shares {
                let power = fraction * entering[z];
                if building.surfaces[i].zone == z {
                    absorbed_in[i] += power;
                } else {
                    absorbed_out[i] += power;
                }
            }
        }
        result.solar_w = entering.iter().sum();

        for _ in 0..substeps {
            for x in matrix.iter_mut() {
                *x = S::zero();
            }
            for x in rhs.iter_mut() {
                *x = S::zero();
            }

            // Which way heat moved last step decides the indoor coefficients.
            for (f, face) in faces.iter().enumerate() {
                let t = chains[face.surface].temperature[face.node].value();
                convection[f] =
                    inside_convection(options.inside, face_up[f], air[face.zone].value(), t)
                        * building.surfaces[face.surface].area;
            }

            // Factor each chain: the right-hand side and the response to a
            // unit source at its inner and outer ends.
            for (i, s) in building.surfaces.iter().enumerate() {
                let factor = match s.element {
                    Element::Wall | Element::Door => tune.conduction[0],
                    Element::Roof => tune.conduction[1],
                    Element::Floor => tune.conduction[2],
                    Element::Window => tune.conduction[3],
                    Element::Interior => S::from_f64(1.0),
                };
                let c = &mut chains[i];
                c.factor = factor;
                let last = c.capacity.len() - 1;
                for k in 0..=last {
                    let store = S::from_f64(c.capacity[k] / dt);
                    c.diagonal[k] = store;
                    c.rhs[0][k] = store * c.temperature[k];
                    c.rhs[1][k] = S::zero();
                    c.rhs[2][k] = S::zero();
                }
                c.rhs[1][last] = S::from_f64(1.0);
                c.rhs[2][0] = S::from_f64(1.0);
                for k in 0..last {
                    let theta = c.theta[k];
                    let g = factor * S::from_f64(c.conductance[k]);
                    let implicit = S::from_f64(theta) * g;
                    let explicit = S::from_f64(1.0 - theta) * g;
                    let flow = explicit * (c.temperature[k + 1] - c.temperature[k]);
                    c.diagonal[k] = c.diagonal[k] + implicit;
                    c.diagonal[k + 1] = c.diagonal[k + 1] + implicit;
                    c.rhs[0][k] = c.rhs[0][k] + flow;
                    c.rhs[0][k + 1] = c.rhs[0][k + 1] - flow;
                }
                c.rhs[0][0] = c.rhs[0][0] + S::from_f64(absorbed_out[i]);
                c.rhs[0][last] = c.rhs[0][last] + S::from_f64(absorbed_in[i]);
                match s.outside {
                    Outside::Air => {
                        let (g, sky) = exterior[i];
                        c.diagonal[0] = c.diagonal[0] + S::from_f64(g);
                        c.rhs[0][0] = c.rhs[0][0] + S::from_f64(g * outdoor + sky);
                    }
                    Outside::Fixed(t) => {
                        let g = 1e4 * s.area;
                        c.diagonal[0] = c.diagonal[0] + S::from_f64(g);
                        c.rhs[0][0] = c.rhs[0][0] + S::from_f64(g * t);
                    }
                    Outside::Zone(_) | Outside::Adiabatic => {}
                }
            }
            for (f, face) in faces.iter().enumerate() {
                let g = S::from_f64(convection[f] + face.radiant);
                let c = &mut chains[face.surface];
                c.diagonal[face.node] = c.diagonal[face.node] + g;
            }
            for c in chains.iter_mut() {
                thomas(c);
            }

            // Zone equations. Unknown 2z is the air, 2z + 1 the radiant node.
            for (f, face) in faces.iter().enumerate() {
                let (a, m) = (2 * face.zone, 2 * face.zone + 1);
                let c = &chains[face.surface];
                for (row, g) in [(a, convection[f]), (m, face.radiant)] {
                    let g = S::from_f64(g);
                    matrix[row * n + row] = matrix[row * n + row] + g;
                    rhs[row] = rhs[row] + g * c.rhs[0][face.node];
                    // The face temperature depends on the zones at both ends.
                    for &o in &faces_of[face.surface] {
                        let other = (o, &faces[o]);
                        let response = if other.1.node == 0 {
                            c.rhs[2][face.node]
                        } else {
                            c.rhs[1][face.node]
                        };
                        let (oa, om) = (2 * other.1.zone, 2 * other.1.zone + 1);
                        matrix[row * n + oa] =
                            matrix[row * n + oa] - g * response * S::from_f64(convection[other.0]);
                        matrix[row * n + om] =
                            matrix[row * n + om] - g * response * S::from_f64(other.1.radiant);
                    }
                }
            }
            let mut leak = vec![S::zero(); zones];
            for (z, zone) in building.zones.iter().enumerate() {
                let (a, m) = (2 * z, 2 * z + 1);
                let use_ = hour.zones[z];
                let envelope = match zone.leakage {
                    Leakage::Constant(ach) => ach * zone.volume / 3600.0,
                    Leakage::Ela { ela_cm2, cs, cw } => {
                        let difference = (air[z].value() - outdoor).abs();
                        ela_cm2 * libm::sqrt(cs * difference + cw * hour.wind_ms * hour.wind_ms)
                            / 1000.0
                    }
                };
                let now = air[z].value();
                let open = now > use_.window_above_c && now > outdoor;
                let windows = if open { use_.window_ach } else { 0.0 };
                let flow = S::from_f64(envelope) * tune.leakage
                    + S::from_f64((use_.ventilation_ach + windows) * zone.volume / 3600.0);
                leak[z] = flow * S::from_f64(density * AIR_HEAT_CAPACITY);
                let store =
                    S::from_f64((density * AIR_HEAT_CAPACITY * zone.volume + zone.furniture) / dt);
                matrix[a * n + a] = matrix[a * n + a] + store + leak[z];
                rhs[a] = rhs[a]
                    + store * air[z]
                    + leak[z] * S::from_f64(outdoor)
                    + S::from_f64(use_.convective_w);
                rhs[m] = rhs[m] + S::from_f64(use_.radiant_w);
                let fixed = use_.heat_fixed_w;
                rhs[a] = rhs[a] + S::from_f64(fixed * (1.0 - use_.heat_radiant_fraction));
                rhs[m] = rhs[m] + S::from_f64(fixed * use_.heat_radiant_fraction);
            }

            // What one zone gains the other loses, so the balance is untouched.
            for link in &building.mixing {
                let g = S::from_f64(density * AIR_HEAT_CAPACITY * link.flow);
                let (a, b) = (2 * link.zones.0, 2 * link.zones.1);
                for (from, to) in [(a, b), (b, a)] {
                    matrix[from * n + from] = matrix[from * n + from] + g;
                    matrix[from * n + to] = matrix[from * n + to] - g;
                }
            }

            let solution = thermostat(&matrix, &rhs, &hour.zones, tune.setpoint, &mut power);

            // Recover node temperatures.
            for (i, c) in chains.iter_mut().enumerate() {
                let mut ends = [S::zero(); 2];
                for &f in &faces_of[i] {
                    let face = &faces[f];
                    let end = usize::from(face.node == 0);
                    ends[end] = ends[end]
                        + S::from_f64(convection[f]) * solution[2 * face.zone]
                        + S::from_f64(face.radiant) * solution[2 * face.zone + 1];
                }
                for k in 0..c.capacity.len() {
                    let new = c.rhs[0][k] + c.rhs[1][k] * ends[0] + c.rhs[2][k] * ends[1];
                    c.diagonal[k] = c.temperature[k];
                    c.temperature[k] = new;
                }
            }

            // Bookkeeping. `diagonal` now holds the previous temperatures.
            let mut balance = 0.0;
            for (i, s) in building.surfaces.iter().enumerate() {
                let c = &chains[i];
                for k in 0..c.capacity.len() {
                    balance +=
                        c.capacity[k] / dt * (c.temperature[k].value() - c.diagonal[k].value());
                }
                balance -= absorbed_out[i] + absorbed_in[i];
                let outer = c.temperature[0].value();
                // Outward through the far side, for reporting.
                let mut escaping = S::zero();
                match s.outside {
                    Outside::Air => {
                        let (g, sky) = exterior[i];
                        balance -= g * (outdoor - outer) + sky;
                        escaping = S::from_f64(g) * (c.temperature[0] - S::from_f64(outdoor))
                            - S::from_f64(sky);
                    }
                    Outside::Fixed(t) => {
                        balance -= 1e4 * s.area * (t - outer);
                        escaping = S::from_f64(1e4 * s.area) * (c.temperature[0] - S::from_f64(t));
                    }
                    Outside::Zone(_) => {
                        for &f in &faces_of[i] {
                            let face = &faces[f];
                            if face.node == 0 {
                                let t = c.temperature[0];
                                escaping = S::from_f64(convection[f])
                                    * (t - solution[2 * face.zone])
                                    + S::from_f64(face.radiant) * (t - solution[2 * face.zone + 1]);
                            }
                        }
                    }
                    Outside::Adiabatic => {}
                }
                if !building.zones[s.zone].buffer {
                    let k = element_index(s.element);
                    result.loss_w[k] = result.loss_w[k] + escaping;
                }
            }
            for (f, face) in faces.iter().enumerate() {
                let t = chains[face.surface].temperature[face.node];
                let s = &building.surfaces[face.surface];
                let into = S::from_f64(convection[f]) * (solution[2 * face.zone] - t)
                    + S::from_f64(face.radiant) * (solution[2 * face.zone + 1] - t);
                if !building.zones[face.zone].buffer {
                    let k = element_index(s.element);
                    result.inner_w[k] = result.inner_w[k] + into;
                }
                if s.glazing.is_some() {
                    let z = face.zone;
                    result.glass_c[z] += convection[f] * t.value() / f64::from(substeps);
                    result.glass_w_per_k[z] += convection[f] / f64::from(substeps);
                }
                if s.glazing.is_none() {
                    let coldest = &mut result.coldest_surface_c[face.zone];
                    *coldest = coldest.min(t.value());
                }
            }
            for (z, zone) in building.zones.iter().enumerate() {
                let use_ = hour.zones[z];
                let new = solution[2 * z];
                let lost_air = leak[z] * (new - S::from_f64(outdoor));
                let store = (density * AIR_HEAT_CAPACITY * zone.volume + zone.furniture) / dt;
                balance += store * (new.value() - air[z].value()) + lost_air.value();
                balance -= use_.convective_w + use_.radiant_w + use_.heat_fixed_w;
                balance -= power[z].value();
                air[z] = new;
                result.air_c[z] = result.air_c[z] + new;
                if !zone.buffer {
                    result.air_loss_w = result.air_loss_w + lost_air;
                }
                result.air_flow_kg_s[z] +=
                    leak[z].value() / AIR_HEAT_CAPACITY / f64::from(substeps);
                if power[z].value() >= 0.0 {
                    result.heating_w = result.heating_w + power[z] + S::from_f64(use_.heat_fixed_w);
                } else {
                    result.cooling_w = result.cooling_w - power[z];
                    result.heating_w = result.heating_w + S::from_f64(use_.heat_fixed_w);
                }
            }
            result.residual_w = result.residual_w.max(balance.abs());
        }

        if keep {
            for (t, g) in result.glass_c.iter_mut().zip(&result.glass_w_per_k) {
                if *g > 0.0 {
                    *t /= g;
                }
            }
            let per = S::from_f64(1.0 / f64::from(substeps));
            for t in result.air_c.iter_mut() {
                *t = *t * per;
            }
            for x in result.loss_w.iter_mut().chain(result.inner_w.iter_mut()) {
                *x = *x * per;
            }
            result.air_loss_w = result.air_loss_w * per;
            result.heating_w = result.heating_w * per;
            result.cooling_w = result.cooling_w * per;
            results.push(result);
        }
    }
    results
}

/// Solves the chain's tridiagonal system for its three right-hand sides in
/// place. The diagonal is consumed.
fn thomas<S: Scalar>(c: &mut Chain<S>) {
    let n = c.capacity.len();
    let off = |k: usize, c: &Chain<S>| -> f64 { -c.theta[k] * c.conductance[k] };
    for k in 1..n {
        let lower = S::from_f64(off(k - 1, c)) * c.factor;
        let f = lower / c.diagonal[k - 1];
        c.diagonal[k] = c.diagonal[k] - f * lower;
        for r in c.rhs.iter_mut() {
            r[k] = r[k] - f * r[k - 1];
        }
    }
    for k in (0..n).rev() {
        let upper = if k + 1 < n {
            S::from_f64(off(k, c)) * c.factor
        } else {
            S::zero()
        };
        for r in c.rhs.iter_mut() {
            let next = if k + 1 < n { r[k + 1] } else { S::zero() };
            r[k] = (r[k] - upper * next) / c.diagonal[k];
        }
    }
}

/// Solves the zone system, holding the air of every zone that needs heating or
/// cooling at its setpoint (the unknown becomes the power instead).
fn thermostat<S: Scalar>(
    matrix: &[S],
    rhs: &[S],
    zones: &[ZoneHour],
    offset: S,
    power: &mut [S],
) -> Vec<S> {
    let n = rhs.len();
    // What each zone's equipment is doing. Every change in one zone moves the
    // others, so the states are revised until all of them hold together: at its
    // setpoint and within its power, flat out and still short of it, or off and
    // not needed.
    let mut states = vec![State::Off; zones.len()];
    // Each pass moves at least one zone; three states a side bound the walk.
    let passes = 4 * zones.len() + 4;
    for pass in 1..=passes {
        let mut a = matrix.to_vec();
        let mut b = rhs.to_vec();
        for (z, (use_, state)) in zones.iter().zip(&states).enumerate() {
            let column = 2 * z;
            let radiant = use_.heat_radiant_fraction;
            match *state {
                State::Off => {}
                State::HeatFull => {
                    let q = S::from_f64(use_.heat_max_w);
                    b[column] = b[column] + q * S::from_f64(1.0 - radiant);
                    b[column + 1] = b[column + 1] + q * S::from_f64(radiant);
                }
                State::CoolFull => b[column] = b[column] - S::from_f64(use_.cool_max_w),
                State::Heating(set) | State::Cooling(set) => {
                    let radiant = if matches!(state, State::Heating(_)) {
                        radiant
                    } else {
                        0.0
                    };
                    let set = S::from_f64(set)
                        + if matches!(state, State::Heating(_)) {
                            offset
                        } else {
                            S::zero()
                        };
                    for row in 0..n {
                        b[row] = b[row] - a[row * n + column] * set;
                        a[row * n + column] = S::zero();
                    }
                    a[column * n + column] = S::from_f64(-(1.0 - radiant));
                    a[(column + 1) * n + column] = S::from_f64(-radiant);
                }
            }
        }
        solve_dense(&mut a, &mut b);

        let mut changed = false;
        for (z, (use_, state)) in zones.iter().zip(&mut states).enumerate() {
            let x = b[2 * z].value();
            let heat = use_.heat_setpoint.filter(|_| use_.heat_max_w > 0.0);
            let cool = use_.cool_setpoint.filter(|_| use_.cool_max_w > 0.0);
            let next = match *state {
                State::Off => match (heat, cool) {
                    (Some(set), _) if x < set + offset.value() - SLACK => State::Heating(set),
                    (_, Some(set)) if x > set + SLACK => State::Cooling(set),
                    _ => State::Off,
                },
                State::Heating(_) if x < -SLACK => State::Off,
                State::Heating(_) if x > use_.heat_max_w + SLACK => State::HeatFull,
                State::Cooling(_) if x > SLACK => State::Off,
                State::Cooling(_) if x < -use_.cool_max_w - SLACK => State::CoolFull,
                State::HeatFull => match heat {
                    Some(set) if x > set + offset.value() + SLACK => State::Heating(set),
                    _ => State::HeatFull,
                },
                State::CoolFull => match cool {
                    Some(set) if x < set - SLACK => State::Cooling(set),
                    _ => State::CoolFull,
                },
                held => held,
            };
            changed |= next != *state;
            *state = next;
        }
        if changed && pass < passes {
            continue;
        }
        // Never seen; a page must not die of it, so the last pass is taken and
        // held within the equipment.
        debug_assert!(!changed, "thermostats did not settle");

        for (z, (use_, state)) in zones.iter().zip(&states).enumerate() {
            match *state {
                State::Off => power[z] = S::zero(),
                State::HeatFull => power[z] = S::from_f64(use_.heat_max_w),
                State::CoolFull => power[z] = S::from_f64(-use_.cool_max_w),
                State::Heating(set) => {
                    power[z] = held_within(b[2 * z], 0.0, use_.heat_max_w);
                    b[2 * z] = S::from_f64(set) + offset;
                }
                State::Cooling(set) => {
                    power[z] = held_within(b[2 * z], -use_.cool_max_w, 0.0);
                    b[2 * z] = S::from_f64(set);
                }
            }
        }
        return b;
    }
    unreachable!("the last pass returns");
}

/// `q` unless it is beyond what the equipment gives.
fn held_within<S: Scalar>(q: S, least: f64, most: f64) -> S {
    if q.value() < least - SLACK {
        S::from_f64(least)
    } else if q.value() > most + SLACK {
        S::from_f64(most)
    } else {
        q
    }
}

/// Rounding allowed before a thermostat changes its mind, K or W.
const SLACK: f64 = 1e-9;

#[derive(Clone, Copy, PartialEq)]
enum State {
    Off,
    /// Holding this setpoint.
    Heating(f64),
    HeatFull,
    Cooling(f64),
    CoolFull,
}
