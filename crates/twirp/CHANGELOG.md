# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/), and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

### Security

- Require `url` 2.5.9 or later to address [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592.html) ([#386](https://github.com/github/twirp-rs/pull/386)).

## [0.12.1](https://github.com/github/twirp-rs/compare/twirp-v0.12.0...twirp-v0.12.1) - 2026-12-02

### Changed

- Make `ClientBuilder` construction typesafe by parameterizing `ClientBuilder<T = Http>` by client mode (`Http` vs `Direct`), making it a compile-time error to call direct-only methods (`with_handler`, `with_handler_for_host`, `with_default_header`) on an HTTP builder (previously a runtime panic) or `with_http_client` on a direct builder (previously silently ignored); code that passes a `ClientBuilder::direct()` builder by concrete type may need updated type annotations ([#336](https://github.com/github/twirp-rs/pull/336)).
- Disable automatic HTTP redirects in default Twirp clients created with `Client::from_base_url` and `ClientBuilder::new` (`reqwest::redirect::Policy::none()`); pass a configured `reqwest::Client` via `ClientBuilder::with_http_client` or `Client::new` to use a different redirect policy ([#362](https://github.com/github/twirp-rs/pull/362)).

## [0.12.0](https://github.com/github/twirp-rs/compare/twirp-v0.11.1...twirp-v0.12.0) - 2026-10-06

### Breaking

- Reduce the size of `TwirpErrorResponse` by boxing its fields behind a private inner struct, making `code`, `msg`, and `meta` private and adding `code()`, `msg()`, and `meta()` accessor methods ([#358](https://github.com/github/twirp-rs/pull/358)).

## [0.11.1](https://github.com/github/twirp-rs/compare/twirp-v0.11.0...twirp-v0.11.1) - 2026-07-15

### Changed

- Make the internal client kind explicit (`Direct` vs `Http`), avoiding constructing a `reqwest::Client` for direct-mode clients ([#335](https://github.com/github/twirp-rs/pull/335)).
- Change `Cargo.toml` license metadata from `license-file = "./LICENSE"` to `license = "MIT"` ([#318](https://github.com/github/twirp-rs/pull/318)).

### Other

- Bump `hyper` from `1.8` to `1.10` ([#327](https://github.com/github/twirp-rs/pull/327)).
- Bump `tokio` from `1.49` to `1.52` ([#322](https://github.com/github/twirp-rs/pull/322)).

## [0.11.0](https://github.com/github/twirp-rs/compare/twirp-v0.10.1...twirp-v0.11.0) - 2026-04-10

### Breaking

- Bump `reqwest` (re-exported by `twirp`) from `0.12` to `0.13` ([#291](https://github.com/github/twirp-rs/pull/291)).

### Changed

- Map `reqwest::Error` values to semantically appropriate Twirp error codes (`InvalidArgument` for builder errors, `Internal` for redirect, body, and decode errors, and `Unavailable` for transient transport, connect, timeout, and request errors) instead of mapping all errors to `InvalidArgument` ([#314](https://github.com/github/twirp-rs/pull/314)).
- Allow different types implementing `ToString` for the key and value arguments of `TwirpErrorResponse::with_meta` ([#301](https://github.com/github/twirp-rs/pull/301)).

### Other

- Bump `http` from `1.3` to `1.4` ([#276](https://github.com/github/twirp-rs/pull/276)).
- Bump `hyper` from `1.7` to `1.8` ([#274](https://github.com/github/twirp-rs/pull/274)).
- Bump `tokio` from `1.47` to `1.49` ([#267](https://github.com/github/twirp-rs/pull/267), [#299](https://github.com/github/twirp-rs/pull/299)).

## [0.10.1](https://github.com/github/twirp-rs/compare/twirp-v0.10.0...twirp-v0.10.1) - 2025-10-14

### Added

- Add `ClientBuilder::with_default_header` to configure default request headers for direct-mode clients ([#263](https://github.com/github/twirp-rs/pull/263)).

## [0.10.0](https://github.com/github/twirp-rs/compare/twirp-v0.9.1...twirp-v0.10.0) - 2025-10-13

### Breaking

- Move `http_client` out of `ClientBuilder::new` into `ClientBuilder::with_http_client` so callers only supply a custom `reqwest::Client` when needed ([#261](https://github.com/github/twirp-rs/pull/261)).
- Update `prost` from `0.13` to `0.14` ([#223](https://github.com/github/twirp-rs/pull/223)).

### Other

- Bump `hyper` from `1.6` to `1.7` ([#248](https://github.com/github/twirp-rs/pull/248)).

## [0.9.1](https://github.com/github/twirp-rs/compare/twirp-v0.9.0...twirp-v0.9.1) - 2025-08-14

### Fixed

- Preserve HTTP version in Twirp client responses ([#235](https://github.com/github/twirp-rs/pull/235)).

### Other

- Bump `tokio` from `1.46` to `1.47` ([#231](https://github.com/github/twirp-rs/pull/231)).

## [0.9.0](https://github.com/github/twirp-rs/compare/v0.8.0...twirp-v0.9.0) - 2025-07-31

### Breaking

- Remove `SERVICE_FQN` to avoid upgrade confusion ([#222](https://github.com/github/twirp-rs/pull/222)).

#### Breaking: Allow custom headers and extensions for twirp clients and servers; unify traits; unify error type ([#212](https://github.com/github/twirp-rs/pull/212))

- No more `Context`. The same capabilities now exist via http request and response [Extensions](https://docs.rs/http/latest/http/struct.Extensions.html) and [Headers](https://docs.rs/http/latest/http/header/struct.HeaderMap.html).
- Clients and servers now share a single trait (the rpc interface).
- It is possible to set custom headers on requests (client side) and it's possible for server handlers to read request headers and set custom response headers.
- The same ☝🏻 is true for extensions to allow interactivity with middleware.
- All the above is accomplished by using `http::request::Request<In>` and `http::response::Response<Out>` where `In` and `Out` are the individual rpc message types.
- We have unified and simplified the error types. There is now just `TwirpErrorResponse` which models the [twirp error response spec](https://twitchtv.github.io/twirp/docs/spec_v7.html#error-codes).

#### Breaking: Generate service fqn ([#221](https://github.com/github/twirp-rs/pull/221))

Applications will need to remove any manual service nesting they are doing today.

In 0.8.0, server consumers of this library have to know how to properly construct the fully qualified service path by using `nest` on an `axum` `Router` like so:

```rust
let twirp_routes = Router::new()
        .nest(haberdash::SERVICE_FQN, haberdash::router(api_impl));
```

This is unnecessary in 0.9.0 (the generated `router` function for each service does that for you). Instead, you would write:

```rust
let twirp_routes = haberdash::router(api_impl);
```

It is still canonical (but not required) to then nest with a `/twirp` prefix (the examples show this).

### Added

- Allow mocking out requests via `ClientBuilder::direct()`, `DirectHandler`, and `RequestHandlers` ([#220](https://github.com/github/twirp-rs/pull/220)).

### Other

- Swap `twirp` and `twirp-build` READMEs and replace the repository README with a symlink to `twirp`'s README ([#215](https://github.com/github/twirp-rs/pull/215)).
- Update the content of the README ([#216](https://github.com/github/twirp-rs/pull/216)).
- Include the README in rustdoc ([#225](https://github.com/github/twirp-rs/pull/225)).
- Bump `tokio` from `1.44` to `1.46` ([#196](https://github.com/github/twirp-rs/pull/196), [#217](https://github.com/github/twirp-rs/pull/217)).

## [0.8.0](https://github.com/github/twirp-rs/releases/tag/v0.8.0) - 2025-04-24

- First official crates.io release of `twirp` ([#186](https://github.com/github/twirp-rs/pull/186)); see the [v0.8.0 release notes](https://github.com/github/twirp-rs/releases/tag/v0.8.0) for the full summary of changes from prior unofficial community releases.
