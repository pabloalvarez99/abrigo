# Changelog

## Unreleased

### Fixed: two ways abrigo could advise sealing a house it should not

Both are in `main` at 6c68ce4.

- **An electric heater, a flue answered «yes» and a stove drawing left at «I do
  not know».** Insulating the ceiling was allowed. With a certified stove or a
  salamander drawn it was refused. Not knowing which stove it is now refuses,
  and says so.
- **«I do not know which heater I have».** The page sent it as a paraffin
  heater, so a plan that replaced it could also seal the house. Nothing is
  sealed now, with or without a new heater, until someone says which it is.

The engine takes `"unknown"` for `heater` and for `woodStove`; both fixes need
the page to send it.
