//! The solver against solutions known in closed form.

use abrigo_thermal::model::{Building, Element, Layer, Leakage, Mixing, Outside, Surface, Zone};
use abrigo_thermal::scalar::{Dual, Scalar};
use abrigo_thermal::sim::{Hour, Options, Tune, ZoneHour, simulate};

const SIGMA: f64 = 5.670_374e-8;
/// Indoor convection of a wall, W/m²K.
const H_IN: f64 = 3.16;
/// Outdoor convection of a rough surface in still air, W/m²K.
const H_OUT: f64 = 12.49 - 4.63;

fn concrete(thickness: f64) -> Layer {
    Layer {
        thickness,
        conductivity: 1.13,
        density: 1400.0,
        specific_heat: 1000.0,
    }
}

fn insulation(thickness: f64) -> Layer {
    Layer {
        thickness,
        conductivity: 0.04,
        density: 12.0,
        specific_heat: 840.0,
    }
}

/// A room with one wall that neither radiates outdoors nor sees the sun.
fn one_wall(layers: Vec<Layer>, ach: f64, furniture: f64) -> Building {
    let mut wall = Surface::opaque(Element::Wall, 20.0, layers);
    wall.emissivity_out = 0.0;
    Building {
        zones: vec![Zone {
            volume: 50.0,
            furniture,
            leakage: Leakage::Constant(ach),
            buffer: false,
        }],
        surfaces: vec![wall],
        elevation: 0.0,
        mixing: Vec::new(),
    }
}

fn weather(outdoor: f64, use_: ZoneHour) -> impl FnMut(&mut Hour) {
    move |hour| {
        hour.outdoor_c = outdoor;
        hour.wind_ms = 0.0;
        hour.sky_ir = SIGMA * (outdoor + 273.15).powi(4);
        hour.zones[0] = use_;
    }
}

fn held_at(setpoint: f64) -> ZoneHour {
    ZoneHour {
        heat_setpoint: Some(setpoint),
        cool_setpoint: Some(setpoint),
        heat_max_w: 1e9,
        cool_max_w: 1e9,
        ..ZoneHour::default()
    }
}

#[test]
fn steady_loss_is_the_u_value() {
    let layers = vec![concrete(0.1), insulation(0.05)];
    let r = 1.0 / H_OUT + 0.1 / 1.13 + 0.05 / 0.04 + 1.0 / H_IN;
    let building = one_wall(layers, 0.5, 0.0);
    let mut fill = weather(0.0, held_at(20.0));
    let out = simulate::<f64>(
        &building,
        &Tune::default(),
        Options {
            substeps: 1,
            warmup_days: 0,
            ..Options::default()
        },
        24 * 60,
        |_, h| fill(h),
    );
    let last = out.last().unwrap();
    let wall = 20.0 * 20.0 / r;
    let air = 1.2 * 1005.0 * 50.0 * 0.5 / 3600.0 * 20.0;
    assert!(
        (last.loss_w[0] - wall).abs() < 1e-6 * wall,
        "{}",
        last.loss_w[0]
    );
    assert!((last.inner_w[0] - wall).abs() < 1e-6 * wall);
    assert!((last.air_loss_w - air).abs() < 1e-9);
    assert!((last.heating_w - wall - air).abs() < 1e-6 * wall);
    assert!((last.air_c[0] - 20.0).abs() < 1e-12);
}

#[test]
fn a_room_without_mass_in_its_walls_cools_exponentially() {
    // Massless wall: the room is a single capacitance.
    let furniture = 2e6;
    let building = one_wall(vec![Layer::resistance(2.0)], 0.0, furniture);
    let conductance = 20.0 / (1.0 / H_OUT + 2.0 + 1.0 / H_IN);
    let capacitance = furniture + 1.2 * 1005.0 * 50.0;
    let mut fill = weather(0.0, ZoneHour::default());
    let out = simulate::<f64>(
        &building,
        &Tune::default(),
        Options {
            substeps: 60,
            warmup_days: 0,
            ..Options::default()
        },
        48,
        |_, h| fill(h),
    );
    // End-of-hour values are not exposed; compare the mean of each hour.
    let tau = capacitance / conductance;
    for (i, hour) in out.iter().enumerate() {
        let (a, b) = (i as f64 * 3600.0, (i + 1) as f64 * 3600.0);
        let mean = 15.0 * tau / 3600.0 * ((-a / tau).exp() - (-b / tau).exp());
        assert!(
            (hour.air_c[0] - mean).abs() < 0.02,
            "hour {i}: {} != {mean}",
            hour.air_c[0]
        );
    }
}

#[derive(Clone, Copy)]
struct C(f64, f64);
impl C {
    fn mul(self, o: C) -> C {
        C(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0)
    }
    fn add(self, o: C) -> C {
        C(self.0 + o.0, self.1 + o.1)
    }
    fn div(self, o: C) -> C {
        let d = o.0 * o.0 + o.1 * o.1;
        C(
            (self.0 * o.0 + self.1 * o.1) / d,
            (self.1 * o.0 - self.0 * o.1) / d,
        )
    }
    fn abs(self) -> f64 {
        self.0.hypot(self.1)
    }
}

