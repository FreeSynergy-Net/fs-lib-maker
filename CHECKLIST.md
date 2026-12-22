# Checklist of fs-lib-maker

- [x] M1 base: `MakeModel`, `FigureGenerator` + composed `Rigger`, registry, null maker, conformance kit (22.12.2026, local branch, rows and CI pending)
- [ ] CI callers (check, windows, release kind library) by `fs-release repo-init` once the tool bundle is on main
- [ ] Release 0.0.1 through the CI after an advisor row
- [ ] `Rigger` for imported VRM 1.0 / glTF models (same object, bone map by humanoid bone name)
- [ ] A made model passes the same model gate as an imported one (host side; check with C8)
- [x] (22.12.2026, `Being::BOX/HUMANOID/QUADRUPED/WINGED`, local branch c15/m1-cards) A named constant for the kind of being (`Being::BOX`, `Being::HUMANOID`) so no maker spells the name twice (Advisor4 card)
- [x] (22.12.2026, `GeneratorText`, never empty, local branch c15/m1-cards) A typed `GeneratorText` for what the drawing half reads, instead of a bare `String` from `text()` (Advisor4 card)
- [x] (22.12.2026, kit rule `refuses-a-recipe-longer-than-its-parameters`, local branch c15/m1-cards) Kit row: an over-long recipe (more values than parameters, or a key twice) is refused (Advisor4 card)
