# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.4.0](https://github.com/acpiccolo/R413D08-Controller/compare/v0.3.4...v0.4.0) - 2026-12-28

### Added

- Add daemon mode with MQTT integration

### Other

- *(deps)* update rumqttc-v4-next requirement from 0.34 to 0.35
- *(deps)* bump crate-ci/typos from 1.52.2 to 1.53.0
- Refactor to use async Tokio Modbus clients
- *(deps)* update flexi_logger requirement from 0.31 to 0.32
- *(deps)* bump crate-ci/typos from 1.52.0 to 1.52.2

## [0.3.4](https://github.com/acpiccolo/R413D08-Controller/compare/v0.3.3...v0.3.4) - 2026-11-16

### Other

- add slave option to tcp connection ([#98](https://github.com/acpiccolo/R413D08-Controller/pull/98))
- *(deps)* bump crate-ci/typos from 1.51.1 to 1.52.0
- *(deps)* bump crate-ci/typos from 1.50.3 to 1.51.1
- *(deps)* bump crate-ci/typos from 1.50.2 to 1.50.3
- *(deps)* bump crate-ci/typos from 1.50.1 to 1.50.2
- *(deps)* bump crate-ci/typos from 1.50.0 to 1.50.1
- *(deps)* bump crate-ci/typos from 1.49.0 to 1.50.0
- *(deps)* bump crate-ci/typos from 1.48.0 to 1.49.0
- *(deps)* bump crate-ci/typos from 1.47.2 to 1.48.0
- *(deps)* bump actions/checkout from 6 to 7
- *(deps)* bump crate-ci/typos from 1.47.0 to 1.47.2
- *(deps)* bump crate-ci/typos from 1.46.3 to 1.47.0
- *(deps)* bump crate-ci/typos from 1.46.2 to 1.46.3
- *(deps)* bump crate-ci/typos from 1.46.1 to 1.46.2
- *(deps)* bump crate-ci/typos from 1.46.0 to 1.46.1
- *(deps)* bump crate-ci/typos from 1.45.1 to 1.46.0

## [0.3.3](https://github.com/acpiccolo/R413D08-Controller/compare/v0.3.2...v0.3.3) - 2026-04-20

### Other

- *(deps)* bump crate-ci/typos from 1.45.0 to 1.45.1
- *(deps)* bump crate-ci/typos from 1.44.0 to 1.45.0
- *(deps)* bump crate-ci/typos from 1.43.5 to 1.44.0
- *(deps)* bump crate-ci/typos from 1.43.4 to 1.43.5
- *(deps)* bump crate-ci/typos from 1.43.3 to 1.43.4
- *(deps)* bump crate-ci/typos from 1.42.3 to 1.43.3
- *(deps)* bump crate-ci/typos from 1.42.1 to 1.42.3
- *(deps)* bump crate-ci/typos from 1.42.0 to 1.42.1
- *(deps)* bump crate-ci/typos from 1.41.0 to 1.42.0
- *(deps)* bump crate-ci/typos from 1.40.0 to 1.41.0
- *(deps)* bump crate-ci/typos from 1.39.2 to 1.40.0
- *(deps)* bump crate-ci/typos from 1.39.0 to 1.39.2
- *(deps)* bump actions/checkout from 5 to 6
- *(deps)* bump crate-ci/typos from 1.38.1 to 1.39.0
- *(deps)* update tokio-modbus requirement from 0.16 to 0.17

## [0.3.2](https://github.com/acpiccolo/R413D08-Controller/compare/v0.3.1...v0.3.2) - 2025-10-20

### Other

- update cocogitto-action to version 4
- *(deps)* bump crate-ci/typos from 1.37.2 to 1.38.1
- *(deps)* bump crate-ci/typos from 1.36.3 to 1.37.2
- *(deps)* bump crate-ci/typos from 1.36.2 to 1.36.3
- *(deps)* bump crate-ci/typos from 1.35.5 to 1.36.2
- improve feature description in lib.rs

## [0.3.1](https://github.com/acpiccolo/R413D08-Controller/compare/v0.3.0...v0.3.1) - 2025-08-28

### Other

- Enable doc_cfg feature for docs.rs builds

## [0.3.0](https://github.com/acpiccolo/R413D08-Controller/compare/v0.2.1...v0.3.0) - 2025-08-27

### Other

- upgrade dependency
- improve documentation and API ([#57](https://github.com/acpiccolo/R413D08-Controller/pull/57))
- *(deps)* bump crate-ci/typos from 1.35.4 to 1.35.5
- *(deps)* bump actions/checkout from 4 to 5
- *(deps)* bump crate-ci/typos from 1.35.3 to 1.35.4
- *(deps)* bump crate-ci/typos from 1.34.0 to 1.35.3
- fix clippy issues
- cleanup
- *(deps)* bump crate-ci/typos from 1.33.1 to 1.34.0
# Changelog
All notable changes to this project will be documented in this file. See [conventional commits](https://www.conventionalcommits.org/) for commit guidelines.

- - -

## [0.2.1](https://github.com/acpiccolo/R413D08-Controller/compare/v0.2.0...v0.2.1) - 2025-06-24

### Fixed

- fixed protocol address and port range check during deserialization

### Other

- enhance PortStates with panic checks, indexing, and iterator implementations; improve Address decoding and formatting
- improve set_timeout method in tokio synchronous Modbus client
- update README.md to clarify image description
- *(deps)* update flexi_logger requirement from 0.30 to 0.31
- *(deps)* bump crate-ci/typos from 1.32.0 to 1.33.1
- *(deps)* bump crate-ci/typos from 1.31.1 to 1.32.0
- add port display implementation
- removed command line example
- fix typo

## [0.2.0](https://github.com/acpiccolo/R413D08-Controller/compare/v0.1.1...v0.2.0) - 2025-04-29

### Other

- update Cargo.toml dependencies

## [v0.1.1](https://github.com/acpiccolo/R413D08-controller/compare/f6080b867a6631289dbad4fee81e2054df1fbdb1..v0.1.1) - 2025-04-29
#### Miscellaneous Chores
- revert "chore: update CHANGELOG.md" - ([f6080b8](https://github.com/acpiccolo/R413D08-controller/commit/f6080b867a6631289dbad4fee81e2054df1fbdb1)) - acpiccolo

- - -

## [v0.1.0](https://github.com/acpiccolo/R413D08-controller/compare/e8351627f58de1f473f1e0bd1f57ca1fa19b51ee..v0.1.0) - 2025-04-29
#### Build system
- create release-plz.yml - ([7698fa0](https://github.com/acpiccolo/R413D08-controller/commit/7698fa0b8596a50c57438840ebc926aadffe4a5b)) - acpiccolo
#### Miscellaneous Chores
- **(deps)** update flexi_logger requirement from 0.29 to 0.30 - ([6d93a7e](https://github.com/acpiccolo/R413D08-controller/commit/6d93a7e3a9bb61d4a1e99972ff6582be24e3e2da)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.31.0 to 1.31.1 - ([9f30564](https://github.com/acpiccolo/R413D08-controller/commit/9f305649a21550689cd0219f4e018d078b9565ff)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.30.2 to 1.31.0 - ([cc7d918](https://github.com/acpiccolo/R413D08-controller/commit/cc7d9182409678846d3532d9b3d4484827910b4f)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.30.1 to 1.30.2 - ([54d6617](https://github.com/acpiccolo/R413D08-controller/commit/54d661794f5c02f92ad1c71d5a38611de3703597)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.30.0 to 1.30.1 - ([89b505b](https://github.com/acpiccolo/R413D08-controller/commit/89b505b95a3964ab5c1424d68da2d39768ca098d)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.29.9 to 1.30.0 - ([79f9b45](https://github.com/acpiccolo/R413D08-controller/commit/79f9b459aa3a76f7b9b23f9bccf208f4596fa51c)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.29.7 to 1.29.9 - ([e016def](https://github.com/acpiccolo/R413D08-controller/commit/e016def5ee71c5f176baf0e6301af4e6084d024c)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.29.5 to 1.29.7 - ([4ae6fc2](https://github.com/acpiccolo/R413D08-controller/commit/4ae6fc22032856c4436bbe627b0ca27153555380)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.29.4 to 1.29.5 - ([f5d1662](https://github.com/acpiccolo/R413D08-controller/commit/f5d166201db357e02cf349f45a04a56c982da678)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.28.3 to 1.29.4 - ([daed175](https://github.com/acpiccolo/R413D08-controller/commit/daed175c3d6aecdfe5d8439a74ab6b85c3d30726)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.28.2 to 1.28.3 - ([3e0ca29](https://github.com/acpiccolo/R413D08-controller/commit/3e0ca29ba9da9de8991555b0715e59467d46e9bf)) - dependabot[bot]
- **(deps)** update tokio-modbus requirement from 0.15 to 0.16 - ([e6a3054](https://github.com/acpiccolo/R413D08-controller/commit/e6a3054ff3c0f2da6aa324c0740315cef23bc8df)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.28.1 to 1.28.2 - ([49d1dfd](https://github.com/acpiccolo/R413D08-controller/commit/49d1dfd59a4d7998e244f3a62af4f96883fbb577)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.27.3 to 1.28.1 - ([5463494](https://github.com/acpiccolo/R413D08-controller/commit/5463494bab6ce77a889ac418ed4514e082b3e996)) - dependabot[bot]
- **(deps)** update clap-verbosity-flag requirement from 2 to 3 (#30) - ([98c8ad7](https://github.com/acpiccolo/R413D08-controller/commit/98c8ad71fed082c47f92fc7b8696ec99a759020f)) - dependabot[bot]
- **(deps)** update thiserror requirement from 1 to 2 (#28) - ([41b4792](https://github.com/acpiccolo/R413D08-controller/commit/41b4792d2cce0b159c6376bdabf33c7e046d43b4)) - dependabot[bot]
- **(deps)** update tokio-modbus requirement from 0.14 to 0.15 - ([1b79b75](https://github.com/acpiccolo/R413D08-controller/commit/1b79b75249f5c4ce43ee579d237e4c2169fe45d5)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.27.0 to 1.27.3 - ([48af6e9](https://github.com/acpiccolo/R413D08-controller/commit/48af6e9632bd29e5666b0e1c8118165d0a14bee1)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.26.8 to 1.27.0 - ([e41dd5b](https://github.com/acpiccolo/R413D08-controller/commit/e41dd5ba5ad4ee403ced5d1cae9f85e391e99c17)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.26.0 to 1.26.8 - ([8ec5850](https://github.com/acpiccolo/R413D08-controller/commit/8ec5850660ace8e67c83d4e575b1f3ceb658e8db)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.25.0 to 1.26.0 - ([8925045](https://github.com/acpiccolo/R413D08-controller/commit/892504534ce9fa471c8f16dddec0419b037bc94d)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.24.6 to 1.25.0 - ([300c136](https://github.com/acpiccolo/R413D08-controller/commit/300c136e5764f2b7bb2320c1583b659d6bcf9725)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.24.5 to 1.24.6 - ([5f7dd04](https://github.com/acpiccolo/R413D08-controller/commit/5f7dd04070ca57d91edd4d0d3f2803bbd9e18853)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.24.3 to 1.24.5 - ([92bf454](https://github.com/acpiccolo/R413D08-controller/commit/92bf45470584174f0aae1534b4c6f2297f005132)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.24.1 to 1.24.3 - ([423dfaf](https://github.com/acpiccolo/R413D08-controller/commit/423dfaf8ebeffaa09a5ed920678a9895c5fe8e9c)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.23.6 to 1.24.1 - ([18acca8](https://github.com/acpiccolo/R413D08-controller/commit/18acca8024c994fe48537753d053aeeb560ef441)) - dependabot[bot]
- **(deps)** update flexi_logger requirement from 0.28 to 0.29 - ([1bd3e2b](https://github.com/acpiccolo/R413D08-controller/commit/1bd3e2b9489dc3d4cf48f208d4403ce16aef464a)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.23.5 to 1.23.6 - ([47db2c8](https://github.com/acpiccolo/R413D08-controller/commit/47db2c811a48eebb5f8367cf9508f8c30ca5a30f)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.23.2 to 1.23.5 - ([98d942a](https://github.com/acpiccolo/R413D08-controller/commit/98d942a99246772bd22445a2f5ae8640a2dfd90a)) - dependabot[bot]
- **(deps)** update tokio-modbus requirement from 0.11 to 0.14 - ([485d61e](https://github.com/acpiccolo/R413D08-controller/commit/485d61ebff13642b0415b6e5f064a79dfbe4e969)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.23.1 to 1.23.2 - ([e899bf7](https://github.com/acpiccolo/R413D08-controller/commit/e899bf70cde910fd8bc236750a02d84fabebfa61)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.22.9 to 1.23.1 - ([0a1b599](https://github.com/acpiccolo/R413D08-controller/commit/0a1b599933d385ca2ba4f0954b3cea8df163a68d)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.22.7 to 1.22.9 - ([e206288](https://github.com/acpiccolo/R413D08-controller/commit/e206288b97a13dd2a9a5f3770a4940afbf94d897)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.22.3 to 1.22.7 - ([91f78cd](https://github.com/acpiccolo/R413D08-controller/commit/91f78cdc95dd411d82e0db4bf5b7663c79700e65)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.21.0 to 1.22.3 - ([1b18d24](https://github.com/acpiccolo/R413D08-controller/commit/1b18d240f33810687a9751a54cfe721a32c5d6e9)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.20.10 to 1.21.0 - ([a52eac6](https://github.com/acpiccolo/R413D08-controller/commit/a52eac6b5345fd6962aa48f19d1eebee8051864c)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.20.9 to 1.20.10 - ([bbda128](https://github.com/acpiccolo/R413D08-controller/commit/bbda128104b1bc3ce032471534740d047b9f7ee1)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.20.8 to 1.20.9 - ([a5d2c1f](https://github.com/acpiccolo/R413D08-controller/commit/a5d2c1f6c1503b5f3da16e8fe5f838cacb6f9edf)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.20.4 to 1.20.8 - ([dd05171](https://github.com/acpiccolo/R413D08-controller/commit/dd0517137805974109dc117ffd83fec809206af2)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.19.0 to 1.20.4 - ([397e7a1](https://github.com/acpiccolo/R413D08-controller/commit/397e7a1a7a0309ae58388419a65f3f7774611a78)) - dependabot[bot]
- **(deps)** update tokio-modbus requirement from 0.11 to 0.12 - ([328ca7e](https://github.com/acpiccolo/R413D08-controller/commit/328ca7ed54471781c5a898e57e9335a48002f7a2)) - dependabot[bot]
- **(deps)** update flexi_logger requirement from 0.27 to 0.28 - ([5db1100](https://github.com/acpiccolo/R413D08-controller/commit/5db1100c796d3b5d12ae8775315b432e6f7957b1)) - dependabot[bot]
- **(deps)** bump crate-ci/typos from 1.18.2 to 1.19.0 - ([db54148](https://github.com/acpiccolo/R413D08-controller/commit/db541481c32c4b8c3864ab8bf4de8297436cc105)) - dependabot[bot]
- update CHANGELOG.md - ([0dcb37a](https://github.com/acpiccolo/R413D08-controller/commit/0dcb37a9e2b13a1993a262fab6496da044131d0a)) - acpiccolo
- create CHANGELOG.md - ([963c849](https://github.com/acpiccolo/R413D08-controller/commit/963c8499da41972ced4f3662f45fb4f8a5056f33)) - acpiccolo
- improved protocol - ([646a37d](https://github.com/acpiccolo/R413D08-controller/commit/646a37d7984b1e16ef584608e104feca01873ff3)) - acpiccolo
- update edition from 2021 to 2024 - ([1e53fd1](https://github.com/acpiccolo/R413D08-controller/commit/1e53fd1b75ce8763147e1f36d7cbf83845655195)) - acpiccolo
- Changed tokio error from Exception to ExceptionCode - ([87bcd2c](https://github.com/acpiccolo/R413D08-controller/commit/87bcd2c0f1f8cc0cb3bf9c3e4c00080a02752f02)) - acpiccolo
- changed command line argument "timeout" - ([2f8f294](https://github.com/acpiccolo/R413D08-controller/commit/2f8f294687b8276cda4edbfb297d9f62b054a05e)) - acpiccolo
- improved command line parsing - ([797d144](https://github.com/acpiccolo/R413D08-controller/commit/797d1440615128cf0ccf08c6b7caf826666bd87c)) - acpiccolo
- improved error handling - ([672caec](https://github.com/acpiccolo/R413D08-controller/commit/672caec74bbf5fa9b9fc90f3683d31c52218a236)) - acpiccolo
- Revert "chore(deps): update tokio-modbus requirement from 0.11 to 0.12" - ([4406836](https://github.com/acpiccolo/R413D08-controller/commit/4406836bf9635af3a7e3ff2aa26e6e7162b707e8)) - acpiccolo
- first commit - ([e835162](https://github.com/acpiccolo/R413D08-controller/commit/e8351627f58de1f473f1e0bd1f57ca1fa19b51ee)) - acpiccolo