type Matrix = [[C; 2]; 2];

fn product(a: Matrix, b: Matrix) -> Matrix {
    std::array::from_fn(|i| std::array::from_fn(|j| a[i][0].mul(b[0][j]).add(a[i][1].mul(b[1][j]))))
}

/// Heat-transfer matrix of one layer for a sinusoid of angular frequency `w`
/// (ISO 13786): maps (temperature, flux) on one face to the other.
fn layer_matrix(l: Layer, w: f64) -> Matrix {
    // γ = sqrt(iω/α)
    let k = (w * l.density * l.specific_heat / l.conductivity / 2.0).sqrt();
    let gamma = C(k, k);
    let x = k * l.thickness;
    let cosh = C(x.cosh() * x.cos(), x.sinh() * x.sin());
    let sinh = C(x.sinh() * x.cos(), x.cosh() * x.sin());
    let lg = C(l.conductivity, 0.0).mul(gamma);
    let neg = C(-1.0, 0.0);
    [[cosh, neg.mul(sinh).div(lg)], [neg.mul(sinh).mul(lg), cosh]]
}

fn film(h: f64) -> Matrix {
    [[C(1.0, 0.0), C(-1.0 / h, 0.0)], [C(0.0, 0.0), C(1.0, 0.0)]]
}

/// A daily sinusoid outdoors, room air held constant: the wall's flux into the
/// room has a closed-form amplitude and delay.
#[test]
fn periodic_conduction_matches_the_harmonic_solution() {
    for layers in [
        vec![concrete(0.2)],
        vec![concrete(0.1), insulation(0.06)],
        vec![insulation(0.06), concrete(0.1)],
    ] {
        let w = std::f64::consts::TAU / 86400.0;
        // From outdoor air to room air.
        let mut m = film(H_OUT);
        for l in &layers {
            m = product(layer_matrix(*l, w), m);
        }
        m = product(film(H_IN), m);
        // Room air swing is zero, so flux_in = response × outdoor swing.
        let response = m[1][0].add(C(-1.0, 0.0).mul(m[1][1].mul(m[0][0]).div(m[0][1])));
        let amplitude = response.abs() * 10.0 * 20.0;

        let building = one_wall(layers.clone(), 0.0, 0.0);
        let step = Options {
            substeps: 12,
            warmup_days: 0,
            ..Options::default()
        };
        let out = simulate::<f64>(&building, &Tune::default(), step, 24 * 30, |i, hour| {
            // The hour's value is the sinusoid at its middle.
            let t = (i as f64 + 0.5) * 3600.0;
            let outdoor = 10.0 * (w * t).sin();
            weather(outdoor, held_at(0.0))(hour);
        });
        // Fit the first harmonic of the last day of wall flux (out of the room).
        let day = &out[24 * 29..];
        let (mut s, mut c) = (0.0, 0.0);
        for (i, hour) in day.iter().enumerate() {
            let phase = w * (i as f64 + 0.5) * 3600.0;
            s += hour.inner_w[0] * phase.sin() / 12.0;
            c += hour.inner_w[0] * phase.cos() / 12.0;
        }
        // Holding each hour constant and averaging over it both scale a
        // sinusoid by sinc(ω·1h/2).
        let half = w * 1800.0;
        let sinc = half.sin() / half;
        let got = s.hypot(c) / (sinc * sinc);
        assert!(
            (got / amplitude - 1.0).abs() < 0.02,
            "{layers:?}: {got} W != {amplitude} W"
        );
        // loss = −flux_in; compare the delay in hours.
        let expected = (-response.1).atan2(-response.0);
        let measured = c.atan2(s);
        let hours = (measured - expected).sin().asin() / w / 3600.0;
        assert!(hours.abs() < 0.6, "{layers:?}: off by {hours} h");
    }
}

fn busy_building() -> Building {
    let mut b = one_wall(vec![concrete(0.1), insulation(0.05)], 0.7, 5e5);
    b.surfaces[0].emissivity_out = 0.9;
    let mut roof = Surface::opaque(Element::Roof, 25.0, vec![insulation(0.1)]);
    roof.emissivity_out = 0.9;
    let floor = Surface::opaque(Element::Floor, 25.0, vec![concrete(0.1)]);
    let window = Surface::window(
        4.0,
        3.0,
        abrigo_thermal::optics::Glazing {
            pane: abrigo_thermal::optics::Pane {
                extinction: 19.6,
                thickness: 0.003,
            },
            double: true,
            scale: 1.0,
        },
    );
    b.surfaces.extend([roof, floor, window]);
    b
}

/// Same weather, with a heater too large to saturate.
fn roomy_hour(i: usize, hour: &mut Hour) {
    busy_hour(i, hour);
    hour.zones[0].heat_max_w = 1e5;
}

