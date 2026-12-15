//! Signal CLI REST API client for registration operations.

use crate::error::ProxyError;
use reqwest::Client;
use serde::{Deserialize, Serialize};
use std::time::Duration;
use tracing::{debug, instrument, warn};
use urlencoding::encode;

/// One `GET /v1/accounts` entry. signal-cli-rest-api returned bare numbers
/// (`["+1…"]`) and now returns objects (`[{"number": "+1…", "aci": "…"}]`). A
/// phone-numberless account has an empty or null `number` and is addressed by
/// its ACI, which the API accepts wherever it takes a number. Accept both shapes.
#[derive(Debug, Clone, Deserialize)]
#[serde(untagged)]
pub enum AccountEntry {
    Number(String),
    Object {
        /// Required key, null allowed: an object without `number` (a future format
        /// change) fails to parse loudly instead of silently yielding no accounts.
        #[serde(deserialize_with = "Option::deserialize")]
        number: Option<String>,
        #[serde(default)]
        aci: Option<String>,
    },
}

impl AccountEntry {
    /// The identifier to address the account by: its phone number, or its ACI
    /// when it has no number. `None` when the entry carries neither.
    pub fn into_id(self) -> Option<String> {
        let non_empty = |s: Option<String>| s.filter(|s| !s.trim().is_empty());
        match self {
            Self::Number(n) => non_empty(Some(n)),
            Self::Object { number, aci } => non_empty(number).or_else(|| non_empty(aci)),
        }
    }
}

/// Signal CLI REST API client focused on registration operations.
#[derive(Clone)]
pub struct SignalRegistrationClient {
    client: Client,
    base_url: String,
}

impl SignalRegistrationClient {
    /// Create a new Signal registration client.
    pub fn new(base_url: impl Into<String>) -> Result<Self, ProxyError> {
        let client = Client::builder()
            .timeout(Duration::from_secs(30))
            .build()
            .map_err(|e| ProxyError::Internal(format!("Failed to create HTTP client: {}", e)))?;

        Ok(Self {
            client,
            base_url: base_url.into(),
        })
    }

    /// Check if the Signal API is healthy.
    pub async fn health_check(&self) -> bool {
        self.client
            .get(format!("{}/v1/health", self.base_url))
            .send()
            .await
            .map(|r| r.status().is_success())
            .unwrap_or(false)
    }

    /// Start linking signal-cli as a secondary device of an existing account and
    /// return the QR code to scan, as PNG bytes. signal-cli finishes the link in the
    /// background once the primary device scans it.
    #[instrument(skip(self))]
    pub async fn qrcode_link(&self, device_name: &str) -> Result<Vec<u8>, ProxyError> {
        let url = format!(
            "{}/v1/qrcodelink?device_name={}",
            self.base_url,
            encode(device_name)
        );
        let response = self
            .client
            .get(&url)
            .send()
            .await
            .map_err(|e| ProxyError::SignalApi(format!("Request failed: {}", e)))?;

        let status = response.status();
        if !status.is_success() {
            let error_text = response.text().await.unwrap_or_default();
            warn!(status = %status, error = %error_text, "QR code link request failed");
            return Err(ProxyError::SignalApi(format!(
                "QR code link failed ({}): {}",
                status, error_text
            )));
        }

        let bytes = response
            .bytes()
            .await
            .map_err(|e| ProxyError::SignalApi(format!("Failed to read QR code: {}", e)))?;
        debug!(bytes = bytes.len(), "QR code link generated");
        Ok(bytes.to_vec())
    }

