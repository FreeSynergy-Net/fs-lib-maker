# Changelog

## 0.0.1

Working version, only lightly tested, may change.

- `fs-lib-maker`: `MakeModel`, `FigureGenerator`, `Rigger` (`HumanoidRigger`), `Makers` registry, `NullMaker`, conformance kit behind the feature `conformance`.
- New public API of this version: `Being::BOX`, `Being::HUMANOID`, `Being::QUADRUPED`, `Being::WINGED`, `Being::fixed` (the kinds of being as constants), `GeneratorText` (a text that is never empty; `MakeModel::text` returns it instead of a bare `String`), `MakeError::NoText` (code `maker-no-text`), and the seventh kit rule `an-empty-recipe-says-the-defaults` (the text of a recipe with no values is the text of its defaults, so `NullMaker` never calls a box unknown). The kit has seven rules, the earlier sixth, renamed from `refuses-a-recipe-longer-than-its-parameters` because it adds unknown keys, being `refuses-many-unknown-keys-at-once`.
