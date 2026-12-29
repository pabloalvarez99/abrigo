# Contributing

## Build and test

```sh
rustup target add wasm32-unknown-unknown
./ci.sh
```

It needs a stable Rust toolchain, Python 3 and `curl`. It checks formatting,
`THIRD_PARTY.md`, lints, tests and the WebAssembly build.

## Propose a change

Open an issue first if the change is large. Otherwise send a pull request with
one subject and `./ci.sh` passing.

- A change to a calculation (decoding, projection, averaging, compression) needs
  a test against something independent: an exact solution, another
  implementation or published values. Say which.
- A new dependency needs a reason and a permissive licence. Regenerate
  `THIRD_PARTY.md` with `python3 scripts/third_party.py`.
- A new data file needs a row in `DATA.md`. If its licence is unclear, it is not
  committed.

Regenerating the fixtures (`scripts/make_fixtures.py`) and comparing with GDAL
(`scripts/compare_gdal.py`) need the GDAL Python bindings.
