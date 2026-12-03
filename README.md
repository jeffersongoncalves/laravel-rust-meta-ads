![Laravel Rust Meta Ads](banners/laravel-rust-meta-ads.png)

# Laravel Rust Meta Ads

[![Release](https://img.shields.io/github/v/release/jeffersongoncalves/laravel-rust-meta-ads?style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-meta-ads/releases)
[![Tests](https://img.shields.io/github/actions/workflow/status/jeffersongoncalves/laravel-rust-meta-ads/tests.yml?branch=main&label=tests&style=flat-square)](https://github.com/jeffersongoncalves/laravel-rust-meta-ads/actions/workflows/tests.yml)
[![License](https://img.shields.io/github/license/jeffersongoncalves/laravel-rust-meta-ads?style=flat-square)](LICENSE.md)

Meta (Facebook and Instagram) Marketing API client for [Laravel for Rust](https://laravel.com/rust). It covers:

- ad accounts;
- campaigns: list, insights, create and change status;
- ad sets and ads;
- custom and lookalike audiences.

Built on the framework's HTTP client — `laravel::http::client::fake()` works in your tests.

Rust port of [jeffersongoncalves/laravel-meta-ads](https://github.com/jeffersongoncalves/laravel-meta-ads).

> Laravel for Rust is in beta (0.x). This crate follows it and may break with it until 1.0.

## Installation

```toml
[dependencies]
laravel-rust-meta-ads = { git = "https://github.com/jeffersongoncalves/laravel-rust-meta-ads" }
```

```rust
Application::configure()
    .with_providers(|providers| {
        providers.add(laravel_rust_meta_ads::MetaAdsServiceProvider);
    })
```

## Configuration

| Env | Default | Meaning |
|---|---|---|
| `META_ACCESS_TOKEN` | — | System-user or user access token |
| `META_AD_ACCOUNT_ID` | — | Default ad account (with or without `act_`) |
| `META_ADS_API_VERSION` | `v18.0` | Graph API version |

## Usage

```rust
use laravel::container::Inject;
use laravel_rust_meta_ads::{MetaAds, MetaAdsError};

async fn example(meta: Inject<MetaAds>) -> Result<(), MetaAdsError> {
    meta.accounts().await?;
    meta.campaigns(None).await?;
    meta.campaign_insights("120200000000", Some("last_7d")).await?;
    meta.create_campaign("Black Friday", "OUTCOME_SALES", None, None).await?; // PAUSED by default
    meta.update_campaign_status("120200000000", "ACTIVE").await?;
    meta.ad_sets(None).await?;
    meta.ads("120200000001").await?;
    meta.audiences(None).await?;
    meta.create_lookalike_audience("238000000", "BR", Some("BR buyers 1%"), None).await?;
    Ok(())
}
```

Each account-scoped method takes an optional ad account id, which overrides `META_AD_ACCOUNT_ID`. Every call returns the Graph API JSON as `serde_json::Value`.

Errors:

- `MissingAdAccount`: no ad account id was passed or configured.
- `Api { status, message }`: the Graph API refused the call (`message` comes from `error.message`).
- `Http`: the request itself failed.

## Testing

```bash
cargo test
```

## License

The MIT License (MIT). See [LICENSE](LICENSE.md).