    /// Initiate registration for a phone number.
    ///
    /// This triggers Signal to send a verification code via SMS or voice call.
    #[instrument(skip(self, captcha))]
    pub async fn register(
        &self,
        phone_number: &str,
        captcha: Option<&str>,
        use_voice: bool,
    ) -> Result<(), ProxyError> {
        let encoded_number = encode(phone_number);
        let url = format!("{}/v1/register/{}", self.base_url, encoded_number);

        // Build JSON body with captcha and use_voice
        let body = RegisterRequestBody {
            captcha: captcha.map(String::from),
            use_voice: Some(use_voice),
        };

        debug!(url = %url, use_voice = %use_voice, has_captcha = %captcha.is_some(), "Sending registration request");

        let response = self.client.post(&url).json(&body).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            warn!(status = %status, body = %body, "Signal registration failed");

            // Parse specific error types
            if body.contains("captcha") {
                return Err(ProxyError::SignalApi(
                    "CAPTCHA required. Please provide a captcha token.".to_string(),
                ));
            }

            return Err(ProxyError::SignalApi(format!(
                "Registration failed: {} - {}",
                status, body
            )));
        }

        debug!(phone_number = %phone_number, "Registration request sent successfully");
        Ok(())
    }

    /// Verify registration with the code received via SMS/voice.
    #[instrument(skip(self, code, pin))]
    pub async fn verify(
        &self,
        phone_number: &str,
        code: &str,
        pin: Option<&str>,
    ) -> Result<(), ProxyError> {
        let encoded_number = encode(phone_number);
        let encoded_code = encode(code);

        let mut url = format!(
            "{}/v1/register/{}/verify/{}",
            self.base_url, encoded_number, encoded_code
        );

        if let Some(p) = pin {
            url = format!("{}?pin={}", url, encode(p));
        }

        debug!(url = %url, "Sending verification request");

        let response = self.client.post(&url).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            warn!(status = %status, body = %body, "Signal verification failed");

            if body.contains("Invalid verification code") || body.contains("incorrect") {
                return Err(ProxyError::SignalApi(
                    "Invalid verification code".to_string(),
                ));
            }

            return Err(ProxyError::SignalApi(format!(
                "Verification failed: {} - {}",
                status, body
            )));
        }

        debug!(phone_number = %phone_number, "Verification successful");
        Ok(())
    }

    /// Unregister a phone number from Signal.
    #[instrument(skip(self))]
    pub async fn unregister(&self, phone_number: &str) -> Result<(), ProxyError> {
        let encoded_number = encode(phone_number);
        let url = format!("{}/v1/unregister/{}", self.base_url, encoded_number);

        debug!(url = %url, "Sending unregister request");

        let response = self.client.post(&url).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            warn!(status = %status, body = %body, "Signal unregister failed");

            return Err(ProxyError::SignalApi(format!(
                "Unregister failed: {} - {}",
                status, body
            )));
        }

        debug!(phone_number = %phone_number, "Unregister successful");
        Ok(())
    }

    /// Get account information for a registered number.
    #[instrument(skip(self))]
    pub async fn get_account(&self, phone_number: &str) -> Result<AccountInfo, ProxyError> {
        let encoded_number = encode(phone_number);
        let url = format!("{}/v1/accounts/{}", self.base_url, encoded_number);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(ProxyError::SignalApi(format!(
                "Get account failed: {} - {}",
                status, body
            )));
        }

        let account: AccountInfo = response.json().await.map_err(|e| {
            ProxyError::SignalApi(format!("Failed to parse account response: {}", e))
        })?;

        Ok(account)
    }

    /// List all registered accounts.
    #[instrument(skip(self))]
    pub async fn list_accounts(&self) -> Result<Vec<String>, ProxyError> {
        let url = format!("{}/v1/accounts", self.base_url);

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            return Err(ProxyError::SignalApi(format!(
                "List accounts failed: {} - {}",
                status, body
            )));
        }

        let entries: Vec<AccountEntry> = response.json().await.map_err(|e| {
            ProxyError::SignalApi(format!("Failed to parse accounts response: {}", e))
        })?;

        Ok(entries
            .into_iter()
            .filter_map(AccountEntry::into_id)
            .collect())
    }

    /// Update profile for a phone number.
    #[instrument(skip(self))]
    pub async fn update_profile(
        &self,
        phone_number: &str,
        name: Option<&str>,
        about: Option<&str>,
    ) -> Result<(), ProxyError> {
        let encoded_number = encode(phone_number);
        let url = format!("{}/v1/profiles/{}", self.base_url, encoded_number);

        let body = ProfileRequestBody {
            name: name.map(String::from),
            about: about.map(String::from),
        };

        debug!(url = %url, "Sending profile update request");

        let response = self.client.put(&url).json(&body).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            warn!(status = %status, body = %body, "Signal profile update failed");

            return Err(ProxyError::SignalApi(format!(
                "Profile update failed: {} - {}",
                status, body
            )));
        }

        debug!(phone_number = %phone_number, "Profile updated successfully");
        Ok(())
    }

    /// Set username for a phone number.
    #[instrument(skip(self))]
    pub async fn set_username(
        &self,
        phone_number: &str,
        username: &str,
    ) -> Result<UsernameInfo, ProxyError> {
        let encoded_number = encode(phone_number);
        let url = format!("{}/v1/accounts/{}/username", self.base_url, encoded_number);

        let body = UsernameRequestBody {
            username: username.to_string(),
        };

        debug!(url = %url, username = %username, "Sending set username request");

        let response = self.client.post(&url).json(&body).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            warn!(status = %status, body = %body, "Signal set username failed");

            return Err(ProxyError::SignalApi(format!(
                "Set username failed: {} - {}",
                status, body
            )));
        }

        let info: UsernameInfo = response.json().await.map_err(|e| {
            ProxyError::SignalApi(format!("Failed to parse username response: {}", e))
        })?;

        debug!(phone_number = %phone_number, username = ?info.username, "Username set successfully");
        Ok(info)
    }

    /// Delete username for a phone number.
    #[instrument(skip(self))]
    pub async fn delete_username(&self, phone_number: &str) -> Result<(), ProxyError> {
        let encoded_number = encode(phone_number);
        let url = format!("{}/v1/accounts/{}/username", self.base_url, encoded_number);

        debug!(url = %url, "Sending delete username request");

        let response = self.client.delete(&url).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            let body = response.text().await.unwrap_or_default();
            warn!(status = %status, body = %body, "Signal delete username failed");

            return Err(ProxyError::SignalApi(format!(
                "Delete username failed: {} - {}",
                status, body
            )));
        }

        debug!(phone_number = %phone_number, "Username deleted successfully");
        Ok(())
    }

    /// Get identity/fingerprint information for a phone number.
    /// Returns the safety number that users can compare with their Signal app.
    #[instrument(skip(self))]
    pub async fn get_identity(
        &self,
        phone_number: &str,
    ) -> Result<Option<IdentityInfo>, ProxyError> {
        let encoded_number = encode(phone_number);
        let url = format!("{}/v1/identities/{}", self.base_url, encoded_number);

        debug!(url = %url, "Fetching identity information");

        let response = self.client.get(&url).send().await?;

        if !response.status().is_success() {
            let status = response.status();
            // 404 is expected if no identity exists yet
            if status.as_u16() == 404 {
                return Ok(None);
            }
            let body = response.text().await.unwrap_or_default();
            warn!(status = %status, body = %body, "Signal get identity failed");
            return Err(ProxyError::SignalApi(format!(
                "Get identity failed: {} - {}",
                status, body
            )));
        }

        // Signal CLI returns an array of identities, we want our own identity (first one)
        let identities: Vec<IdentityInfo> = response.json().await.map_err(|e| {
            ProxyError::SignalApi(format!("Failed to parse identity response: {}", e))
        })?;

        // Find the identity for this phone number (the account's own identity)
        let own_identity = identities.into_iter().find(|i| i.number == phone_number);

        Ok(own_identity)
    }
}

