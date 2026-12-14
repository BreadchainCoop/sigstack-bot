//! TEE-encrypted persistent storage for the registry.

use super::Registry;
use crate::error::ProxyError;
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Key, Nonce,
};
use dstack_client::DstackClient;
use rand::RngCore;
use sha2::{Digest, Sha256};
use std::path::PathBuf;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::RwLock;
use tokio::fs;
use tracing::{debug, info, warn};

/// Key derivation path for registry encryption.
const KEY_DERIVATION_PATH: &str = "signal-registration-proxy/registry";

/// Nonce size for AES-GCM (96 bits = 12 bytes).
const NONCE_SIZE: usize = 12;

/// `.appinfo-bak` files older than this are deleted once the registry loads with GetKey.
const BACKUP_RETENTION: std::time::Duration = std::time::Duration::from_secs(30 * 24 * 60 * 60);

/// Legacy AppInfo key: SHA256(compose_hash || app_id || path).
fn appinfo_key(compose_hash: &str, app_id: &str) -> [u8; 32] {
    let mut hasher = Sha256::new();
    hasher.update(compose_hash.as_bytes());
    hasher.update(app_id.as_bytes());
    hasher.update(KEY_DERIVATION_PATH.as_bytes());
    hasher.finalize().into()
}

fn encrypt_blob(plaintext: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, ProxyError> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let mut nonce_bytes = [0u8; NONCE_SIZE];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let ciphertext = cipher.encrypt(Nonce::from_slice(&nonce_bytes), plaintext)?;
    let mut data = nonce_bytes.to_vec();
    data.extend(ciphertext);
    Ok(data)
}

fn decrypt_blob(data: &[u8], key: &[u8; 32]) -> Option<Vec<u8>> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    cipher
        .decrypt(Nonce::from_slice(&data[..NONCE_SIZE]), &data[NONCE_SIZE..])
        .ok()
}

/// TEE-encrypted persistent store for the registry.
pub struct EncryptedStore {
    dstack: DstackClient,
    storage_path: PathBuf,
    /// Save key: the dstack `GetKey` key once obtained (or a fixed test key). Never the
    /// public AppInfo key, so a failed GetKey call is retried on the next save.
    cached_key: RwLock<Option<[u8; 32]>>,
    /// True for [`Self::with_key`]: use only the fixed key, never dstack.
    fixed_key: bool,
    /// Set when the file exists but could not be read, decrypted or parsed at load. Blocks
    /// saves, so a boot that cannot read it never replaces the real registry with an empty one.
    save_blocked: AtomicBool,
}

impl EncryptedStore {
    /// Create a new encrypted store.
    pub fn new(dstack: DstackClient, storage_path: PathBuf) -> Self {
        Self {
            dstack,
            storage_path,
            cached_key: RwLock::new(None),
            fixed_key: false,
            save_blocked: AtomicBool::new(false),
        }
    }

    /// Create a new encrypted store with a pre-derived key.
    pub fn with_key(dstack: DstackClient, storage_path: PathBuf, key: [u8; 32]) -> Self {
        Self {
            dstack,
            storage_path,
            cached_key: RwLock::new(Some(key)),
            fixed_key: true,
            save_blocked: AtomicBool::new(false),
        }
    }

    /// Key for saving: dstack `GetKey` (bound to this app's KMS root key; stable across
    /// restarts and compose upgrades). Never falls back to the public AppInfo key.
    async fn save_key(&self) -> Result<[u8; 32], ProxyError> {
        if let Some(key) = *self.cached_key.read().unwrap() {
            return Ok(key);
        }
        let key = self
            .dstack
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .map_err(|e| {
                ProxyError::Encryption(format!("not saving the registry without the TEE key: {e}"))
            })?;
        *self.cached_key.write().unwrap() = Some(key);
        Ok(key)
    }

