use abrigo_solar::{Array, cell_temperature};

#[test]
fn agrees_with_pvlib() {
    let mut rows = 0;
    for line in include_str!("pvlib_pv.csv").lines().skip(1) {
        let v: Vec<f64> = line.split(',').map(|f| f.parse().unwrap()).collect();
        let (poa, air, wind, rated) = (v[0], v[1], v[2], v[3]);
        assert!(
            (cell_temperature(poa, air, wind) - v[4]).abs() < 1e-3,
            "{line}"
        );
        let ac = Array::typical(rated).output(poa, air, wind);
        assert!((ac - v[5]).abs() < 0.05, "{line} -> {ac}");
        rows += 1;
    }
    assert_eq!(rows, 300);
}

#[test]
fn no_light_no_power() {
    assert_eq!(Array::typical(3000.0).output(0.0, 10.0, 2.0), 0.0);
}