fn busy_hour(i: usize, hour: &mut Hour) {
    let day = (i % 24) as f64 / 24.0 * std::f64::consts::TAU;
    hour.outdoor_c = 8.0 - 6.0 * day.cos() + (i as f64 / 100.0).sin();
    hour.wind_ms = 2.0 + (i % 7) as f64;
    hour.sky_ir = 300.0;
    for light in &mut hour.incident {
        light.beam = 400.0 * (-day.cos()).max(0.0);
        light.diffuse = 80.0 * (-day.cos()).max(0.0);
        light.cos_incidence = 0.7;
    }
    hour.zones[0] = ZoneHour {
        convective_w: 100.0,
        radiant_w: 150.0,
        heat_setpoint: (i % 24 < 9).then_some(19.0),
        cool_setpoint: Some(27.0),
        heat_max_w: 900.0,
        cool_max_w: 2000.0,
        heat_radiant_fraction: 0.4,
        heat_fixed_w: if i % 24 > 20 { 500.0 } else { 0.0 },
        ventilation_ach: 0.1,
        window_ach: 2.0,
        window_above_c: 20.0,
    };
}

#[test]
fn the_energy_balance_closes_every_step() {
    let out = simulate::<f64>(
        &busy_building(),
        &Tune::default(),
        Options::default(),
        24 * 20,
        busy_hour,
    );
    let worst = out.iter().map(|h| h.residual_w).fold(0.0, f64::max);
    assert!(worst < 1e-6, "{worst} W unaccounted");
    assert!(out.iter().any(|h| h.heating_w == 900.0), "limit never hit");
    assert!(out.iter().any(|h| h.solar_w > 0.0));
}

#[test]
fn dual_numbers_give_the_derivatives() {
    let run = |tune: Tune<f64>| -> f64 {
        simulate(
            &busy_building(),
            &tune,
            Options::default(),
            24 * 5,
            roomy_hour,
        )
        .iter()
        .map(|h| h.heating_w)
        .sum()
    };
    let tune = Tune {
        leakage: Dual::parameter(1.0, 0),
        conduction: [
            Dual::from_f64(1.0),
            Dual::parameter(1.0, 1),
            Dual::from_f64(1.0),
            Dual::from_f64(1.0),
        ],
        setpoint: Dual::<3>::parameter(0.0, 2),
    };
    let total = simulate(
        &busy_building(),
        &tune,
        Options::default(),
        24 * 5,
        roomy_hour,
    )
    .iter()
    .fold(Dual::<3>::zero(), |sum, h| sum + h.heating_w);

    assert_eq!(total.v, run(Tune::default()));
    let e = 1e-5;
    let bump = |index: usize, delta: f64| {
        let mut t = Tune::<f64>::default();
        match index {
            0 => t.leakage += delta,
            1 => t.conduction[1] += delta,
            _ => t.setpoint += delta,
        }
        run(t)
    };
    for (index, &exact) in total.d.iter().enumerate() {
        let numeric = (bump(index, e) - bump(index, -e)) / (2.0 * e);
        assert!(
            (exact - numeric).abs() < 1e-4 * numeric.abs(),
            "parameter {index}: {exact} != {numeric}"
        );
    }
}

/// A heated room sharing air with an unheated one that leaks outdoors: two
/// conductances in series.
#[test]
fn air_between_rooms_behaves_as_conductances_in_series() {
    let mut b = one_wall(vec![Layer::resistance(1e9)], 0.0, 0.0);
    let cold = Zone {
        leakage: Leakage::Constant(1.0),
        ..b.zones[0]
    };
    b.zones.push(cold);
    let mut inside = Surface::opaque(Element::Interior, 20.0, vec![Layer::resistance(1.0)]);
    inside.zone = 1;
    inside.outside = Outside::Adiabatic;
    b.surfaces.push(inside);
    b.mixing.push(Mixing {
        zones: (0, 1),
        flow: 0.02,
    });
    let out = simulate::<f64>(
        &b,
        &Tune::default(),
        Options {
            substeps: 1,
            warmup_days: 0,
            ..Options::default()
        },
        200,
        |_, hour| {
            hour.outdoor_c = 0.0;
            hour.sky_ir = SIGMA * 273.15f64.powi(4);
            hour.zones[0] = held_at(20.0);
            hour.zones[1] = ZoneHour::default();
        },
    );
    let last = out.last().unwrap();
    let mixing = 1.2 * 1005.0 * 0.02;
    let leak = 1.2 * 1005.0 * 50.0 / 3600.0;
    let series = 1.0 / (1.0 / mixing + 1.0 / leak);
    assert!(
        (last.heating_w - 20.0 * series).abs() < 1e-3,
        "{}",
        last.heating_w
    );
    assert!((last.air_c[1] - 20.0 * mixing / (mixing + leak)).abs() < 1e-6);
    assert!(last.residual_w < 1e-6);
}
