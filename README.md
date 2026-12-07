![Laravel Rust GDPR Records](banners/laravel-rust-gdpr-records.png)

# Laravel Rust GDPR Records

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-gdpr-records?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-gdpr-records/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-gdpr-records/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-gdpr-records/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-gdpr-records?style=flat-square)](LICENSE.md)

GDPR records of processing activities (Art. 30) for [Laravel for Rust](https://laravel.com/rust): the controller, its EU representative (Art. 27), the data protection officer (Art. 37(7)) and each processing activity, joined with the personal data declared on the [laravel-rust-gdpr](https://github.com/jeffersongoncalves/laravel-rust-gdpr) models it processes. `gdpr:ropa` prints or exports the record, and `privacy_notice` renders a privacy notice (Arts. 13 and 14) from it, in English, German, Spanish or French.

Rust port of [jeffersongoncalves/laravel-gdpr-records](https://github.com/jeffersongoncalves/laravel-gdpr-records).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.
>
> This crate gives you tooling. It does not make you compliant on its own; the notice text needs legal review.

## Installation

```toml
[dependencies]
laravel-rust-gdpr = { git = "https://github.com/jeffersongoncalves/laravel-rust-gdpr" }
laravel-rust-gdpr-records = { git = "https://github.com/jeffersongoncalves/laravel-rust-gdpr-records" }
```

```rust
providers.add(GdprServiceProvider::new().model(
    ModelSpec::new("Customer", "customers")
        .field(Field::new("email"))
        .field(Field::new("health_notes").category(DataCategory::Special)),
));
providers.add(laravel_rust_gdpr_records::GdprRecordsServiceProvider); // migration + gdpr:ropa
```

| Env | |
|---|---|
| `GDPR_CONTROLLER_NAME` | Controller name, default `APP_NAME` |
| `GDPR_CONTROLLER_ADDRESS`, `GDPR_CONTROLLER_CONTACT` | Controller details (Art. 13(1)(a)) |
| `GDPR_REPRESENTATIVE_NAME`, `GDPR_REPRESENTATIVE_CONTACT` | Representative in the EU, for controllers outside it (Art. 27) |
| `GDPR_DPO_NAME`, `GDPR_DPO_EMAIL`, `GDPR_DPO_PHONE` | Data protection officer (Art. 37(7)) |
| `GDPR_SUPERVISORY_AUTHORITY`, `GDPR_SUPERVISORY_AUTHORITY_URL` | Where data subjects can complain (Art. 13(2)(d)) |

## Usage

```rust
use laravel_rust_gdpr::LegalBasis;
use laravel_rust_gdpr_records::{Activity, Locale, Recipient, Transfer, export, privacy_notice, register};

register(Activity {
    name: "Newsletter".into(),
    purpose: "Send product news".into(),
    legal_basis: Some(LegalBasis::Consent),
    data_subjects: vec!["Subscribers".into()],
    models: vec!["Customer".into()], // its declared columns join the record
    recipients: vec![Recipient { name: "Mailchimp".into(), role: Some("processor".into()) }],
    international_transfers: vec![Transfer { country: "United States".into(), mechanism: Some("standard_clauses".into()) }],
    retention: Some("Until you unsubscribe".into()),
    ..Activity::default()
}).await?;

export().await?;                                               // {"controller", "representative", "dpo", "activities": [..]}
let html = privacy_notice(Locale::De, Some("/privacy/requests")).await?; // <article class="gdpr-privacy-policy">
```

Roles: `processor`, `controller`, `public_authority`. Transfer mechanisms (Chapter V): `adequacy`, `standard_clauses`, `binding_corporate_rules`, `codes_certification`, `derogation`. Unknown values are shown as given. The notice adds the consent withdrawal sentence when an activity relies on consent, escapes every value, and is styled through its classes (`gdpr-privacy-policy`, `gdpr-dpo`).

```bash
your-app gdpr:ropa          # one line per activity; warns when no DPO email is set
your-app gdpr:ropa --json   # the full record
```

## Errors

Every function returns `laravel::Result` (a failed query is an error). Differences from the PHP package: the notice is a function returning HTML instead of a Blade component, with English, German, Spanish and French built in.

## Testing

```bash
cargo test
```

On Windows, run the database tests in Docker (`rust:1`); SQLite paths on `D:\` trip the test database.

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
