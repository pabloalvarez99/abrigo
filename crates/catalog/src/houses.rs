//! Reference houses.
//!
//! Floor area (56.5 m2), ceiling height and window areas by orientation are
//! "tipología 1", a detached one-storey house, from CDT/In-Data, *Usos finales
//! y curva de oferta de la conservación de la energía en el sector
//! residencial* (2019), p. 296. The rectangle's width, the layer build-ups,
//! the glazing and the occupants are our assumptions. Air leakage at 50 Pa is
//! the UBB / DECON UC measured mean by wall material.

use crate::materials::{
    ADOBE, AIR_GAP, BRICK, CEMENT_PLASTER, CONCRETE, FIBRE_CEMENT, GYPSUM_BOARD, METAL_SHEET,
    PLYWOOD_OSB,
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
        open_stove: false,
        doubtful_flue: false,
        unknown_heater: false,
        unnamed_stove: false,
        heated_fraction: 1.0,
        shared_sides: [false; 4],
        roof_exposed: true,
        floor_exposed: true,
        side_walls: [None, None, None, None],
        storeys: 1,
    }
}

const SEMI_SOURCE: Source = Source {
    name: "CDT/In-Data 2019, tipología 5; UBB/DECON UC air leakage; assumed shape and build-ups",
    url: SOURCE.url,
    date: "2026-12-29",
    assumed: true,
};

const FLAT_SOURCE: Source = Source {
    name: "CDT/In-Data 2019, tipología 7, turned; assumed shape, build-ups and air leakage",
    url: SOURCE.url,
    date: "2026-12-29",
    assumed: true,
};

const ADOBE_SOURCE: Source = Source {
    name: "CDT/In-Data 2019, adobe wall U 1.4; CTE catalogue conductivity; assumed thickness and air leakage",
    url: SOURCE.url,
    date: "2026-12-29",
    assumed: true,
};

const TWO_STOREY_SOURCE: Source = Source {
    name: "CDT/In-Data 2019, tipología 2; assumed shape, build-ups and air leakage",
    url: SOURCE.url,
    date: "2026-12-29",
    assumed: true,
};

const EXTENDED_SOURCE: Source = Source {
    name: "CDT/In-Data 2019 areas and wall types; which side is extended is assumed",
    url: SOURCE.url,
    date: "2026-12-29",
    assumed: true,
};

/// "Tipología 2", p. 297: two storeys of brick, 221.2 m2 in all, 199.8 m2 of
/// outside wall, windows to the north, south and east.
fn two_storey(heater: Heater) -> HouseSpec {
    HouseSpec {
        floor_area_m2: 221.2,
        ceiling_height_m: 2.85,
        storeys: 2,
        // The front that, at this floor area, gives the surveyed outside wall.
        width_m: 14.9,
        front_azimuth_deg: 0.0,
        window_area_m2: [28.7, 7.3, 16.4, 0.0],
        ..base(brick_walls(), 11.8, (8.0, 16.0), heater)
    }
}

/// Stud wall with no insulation, the same as the timber house.
fn stud_walls() -> Vec<Layer> {
    vec![
        Layer::new(FIBRE_CEMENT, 6.0),
        Layer::new(PLYWOOD_OSB, 11.0),
        Layer::new(AIR_GAP, 90.0),
        Layer::new(GYPSUM_BOARD, 12.5),
    ]
}

const CONCRETE_FLAT_SOURCE: Source = Source {
    name: "CDT/In-Data 2019, tipología 8; assumed air leakage and which sides are shared",
    url: SOURCE.url,
    date: "2026-12-29",
    assumed: true,
};

/// "Tipología 8", p. 303: a concrete corner flat of 109.7 m2 between floors,
/// 33.2 m2 of outside wall, windows north (9.8 m2) and west (12 m2). Those
/// areas at 2.6 m high give facades of 12.0 and 9.1 m.
fn concrete_flat(heater: Heater) -> HouseSpec {
    HouseSpec {
        floor_area_m2: 109.7,
        ceiling_height_m: 2.6,
        width_m: 12.03,
        front_azimuth_deg: 0.0,
        // 150 mm of concrete gives the survey's U of 3.8 W/m2K.
        ceiling: vec![Layer::new(CONCRETE, 150.0)],
        window_area_m2: [9.8, 0.0, 0.0, 12.0],
        door_area_m2: 0.0,
        shared_sides: [false, true, true, false],
        roof_exposed: false,
        floor_exposed: false,
        ..base(vec![Layer::new(CONCRETE, 150.0)], 11.8, (8.0, 16.0), heater)
    }
}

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