    /// The GetKey key (if dstack answers) plus labelled decrypt candidates. The legacy
    /// AppInfo key, SHA256(compose_hash || app_id || path), only reads old files.
    async fn decrypt_keys(
        &self,
    ) -> Result<(Option<[u8; 32]>, Vec<(&'static str, [u8; 32])>), ProxyError> {
        if self.fixed_key {
            let key = self.cached_key.read().unwrap().expect("fixed key");
            return Ok((Some(key), vec![("fixed key", key)]));
        }

        let mut candidates = Vec::new();
        let tee_key = match self.dstack.get_encryption_key(KEY_DERIVATION_PATH).await {
            Ok(key) => {
                candidates.push(("GetKey", key));
                Some(key)
            }
            Err(e) => {
                warn!("dstack GetKey unavailable for the registry: {}", e);
                None
            }
        };

        let app_info = match self.dstack.get_app_info().await {
            Ok(info) => info,
            Err(e) if !candidates.is_empty() => {
                warn!(
                    "dstack AppInfo unavailable; trying only the GetKey key: {}",
                    e
                );
                return Ok((tee_key, candidates));
            }
            Err(e) => {
                return Err(ProxyError::Encryption(format!(
                    "Failed to get AppInfo for key derivation: {}",
                    e
                )))
            }
        };
        let compose_hash = app_info.compose_hash.as_deref().unwrap_or("unknown");
        let app_id = app_info.app_id.as_deref().unwrap_or("unknown");
        candidates.push(("AppInfo compose_hash", appinfo_key(compose_hash, app_id)));

        Ok((tee_key, candidates))
    }

    /// Save the registry to encrypted persistent storage.
    ///
    /// File format: [12 bytes nonce][ciphertext with auth tag]
    pub async fn save(&self, registry: &Registry) -> Result<(), ProxyError> {
        if self.save_blocked.load(Ordering::SeqCst) {
            return Err(ProxyError::Encryption(format!(
                "not overwriting {:?}: it could not be read at load",
                self.storage_path
            )));
        }
        let key = self.save_key().await?;
        let data = encrypt_blob(&serde_json::to_vec(registry)?, &key)?;

        // Ensure parent directory exists
        if let Some(parent) = self.storage_path.parent() {
            fs::create_dir_all(parent).await?;
        }

        // Write atomically using temp file + rename
        let temp_path = self.storage_path.with_extension("tmp");
        fs::write(&temp_path, &data).await?;
        fs::rename(&temp_path, &self.storage_path).await?;

        debug!(
            "Saved encrypted registry ({} bytes) to {:?}",
            data.len(),
            self.storage_path
        );
        Ok(())
    }

    /// Load the registry from encrypted persistent storage.
    ///
    /// Returns an empty registry if the file doesn't exist. A file in the old AppInfo key is
    /// re-encrypted with the GetKey key (the old file is kept once as `.appinfo-bak`).
    pub async fn load(&self) -> Result<Registry, ProxyError> {
        // Check if file exists
        if !self.storage_path.exists() {
            info!(
                "Registry file not found at {:?}, starting with empty registry",
                self.storage_path
            );
            return Ok(Registry::new());
        }

        if std::fs::metadata(&self.storage_path).map(|m| m.len() < NONCE_SIZE as u64)? {
            warn!("Registry file too short, starting with empty registry");
            return Ok(Registry::new());
        }

        let result = self.read_existing().await;
        self.save_blocked.store(result.is_err(), Ordering::SeqCst);
        let (registry, data, used, tee_key) = result?;

        match tee_key {
            Some(tee_key) => {
                *self.cached_key.write().unwrap() = Some(tee_key);
                if used == tee_key {
                    self.prune_old_backup().await;
                } else {
                    // The registry is loaded either way; a failed migration retries next boot.
                    match self.migrate(&registry, &data).await {
                        Ok(()) => info!("Re-encrypted the registry with the GetKey key"),
                        Err(e) => warn!("Could not re-encrypt the registry: {}", e),
                    }
                }
            }
            None => {
                warn!("Loaded the registry with the AppInfo key; saves fail until GetKey works")
            }
        }
        Ok(registry)
    }

    /// Read, decrypt and parse an existing file.
    async fn read_existing(
        &self,
    ) -> Result<(Registry, Vec<u8>, [u8; 32], Option<[u8; 32]>), ProxyError> {
        let data = fs::read(&self.storage_path).await?;
        if data.len() < NONCE_SIZE {
            return Err(ProxyError::Encryption("registry file too short".into()));
        }

        let (tee_key, candidates) = self.decrypt_keys().await?;
        let Some((label, used, plaintext)) = candidates
            .into_iter()
            .find_map(|(label, key)| decrypt_blob(&data, &key).map(|p| (label, key, p)))
        else {
            return Err(ProxyError::Encryption(format!(
                "Failed to decrypt registry with any known key; saves to {:?} are blocked",
                self.storage_path
            )));
        };
        let registry: Registry = serde_json::from_slice(&plaintext)?;
        info!(
            "Loaded encrypted registry with {} records from {:?} ({})",
            registry.count(),
            self.storage_path,
            label
        );
        Ok((registry, data, used, tee_key))
    }

    fn backup_path(&self) -> PathBuf {
        let mut bak = self.storage_path.as_os_str().to_owned();
        bak.push(".appinfo-bak");
        PathBuf::from(bak)
    }

    /// Keep the old ciphertext as `.appinfo-bak` (atomically; overwritten on every migration,
    /// so it holds the newest pre-GetKey data), then save with the GetKey key.
    async fn migrate(&self, registry: &Registry, old: &[u8]) -> Result<(), ProxyError> {
        let bak = self.backup_path();
        let mut tmp = bak.as_os_str().to_owned();
        tmp.push(".tmp");
        let tmp = PathBuf::from(tmp);
        fs::write(&tmp, old).await?;
        fs::rename(&tmp, &bak).await?;
        self.save(registry).await
    }

    /// Delete `.appinfo-bak` once it is older than [`BACKUP_RETENTION`]: it is encrypted with
    /// the public-derived AppInfo key.
    async fn prune_old_backup(&self) {
        let bak = self.backup_path();
        let old_enough = std::fs::metadata(&bak)
            .and_then(|m| m.modified())
            .ok()
            .and_then(|t| t.elapsed().ok())
            .is_some_and(|age| age > BACKUP_RETENTION);
        if old_enough {
            match fs::remove_file(&bak).await {
                Ok(()) => info!("Deleted the expired pre-GetKey backup {:?}", bak),
                Err(e) => warn!("Could not delete {:?}: {}", bak, e),
            }
        }
    }

    /// Check if a registry file exists.
    pub fn exists(&self) -> bool {
        self.storage_path.exists()
    }
}

/// In-memory store for testing or when TEE is not available.
pub struct MemoryStore;

impl MemoryStore {
    /// "Save" does nothing for memory store.
    pub async fn save(&self, _registry: &Registry) -> Result<(), ProxyError> {
        debug!("Memory store: save is a no-op");
        Ok(())
    }