/// Account information from Signal CLI API.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AccountInfo {
    pub number: String,
    #[serde(default)]
    pub uuid: Option<String>,
    #[serde(default)]
    pub username: Option<String>,
}

/// Request body for registration endpoint.
#[derive(Debug, Clone, Serialize)]
struct RegisterRequestBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    captcha: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    use_voice: Option<bool>,
}

/// Request body for profile update.
#[derive(Debug, Clone, Serialize)]
struct ProfileRequestBody {
    #[serde(skip_serializing_if = "Option::is_none")]
    name: Option<String>,
    #[serde(skip_serializing_if = "Option::is_none")]
    about: Option<String>,
}

/// Request body for username.
#[derive(Debug, Clone, Serialize)]
struct UsernameRequestBody {
    username: String,
}

/// Response from username endpoint.
#[derive(Debug, Clone, Deserialize)]
pub struct UsernameInfo {
    pub username: Option<String>,
    pub username_link: Option<String>,
}

/// Identity/fingerprint information from Signal CLI API.
#[derive(Debug, Clone, Deserialize)]
pub struct IdentityInfo {
    /// Phone number this identity belongs to
    pub number: String,
    /// Trust status (e.g., "TRUSTED_VERIFIED", "TRUSTED_UNVERIFIED")
    pub status: String,
    /// Fingerprint in hex format (e.g., "05 d1 6a 0a ...")
    pub fingerprint: String,
    /// Safety number for verification (e.g., "96616 40685 ...")
    pub safety_number: String,
    /// UUID of the account
    #[serde(default)]
    pub uuid: Option<String>,
}

