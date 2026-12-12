# Changelog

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
