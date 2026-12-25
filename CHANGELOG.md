# Changelog

## [1.2.0](https://github.com/StephaneTrebel/les-aventures-de-michel/compare/v1.1.1...v1.2.0) (2026-12-25)


### Features

* add dissolve shader when building a village ([3380a50](https://github.com/StephaneTrebel/les-aventures-de-michel/commit/3380a506110f599fe0a9a95d0c398ceebadeb8ae))


### Bug Fixes

* decouple input management systems (Esc vs B) ([806907d](https://github.com/StephaneTrebel/les-aventures-de-michel/commit/806907dfed914f90e893d31312e27868627f9b4d))

## [1.1.1](https://github.com/StephaneTrebel/les-aventures-de-michel/compare/v1.1.0...v1.1.1) (2026-12-12)


### Features

* **ci:** add release builds ([a7bf659](https://github.com/StephaneTrebel/les-aventures-de-michel/commit/a7bf659bbec6ec028d0afd235c853ddfaecbec75))

## [1.1.0](https://github.com/StephaneTrebel/les-aventures-de-michel/compare/v1.0.0...v1.1.0) (2026-12-11)

### Features

#### Save & Load

- You can now Save and Load game state into a `ron` file located in `dirs.data_dir` (see [dirs documetation](https://crates.io/crates/dirs))

#### Unit animation

- Unit movement is now animated 🏃💨

### Refactors

- Rework feedback text ("Game loaded !", "Game saved !", and other temporary messages)
- Rework game initialization to support both a cold start and a game load

### Bug Fixes

Lots.
