# terreno

Terrain heights from public data, in Rust, without GDAL. For people who write
tools that need the shape of the ground: where smoke, water or cold air goes.

- `terreno-cog` reads cloud-optimized GeoTIFF over HTTP ranges: tiled TIFF and
  BigTIFF, single band, uncompressed or DEFLATE, all three predictors. Only the
  header and the tiles under the requested window are downloaded.
- `terreno-height` averages Copernicus GLO-30 heights onto a metric grid, and
  converts between WGS84 and a local plane or UTM.
- `terreno-tiles` stores a height grid compactly with a known maximum error.

## Run it

You need stable Rust and, for URLs, `curl`. This prints the first 4 × 3 pixels of
one of the test files:

```console
$ cargo run -q -p terreno-cog --example dump -- \
    crates/cog/tests/data/i16_deflate.tif 0 0 0 4 3 2>/dev/null | od -An -tf4 -w16
           -3000           -2993           -2986           -2979
           -2869           -2861           -2853           -2845
           -2738           -2729           -2720           -2711
```

Mean height of 100 m cells in a 4 km square, from the public Copernicus bucket:

```rust
use terreno_cog::{Cog, Error, HttpSource};
use terreno_height::{Grid, LocalPlane, glo30_tile};

fn heights() -> Result<Vec<f32>, Error> {
    let (_, url) = glo30_tile(-72.59, -38.74);
    let file = Cog::open(HttpSource::new(url)?)?;
    let grid = Grid {
        plane: LocalPlane::new(-72.59, -38.74),
        x0: -2000.0,
        y0: -2000.0,
        dx: 100.0,
        nx: 40,
        ny: 40,
    };
    grid.average(&[file])
}
```

## How much to trust it

| What | Checked against |
| --- | --- |
| Decoding of every sample type, predictor, byte order and BigTIFF | files written by GDAL, pixel values from a formula (`scripts/make_fixtures.py`) |
| A real 3600 × 3600 Copernicus tile and its three overviews | GDAL, bit for bit (`scripts/compare_gdal.py`, run by hand) |
| UTM | PROJ, to 1 mm |
| Local plane | geodesic distances, to 5 cm in 11 km |
| Area averaging | a ramp whose cell means are known exactly |
| Truncated and corrupted input | must return an error, never panic |

The heights are as good as GLO-30: a surface model, with roofs and tree tops.

## What it does not do

No LZW or other codecs, no striped files, no multi-band files. It is not a
general GIS library and it gives no advice. Do not use it where a wrong height
puts someone at risk.

## Data and licences

Code: MIT. Heights from Copernicus DEM keep their own licence and need its
notices: [DATA.md](DATA.md). Dependencies: [THIRD_PARTY.md](THIRD_PARTY.md).

[Contributing](CONTRIBUTING.md) · [First tasks](docs/first-tasks.md) ·
[Security](SECURITY.md) · [Español](README.es.md)