#[cfg(test)]
mod tests {
    use super::*;
    use serde_json::json;
    use wiremock::matchers::{method, path, path_regex};
    use wiremock::{Mock, MockServer, ResponseTemplate};

    const PHONE: &str = "+14155551234";
    const PHONE_ENC: &str = "%2B14155551234";

    async fn client_on(server: &MockServer) -> SignalRegistrationClient {
        SignalRegistrationClient::new(server.uri()).unwrap()
    }

    #[test]
    fn test_client_creation() {
        let client = SignalRegistrationClient::new("http://localhost:8080");
        assert!(client.is_ok());
    }

    #[tokio::test]
    async fn health_check_success_and_failure() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/health"))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        let client = client_on(&server).await;
        assert!(client.health_check().await);

        let dead = SignalRegistrationClient::new("http://127.0.0.1:9").unwrap();
        assert!(!dead.health_check().await);
    }

    #[tokio::test]
    async fn register_success() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!("/v1/register/{PHONE_ENC}")))
            .respond_with(ResponseTemplate::new(201))
            .expect(1)
            .mount(&server)
            .await;

        client_on(&server)
            .await
            .register(PHONE, Some("captcha-token"), false)
            .await
            .unwrap();
    }

    #[tokio::test]
    async fn register_captcha_error() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!("/v1/register/{PHONE_ENC}")))
            .respond_with(ResponseTemplate::new(400).set_body_string("captcha required"))
            .mount(&server)
            .await;

        let err = client_on(&server)
            .await
            .register(PHONE, None, false)
            .await
            .unwrap_err();
        assert!(err.to_string().contains("CAPTCHA"));
    }

    #[tokio::test]
    async fn verify_success_and_invalid_code() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!("/v1/register/{PHONE_ENC}/verify/123456")))
            .respond_with(ResponseTemplate::new(200))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path(format!("/v1/register/{PHONE_ENC}/verify/000000")))
            .respond_with(ResponseTemplate::new(400).set_body_string("Invalid verification code"))
            .mount(&server)
            .await;

        let client = client_on(&server).await;
        client.verify(PHONE, "123456", Some("pin")).await.unwrap();
        let err = client.verify(PHONE, "000000", None).await.unwrap_err();
        assert!(err.to_string().contains("Invalid verification code"));
    }

    #[tokio::test]
    async fn unregister_success_and_failure() {
        let server = MockServer::start().await;
        Mock::given(method("POST"))
            .and(path(format!("/v1/unregister/{PHONE_ENC}")))
            .respond_with(ResponseTemplate::new(200))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path(format!("/v1/unregister/{PHONE_ENC}")))
            .respond_with(ResponseTemplate::new(500).set_body_string("boom"))
            .mount(&server)
            .await;

        let client = client_on(&server).await;
        client.unregister(PHONE).await.unwrap();
        assert!(client.unregister(PHONE).await.is_err());
    }

    #[tokio::test]
    async fn get_and_list_accounts() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("/v1/accounts/{PHONE_ENC}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "number": PHONE,
                "uuid": "uuid-1",
                "username": "bot.01"
            })))
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path("/v1/accounts"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([PHONE, "+15551234567"])))
            .mount(&server)
            .await;

        let client = client_on(&server).await;
        let account = client.get_account(PHONE).await.unwrap();
        assert_eq!(account.number, PHONE);
        assert_eq!(account.username.as_deref(), Some("bot.01"));
        let list = client.list_accounts().await.unwrap();
        assert_eq!(list.len(), 2);
    }

    #[tokio::test]
    async fn list_accounts_object_format() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path("/v1/accounts"))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([
                {"number": PHONE, "aci": "11111111-1111-4111-8111-111111111111"},
                {"number": "", "aci": "22222222-2222-4222-8222-222222222222"},
                {"number": null}
            ])))
            .mount(&server)
            .await;
        let client = client_on(&server).await;
        assert_eq!(
            client.list_accounts().await.unwrap(),
            vec![
                PHONE.to_string(),
                "22222222-2222-4222-8222-222222222222".to_string()
            ]
        );
    }

    #[tokio::test]
    async fn profile_and_username_ops() {
        let server = MockServer::start().await;
        Mock::given(method("PUT"))
            .and(path(format!("/v1/profiles/{PHONE_ENC}")))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;
        Mock::given(method("POST"))
            .and(path(format!("/v1/accounts/{PHONE_ENC}/username")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!({
                "username": "sigstack.12",
                "username_link": "https://signal.me/#eu/abc"
            })))
            .mount(&server)
            .await;
        Mock::given(method("DELETE"))
            .and(path(format!("/v1/accounts/{PHONE_ENC}/username")))
            .respond_with(ResponseTemplate::new(204))
            .mount(&server)
            .await;

        let client = client_on(&server).await;
        client
            .update_profile(PHONE, Some("Bot"), Some("hello"))
            .await
            .unwrap();
        let info = client.set_username(PHONE, "sigstack").await.unwrap();
        assert_eq!(info.username.as_deref(), Some("sigstack.12"));
        client.delete_username(PHONE).await.unwrap();
    }

    #[tokio::test]
    async fn get_identity_found_missing_and_error() {
        let server = MockServer::start().await;
        Mock::given(method("GET"))
            .and(path(format!("/v1/identities/{PHONE_ENC}")))
            .respond_with(ResponseTemplate::new(200).set_body_json(json!([{
                "number": PHONE,
                "status": "TRUSTED_VERIFIED",
                "fingerprint": "aa bb",
                "safety_number": "12345 67890",
                "uuid": "u1"
            }])))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path(format!("/v1/identities/{PHONE_ENC}")))
            .respond_with(ResponseTemplate::new(404))
            .up_to_n_times(1)
            .mount(&server)
            .await;
        Mock::given(method("GET"))
            .and(path_regex(r"/v1/identities/.*"))
            .respond_with(ResponseTemplate::new(500).set_body_string("fail"))
            .mount(&server)
            .await;

        let client = client_on(&server).await;
        let id = client.get_identity(PHONE).await.unwrap().unwrap();
        assert_eq!(id.safety_number, "12345 67890");
        assert!(client.get_identity(PHONE).await.unwrap().is_none());
        assert!(client.get_identity(PHONE).await.is_err());
    }
}
