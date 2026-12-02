//! Meta (Facebook/Instagram) Marketing API client for Laravel for Rust: ad accounts, campaigns
//! (list, insights, create, status), ad sets, ads, custom and lookalike audiences.

use std::fmt;

use laravel::config::{Config, Env};
use laravel::container::Registrar;
use laravel::foundation::ServiceProvider;
use laravel::http::client::{self, PendingRequest};
use serde_json::{Value, json};

/// Package config, read from `META_*` env vars.
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct MetaAdsConfig {
    /// `META_ACCESS_TOKEN`.
    pub access_token: String,
    /// Default ad account, without `act_`. `META_AD_ACCOUNT_ID`.
    pub ad_account_id: Option<String>,
    /// `META_ADS_API_VERSION`, default `v18.0`.
    pub api_version: String,
}

impl Default for MetaAdsConfig {
    fn default() -> Self {
        Self {
            access_token: String::new(),
            ad_account_id: None,
            api_version: "v18.0".into(),
        }
    }
}

/// A failed call.
#[derive(Debug)]
pub enum MetaAdsError {
    /// No ad account id passed or configured.
    MissingAdAccount,
    /// Graph API error (`error.message`).
    Api {
        status: u16,
        message: String,
    },
    Http(client::Error),
}

impl fmt::Display for MetaAdsError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::MissingAdAccount => {
                f.write_str("ad_account_id required (pass explicitly or set META_AD_ACCOUNT_ID)")
            }
            Self::Api { status, message } => write!(f, "Meta API error ({status}): {message}"),
            Self::Http(error) => write!(f, "Meta request failed: {error}"),
        }
    }
}

impl std::error::Error for MetaAdsError {}

pub type Result<T> = std::result::Result<T, MetaAdsError>;

/// Meta Marketing API client.
#[derive(Debug, Clone, Default)]
pub struct MetaAds {
    config: MetaAdsConfig,
}

#[allow(clippy::missing_errors_doc)]
impl MetaAds {
    #[must_use]
    pub fn new(config: MetaAdsConfig) -> Self {
        Self { config }
    }

    fn http(&self) -> PendingRequest {
        PendingRequest::new()
            .base_url(format!(
                "https://graph.facebook.com/{}",
                self.config.api_version
            ))
            .token(&self.config.access_token)
            .accept_json()
    }

    fn account(&self, ad_account_id: Option<&str>) -> Result<String> {
        ad_account_id
            .or(self.config.ad_account_id.as_deref())
            .filter(|id| !id.is_empty())
            .map(|id| format!("/act_{}", id.trim_start_matches("act_")))
            .ok_or(MetaAdsError::MissingAdAccount)
    }

    async fn send(request: PendingRequest) -> Result<Value> {
        let response = request.send().await.map_err(MetaAdsError::Http)?;
        let body: Value = response.json().unwrap_or(Value::Null);
        if response.failed() {
            return Err(MetaAdsError::Api {
                status: response.status().as_u16(),
                message: body["error"]["message"]
                    .as_str()
                    .map_or_else(|| response.text().into_owned(), str::to_owned),
            });
        }
        Ok(body)
    }

    pub async fn get(&self, path: &str, fields: &str) -> Result<Value> {
        Self::send(self.http().get(path).query([("fields", fields)])).await
    }

    pub async fn post(&self, path: &str, data: Value) -> Result<Value> {
        Self::send(self.http().post(path).json(data)).await
    }

    pub async fn accounts(&self) -> Result<Value> {
        self.get("/me/adaccounts", "id,name,account_status").await
    }

    pub async fn campaigns(&self, ad_account_id: Option<&str>) -> Result<Value> {
        let account = self.account(ad_account_id)?;
        self.get(
            &format!("{account}/campaigns"),
            "id,name,status,objective,daily_budget",
        )
        .await
    }

    /// `date_preset` such as `last_7d`, `last_30d` (default), `this_month`.
    pub async fn campaign_insights(
        &self,
        campaign_id: &str,
        date_preset: Option<&str>,
    ) -> Result<Value> {
        let request = self.http().get(format!("/{campaign_id}/insights")).query([
            (
                "fields",
                "impressions,clicks,spend,actions,cost_per_action_type",
            ),
            ("date_preset", date_preset.unwrap_or("last_30d")),
        ]);
        Self::send(request).await
    }

    /// Create a campaign (default status `PAUSED`).
    pub async fn create_campaign(
        &self,
        name: &str,
        objective: &str,
        status: Option<&str>,
        ad_account_id: Option<&str>,
    ) -> Result<Value> {
        let account = self.account(ad_account_id)?;
        self.post(
            &format!("{account}/campaigns"),
            json!({ "name": name, "objective": objective, "status": status.unwrap_or("PAUSED"), "special_ad_categories": [] }),
        )
        .await
    }

    pub async fn update_campaign_status(&self, campaign_id: &str, status: &str) -> Result<Value> {
        self.post(&format!("/{campaign_id}"), json!({ "status": status }))
            .await
    }

    pub async fn ad_sets(&self, ad_account_id: Option<&str>) -> Result<Value> {
        let account = self.account(ad_account_id)?;
        self.get(
            &format!("{account}/adsets"),
            "id,name,status,targeting,daily_budget,bid_amount",
        )
        .await
    }

    pub async fn ads(&self, ad_set_id: &str) -> Result<Value> {
        self.get(&format!("/{ad_set_id}/ads"), "id,name,status,creative")
            .await
    }

    pub async fn audiences(&self, ad_account_id: Option<&str>) -> Result<Value> {
        let account = self.account(ad_account_id)?;
        self.get(
            &format!("{account}/customaudiences"),
            "id,name,approximate_count",
        )
        .await
    }

    /// Lookalike of a source audience in one country (ISO code).
    pub async fn create_lookalike_audience(
        &self,
        source_id: &str,
        country: &str,
        name: Option<&str>,
        ad_account_id: Option<&str>,
    ) -> Result<Value> {
        let account = self.account(ad_account_id)?;
        let spec = json!({ "type": "similarity", "country": country }).to_string();
        self.post(
            &format!("{account}/customaudiences"),
            json!({
                "name": name.unwrap_or("Lookalike Audience"),
                "subtype": "LOOKALIKE",
                "origin_audience_id": source_id,
                "lookalike_spec": spec,
            }),
        )
        .await
    }
}

/// Reads `META_*` env vars and registers a shared [`MetaAds`].
pub struct MetaAdsServiceProvider;

impl ServiceProvider for MetaAdsServiceProvider {
    fn config(&self, config: &mut Config, env: &Env) {
        config.set(MetaAdsConfig {
            access_token: env.get("META_ACCESS_TOKEN").unwrap_or_default(),
            ad_account_id: env
                .get::<String>("META_AD_ACCOUNT_ID")
                .filter(|id| !id.is_empty()),
            api_version: env
                .get("META_ADS_API_VERSION")
                .unwrap_or_else(|| MetaAdsConfig::default().api_version),
        });
    }

    fn register(&self, app: &mut Registrar) {
        let config = app.config().section::<MetaAdsConfig>().clone();
        app.instance(MetaAds::new(config));
    }
}
