//! Dstack TEE guest agent client.

mod client;
mod error;
mod types;

#[cfg(any(test, feature = "test-util"))]
pub mod testing;

pub use client::DstackClient;
pub use error::DstackError;
pub use types::*;

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_is_in_tee_when_socket_not_exists() {
        let client = DstackClient::new("/nonexistent/socket/path");
        assert!(!client.is_in_tee().await);
    }

    #[tokio::test]
    async fn test_get_app_info_when_socket_not_exists() {
        let client = DstackClient::new("/nonexistent/socket/path");
        let result = client.get_app_info().await;
        assert!(result.is_err());
        assert!(matches!(result, Err(DstackError::SocketNotFound(_))));
    }

    #[tokio::test]
    async fn test_get_quote_when_socket_not_exists() {
        let client = DstackClient::new("/nonexistent/socket/path");
        let result = client.get_quote(b"test data").await;
        assert!(result.is_err());
        assert!(matches!(result, Err(DstackError::SocketNotFound(_))));
    }

    #[tokio::test]
    async fn test_get_key_when_socket_not_exists() {
        let client = DstackClient::new("/nonexistent/socket/path");
        let result = client.get_key("/test/path", None).await;
        assert!(result.is_err());
        assert!(matches!(result, Err(DstackError::SocketNotFound(_))));
    }

    #[tokio::test]
    async fn test_get_ra_tls_cert_when_socket_not_exists() {
        let client = DstackClient::new("/nonexistent/socket/path");
        let result = client.get_ra_tls_cert().await;
        assert!(result.is_err());
        assert!(matches!(result, Err(DstackError::SocketNotFound(_))));
    }

    #[test]
    fn test_app_info_deserialization() {
        let json = r#"{
            "app_id": "test-app",
            "compose_hash": "abc123",
            "instance_id": "instance-1",
            "custom_field": "extra"
        }"#;

        let info: AppInfo = serde_json::from_str(json).unwrap();
        assert_eq!(info.app_id, Some("test-app".into()));
        assert_eq!(info.compose_hash, Some("abc123".into()));
        assert_eq!(info.instance_id, Some("instance-1".into()));
    }

    #[test]
    fn test_app_info_with_missing_fields() {
        let json = r#"{}"#;

        let info: AppInfo = serde_json::from_str(json).unwrap();
        assert!(info.app_id.is_none());
        assert!(info.compose_hash.is_none());
        assert!(info.instance_id.is_none());
    }

    #[test]
    fn test_quote_deserialization() {
        let json = r#"{
            "quote": "base64encodedquote",
            "report_data": "hexdata"
        }"#;

        let quote: Quote = serde_json::from_str(json).unwrap();
        assert_eq!(quote.quote, "base64encodedquote");
        assert_eq!(quote.report_data, Some("hexdata".into()));
    }

    #[test]
    fn get_key_request_serialization() {
        let request = GetKeyRequest {
            path: "signal-bot/prefs".into(),
            purpose: Some("encryption".into()),
        };
        let json: serde_json::Value = serde_json::to_value(&request).unwrap();
        assert_eq!(
            json,
            serde_json::json!({"path": "signal-bot/prefs", "purpose": "encryption"})
        );

        let request = GetKeyRequest {
            path: "p".into(),
            purpose: None,
        };
        assert_eq!(serde_json::to_string(&request).unwrap(), r#"{"path":"p"}"#);
    }

    #[test]
    fn get_key_response_deserialization() {
        let response: GetKeyResponse =
            serde_json::from_str(r#"{"key":"deadbeef","signature_chain":["aa","bb"]}"#).unwrap();
        assert_eq!(response.key, "deadbeef");
        assert_eq!(response.signature_chain, vec!["aa", "bb"]);

        let response: GetKeyResponse = serde_json::from_str(r#"{"key":"00"}"#).unwrap();
        assert!(response.signature_chain.is_empty());
    }

    #[test]
    fn test_ra_tls_cert_deserialization() {
        let json = r#"{"cert": "Y2VydGlmaWNhdGU="}"#;

        let cert: RaTlsCert = serde_json::from_str(json).unwrap();
        assert_eq!(cert.cert, "Y2VydGlmaWNhdGU=");
    }

    use testing::{mock_get_key, GetKeyBehavior, MockGuestAgent, MockGuestAgentConfig};

    async fn mock_with(get_key: GetKeyBehavior) -> MockGuestAgent {
        MockGuestAgent::start(MockGuestAgentConfig {
            get_key,
            ..Default::default()
        })
        .await
    }

    #[tokio::test]
    async fn happy_path_info_quote_key_and_cert() {
        let agent = MockGuestAgent::start(MockGuestAgentConfig::default()).await;
        let client = agent.client();

        assert!(client.is_in_tee().await);

        let info = client.get_app_info().await.unwrap();
        assert_eq!(info.app_id.as_deref(), Some("app-1"));
        assert_eq!(info.compose_hash.as_deref(), Some("hash-1"));

        let quote = client.get_quote(b"challenge-bytes").await.unwrap();
        assert_eq!(quote.quote, "cXVvdGU=");

        let cert = client.get_ra_tls_cert().await.unwrap();
        assert_eq!(cert, b"certificate-bytes");
    }

    #[tokio::test]
    async fn get_key_posts_path_and_returns_32_bytes() {
        let agent = mock_with(GetKeyBehavior::Derive([7; 32])).await;
        let client = agent.client();

        let key = client
            .get_key("signal-bot/prefs", Some("enc"))
            .await
            .unwrap();
        assert_eq!(key, mock_get_key(&[7; 32], "signal-bot/prefs"));

        let (path, body) = agent.requests().pop().unwrap();
        assert_eq!(path, "/GetKey");
        let body: serde_json::Value = serde_json::from_str(&body).unwrap();
        assert_eq!(
            body,
            serde_json::json!({"path": "signal-bot/prefs", "purpose": "enc"})
        );
    }

    #[tokio::test]
    async fn get_key_accepts_0x_prefix() {
        let raw = format!(r#"{{"key":"0x{}"}}"#, "ab".repeat(32));
        let agent = mock_with(GetKeyBehavior::Raw(raw)).await;
        assert_eq!(agent.client().get_key("p", None).await.unwrap(), [0xab; 32]);
    }

    #[tokio::test]
    async fn get_key_rejects_invalid_hex_and_wrong_length() {
        let agent = mock_with(GetKeyBehavior::Raw(r#"{"key":"not-hex"}"#.into())).await;
        let err = agent.client().get_key("p", None).await.unwrap_err();
        assert!(matches!(err, DstackError::KeyDerivation(_)));

        let agent = mock_with(GetKeyBehavior::Raw(r#"{"key":"deadbeef"}"#.into())).await;
        let err = agent.client().get_key("p", None).await.unwrap_err();
        assert!(matches!(err, DstackError::KeyDerivation(m) if m.contains("4 bytes")));
    }

    #[tokio::test]
    async fn get_key_missing_method_is_an_error() {
        let agent = mock_with(GetKeyBehavior::Missing).await;
        let err = agent.client().get_key("p", None).await.unwrap_err();
        assert!(err.to_string().contains("Service not found"));
        assert!(agent.client().get_encryption_key("p").await.is_err());
    }

    #[tokio::test]
    async fn encryption_key_is_domain_separated_and_per_path() {
        let agent = mock_with(GetKeyBehavior::Derive([9; 32])).await;
        let client = agent.client();

        let enc = client.get_encryption_key("a").await.unwrap();
        assert_eq!(enc, client.get_encryption_key("a").await.unwrap());
        assert_ne!(enc, client.get_key("a", None).await.unwrap());
        assert_ne!(enc, client.get_encryption_key("b").await.unwrap());
    }

    #[tokio::test]
    async fn error_status_carries_code_and_body() {
        let agent = mock_with(GetKeyBehavior::Missing).await;
        assert!(agent.socket_path().ends_with("dstack.sock"));
        let err = agent.client().get_key("p", None).await.unwrap_err();
        assert!(
            matches!(err, DstackError::QuoteGeneration(m) if m.contains("404") && m.contains("GetKey"))
        );
    }
}
