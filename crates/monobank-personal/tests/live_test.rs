use monobank_personal::{JarClient, PublicClient};

#[tokio::test]
#[ignore]
async fn test_live_public() {
    let client = PublicClient::new();
    let rates = client.rates().await.unwrap();
    assert!(!rates.rates.is_empty());

    let key = client.server_key().await.unwrap();
    assert!(!key.key_id.is_empty());

    if let Ok(long_id) = std::env::var("LONG_JAR_ID") {
        let jar_client = JarClient::new();
        let jar = jar_client.by_long_id(&long_id).await.unwrap();
        assert_eq!(jar.id, long_id);
    }
}