/// "Tipología 7", p. 302: 64.4 m2 between other flats, one facade with 16.3 m2
/// of window and 5.7 m2 of wall. The door opens indoors, and concrete slabs
/// separate it from the flats above and below. The survey's faces north; the
/// person picks which way theirs looks.
fn flat(front_azimuth_deg: f64, heater: Heater) -> HouseSpec {
    HouseSpec {
        floor_area_m2: 64.4,
        ceiling_height_m: 2.6,
        // (16.3 + 5.7) m2 of facade over the height.
        width_m: 8.46,
        front_azimuth_deg,
        ceiling: vec![Layer::new(CONCRETE, 150.0)],
        window_area_m2: [16.3, 0.0, 0.0, 0.0],
        door_area_m2: 0.0,
        shared_sides: [false, true, true, true],
        roof_exposed: false,
        floor_exposed: false,
        ..base(brick_walls(), 11.8, (8.0, 16.0), heater)
    }
}

// No north-facing flat: with no shade from other buildings and no window ever
// opened, the model keeps it at 25 C on a winter night without heating, which
// we do not believe.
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
            spec: base(stud_walls(), 24.6, (18.0, 30.0), heater),
            source: SOURCE,
        },
        HouseKind {
            id: "adobe",
            name_es: "Casa de adobe de un piso",
            name_en: "One-storey adobe house",
            note_es: "56 m², muros de unos 60 cm, sin aislación.",
            note_en: "56 m², walls about 60 cm thick, no insulation.",
            // 60 cm is what gives the survey's U of 1.4 W/m2K with that earth.
            spec: base(vec![Layer::new(ADOBE, 600.0)], 11.8, (8.0, 25.0), heater),
            source: ADOBE_SOURCE,
        },
        HouseKind {
            id: "extended",
            name_es: "Casa de ladrillo ampliada con tabique",
            name_en: "Brick house extended in timber frame",
            note_es: "56 m², el lado de atrás es de tabique sin aislación.",
            note_en: "56 m², the back side is uninsulated stud wall.",
            spec: HouseSpec {
                side_walls: [None, None, Some(stud_walls()), None],
                // Between the brick and the timber house; the join is unknown.
                ..base(brick_walls(), 15.0, (8.0, 30.0), heater)
            },
            source: EXTENDED_SOURCE,
        },
        HouseKind {
            id: "two-storey",
            name_es: "Casa de ladrillo de dos pisos",
            name_en: "Two-storey brick house",
            note_es: "221 m² en dos pisos, muchas ventanas al norte.",
            note_en: "221 m² on two floors, large north windows.",
            spec: two_storey(heater),
            source: TWO_STOREY_SOURCE,
        },
        HouseKind {
            id: "concrete-flat",
            name_es: "Departamento de hormigón, en esquina",
            name_en: "Concrete corner flat",
            note_es: "110 m², ventanas al norte y al poniente, vecinos arriba y abajo.",
            note_en: "110 m², windows north and west, neighbours above and below.",
            spec: concrete_flat(heater),
            source: CONCRETE_FLAT_SOURCE,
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
            id: "flat-east",
            name_es: "Departamento, ventanas al oriente",
            name_en: "Flat, windows facing east",
            note_es: "64 m², vecinos arriba, abajo y a los lados; una sola fachada.",
            note_en: "64 m², neighbours above, below and on both sides; one facade.",
            spec: flat(90.0, heater),
            source: FLAT_SOURCE,
        },
        HouseKind {
            id: "flat-west",
            name_es: "Departamento, ventanas al poniente",
            name_en: "Flat, windows facing west",
            note_es: "64 m², vecinos arriba, abajo y a los lados; una sola fachada.",
            note_en: "64 m², neighbours above, below and on both sides; one facade.",
            spec: flat(270.0, heater),
            source: FLAT_SOURCE,
        },
        HouseKind {
            id: "flat-south",
            name_es: "Departamento, ventanas al sur",
            name_en: "Flat, windows facing south",
            note_es: "64 m², vecinos arriba, abajo y a los lados; una sola fachada.",
            note_en: "64 m², neighbours above, below and on both sides; one facade.",
            spec: flat(180.0, heater),
            source: FLAT_SOURCE,
        },
    ]
}