    /// "Load" returns an empty registry.
    pub async fn load(&self) -> Result<Registry, ProxyError> {
        debug!("Memory store: returning empty registry");
        Ok(Registry::new())
    }
}

/// Direct encryption/decryption with a known key (for testing).
#[cfg(test)]
pub mod testing {
    use super::*;

    /// Encrypt data with a known key (for testing).
    pub fn encrypt_with_key(data: &[u8], key: &[u8; 32]) -> Vec<u8> {
        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));

        let mut nonce_bytes = [0u8; NONCE_SIZE];
        rand::thread_rng().fill_bytes(&mut nonce_bytes);
        let nonce = Nonce::from_slice(&nonce_bytes);

        let ciphertext = cipher.encrypt(nonce, data).expect("encryption failed");

        let mut result = nonce_bytes.to_vec();
        result.extend(ciphertext);
        result
    }

    /// Decrypt data with a known key (for testing).
    pub fn decrypt_with_key(encrypted: &[u8], key: &[u8; 32]) -> Result<Vec<u8>, ProxyError> {
        if encrypted.len() < NONCE_SIZE {
            return Err(ProxyError::Encryption("Data too short".into()));
        }

        let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
        let nonce = Nonce::from_slice(&encrypted[..NONCE_SIZE]);
        let ciphertext = &encrypted[NONCE_SIZE..];

        cipher
            .decrypt(nonce, ciphertext)
            .map_err(|_| ProxyError::Encryption("Decryption failed".into()))
    }
}

