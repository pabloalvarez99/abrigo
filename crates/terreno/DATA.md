# Data

The licence of this repository's code is MIT. Data keeps its own licence, given
here. `scripts/third_party.py` copies the tables below into `THIRD_PARTY.md` and
fails if a committed data file has no row.

No downloaded data is committed.

## Files in this repository

| File | Origin | Date | Licence | Redistribute | Attribution |
|---|---|---|---|---|---|
| `crates/cog/tests/data/*.tif` | Synthetic, written by `scripts/make_fixtures.py` with GDAL | made 2026-12-28 | MIT | Yes | None |

## External sources (downloaded, not committed)

| Source | Used for | Date | Licence | Redistribute | Attribution |
|---|---|---|---|---|---|
| [Copernicus DEM GLO-30](https://registry.opendata.aws/copernicus-dem/), public S3 bucket, no key | Heights | checked 2026-12-28 | [Copernicus WorldDEM-30 licence](https://documentation.dataspace.copernicus.eu/APIs/SentinelHub/Data/DEM/resources/license/License-COPDEM-30.pdf) | Yes, including adaptations, with the notices below | Copernicus notices below |

A small set of tiles over some countries is not public. It is a surface model:
roofs and tree tops are included.

## Copernicus DEM notices

Anything published from GLO-30 must carry both texts (article 6 of the licence):

> produced using Copernicus WorldDEM-30 © DLR e.V. 2010-2014 and © Airbus
> Defence and Space GmbH 2014-2018 provided under COPERNICUS by the European
> Union and ESA; all rights reserved

> The organisations in charge of the Copernicus programme by law or by
> delegation do not incur any liability for any use of the Copernicus
> WorldDEM-30
