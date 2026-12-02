# Changelog

All notable changes to this project will be documented in this file.

The format is based on [Keep a Changelog](https://keepachangelog.com/en/1.0.0/),
and this project adheres to [Semantic Versioning](https://semver.org/spec/v2.0.0.html).

## [Unreleased]

## [0.12.1](https://github.com/github/twirp-rs/compare/twirp-v0.12.0...twirp-v0.12.1) - 2026-12-02

### Other

- Merge remote-tracking branch 'origin/main' into agentic-autofix/fix-code-scanning-alerts
- Merge pull request #336 from github/itsibitzi/20260715-typesafe-client-construction
- Clarify custom client redirect configuration
- Document default client redirect behavior
- Disable redirects in default clients
- Make client construction typesafe

### Changed

- Disable redirects in default Twirp clients.

### Security

- Require `url` 2.5.9 or later to address [RUSTSEC-2026-0592](https://rustsec.org/advisories/RUSTSEC-2026-0592.html).

## [0.12.0](https://github.com/github/twirp-rs/compare/twirp-v0.11.1...twirp-v0.12.0) - 2026-10-06

### Other

- Reduce the size of TwirpErrorResponse ([#358](https://github.com/github/twirp-rs/pull/358))
- Fix a typo ([#323](https://github.com/github/twirp-rs/pull/323))

## [0.11.1](https://github.com/github/twirp-rs/compare/twirp-v0.11.0...twirp-v0.11.1) - 2026-07-15

### Other

- Make client kind explicit ([#335](https://github.com/github/twirp-rs/pull/335))
- Bump hyper from 1.10.0 to 1.10.1 ([#327](https://github.com/github/twirp-rs/pull/327))
- Combined Dependabot PRs 2026-05-02 ([#322](https://github.com/github/twirp-rs/pull/322))
- Change license metadata ([#318](https://github.com/github/twirp-rs/pull/318))

## [0.11.0](https://github.com/github/twirp-rs/compare/twirp-v0.10.1...twirp-v0.11.0) - 2026-04-10

### Other

- Map reqwest errors to semantically correct Twirp error codes ([#314](https://github.com/github/twirp-rs/pull/314))
- Allow different types on with_meta arguments ([#301](https://github.com/github/twirp-rs/pull/301))
- Combined Dependabot PRs 2026-02-09 ([#299](https://github.com/github/twirp-rs/pull/299))
- Combined Dependabot PRs for twirp-rs 2026-01-06 ([#291](https://github.com/github/twirp-rs/pull/291))
- Bump http from 1.3.1 to 1.4.0 ([#276](https://github.com/github/twirp-rs/pull/276))
- Bump hyper from 1.7.0 to 1.8.1 ([#274](https://github.com/github/twirp-rs/pull/274))
- Bump tokio from 1.47.1 to 1.48.0 ([#267](https://github.com/github/twirp-rs/pull/267))

## [0.10.1](https://github.com/github/twirp-rs/compare/twirp-v0.10.0...twirp-v0.10.1) - 2025-10-14

### Added

- Default headers work around ([#263](https://github.com/github/twirp-rs/pull/263))

## [0.10.0](https://github.com/github/twirp-rs/compare/twirp-v0.9.1...twirp-v0.9.2) - 2025-10-13

### Changed

- Move http client on twirp client build to it's own method. ([#261](https://github.com/github/twirp-rs/pull/261))
- update prost; prost-wkt[-build] doesn't have a release, yet ([#223](https://github.com/github/twirp-rs/pull/223))

## [0.9.1](https://github.com/github/twirp-rs/compare/twirp-v0.9.0...twirp-v0.9.1) - 2025-08-14

### Fixed

- Preserve HTTP version in twirp client response ([#235](https://github.com/github/twirp-rs/pull/235))

### Other

- Bump tokio from 1.46.1 to 1.47.1 ([#231](https://github.com/github/twirp-rs/pull/231))

## [0.9.0](https://github.com/github/twirp-rs/compare/twirp-build-v0.8.0...twirp-build-v0.9.0) - 2025-07-31

### Breaking

- Remove `SERVICE_FQN` to avoid upgrade confusion ([#222](https://github.com/github/twirp-rs/pull/222))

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

``` rust
let twirp_routes = haberdash::router(api_impl);
```

It is still canonical (but not required) to then nest with a `/twirp` prefix (the examples show this).

### Other

- Allow mocking out requests ([#220](https://github.com/github/twirp-rs/pull/220))
- Swap twirp and twirp-build readmes. Replace the repo readme with a symlink to twirp's readme. ([#215](https://github.com/github/twirp-rs/pull/215))
- Update the content of the readme ([#216](https://github.com/github/twirp-rs/pull/216))
- Include the readme in rustdoc ([#225](https://github.com/github/twirp-rs/pull/225))
