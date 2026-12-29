# First tasks

Five real gaps, each small enough for a first pull request.

1. **LZW decoding.** `u8_lzw.tif` is already among the fixtures and is rejected
   as unsupported. Decode it and check the pixels against the fixture formula.
2. **Striped files.** Only tiled TIFF is read. Treat each strip as a tile as
   wide as the image, and add GDAL fixtures for it.
3. **Tiles for a grid.** `Grid::average` needs the files that cover the grid and
   every caller works them out by hand. Add a function that lists the GLO-30
   tiles for `Grid::bounds`, with tests across the equator and Greenwich.
4. **Several bands.** Read one chosen band from a multi-band file.
5. **Size against error.** Measure the size of `terreno-tiles` output on a real
   GLO-30 window for several steps and publish the table, with the command that
   makes it.