/// Storage backend that works with or without TEE.
pub enum Store {
    /// TEE-encrypted file storage
    Encrypted(EncryptedStore),
    /// In-memory only (no persistence)
    Memory(MemoryStore),
}

impl Store {
    /// Create an encrypted store if TEE is available, otherwise memory store.
    pub async fn new(dstack: DstackClient, storage_path: PathBuf) -> Self {
        if dstack.is_in_tee().await {
            info!("Running in TEE, using encrypted persistent storage");
            Store::Encrypted(EncryptedStore::new(dstack, storage_path))
        } else {
            warn!("Not running in TEE, using in-memory storage (data will be lost on restart)");
            Store::Memory(MemoryStore)
        }
    }

    /// Force encrypted store (for testing with mock dstack).
    pub fn encrypted(dstack: DstackClient, storage_path: PathBuf) -> Self {
        Store::Encrypted(EncryptedStore::new(dstack, storage_path))
    }

    /// Force memory store.
    pub fn memory() -> Self {
        Store::Memory(MemoryStore)
    }

    /// Save the registry.
    pub async fn save(&self, registry: &Registry) -> Result<(), ProxyError> {
        match self {
            Store::Encrypted(s) => s.save(registry).await,
            Store::Memory(s) => s.save(registry).await,
        }
    }

