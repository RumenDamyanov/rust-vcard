# rumenx-vcard

[![CI](https://github.com/RumenDamyanov/rust-vcard/actions/workflows/ci.yml/badge.svg)](https://github.com/RumenDamyanov/rust-vcard/actions/workflows/ci.yml)
[![CodeQL](https://github.com/RumenDamyanov/rust-vcard/actions/workflows/github-code-scanning/codeql/badge.svg)](https://github.com/RumenDamyanov/rust-vcard/actions/workflows/github-code-scanning/codeql)
[![Dependabot](https://github.com/RumenDamyanov/rust-vcard/actions/workflows/dependabot/dependabot-updates/badge.svg)](https://github.com/RumenDamyanov/rust-vcard/actions/workflows/dependabot/dependabot-updates)
[![codecov](https://codecov.io/gh/RumenDamyanov/rust-vcard/branch/master/graph/badge.svg)](https://codecov.io/gh/RumenDamyanov/rust-vcard)
[![crates.io](https://img.shields.io/crates/v/rumenx-vcard.svg)](https://crates.io/crates/rumenx-vcard)
[![docs.rs](https://docs.rs/rumenx-vcard/badge.svg)](https://docs.rs/rumenx-vcard)
[![License: MIT](https://img.shields.io/badge/license-MIT-blue.svg)](LICENSE.md)

`rumenx-vcard` builds vCard 3.0 and 4.0 documents in Rust. It checks emails, URLs, and required names when you set them. It does not read files, open sockets, or depend on a web framework. Your application writes the HTTP response.

This is a beta. It needs use in real projects before a stable 0.1.0. The crate targets Rust 1.85. Guides live in the [project wiki](https://github.com/RumenDamyanov/rust-vcard/wiki).

## vCard family

These packages generate vCards. Their call shapes differ, and this README says where.

- [php-vcard](https://github.com/RumenDamyanov/php-vcard) — PHP 8.3+
- [go-vcard](https://github.com/RumenDamyanov/go-vcard) — Go module, with Gin, Echo, Fiber, and Chi adapters
- [rust-vcard](https://github.com/RumenDamyanov/rust-vcard) — this crate

## Rust crates

These crates build documents. Each one has its own API.

- [rust-sitemap](https://github.com/RumenDamyanov/rust-sitemap) — XML, text, HTML, and Google News sitemaps
- [rust-feed](https://github.com/RumenDamyanov/rust-feed) — RSS 2.0, Atom 1.0, and JSON Feed 1.1
- [rust-calendar](https://github.com/RumenDamyanov/rust-calendar) — iCalendar events
- [rust-seo](https://github.com/RumenDamyanov/rust-seo) — meta tags, JSON-LD, and a deterministic score
- [rust-geolocation](https://github.com/RumenDamyanov/rust-geolocation) — Cloudflare country headers and language choice
- [rust-chatbot](https://github.com/RumenDamyanov/rust-chatbot) — conversation state and a model trait

## Differences from the other vCard packages

- `0.1.0-beta.1` is a prerelease. `cargo add rumenx-vcard` will not select it. Pin the beta version below.
- There is no framework adapter. The caller owns the response. This crate does not write the `.vcf` file.
- Lines use CRLF and fold at 75 octets. The Go package uses LF.
- A family name or a given name is required before `to_vcard`.
- An anniversary is stored on either version and written only for vCard 4.0.
- A photo is an absolute URL or base64 JPEG text. This crate does not read a photo from disk.
- Custom properties must start with `X-`.

## Install

```toml
[dependencies]
rumenx-vcard = "0.1.0-beta.1"
```

## A contact

```rust
use chrono::NaiveDate;
use rumenx_vcard::{Email, EmailKind, VCard, VCARD_MIME};

let mut card = VCard::new();
card.set_name(Some("Doe"), Some("Ada"), None, None, None)
    .unwrap()
    .add_email(Email {
        address: "ada@example.com".to_owned(),
        kind: Some(EmailKind::Work),
        preferred: true,
    })
    .unwrap()
    .set_birthday(NaiveDate::from_ymd_opt(1990, 5, 1).unwrap());

let body = card.to_vcard().unwrap();
let _mime = VCARD_MIME;
```

Serve the body as `text/vcard`. Use `Content-Disposition: attachment` when the response should download.

## Development

```bash
make quality
make coverage
```

`make quality` checks formatting, runs Clippy with warnings denied, and runs the tests. Coverage uses `cargo-tarpaulin`. `make audit` uses `cargo-audit`.

Publishing happens from a GitHub Release. The tag is `v0.1.0-beta.1` or `0.1.0-beta.1`, and the version after an optional `v` must match `Cargo.toml`. A bare tag push does not publish the crate. If the release was saved as a pre-release and the workflow did not start, open Actions, choose **Publish to crates.io**, run it from branch `master`, and enter that tag.

## License

MIT. See [LICENSE.md](LICENSE.md).
