//! Reference houses.
//!
//! Floor area (56.5 m2), ceiling height and window areas by orientation are
//! "tipología 1", a detached one-storey house, from CDT/In-Data, *Usos finales
//! y curva de oferta de la conservación de la energía en el sector
//! residencial* (2019), p. 296. The rectangle's width, the layer build-ups,
//! the glazing and the occupants are our assumptions. Air leakage at 50 Pa is
//! the UBB / DECON UC measured mean by wall material.

use crate::materials::{
    AIR_GAP, BRICK, CEMENT_PLASTER, CONCRETE, FIBRE_CEMENT, GYPSUM_BOARD, METAL_SHEET, PLYWOOD_OSB,
};
use crate::{Glazing, Heater, HouseSpec, Layer, Source, usual_heater};

#[derive(Clone, Debug, PartialEq)]
pub struct HouseKind {
    pub id: &'static str,
    pub name_es: &'static str,
    pub name_en: &'static str,
    pub note_es: &'static str,
    pub note_en: &'static str,
    /// With the usual heater of Concepción; set `spec.heater` to the person's.
    pub spec: HouseSpec,
    pub source: Source,
}

const SOURCE: Source = Source {
    name: "CDT/In-Data 2019, tipología 1; UBB/DECON UC air leakage; assumed build-ups",
    url: "https://www.energia.gob.cl/sites/default/files/documentos/informe_final_caracterizacion_residencial_2018.pdf",
    date: "2026-12-28",
    assumed: true,
};

fn base(walls: Vec<Layer>, ach50: f64, ach50_range: (f64, f64), heater: Heater) -> HouseSpec {
    HouseSpec {
        floor_area_m2: 56.5,
        ceiling_height_m: 2.4,
        width_m: 8.5,
        front_azimuth_deg: 45.0,
        walls,
        ceiling: vec![Layer::new(GYPSUM_BOARD, 10.0)],
        roof: vec![Layer::new(METAL_SHEET, 0.5), Layer::new(PLYWOOD_OSB, 11.0)],
        floor: vec![Layer::new(CONCRETE, 100.0)],
        window_area_m2: [7.8, 3.8, 0.5, 5.4],
        // Single clear glass in an aluminium frame.
        glazing: Glazing { u: 5.8, shgc: 0.75 },
        door_area_m2: 1.9,
        ach50,
        ach50_range,
        occupants: 3.0,
        heater,
        other_indoor_flame: false,
        heated_fraction: 1.0,
        shared_sides: [false; 4],
        roof_exposed: true,
        floor_exposed: true,
    }
}

const SEMI_SOURCE: Source = Source {
    name: "CDT/In-Data 2019, tipología 5; UBB/DECON UC air leakage; assumed shape and build-ups",
    url: SOURCE.url,
    date: "2026-12-29",
    assumed: true,
};

const FLAT_SOURCE: Source = Source {
    name: "CDT/In-Data 2019, tipología 7; assumed shape, build-ups and air leakage",
    url: SOURCE.url,
    date: "2026-12-29",
    assumed: true,
};

/// Plastered brick, the same wall in every masonry home here.
fn brick_walls() -> Vec<Layer> {
    vec![Layer::new(CEMENT_PLASTER, 20.0), Layer::new(BRICK, 140.0)]
}

/// "Tipología 5", p. 300: 67.7 m2, 51.0 m2 of outside wall, one long side
/// shared. The window areas face north and south.
fn semi_detached(heater: Heater) -> HouseSpec {
    HouseSpec {
        floor_area_m2: 67.7,
        // Front, shared side and back give the surveyed outside wall.
        width_m: 7.8,
        front_azimuth_deg: 0.0,
        window_area_m2: [3.95, 0.0, 1.44, 0.0],
        shared_sides: [false, true, false, false],
        ..base(brick_walls(), 11.8, (8.0, 16.0), heater)
    }
}

/// "Tipología 7", p. 302: 64.4 m2, between other flats, one facade with 16.3 m2
/// of window facing north and 5.7 m2 of wall. The door opens indoors.
fn flat(heater: Heater) -> HouseSpec {
    HouseSpec {
        floor_area_m2: 64.4,
        ceiling_height_m: 2.6,
        // (16.3 + 5.7) m2 of facade over the height.
        width_m: 8.46,
        front_azimuth_deg: 0.0,
        window_area_m2: [16.3, 0.0, 0.0, 0.0],
        door_area_m2: 0.0,
        shared_sides: [false, true, true, true],
        roof_exposed: false,
        floor_exposed: false,
        ..base(brick_walls(), 11.8, (8.0, 16.0), heater)
    }
}

pub fn houses() -> Vec<HouseKind> {
    let heater = usual_heater("concepcion").heater;
    vec![
        HouseKind {
            id: "brick",
            name_es: "Casa de ladrillo de un piso",
            name_en: "One-storey brick house",
            note_es: "56 m², sin aislación, ventanas de un vidrio.",
            note_en: "56 m², no insulation, single glazing.",
            spec: base(brick_walls(), 11.8, (8.0, 16.0), heater),
            source: SOURCE,
        },
        HouseKind {
            id: "timber",
            name_es: "Casa de madera o tabique de un piso",
            name_en: "One-storey timber-frame house",
            note_es: "56 m², sin aislación, se cuela más aire.",
            note_en: "56 m², no insulation, leakier.",
            spec: base(
                vec![
                    Layer::new(FIBRE_CEMENT, 6.0),
                    Layer::new(PLYWOOD_OSB, 11.0),
                    Layer::new(AIR_GAP, 90.0),
                    Layer::new(GYPSUM_BOARD, 12.5),
                ],
                24.6,
                (18.0, 30.0),
                heater,
            ),
            source: SOURCE,
        },
        HouseKind {
            id: "semi",
            name_es: "Casa pareada de ladrillo",
            name_en: "Semi-detached brick house",
            note_es: "68 m², un muro compartido con el vecino.",
            note_en: "68 m², one wall shared with the neighbour.",
            spec: semi_detached(heater),
            source: SEMI_SOURCE,
        },
        HouseKind {
            id: "flat",
            name_es: "Departamento con vecinos arriba y abajo",
            name_en: "Flat with neighbours above and below",
            note_es: "64 m², una sola fachada, ventanas al norte.",
            note_en: "64 m², one facade, windows facing north.",
            spec: flat(heater),
            source: FLAT_SOURCE,
        },
    ]
}
