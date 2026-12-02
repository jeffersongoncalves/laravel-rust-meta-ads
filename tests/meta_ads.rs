use laravel::Application;
use laravel::config::Env;
use laravel::http::client;
use laravel_rust_meta_ads::{MetaAds, MetaAdsConfig, MetaAdsError};
use serde_json::{Value, json};

fn meta() -> MetaAds {
    MetaAds::new(MetaAdsConfig {
        access_token: "tok".into(),
        ad_account_id: Some("123".into()),
        ..MetaAdsConfig::default()
    })
}

#[tokio::test]
async fn calls_the_graph_api() {
    Application::configure()
        .replace_env(Env::default())
        .create()
        .scope(async || {
            let http = client::fake().with("*", json!({ "data": [] }));
            let meta = meta();
            meta.campaigns(None).await.unwrap();
            meta.create_lookalike_audience("aud1", "BR", None, Some("act_999"))
                .await
                .unwrap();

            let sent = http.sent();
            assert!(
                sent[0]
                    .url()
                    .starts_with("https://graph.facebook.com/v18.0/act_123/campaigns?fields=")
            );
            assert_eq!(sent[0].header("authorization"), Some("Bearer tok"));
            assert!(sent[1].url().ends_with("/act_999/customaudiences"));
            let body: Value = sent[1].json().unwrap();
            assert_eq!(body["subtype"], "LOOKALIKE");
            assert_eq!(
                body["lookalike_spec"],
                r#"{"type":"similarity","country":"BR"}"#
            );
        })
        .await;
}

#[tokio::test]
async fn errors() {
    Application::configure()
        .replace_env(Env::default())
        .create()
        .scope(async || {
            let _http = client::fake().with(
                "*",
                client::response()
                    .status(400)
                    .json(json!({ "error": { "message": "Invalid OAuth access token." } })),
            );
            let Err(MetaAdsError::Api { message, .. }) = meta().accounts().await else {
                panic!("expected an API error");
            };
            assert_eq!(message, "Invalid OAuth access token.");
            assert!(matches!(
                MetaAds::default().campaigns(None).await,
                Err(MetaAdsError::MissingAdAccount)
            ));
        })
        .await;
}
