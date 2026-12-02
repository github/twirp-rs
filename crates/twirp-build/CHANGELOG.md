# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.10.2](https://github.com/github/twirp-rs/compare/twirp-build-v0.10.1...twirp-build-v0.10.2) - 2026-10-06

### Other

- Bump `prettyplease` from `0.2` to `0.3` and `syn` from `2.0` to `3.0` ([#359](https://github.com/github/twirp-rs/pull/359)).

## [0.10.1](https://github.com/github/twirp-rs/compare/twirp-build-v0.10.0...twirp-build-v0.10.1) - 2026-07-15

### Changed

- Change `Cargo.toml` license metadata from `license-file = "./LICENSE"` to `license = "MIT"` ([#318](https://github.com/github/twirp-rs/pull/318)).

## [0.10.0](https://github.com/github/twirp-rs/compare/twirp-build-v0.9.0...twirp-build-v0.10.0) - 2025-10-13

### Breaking

- Update `prost-build` from `0.13` to `0.14` ([#223](https://github.com/github/twirp-rs/pull/223)).

### Changed

- Use `syn::parse_quote!` for code generation to make build-time development easier ([#249](https://github.com/github/twirp-rs/pull/249)).

## [0.9.0](https://github.com/github/twirp-rs/compare/v0.8.0...twirp-build-v0.9.0) - 2025-07-31

See [the changelog for `twirp`](https://github.com/github/twirp-rs/blob/main/crates/twirp/CHANGELOG.md) for migration details.

### Breaking

- Unify generated client and server RPC traits into a single trait using `twirp::Request`, `twirp::Response`, and `twirp::TwirpErrorResponse` ([#212](https://github.com/github/twirp-rs/pull/212)).
- Generate the fully qualified service path automatically in `router()` so servers no longer need to manually nest routes by service FQN ([#221](https://github.com/github/twirp-rs/pull/221)).
- Remove the generated `SERVICE_FQN` constant to avoid upgrade confusion ([#222](https://github.com/github/twirp-rs/pull/222)).

### Added

- Generate `handler` modules implementing `twirp::client::DirectHandler` to support mocking and direct requests ([#220](https://github.com/github/twirp-rs/pull/220)).

### Other

- Swap `twirp` and `twirp-build` READMEs, update README content, and include the README in rustdoc ([#215](https://github.com/github/twirp-rs/pull/215), [#216](https://github.com/github/twirp-rs/pull/216), [#225](https://github.com/github/twirp-rs/pull/225)).

## [0.8.0](https://github.com/github/twirp-rs/releases/tag/v0.8.0) - 2025-04-24

- First official crates.io release of `twirp-build` ([#186](https://github.com/github/twirp-rs/pull/186)); see the [v0.8.0 release notes](https://github.com/github/twirp-rs/releases/tag/v0.8.0) for the full summary of changes from prior unofficial community releases.
