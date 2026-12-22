# fs-lib-maker

The base of the makers: how a model is made from parameters. One crate, `fs-lib-maker`.

- `MakeModel`: the base trait. A maker turns a typed `Recipe` (a kind of being plus whole-number parameters, never a mesh) into a model. This crate is the describing half: kinds, parameters with range and unit, check, reroll from a seed, text for the drawing half.
- `FigureGenerator`: a kind of `MakeModel` that makes beings; it carries a composed `Rigger`.
- `Rigger`: builds the skeleton of a being (VRM humanoid bone list). The import path of people's own models uses the same object.
- `Makers`: the registry; `NullMaker`: a labelled box of the given size, the fallback.
- `kit` (feature `conformance`): the rules every maker keeps; every wrapper crate runs them.

Not in here: drawing, storage (fs-module-maker), any foreign generator crate (one wrapper crate each, e.g. fs-lib-maker-symbios).

Working version, only lightly tested, may change. Plan: the maker cut (CUT-3d-games-and-makers). Open items: `CHECKLIST.md`.

Licence: MIT OR Apache-2.0.