    /// Load the registry.
    pub async fn load(&self) -> Result<Registry, ProxyError> {
        match self {
            Store::Encrypted(s) => s.load().await,
            Store::Memory(s) => s.load().await,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::registry::PhoneNumberRecord;

    #[test]
    fn test_encryption_round_trip() {
        let key = [0x42u8; 32]; // Test key
        let data = b"Hello, World!";

        let encrypted = testing::encrypt_with_key(data, &key);
        assert_ne!(encrypted, data); // Should be different
        assert!(encrypted.len() > data.len()); // Should be longer (nonce + tag)

        let decrypted = testing::decrypt_with_key(&encrypted, &key).unwrap();
        assert_eq!(decrypted, data);
    }

    #[test]
    fn test_encryption_different_keys() {
        let key1 = [0x42u8; 32];
        let key2 = [0x43u8; 32];
        let data = b"Secret data";

        let encrypted = testing::encrypt_with_key(data, &key1);

        // Should fail with wrong key
        let result = testing::decrypt_with_key(&encrypted, &key2);
        assert!(result.is_err());
    }

    #[test]
    fn test_encryption_tamper_detection() {
        let key = [0x42u8; 32];
        let data = b"Sensitive information";

        let mut encrypted = testing::encrypt_with_key(data, &key);

        // Tamper with the ciphertext
        if let Some(byte) = encrypted.last_mut() {
            *byte ^= 0xFF;
        }

        // Should fail because of authentication tag
        let result = testing::decrypt_with_key(&encrypted, &key);
        assert!(result.is_err());
    }

    #[test]
    fn test_registry_serialization_round_trip() {
        let mut registry = Registry::new();
        let record =
            PhoneNumberRecord::new_pending("+14155551234".into(), Some("secret"), None, None);
        registry.insert("+14155551234".into(), record);

        // Serialize
        let json = serde_json::to_vec(&registry).unwrap();

        // Encrypt
        let key = [0x42u8; 32];
        let encrypted = testing::encrypt_with_key(&json, &key);

        // Decrypt
        let decrypted = testing::decrypt_with_key(&encrypted, &key).unwrap();

        // Deserialize
        let restored: Registry = serde_json::from_slice(&decrypted).unwrap();

        assert!(restored.get("+14155551234").is_some());
        assert!(restored
            .get("+14155551234")
            .unwrap()
            .verify_ownership(Some("secret")));
    }

    #[test]
    fn test_memory_store_operations() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let store = MemoryStore;

            // Load returns empty registry
            let registry = store.load().await.unwrap();
            assert_eq!(registry.count(), 0);

            // Save is a no-op
            let mut registry = Registry::new();
            registry.insert(
                "+14155551234".into(),
                PhoneNumberRecord::new_pending("+14155551234".into(), None, None, None),
            );
            store.save(&registry).await.unwrap();

            // Load still returns empty (no persistence)
            let registry = store.load().await.unwrap();
            assert_eq!(registry.count(), 0);
        });
    }

    #[test]
    fn test_store_memory_variant() {
        let rt = tokio::runtime::Runtime::new().unwrap();
        rt.block_on(async {
            let store = Store::memory();

            let registry = store.load().await.unwrap();
            assert_eq!(registry.count(), 0);

            let mut registry = Registry::new();
            registry.insert(
                "+14155551234".into(),
                PhoneNumberRecord::new_pending("+14155551234".into(), None, None, None),
            );

            // Save succeeds
            store.save(&registry).await.unwrap();
        });
    }

    #[tokio::test]
    async fn encrypted_store_with_key_round_trip() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("registry.enc");
        let key = [0x11u8; 32];
        let dstack = DstackClient::new("/nonexistent");

        let store = EncryptedStore::with_key(dstack.clone(), path.clone(), key);
        assert!(!store.exists());

        let mut registry = Registry::new();
        registry.insert(
            "+14155551234".into(),
            PhoneNumberRecord::new_pending("+14155551234".into(), Some("secret"), None, None),
        );
        store.save(&registry).await.unwrap();
        assert!(store.exists());

        let loaded = EncryptedStore::with_key(dstack, path.clone(), key)
            .load()
            .await
            .unwrap();
        assert!(loaded
            .get("+14155551234")
            .unwrap()
            .verify_ownership(Some("secret")));

        // Missing file → empty registry
        let missing =
            EncryptedStore::with_key(DstackClient::new("/x"), dir.path().join("nope.enc"), key);
        assert_eq!(missing.load().await.unwrap().count(), 0);

        // Truncated file → empty registry
        std::fs::write(&path, b"short").unwrap();
        let truncated = EncryptedStore::with_key(DstackClient::new("/x"), path.clone(), key);
        assert_eq!(truncated.load().await.unwrap().count(), 0);

        // Wrong key → encryption error
        let path2 = dir.path().join("reg2.enc");
        EncryptedStore::with_key(DstackClient::new("/x"), path2.clone(), key)
            .save(&registry)
            .await
            .unwrap();
        let wrong = EncryptedStore::with_key(DstackClient::new("/x"), path2, [0x22u8; 32]);
        assert!(matches!(
            wrong.load().await.unwrap_err(),
            ProxyError::Encryption(_)
        ));
    }

    #[tokio::test]
    async fn store_new_falls_back_to_memory_outside_tee() {
        let store = Store::new(
            DstackClient::new("/nonexistent"),
            PathBuf::from("/tmp/unused.enc"),
        )
        .await;
        assert!(matches!(store, Store::Memory(_)));
    }

    use dstack_client::testing::{GetKeyBehavior, MockGuestAgent, MockGuestAgentConfig};

    async fn agent(get_key: GetKeyBehavior) -> MockGuestAgent {
        MockGuestAgent::start(MockGuestAgentConfig {
            get_key,
            ..Default::default()
        })
        .await
    }

    fn one_record() -> Registry {
        let mut registry = Registry::new();
        registry.insert(
            "+14155551234".into(),
            PhoneNumberRecord::new_pending("+14155551234".into(), Some("secret"), None, None),
        );
        registry
    }

    #[tokio::test]
    async fn legacy_appinfo_registry_migrates_to_getkey() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("registry.enc");
        let old = encrypt_blob(
            &serde_json::to_vec(&one_record()).unwrap(),
            &appinfo_key("hash-1", "app-1"),
        )
        .unwrap();
        std::fs::write(&path, &old).unwrap();

        let up = agent(GetKeyBehavior::Derive([4; 32])).await;
        let loaded = EncryptedStore::new(up.client(), path.clone())
            .load()
            .await
            .unwrap();
        assert_eq!(loaded.count(), 1);

        let tee_key = up
            .client()
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .unwrap();
        assert!(decrypt_blob(&std::fs::read(&path).unwrap(), &tee_key).is_some());
        let bak = PathBuf::from(format!("{}.appinfo-bak", path.display()));
        assert_eq!(std::fs::read(&bak).unwrap(), old);

        // Survives a compose change now: the mock's compose hash does not feed GetKey.
        let changed = MockGuestAgent::start(MockGuestAgentConfig {
            compose_hash: "hash-2".into(),
            get_key: GetKeyBehavior::Derive([4; 32]),
            ..Default::default()
        })
        .await;
        let again = EncryptedStore::new(changed.client(), path.clone());
        assert_eq!(again.load().await.unwrap().count(), 1);
    }

    #[tokio::test]
    async fn getkey_registry_is_not_overwritten_when_getkey_is_down() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("registry.enc");
        let up = agent(GetKeyBehavior::Derive([4; 32])).await;
        EncryptedStore::new(up.client(), path.clone())
            .save(&one_record())
            .await
            .unwrap();
        let blob = std::fs::read(&path).unwrap();

        let down = agent(GetKeyBehavior::Missing).await;
        let store = EncryptedStore::new(down.client(), path.clone());
        assert!(store.load().await.is_err());
        assert!(store.save(&Registry::new()).await.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), blob);
    }

    #[tokio::test]
    async fn unparseable_registry_blocks_saves() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("registry.enc");
        let up = agent(GetKeyBehavior::Derive([4; 32])).await;
        let tee_key = up
            .client()
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .unwrap();
        let blob = encrypt_blob(br#"{"not":"a registry"}"#, &tee_key).unwrap();
        std::fs::write(&path, &blob).unwrap();

        let store = EncryptedStore::new(up.client(), path.clone());
        assert!(store.load().await.is_err());
        assert!(store.save(&Registry::new()).await.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), blob);
    }

    #[tokio::test]
    async fn failed_migration_still_returns_the_registry() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("registry.enc");
        let old = encrypt_blob(
            &serde_json::to_vec(&one_record()).unwrap(),
            &appinfo_key("hash-1", "app-1"),
        )
        .unwrap();
        std::fs::write(&path, &old).unwrap();
        // A directory where the save's temp file goes makes the re-encrypt fail.
        std::fs::create_dir(path.with_extension("tmp")).unwrap();

        let up = agent(GetKeyBehavior::Derive([4; 32])).await;
        let store = EncryptedStore::new(up.client(), path.clone());
        assert_eq!(store.load().await.unwrap().count(), 1);
        assert_eq!(std::fs::read(&path).unwrap(), old);

        // Not blocked: once the obstacle is gone, a save writes with the GetKey key.
        std::fs::remove_dir(path.with_extension("tmp")).unwrap();
        store.save(&one_record()).await.unwrap();
        let tee_key = up
            .client()
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .unwrap();
        assert!(decrypt_blob(&std::fs::read(&path).unwrap(), &tee_key).is_some());
    }

    #[tokio::test]
    async fn save_without_getkey_fails_instead_of_using_appinfo_key() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("registry.enc");
        let flaky = agent(GetKeyBehavior::FailFirst(1, [4; 32])).await;
        let store = EncryptedStore::new(flaky.client(), path.clone());
        assert!(store.save(&one_record()).await.is_err());
        assert!(!path.exists());
        store.save(&one_record()).await.unwrap();
        assert_eq!(store.load().await.unwrap().count(), 1);
    }

    #[tokio::test]
    async fn info_failure_keeps_the_getkey_candidate() {
        let dir = tempfile::tempdir().unwrap();
        let path = dir.path().join("registry.enc");
        let up = agent(GetKeyBehavior::Derive([4; 32])).await;
        EncryptedStore::new(up.client(), path.clone())
            .save(&one_record())
            .await
            .unwrap();

        let no_info = MockGuestAgent::start(MockGuestAgentConfig {
            info_fails: true,
            get_key: GetKeyBehavior::Derive([4; 32]),
            ..Default::default()
        })
        .await;
        let store = EncryptedStore::new(no_info.client(), path.clone());
        assert_eq!(store.load().await.unwrap().count(), 1);
        store.save(&one_record()).await.unwrap();
    }
}
