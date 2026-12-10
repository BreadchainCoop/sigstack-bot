//! Per-group bot preferences (transcription, auto-translate, menu language), TEE-encrypted at rest.

use crate::commands::translate_lang::{resolve_language, Language};
use crate::menu_language::MenuLanguage;
use aes_gcm::{
    aead::{Aead, KeyInit},
    Aes256Gcm, Key, Nonce,
};
use dstack_client::DstackClient;
use rand::RngCore;
use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};
use std::collections::HashMap;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::{Arc, RwLock};
use std::time::{Duration, Instant};
use tokio::fs;
use tokio::sync::Mutex;
use tracing::{debug, error, info, warn};

const DATA_VERSION: u32 = 1;
const KEY_DERIVATION_PATH: &str = "signal-bot/group-preferences";
const NONCE_SIZE: usize = 12;

/// AppInfo key: the pre-GetKey persist key, now used to decrypt old files (and to write only
/// when dstack `GetKey` is unavailable). It is derived from public values (app_id), so it is
/// not a secret.
///
/// `compose_hash = Some` is the legacy mix (broke on every compose/image bump).
/// `None` is app-id-only and stays valid across in-place upgrades.
fn appinfo_fallback_key(app_id: &str, compose_hash: Option<&str>) -> [u8; 32] {
    let mut hasher = Sha256::new();
    if let Some(compose_hash) = compose_hash {
        hasher.update(compose_hash.as_bytes());
    }
    hasher.update(app_id.as_bytes());
    hasher.update(KEY_DERIVATION_PATH.as_bytes());
    let hash = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&hash);
    key
}

fn decrypt_prefs_blob(data: &[u8], key: &[u8; 32]) -> Result<GroupPreferencesSnapshot, String> {
    if data.len() < NONCE_SIZE {
        return Err("group preferences file too short".into());
    }
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let nonce = Nonce::from_slice(&data[..NONCE_SIZE]);
    let ciphertext = &data[NONCE_SIZE..];
    let plaintext = cipher.decrypt(nonce, ciphertext).map_err(|_| {
        "Failed to decrypt group preferences (TEE deployment may have changed)".to_string()
    })?;
    serde_json::from_slice(&plaintext).map_err(|e| format!("parse group preferences: {e}"))
}

fn encrypt_prefs_blob(
    snapshot: &GroupPreferencesSnapshot,
    key: &[u8; 32],
) -> Result<Vec<u8>, String> {
    let cipher = Aes256Gcm::new(Key::<Aes256Gcm>::from_slice(key));
    let mut nonce_bytes = [0u8; NONCE_SIZE];
    rand::thread_rng().fill_bytes(&mut nonce_bytes);
    let nonce = Nonce::from_slice(&nonce_bytes);
    let plaintext =
        serde_json::to_vec(snapshot).map_err(|e| format!("serialize group preferences: {e}"))?;
    let ciphertext = cipher
        .encrypt(nonce, plaintext.as_ref())
        .map_err(|e| format!("encrypt group preferences: {e}"))?;
    let mut data = nonce_bytes.to_vec();
    data.extend(ciphertext);
    Ok(data)
}

/// Pauses between load attempts at boot while dstack `GetKey` does not answer yet (the guest
/// agent can be slow after a reboot). Short, so a bad file never stalls startup for long; the
/// prefs store keeps retrying in the background after that.
#[cfg(not(test))]
pub(crate) const LOAD_RETRY_DELAYS: &[Duration] = &[
    Duration::from_secs(1),
    Duration::from_secs(2),
    Duration::from_secs(4),
];
#[cfg(test)]
pub(crate) const LOAD_RETRY_DELAYS: &[Duration] = &[Duration::from_millis(1); 2];

/// How often a blocked prefs store retries its load in the background.
#[cfg(not(test))]
const BACKGROUND_RETRY: Duration = Duration::from_secs(60);
#[cfg(test)]
const BACKGROUND_RETRY: Duration = Duration::from_millis(20);

/// `.appinfo-bak` files older than this are deleted once the main file loads with the GetKey
/// key: by then nobody rolls back past the GetKey fix, and the backup is only weakly encrypted.
pub(crate) const BACKUP_RETENTION: Duration = Duration::from_secs(30 * 24 * 60 * 60);

pub(crate) fn backup_path(path: &Path) -> PathBuf {
    let mut bak = path.as_os_str().to_owned();
    bak.push(".appinfo-bak");
    PathBuf::from(bak)
}

/// Copy the pre-migration ciphertext to `<file>.appinfo-bak` (atomically) before
/// re-encrypting. Rolling back to an image without `GetKey` needs it: that image cannot read
/// the re-encrypted file. Overwritten on every migration, so it always holds the newest
/// AppInfo-encrypted data.
pub(crate) async fn backup_before_reencrypt(path: &Path, data: &[u8]) -> Result<(), String> {
    let bak = backup_path(path);
    let mut tmp = bak.as_os_str().to_owned();
    tmp.push(".tmp");
    let tmp = PathBuf::from(tmp);
    fs::write(&tmp, data)
        .await
        .map_err(|e| format!("write backup {tmp:?}: {e}"))?;
    fs::rename(&tmp, &bak)
        .await
        .map_err(|e| format!("rename backup to {bak:?}: {e}"))?;
    info!("Kept the old encrypted file as {bak:?} before re-encrypting");
    Ok(())
}

/// Delete `<file>.appinfo-bak` once it is older than [`BACKUP_RETENTION`].
pub(crate) async fn prune_old_backup(path: &Path) {
    let bak = backup_path(path);
    let old_enough = std::fs::metadata(&bak)
        .and_then(|m| m.modified())
        .ok()
        .and_then(|t| t.elapsed().ok())
        .is_some_and(|age| age > BACKUP_RETENTION);
    if old_enough {
        match fs::remove_file(&bak).await {
            Ok(()) => info!("Deleted the expired pre-GetKey backup {bak:?}"),
            Err(e) => warn!("Could not delete {bak:?}: {e}"),
        }
    }
}

fn push_unique_key(out: &mut Vec<(String, [u8; 32])>, label: String, key: [u8; 32]) {
    if out.iter().any(|(_, existing)| existing == &key) {
        return;
    }
    out.push((label, key));
}

/// Active bidirectional translation pair for a Signal group.
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct GroupTranslateMode {
    pub lang_a: String,
    pub lang_b: String,
}

impl GroupTranslateMode {
    pub fn new(lang_a: &Language, lang_b: &Language) -> Self {
        Self {
            lang_a: lang_a.code.to_string(),
            lang_b: lang_b.code.to_string(),
        }
    }

    /// Human-readable pair for confirmation messages.
    pub fn display_pair(&self) -> String {
        let a = resolve_language(&self.lang_a)
            .map(|l| format!("{} {}", l.flag, l.name))
            .unwrap_or_else(|| self.lang_a.clone());
        let b = resolve_language(&self.lang_b)
            .map(|l| format!("{} {}", l.flag, l.name))
            .unwrap_or_else(|| self.lang_b.clone());
        format!("{a} ↔ {b}")
    }

    /// If `source_code` matches one side of the pair, return the other language.
    pub fn target_for_source(&self, source_code: &str) -> Option<&'static Language> {
        let source = source_code.to_lowercase();
        if source == self.lang_a {
            resolve_language(&self.lang_b)
        } else if source == self.lang_b {
            resolve_language(&self.lang_a)
        } else {
            None
        }
    }

    pub fn source_language(&self, source_code: &str) -> Option<&'static Language> {
        resolve_language(source_code)
    }
}

/// Language sidecar bridge keyed under the **main** group `internal_id`.
#[derive(Debug, Clone, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct LanguageBridge {
    /// lang code → sidecar send id (`group.…`)
    #[serde(default)]
    pub sidecars: HashMap<String, String>,
    /// lang code → sidecar internal_id (inbound match)
    #[serde(default)]
    pub sidecar_internal: HashMap<String, String>,
    /// user key (UUID or phone) → lang code
    #[serde(default)]
    pub members: HashMap<String, String>,
    /// user key → invite address used for Signal members[]
    #[serde(default)]
    pub member_addresses: HashMap<String, String>,
    /// Some = Bilingual Threads locked. None + non-empty sidecars = Language Threads.
    #[serde(default)]
    pub main_lang: Option<String>,
}

impl LanguageBridge {
    pub fn is_empty(&self) -> bool {
        self.sidecars.is_empty()
            && self.sidecar_internal.is_empty()
            && self.members.is_empty()
            && self.member_addresses.is_empty()
            && self.main_lang.is_none()
    }

    pub fn is_bilingual(&self) -> bool {
        self.main_lang.is_some()
    }

    /// Sidecar language when bilingual is locked (exactly one sidecar).
    pub fn bilingual_thread_lang(&self) -> Option<&str> {
        if !self.is_bilingual() {
            return None;
        }
        self.sidecars.keys().next().map(String::as_str)
    }

    pub fn sidecar_send_id(&self, lang: &str) -> Option<&str> {
        self.sidecars.get(lang).map(String::as_str)
    }

    pub fn member_lang(&self, user: &str) -> Option<&str> {
        self.members.get(user).map(String::as_str)
    }
}

/// Pending product switch after a refused enable (Threads ↔ in-chat mutual exclusion).
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
#[serde(tag = "kind", rename_all = "snake_case")]
pub enum PendingSwitch {
    /// Apply `!translate-me-thread <lang>` after `!enable-threads`.
    EnableThreads {
        user: String,
        lang: String,
        #[serde(default)]
        address: Option<String>,
    },
    /// Apply `!translate-me-thread <main> <thread>` after `!enable-threads`.
    EnableBilingualThreads {
        user: String,
        main_lang: String,
        thread_lang: String,
        #[serde(default)]
        address: Option<String>,
    },
    /// Apply `!translate-all-on` after `!enable-in-chat`.
    EnableAllOn {
        user: String,
        lang_a: String,
        lang_b: String,
    },
    /// Apply `!translate-me-on` after `!enable-in-chat`.
    EnableMeOn {
        user: String,
        lang_a: String,
        lang_b: String,
    },
}

#[derive(Debug, Clone, Serialize, Deserialize)]
struct GroupPreference {
    #[serde(default = "default_false")]
    transcribe_enabled: bool,
    #[serde(default)]
    translate: Option<GroupTranslateMode>,
    /// Per-user in-chat auto-translate pairs (`message.source` → pair).
    #[serde(default)]
    translate_members: HashMap<String, GroupTranslateMode>,
    #[serde(default)]
    menu_language: MenuLanguage,
    /// Mutual-aid language sidecar bridge (replaces legacy per-user translate map).
    #[serde(default)]
    language_bridge: Option<LanguageBridge>,
    #[serde(default)]
    pending_switch: Option<PendingSwitch>,
}

impl Default for GroupPreference {
    fn default() -> Self {
        Self {
            transcribe_enabled: false,
            translate: None,
            translate_members: HashMap::new(),
            menu_language: MenuLanguage::En,
            language_bridge: None,
            pending_switch: None,
        }
    }
}

impl GroupPreference {
    fn is_default(&self) -> bool {
        !self.transcribe_enabled
            && self.translate.is_none()
            && self.translate_members.is_empty()
            && self.menu_language == MenuLanguage::En
            && self
                .language_bridge
                .as_ref()
                .is_none_or(LanguageBridge::is_empty)
            && self.pending_switch.is_none()
    }
}

#[derive(Debug, Serialize, Deserialize)]
struct GroupPreferencesSnapshot {
    version: u32,
    groups: HashMap<String, GroupPreference>,
}

/// In-memory group preferences with optional TEE-encrypted persistence.
pub struct GroupPreferencesStore {
    groups: RwLock<HashMap<String, GroupPreference>>,
    /// sidecar internal_id → (main internal_id, lang code); rebuilt on load/mutate.
    sidecar_index: RwLock<HashMap<String, (String, String)>>,
    rate_limits: RwLock<HashMap<String, Vec<Instant>>>,
    max_per_minute: u32,
    dstack: Option<Arc<DstackClient>>,
    storage_path: Option<PathBuf>,
    cached_key: RwLock<Option<[u8; 32]>>,
    persist_lock: Mutex<()>,
    /// Set when the file exists but could not be read or decrypted. Blocks writes, so a boot
    /// that cannot decrypt (GetKey down, rollback) never replaces the real data with an
    /// empty store.
    persist_blocked: AtomicBool,
    /// Set with `persist_blocked` when the cause may pass (GetKey did not answer).
    load_retryable: AtomicBool,
    /// Previous dstack compose hashes (AppInfo fallback used to mix these into the key).
    legacy_compose_hashes: Vec<String>,
}

impl GroupPreferencesStore {
    /// Memory-only store (lost on restart).
    pub fn new_in_memory(max_per_minute: u32) -> Arc<Self> {
        Arc::new(Self {
            groups: RwLock::new(HashMap::new()),
            sidecar_index: RwLock::new(HashMap::new()),
            rate_limits: RwLock::new(HashMap::new()),
            max_per_minute,
            dstack: None,
            storage_path: None,
            cached_key: RwLock::new(None),
            persist_lock: Mutex::new(()),
            persist_blocked: AtomicBool::new(false),
            load_retryable: AtomicBool::new(false),
            legacy_compose_hashes: Vec::new(),
        })
    }

    /// Load from encrypted storage when `persist` is true; otherwise in-memory only.
    pub async fn open(
        dstack: Arc<DstackClient>,
        storage_path: PathBuf,
        persist: bool,
        max_per_minute: u32,
        legacy_compose_hashes: Vec<String>,
    ) -> Arc<Self> {
        let store = Arc::new(Self {
            groups: RwLock::new(HashMap::new()),
            sidecar_index: RwLock::new(HashMap::new()),
            rate_limits: RwLock::new(HashMap::new()),
            max_per_minute,
            dstack: if persist { Some(dstack) } else { None },
            storage_path: if persist { Some(storage_path) } else { None },
            cached_key: RwLock::new(None),
            persist_lock: Mutex::new(()),
            persist_blocked: AtomicBool::new(false),
            load_retryable: AtomicBool::new(false),
            legacy_compose_hashes,
        });

        if persist {
            let mut delays = LOAD_RETRY_DELAYS.iter();
            loop {
                match store.load().await {
                    Ok(count) => {
                        info!("Loaded group preferences for {count} groups");
                        break;
                    }
                    // GetKey did not answer: the guest agent may still be starting.
                    Err(e) if store.load_retryable.load(Ordering::SeqCst) => match delays.next() {
                        Some(delay) => {
                            warn!("Could not load group preferences, retrying in {delay:?}: {e}");
                            tokio::time::sleep(*delay).await;
                        }
                        None => {
                            error!("Could not load group preferences: {e}");
                            break;
                        }
                    },
                    Err(e) => {
                        error!("Could not load group preferences: {e}");
                        break;
                    }
                }
            }
            if store.persist_blocked.load(Ordering::SeqCst) {
                Self::retry_load_in_background(Arc::clone(&store));
            }
        }

        store
    }

    /// Keep retrying a blocked load until it succeeds, which unblocks saves. The file on disk
    /// wins: changes made while blocked were never saved anyway.
    fn retry_load_in_background(store: Arc<Self>) {
        tokio::spawn(async move {
            loop {
                tokio::time::sleep(BACKGROUND_RETRY).await;
                match store.load().await {
                    Ok(count) => {
                        info!(
                            "Loaded group preferences for {count} groups on retry; saves unblocked"
                        );
                        break;
                    }
                    Err(e) => debug!("Group preferences still not loadable: {e}"),
                }
            }
        });
    }

    #[cfg(test)]
    pub async fn with_test_key(
        dstack: DstackClient,
        storage_path: PathBuf,
        key: [u8; 32],
        max_per_minute: u32,
    ) -> Arc<Self> {
        let store = Arc::new(Self {
            groups: RwLock::new(HashMap::new()),
            sidecar_index: RwLock::new(HashMap::new()),
            rate_limits: RwLock::new(HashMap::new()),
            max_per_minute,
            dstack: Some(Arc::new(dstack)),
            storage_path: Some(storage_path),
            cached_key: RwLock::new(Some(key)),
            persist_lock: Mutex::new(()),
            persist_blocked: AtomicBool::new(false),
            load_retryable: AtomicBool::new(false),
            legacy_compose_hashes: Vec::new(),
        });
        let _ = store.load().await;
        store
    }

    fn rebuild_sidecar_index(&self) {
        let mut index = HashMap::new();
        for (main_id, pref) in self.groups.read().unwrap().iter() {
            if let Some(bridge) = &pref.language_bridge {
                for (lang, internal) in &bridge.sidecar_internal {
                    index.insert(internal.clone(), (main_id.clone(), lang.clone()));
                }
            }
        }
        *self.sidecar_index.write().unwrap() = index;
    }

    // --- Transcription (per group) ---

    pub fn is_transcribe_enabled(&self, group_id: &str) -> bool {
        self.groups
            .read()
            .unwrap()
            .get(group_id)
            .is_some_and(|p| p.transcribe_enabled)
    }

    pub fn set_transcribe_enabled(self: &Arc<Self>, group_id: &str, enabled: bool) {
        {
            let mut groups = self.groups.write().unwrap();
            let entry = groups.entry(group_id.to_string()).or_default();
            entry.transcribe_enabled = enabled;
            if entry.is_default() {
                groups.remove(group_id);
            }
        }
        self.schedule_persist();
    }

    // --- Menu language (per group) ---

    pub fn get_menu_language(&self, group_id: &str) -> MenuLanguage {
        self.groups
            .read()
            .unwrap()
            .get(group_id)
            .map(|p| p.menu_language)
            .unwrap_or_default()
    }

    pub fn set_menu_language(self: &Arc<Self>, group_id: &str, language: MenuLanguage) {
        {
            let mut groups = self.groups.write().unwrap();
            let entry = groups.entry(group_id.to_string()).or_default();
            entry.menu_language = language;
            if entry.is_default() {
                groups.remove(group_id);
            }
        }
        self.schedule_persist();
    }

    // --- Auto-translate (per group + per-user) ---

    pub fn is_active(&self, group_id: &str) -> bool {
        self.groups
            .read()
            .unwrap()
            .get(group_id)
            .and_then(|p| p.translate.as_ref())
            .is_some()
    }

    /// Group-wide or any personal in-chat auto-translate is configured.
    pub fn in_chat_auto_active(&self, group_id: &str) -> bool {
        self.groups
            .read()
            .unwrap()
            .get(group_id)
            .is_some_and(|p| p.translate.is_some() || !p.translate_members.is_empty())
    }

    /// Language Threads or Bilingual Threads bridge exists for this main group.
    pub fn threads_active(&self, main_group_id: &str) -> bool {
        self.get_bridge(main_group_id).is_some()
    }

    pub fn is_bilingual(&self, main_group_id: &str) -> bool {
        self.get_bridge(main_group_id)
            .is_some_and(|b| b.is_bilingual())
    }

    pub fn is_language_threads(&self, main_group_id: &str) -> bool {
        self.get_bridge(main_group_id)
            .is_some_and(|b| !b.is_bilingual())
    }

    pub fn get(&self, group_id: &str) -> Option<GroupTranslateMode> {
        self.groups
            .read()
            .unwrap()
            .get(group_id)
            .and_then(|p| p.translate.clone())
    }

    /// Resolve intercept pair: group-wide wins while set; otherwise personal for `user`.
    pub fn resolve_in_chat_mode(&self, group_id: &str, user: &str) -> Option<GroupTranslateMode> {
        let groups = self.groups.read().unwrap();
        let pref = groups.get(group_id)?;
        pref.translate
            .clone()
            .or_else(|| pref.translate_members.get(user).cloned())
    }

    pub fn set(self: &Arc<Self>, group_id: String, mode: GroupTranslateMode) {
        {
            let mut groups = self.groups.write().unwrap();
            let entry = groups.entry(group_id).or_default();
            entry.translate = Some(mode);
        }
        self.schedule_persist();
    }

    pub fn clear(self: &Arc<Self>, group_id: &str) -> bool {
        let had_translate = {
            let mut groups = self.groups.write().unwrap();
            let Some(entry) = groups.get_mut(group_id) else {
                return false;
            };
            let had = entry.translate.is_some();
            entry.translate = None;
            if entry.is_default() {
                groups.remove(group_id);
            }
            had
        };
        self.schedule_persist();
        had_translate
    }

    pub fn get_member_translate(&self, group_id: &str, user: &str) -> Option<GroupTranslateMode> {
        self.groups
            .read()
            .unwrap()
            .get(group_id)
            .and_then(|p| p.translate_members.get(user).cloned())
    }

    pub fn set_member_translate(
        self: &Arc<Self>,
        group_id: &str,
        user: &str,
        mode: GroupTranslateMode,
    ) {
        {
            let mut groups = self.groups.write().unwrap();
            let entry = groups.entry(group_id.to_string()).or_default();
            entry.translate_members.insert(user.to_string(), mode);
        }
        self.schedule_persist();
    }

    pub fn clear_member_translate(self: &Arc<Self>, group_id: &str, user: &str) -> bool {
        let cleared = {
            let mut groups = self.groups.write().unwrap();
            let Some(entry) = groups.get_mut(group_id) else {
                return false;
            };
            let had = entry.translate_members.remove(user).is_some();
            if entry.is_default() {
                groups.remove(group_id);
            }
            had
        };
        self.schedule_persist();
        cleared
    }

    /// Clear group-wide and all personal in-chat auto; returns whether anything was cleared.
    pub fn disable_in_chat(self: &Arc<Self>, group_id: &str) -> bool {
        let cleared = {
            let mut groups = self.groups.write().unwrap();
            let Some(entry) = groups.get_mut(group_id) else {
                return false;
            };
            let had = entry.translate.is_some() || !entry.translate_members.is_empty();
            entry.translate = None;
            entry.translate_members.clear();
            if entry.is_default() {
                groups.remove(group_id);
            }
            had
        };
        self.schedule_persist();
        cleared
    }

    /// Clear in-chat auto and consume pending switch without removing the group row.
    pub fn disable_in_chat_and_take_pending(
        self: &Arc<Self>,
        group_id: &str,
    ) -> (bool, Option<PendingSwitch>) {
        let result = {
            let mut groups = self.groups.write().unwrap();
            match groups.get_mut(group_id) {
                None => (false, None),
                Some(entry) => {
                    let had = entry.translate.is_some() || !entry.translate_members.is_empty();
                    entry.translate = None;
                    entry.translate_members.clear();
                    let pending = entry.pending_switch.take();
                    (had, pending)
                }
            }
        };
        self.schedule_persist();
        result
    }

    pub fn set_pending_switch(self: &Arc<Self>, group_id: &str, pending: PendingSwitch) {
        {
            let mut groups = self.groups.write().unwrap();
            let entry = groups.entry(group_id.to_string()).or_default();
            entry.pending_switch = Some(pending);
        }
        self.schedule_persist();
    }

    pub fn take_pending_switch(self: &Arc<Self>, group_id: &str) -> Option<PendingSwitch> {
        let pending = {
            let mut groups = self.groups.write().unwrap();
            let entry = groups.get_mut(group_id)?;
            let pending = entry.pending_switch.take();
            if entry.is_default() {
                groups.remove(group_id);
            }
            pending
        };
        self.schedule_persist();
        pending
    }

    pub fn get_pending_switch(&self, group_id: &str) -> Option<PendingSwitch> {
        self.groups
            .read()
            .unwrap()
            .get(group_id)
            .and_then(|p| p.pending_switch.clone())
    }

    // --- Language sidecar bridge (keyed by main group internal_id) ---

    pub fn get_bridge(&self, main_group_id: &str) -> Option<LanguageBridge> {
        self.groups
            .read()
            .unwrap()
            .get(main_group_id)
            .and_then(|p| p.language_bridge.clone())
            .filter(|b| !b.is_empty())
    }

    /// Remove and return the language bridge (for `!enable-in-chat` teardown).
    pub fn take_bridge(self: &Arc<Self>, main_group_id: &str) -> Option<LanguageBridge> {
        let bridge = {
            let mut groups = self.groups.write().unwrap();
            let entry = groups.get_mut(main_group_id)?;
            let bridge = entry.language_bridge.take().filter(|b| !b.is_empty());
            if entry.is_default() {
                groups.remove(main_group_id);
            }
            bridge
        };
        self.rebuild_sidecar_index();
        self.schedule_persist();
        bridge
    }

    /// Resolve sidecar internal_id → (main_id, lang).
    pub fn lookup_sidecar(&self, sidecar_internal_id: &str) -> Option<(String, String)> {
        self.sidecar_index
            .read()
            .unwrap()
            .get(sidecar_internal_id)
            .cloned()
    }

    /// Match inbound sidecar send id (`group.…`) when index only has internal ids.
    pub fn lookup_sidecar_by_send_id(&self, send_id: &str) -> Option<(String, String)> {
        for (main_id, pref) in self.groups.read().unwrap().iter() {
            if let Some(bridge) = &pref.language_bridge {
                for (lang, sid) in &bridge.sidecars {
                    if sid == send_id {
                        return Some((main_id.clone(), lang.clone()));
                    }
                }
            }
        }
        None
    }

    pub fn update_sidecar_internal(
        self: &Arc<Self>,
        main_group_id: &str,
        lang: &str,
        internal_id: &str,
    ) {
        let updated = {
            let mut groups = self.groups.write().unwrap();
            match groups.get_mut(main_group_id) {
                None => false,
                Some(entry) => match entry.language_bridge.as_mut() {
                    None => false,
                    Some(bridge) => {
                        if bridge.sidecar_internal.get(lang).map(String::as_str)
                            == Some(internal_id)
                        {
                            return;
                        }
                        bridge
                            .sidecar_internal
                            .insert(lang.to_string(), internal_id.to_string());
                        true
                    }
                },
            }
        };
        if updated {
            self.rebuild_sidecar_index();
            self.schedule_persist();
        }
    }

    /// Fix stored internal id using `list_groups` output; returns route when matched.
    pub fn reconcile_sidecar_internal_from_groups(
        self: &Arc<Self>,
        inbound_internal_id: &str,
        groups: &[signal_client::Group],
    ) -> Option<(String, String)> {
        let send_id = groups
            .iter()
            .find(|g| g.internal_id == inbound_internal_id)
            .map(|g| g.id.as_str())?;
        let mut matched: Option<(String, String)> = None;
        for (main_id, pref) in self.groups.read().unwrap().iter() {
            if let Some(bridge) = &pref.language_bridge {
                for (lang, sid) in &bridge.sidecars {
                    if sid == send_id {
                        matched = Some((main_id.clone(), lang.clone()));
                        break;
                    }
                }
            }
            if matched.is_some() {
                break;
            }
        }
        let (main_id, lang) = matched?;
        self.update_sidecar_internal(&main_id, &lang, inbound_internal_id);
        Some((main_id, lang))
    }

    pub fn member_lang(&self, main_group_id: &str, user: &str) -> Option<String> {
        self.get_bridge(main_group_id)
            .and_then(|b| b.members.get(user).cloned())
    }

    pub fn set_sidecar(
        self: &Arc<Self>,
        main_group_id: &str,
        lang: &str,
        send_id: String,
        internal_id: String,
    ) {
        self.insert_sidecar(main_group_id, lang, send_id, internal_id, None);
    }

    /// Register the one bilingual sidecar and lock `main_lang` in the same write.
    pub fn set_bilingual_sidecar(
        self: &Arc<Self>,
        main_group_id: &str,
        main_lang: &str,
        thread_lang: &str,
        send_id: String,
        internal_id: String,
    ) {
        self.insert_sidecar(
            main_group_id,
            thread_lang,
            send_id,
            internal_id,
            Some(main_lang),
        );
    }

    fn insert_sidecar(
        self: &Arc<Self>,
        main_group_id: &str,
        lang: &str,
        send_id: String,
        internal_id: String,
        bilingual_main: Option<&str>,
    ) {
        {
            let mut groups = self.groups.write().unwrap();
            let entry = groups.entry(main_group_id.to_string()).or_default();
            let bridge = entry
                .language_bridge
                .get_or_insert_with(LanguageBridge::default);
            bridge.sidecars.insert(lang.to_string(), send_id);
            bridge
                .sidecar_internal
                .insert(lang.to_string(), internal_id);
            if let Some(main_lang) = bilingual_main {
                bridge.main_lang = Some(main_lang.to_string());
            }
        }
        self.rebuild_sidecar_index();
        self.schedule_persist();
    }

    /// Lock Bilingual Threads on an existing sidecar (join path).
    pub fn set_bilingual_main_lang(self: &Arc<Self>, main_group_id: &str, lang: &str) {
        {
            let mut groups = self.groups.write().unwrap();
            let entry = groups.entry(main_group_id.to_string()).or_default();
            let bridge = entry
                .language_bridge
                .get_or_insert_with(LanguageBridge::default);
            bridge.main_lang = Some(lang.to_string());
        }
        self.schedule_persist();
    }

    /// Record user membership; returns previous lang if switching.
    pub fn set_bridge_member(
        self: &Arc<Self>,
        main_group_id: &str,
        user: &str,
        lang: &str,
        address: Option<String>,
    ) -> Option<String> {
        let previous = {
            let mut groups = self.groups.write().unwrap();
            let entry = groups.entry(main_group_id.to_string()).or_default();
            let bridge = entry
                .language_bridge
                .get_or_insert_with(LanguageBridge::default);
            let prev = bridge.members.insert(user.to_string(), lang.to_string());
            if let Some(addr) = address {
                bridge.member_addresses.insert(user.to_string(), addr);
            }
            prev
        };
        self.schedule_persist();
        previous
    }

    /// Remove member; returns (lang, address) if they were subscribed.
    pub fn clear_bridge_member(
        self: &Arc<Self>,
        main_group_id: &str,
        user: &str,
    ) -> Option<(String, Option<String>)> {
        let removed = {
            let mut groups = self.groups.write().unwrap();
            let entry = groups.get_mut(main_group_id)?;
            let bridge = entry.language_bridge.as_mut()?;
            let lang = bridge.members.remove(user)?;
            let address = bridge.member_addresses.remove(user);
            if bridge.is_empty() {
                entry.language_bridge = None;
            }
            if entry.is_default() {
                groups.remove(main_group_id);
            }
            Some((lang, address))
        };
        self.schedule_persist();
        removed
    }

    /// Returns false when the group exceeded `max_per_minute` in the rolling window.
    pub fn allow_message(&self, group_id: &str) -> bool {
        if self.max_per_minute == 0 {
            return true;
        }

        let mut limits = self.rate_limits.write().unwrap();
        let now = Instant::now();
        let window = Duration::from_secs(60);
        let entries = limits.entry(group_id.to_string()).or_default();
        entries.retain(|t| now.duration_since(*t) < window);

        if entries.len() >= self.max_per_minute as usize {
            return false;
        }

        entries.push(now);
        true
    }

    fn schedule_persist(self: &Arc<Self>) {
        if self.storage_path.is_none() {
            return;
        }
        let store = Arc::clone(self);
        tokio::spawn(async move {
            if let Err(e) = store.persist().await {
                error!("Failed to persist group preferences: {e}");
            }
        });
    }

    /// Key for writing: only the dstack `GetKey` key, never the public AppInfo key. Only a
    /// GetKey result is cached, so a failed call is retried on the next save.
    async fn persist_key(&self) -> Result<[u8; 32], String> {
        if let Some(key) = *self.cached_key.read().unwrap() {
            return Ok(key);
        }
        let dstack = self
            .dstack
            .as_ref()
            .ok_or_else(|| "persistence not configured".to_string())?;
        let key = dstack
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .map_err(|e| format!("not saving group preferences without the TEE key: {e}"))?;
        *self.cached_key.write().unwrap() = Some(key);
        Ok(key)
    }

    /// The GetKey key (if dstack answers) plus decrypt candidates: GetKey first, then the
    /// AppInfo keys old files were written with (legacy compose-hash mixes last).
    async fn decrypt_keys(&self) -> Result<(Option<[u8; 32]>, Vec<(String, [u8; 32])>), String> {
        let dstack = self
            .dstack
            .as_ref()
            .ok_or_else(|| "persistence not configured".to_string())?;

        let mut candidates = Vec::new();
        let tee_key = match dstack.get_encryption_key(KEY_DERIVATION_PATH).await {
            Ok(key) => {
                push_unique_key(&mut candidates, "GetKey".into(), key);
                Some(key)
            }
            Err(e) => {
                warn!("dstack GetKey unavailable for group preferences: {e}");
                None
            }
        };

        let app_info = match dstack.get_app_info().await {
            Ok(info) => info,
            Err(e) if !candidates.is_empty() => {
                warn!("dstack AppInfo unavailable; trying only the GetKey key: {e}");
                return Ok((tee_key, candidates));
            }
            Err(e) => return Err(format!("Failed to get AppInfo for key derivation: {e}")),
        };
        let app_id = app_info.app_id.as_deref().unwrap_or("unknown");
        let compose_hash = app_info.compose_hash.as_deref().unwrap_or("unknown");

        push_unique_key(
            &mut candidates,
            "AppInfo app_id".into(),
            appinfo_fallback_key(app_id, None),
        );
        push_unique_key(
            &mut candidates,
            format!("AppInfo compose_hash {compose_hash}"),
            appinfo_fallback_key(app_id, Some(compose_hash)),
        );
        for hash in &self.legacy_compose_hashes {
            push_unique_key(
                &mut candidates,
                format!("legacy compose_hash {hash}"),
                appinfo_fallback_key(app_id, Some(hash)),
            );
        }

        Ok((tee_key, candidates))
    }

    fn snapshot(&self) -> GroupPreferencesSnapshot {
        GroupPreferencesSnapshot {
            version: DATA_VERSION,
            groups: self.groups.read().unwrap().clone(),
        }
    }

    async fn persist(&self) -> Result<(), String> {
        let _guard = self.persist_lock.lock().await;

        let path = self
            .storage_path
            .as_ref()
            .ok_or_else(|| "persistence not configured".to_string())?;

        if self.persist_blocked.load(Ordering::SeqCst) {
            return Err(format!(
                "not overwriting {path:?}: it could not be decrypted at load (restart once \
                 dstack GetKey works)"
            ));
        }

        let key = self.persist_key().await?;
        let data = encrypt_prefs_blob(&self.snapshot(), &key)?;

        if let Some(parent) = path.parent() {
            fs::create_dir_all(parent)
                .await
                .map_err(|e| format!("create storage dir: {e}"))?;
        }

        let temp_path = path.with_extension("tmp");
        fs::write(&temp_path, &data)
            .await
            .map_err(|e| format!("write temp file: {e}"))?;
        fs::rename(&temp_path, path)
            .await
            .map_err(|e| format!("rename temp file: {e}"))?;

        debug!(
            "Saved encrypted group preferences ({} bytes) to {path:?}",
            data.len()
        );
        Ok(())
    }

    async fn load(&self) -> Result<usize, String> {
        let path = self
            .storage_path
            .as_ref()
            .ok_or_else(|| "persistence not configured".to_string())?;

        if !path.exists() {
            info!("Group preferences file not found at {path:?}, starting fresh");
            return Ok(0);
        }

        let data = match fs::read(path).await {
            Ok(data) => data,
            Err(e) => {
                self.persist_blocked.store(true, Ordering::SeqCst);
                self.load_retryable.store(false, Ordering::SeqCst);
                return Err(format!("read group preferences: {e}"));
            }
        };

        let (snapshot, used_key, tee_key) = match self.decrypt_with_candidates(&data).await {
            Ok(decrypted) => decrypted,
            Err(e) => {
                self.persist_blocked.store(true, Ordering::SeqCst);
                return Err(format!("{e}; writes to {path:?} are blocked"));
            }
        };

        if snapshot.version != DATA_VERSION {
            warn!(
                "Group preferences version {} != expected {DATA_VERSION}",
                snapshot.version
            );
        }

        let count = snapshot.groups.len();
        *self.groups.write().unwrap() = snapshot.groups;
        self.rebuild_sidecar_index();
        self.persist_blocked.store(false, Ordering::SeqCst);
        match tee_key {
            Some(tee_key) => {
                *self.cached_key.write().unwrap() = Some(tee_key);
                if used_key == tee_key {
                    prune_old_backup(path).await;
                } else {
                    // The data is loaded either way; a failed migration is retried next boot.
                    let migrated = match backup_before_reencrypt(path, &data).await {
                        Ok(()) => self.persist().await,
                        Err(e) => Err(e),
                    };
                    match migrated {
                        Ok(()) => info!("Re-encrypted group preferences with the GetKey key"),
                        Err(e) => warn!("Could not re-encrypt group preferences: {e}"),
                    }
                }
            }
            None => warn!(
                "Loaded group preferences with an AppInfo key; saves fail until dstack GetKey works"
            ),
        }
        Ok(count)
    }

    async fn decrypt_with_candidates(
        &self,
        data: &[u8],
    ) -> Result<(GroupPreferencesSnapshot, [u8; 32], Option<[u8; 32]>), String> {
        if let Some(key) = *self.cached_key.read().unwrap() {
            if let Ok(snapshot) = decrypt_prefs_blob(data, &key) {
                return Ok((snapshot, key, Some(key)));
            }
        }

        let (tee_key, candidates) = match self.decrypt_keys().await {
            Ok(keys) => keys,
            Err(e) => {
                self.load_retryable.store(true, Ordering::SeqCst);
                return Err(e);
            }
        };
        // Worth retrying only while GetKey does not answer: with its key in hand, a file
        // that still does not decrypt will not decrypt later either.
        self.load_retryable
            .store(tee_key.is_none(), Ordering::SeqCst);
        let mut last_err = "no candidate keys".to_string();
        for (label, key) in candidates {
            match decrypt_prefs_blob(data, &key) {
                Ok(snapshot) => {
                    info!("Decrypted group preferences with {label}");
                    return Ok((snapshot, key, tee_key));
                }
                Err(e) => last_err = e,
            }
        }
        Err(last_err)
    }

    #[cfg(test)]
    pub async fn persist_now(&self) -> Result<(), String> {
        self.persist().await
    }

    #[cfg(test)]
    pub async fn load_now(&self) -> Result<usize, String> {
        self.load().await
    }
}

fn default_false() -> bool {
    false
}

#[cfg(test)]
mod tests {
    use super::*;
    use tempfile::tempdir;

    #[test]
    fn target_for_source_swaps_pair() {
        let mode = GroupTranslateMode::new(
            resolve_language("es").unwrap(),
            resolve_language("en").unwrap(),
        );
        assert_eq!(mode.target_for_source("es").unwrap().code, "en");
        assert_eq!(mode.target_for_source("en").unwrap().code, "es");
        assert!(mode.target_for_source("fr").is_none());
    }

    #[test]
    fn rate_limit_enforced_per_minute() {
        let store = GroupPreferencesStore::new_in_memory(2);
        let gid = "group.test";
        assert!(store.allow_message(gid));
        assert!(store.allow_message(gid));
        assert!(!store.allow_message(gid));
    }

    #[test]
    fn personal_and_group_in_chat_helpers() {
        let store = GroupPreferencesStore::new_in_memory(0);
        let gid = "group.main";
        let mode = GroupTranslateMode::new(
            resolve_language("es").unwrap(),
            resolve_language("en").unwrap(),
        );

        assert!(!store.in_chat_auto_active(gid));
        store.set_member_translate(gid, "+alice", mode.clone());
        assert!(store.in_chat_auto_active(gid));
        assert!(!store.is_active(gid));
        assert_eq!(
            store.resolve_in_chat_mode(gid, "+alice").unwrap().lang_a,
            "es"
        );
        assert!(store.resolve_in_chat_mode(gid, "+bob").is_none());

        store.set(gid.into(), mode.clone());
        assert_eq!(
            store.resolve_in_chat_mode(gid, "+bob").unwrap().lang_a,
            "es"
        );
        // Group-wide wins over a stale personal pair (e.g. fa/en left from !translate-me-on).
        let fa_en = GroupTranslateMode::new(
            resolve_language("fa").unwrap(),
            resolve_language("en").unwrap(),
        );
        store.set_member_translate(gid, "+alice", fa_en);
        assert_eq!(
            store.resolve_in_chat_mode(gid, "+alice").unwrap().lang_a,
            "es"
        );
        assert_eq!(
            store.resolve_in_chat_mode(gid, "+alice").unwrap().lang_b,
            "en"
        );

        assert!(store.clear(gid));
        assert_eq!(
            store.resolve_in_chat_mode(gid, "+alice").unwrap().lang_a,
            "fa"
        );

        assert!(store.disable_in_chat(gid));
        assert!(!store.in_chat_auto_active(gid));
    }

    #[test]
    fn disable_in_chat_and_take_pending_keeps_group_row() {
        let store = GroupPreferencesStore::new_in_memory(0);
        let gid = "main";
        let mode = GroupTranslateMode::new(
            resolve_language("es").unwrap(),
            resolve_language("en").unwrap(),
        );
        store.set_member_translate(gid, "+alice", mode);
        store.set_pending_switch(
            gid,
            PendingSwitch::EnableThreads {
                user: "+alice".into(),
                lang: "es".into(),
                address: Some("+alice".into()),
            },
        );
        let (had, pending) = store.disable_in_chat_and_take_pending(gid);
        assert!(had);
        assert!(matches!(pending, Some(PendingSwitch::EnableThreads { .. })));
        assert!(!store.in_chat_auto_active(gid));
        assert!(store.groups.read().unwrap().contains_key(gid));
    }

    #[test]
    fn reconcile_sidecar_internal_from_groups() {
        let store = GroupPreferencesStore::new_in_memory(0);
        store.set_sidecar("main-internal", "es", "group.es".into(), "group.es".into());
        let groups = vec![signal_client::Group {
            name: "es".into(),
            id: "group.es".into(),
            internal_id: "es-internal".into(),
            members: vec![],
            pending_invites: vec![],
            pending_requests: vec![],
            admins: vec![],
        }];
        let route = store.reconcile_sidecar_internal_from_groups("es-internal", &groups);
        assert_eq!(route, Some(("main-internal".into(), "es".into())));
        assert_eq!(
            store.lookup_sidecar("es-internal"),
            Some(("main-internal".into(), "es".into()))
        );
    }

    #[test]
    fn pending_switch_and_take_bridge() {
        let store = GroupPreferencesStore::new_in_memory(0);
        let gid = "main";
        store.set_sidecar(gid, "es", "group.es".into(), "es-internal".into());
        assert!(store.threads_active(gid));
        store.set_pending_switch(
            gid,
            PendingSwitch::EnableAllOn {
                user: "+1".into(),
                lang_a: "es".into(),
                lang_b: "en".into(),
            },
        );
        let bridge = store.take_bridge(gid).unwrap();
        assert!(bridge.sidecars.contains_key("es"));
        assert!(!store.threads_active(gid));
        let pending = store.take_pending_switch(gid).unwrap();
        assert!(matches!(pending, PendingSwitch::EnableAllOn { .. }));
        assert!(store.take_pending_switch(gid).is_none());
    }

    #[test]
    fn transcribe_defaults_off() {
        let store = GroupPreferencesStore::new_in_memory(0);
        assert!(!store.is_transcribe_enabled("group.new"));
    }

    #[test]
    fn transcribe_toggle_persists_in_memory() {
        let store = GroupPreferencesStore::new_in_memory(0);
        let gid = "group.abc";
        store.set_transcribe_enabled(gid, true);
        assert!(store.is_transcribe_enabled(gid));
        store.set_transcribe_enabled(gid, false);
        assert!(!store.is_transcribe_enabled(gid));
    }

    #[test]
    fn menu_language_defaults_english() {
        let store = GroupPreferencesStore::new_in_memory(0);
        assert_eq!(store.get_menu_language("group.new"), MenuLanguage::En);
    }

    #[test]
    fn menu_language_toggle() {
        let store = GroupPreferencesStore::new_in_memory(0);
        let gid = "group.lang";
        store.set_menu_language(gid, MenuLanguage::Es);
        assert_eq!(store.get_menu_language(gid), MenuLanguage::Es);
        store.set_menu_language(gid, MenuLanguage::En);
        assert_eq!(store.get_menu_language(gid), MenuLanguage::En);
    }

    #[tokio::test]
    async fn encrypted_round_trip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let key = [7u8; 32];
        let dstack = DstackClient::new("/nonexistent/dstack.sock");

        let store = GroupPreferencesStore::with_test_key(dstack, path.clone(), key, 30).await;
        let mode = GroupTranslateMode::new(
            resolve_language("es").unwrap(),
            resolve_language("en").unwrap(),
        );
        store.set("group.one".into(), mode);
        store.set_transcribe_enabled("group.two", true);
        store.set_menu_language("group.three", MenuLanguage::Es);
        store.persist_now().await.unwrap();

        let store2 =
            GroupPreferencesStore::with_test_key(DstackClient::new("/x"), path, key, 30).await;
        assert!(store2.is_active("group.one"));
        assert!(store2.is_transcribe_enabled("group.two"));
        assert_eq!(store2.get_menu_language("group.three"), MenuLanguage::Es);
    }

    #[test]
    fn language_bridge_sidecar_and_members() {
        let store = GroupPreferencesStore::new_in_memory(0);
        let main = "main-internal";
        store.set_sidecar(main, "es", "group.es-send".into(), "es-internal".into());
        store.set_sidecar(main, "en", "group.en-send".into(), "en-internal".into());

        assert_eq!(
            store.lookup_sidecar("es-internal"),
            Some((main.into(), "es".into()))
        );
        assert_eq!(
            store.get_bridge(main).unwrap().sidecar_send_id("en"),
            Some("group.en-send")
        );

        assert!(store
            .set_bridge_member(main, "user-a", "es", Some("+1".into()))
            .is_none());
        assert_eq!(store.member_lang(main, "user-a").as_deref(), Some("es"));

        let prev = store.set_bridge_member(main, "user-a", "en", None);
        assert_eq!(prev.as_deref(), Some("es"));
        assert_eq!(store.member_lang(main, "user-a").as_deref(), Some("en"));

        let removed = store.clear_bridge_member(main, "user-a").unwrap();
        assert_eq!(removed.0, "en");
        assert!(store.member_lang(main, "user-a").is_none());
    }

    #[tokio::test]
    async fn language_bridge_encrypted_round_trip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("bridge.enc");
        let key = [9u8; 32];
        let dstack = DstackClient::new("/nonexistent/dstack.sock");

        let store = GroupPreferencesStore::with_test_key(dstack, path.clone(), key, 30).await;
        store.set_sidecar("main-1", "es", "group.es".into(), "es-int".into());
        store.set_bridge_member("main-1", "uuid-1", "es", Some("+1555".into()));
        store.persist_now().await.unwrap();

        let store2 =
            GroupPreferencesStore::with_test_key(DstackClient::new("/x"), path, key, 30).await;
        let bridge = store2.get_bridge("main-1").unwrap();
        assert_eq!(bridge.sidecar_send_id("es"), Some("group.es"));
        assert_eq!(bridge.member_lang("uuid-1"), Some("es"));
        assert_eq!(
            store2.lookup_sidecar("es-int"),
            Some(("main-1".into(), "es".into()))
        );
        assert!(bridge.main_lang.is_none());
        assert!(!store2.is_bilingual("main-1"));
        assert!(store2.is_language_threads("main-1"));
    }

    #[test]
    fn language_bridge_main_lang_defaults_none_on_legacy_json() {
        let json = r#"{"sidecars":{"es":"group.es"},"sidecar_internal":{"es":"es-int"},"members":{},"member_addresses":{}}"#;
        let bridge: LanguageBridge = serde_json::from_str(json).unwrap();
        assert!(bridge.main_lang.is_none());
        assert!(!bridge.is_bilingual());
        assert!(!bridge.is_empty());
        assert_eq!(bridge.bilingual_thread_lang(), None);
    }

    #[test]
    fn bilingual_lock_is_not_empty_with_only_main_lang() {
        let bridge = LanguageBridge {
            main_lang: Some("es".into()),
            ..Default::default()
        };
        assert!(!bridge.is_empty());
        assert!(bridge.is_bilingual());
        assert_eq!(bridge.bilingual_thread_lang(), None);
    }

    #[test]
    fn bilingual_sidecar_locks_and_threads_active() {
        let store = GroupPreferencesStore::new_in_memory(0);
        let gid = "main-bi";
        store.set_bilingual_sidecar(gid, "es", "en", "group.en".into(), "en-internal".into());
        assert!(store.threads_active(gid));
        assert!(store.is_bilingual(gid));
        assert!(!store.is_language_threads(gid));
        let bridge = store.get_bridge(gid).unwrap();
        assert_eq!(bridge.main_lang.as_deref(), Some("es"));
        assert_eq!(bridge.bilingual_thread_lang(), Some("en"));
    }

    #[test]
    fn pending_enable_bilingual_threads_round_trip() {
        let pending = PendingSwitch::EnableBilingualThreads {
            user: "+1555".into(),
            main_lang: "es".into(),
            thread_lang: "en".into(),
            address: Some("+1555".into()),
        };
        let json = serde_json::to_string(&pending).unwrap();
        assert!(json.contains("enable_bilingual_threads"));
        let back: PendingSwitch = serde_json::from_str(&json).unwrap();
        assert_eq!(pending, back);

        let legacy: PendingSwitch =
            serde_json::from_str(r#"{"kind":"enable_threads","user":"+1","lang":"es"}"#).unwrap();
        assert!(matches!(
            legacy,
            PendingSwitch::EnableThreads { lang, .. } if lang == "es"
        ));
    }

    #[tokio::test]
    async fn bilingual_bridge_encrypted_round_trip() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("bilingual.enc");
        let key = [11u8; 32];
        let dstack = DstackClient::new("/nonexistent/dstack.sock");

        let store = GroupPreferencesStore::with_test_key(dstack, path.clone(), key, 30).await;
        store.set_bilingual_sidecar("main-1", "es", "en", "group.en".into(), "en-int".into());
        store.set_bridge_member("main-1", "uuid-1", "en", Some("+1555".into()));
        store.persist_now().await.unwrap();

        let store2 =
            GroupPreferencesStore::with_test_key(DstackClient::new("/x"), path, key, 30).await;
        let bridge = store2.get_bridge("main-1").unwrap();
        assert_eq!(bridge.main_lang.as_deref(), Some("es"));
        assert_eq!(bridge.sidecar_send_id("en"), Some("group.en"));
        assert!(store2.is_bilingual("main-1"));
        assert!(!store2.is_language_threads("main-1"));
    }

    #[test]
    fn appinfo_key_without_compose_hash_differs_from_legacy_mix() {
        let stable = appinfo_fallback_key("app-1", None);
        let legacy = appinfo_fallback_key("app-1", Some("old-compose"));
        assert_ne!(stable, legacy);
        assert_eq!(stable, appinfo_fallback_key("app-1", None));
    }

    #[test]
    fn decrypts_blob_encrypted_with_legacy_compose_hash_key() {
        let mut groups = HashMap::new();
        groups.insert(
            "group.one".into(),
            GroupPreference {
                transcribe_enabled: true,
                ..Default::default()
            },
        );
        let snapshot = GroupPreferencesSnapshot {
            version: DATA_VERSION,
            groups,
        };
        let legacy = appinfo_fallback_key("app-1", Some("old-compose"));
        let stable = appinfo_fallback_key("app-1", None);
        let blob = encrypt_prefs_blob(&snapshot, &legacy).unwrap();

        assert!(decrypt_prefs_blob(&blob, &stable).is_err());
        let loaded = decrypt_prefs_blob(&blob, &legacy).unwrap();
        assert!(loaded.groups["group.one"].transcribe_enabled);
    }

    #[test]
    fn push_unique_key_skips_duplicates() {
        let mut keys = Vec::new();
        let key = [3u8; 32];
        push_unique_key(&mut keys, "a".into(), key);
        push_unique_key(&mut keys, "b".into(), key);
        assert_eq!(keys.len(), 1);
        assert_eq!(keys[0].0, "a");
    }

    // --- GetKey migration (mock dstack guest agent) ---

    use dstack_client::testing::{GetKeyBehavior, MockGuestAgent, MockGuestAgentConfig};

    async fn agent(get_key: GetKeyBehavior) -> MockGuestAgent {
        MockGuestAgent::start(MockGuestAgentConfig {
            get_key,
            ..Default::default()
        })
        .await
    }

    fn one_group_blob(key: &[u8; 32]) -> Vec<u8> {
        let mut groups = HashMap::new();
        groups.insert(
            "group.one".into(),
            GroupPreference {
                transcribe_enabled: true,
                ..Default::default()
            },
        );
        let snapshot = GroupPreferencesSnapshot {
            version: DATA_VERSION,
            groups,
        };
        encrypt_prefs_blob(&snapshot, key).unwrap()
    }

    async fn open_with(agent: &MockGuestAgent, path: &Path) -> Arc<GroupPreferencesStore> {
        GroupPreferencesStore::open(
            Arc::new(agent.client()),
            path.to_path_buf(),
            true,
            30,
            Vec::new(),
        )
        .await
    }

    fn bak_path(path: &Path) -> PathBuf {
        PathBuf::from(format!("{}.appinfo-bak", path.display()))
    }

    #[tokio::test]
    async fn migrates_appinfo_file_to_getkey_and_keeps_backup() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let old = one_group_blob(&appinfo_fallback_key("app-1", None));
        std::fs::write(&path, &old).unwrap();

        let agent = agent(GetKeyBehavior::Derive([3; 32])).await;
        let store = open_with(&agent, &path).await;
        assert!(store.is_transcribe_enabled("group.one"));

        let tee_key = agent
            .client()
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .unwrap();
        let on_disk = std::fs::read(&path).unwrap();
        assert!(decrypt_prefs_blob(&on_disk, &tee_key).is_ok());
        assert!(decrypt_prefs_blob(&on_disk, &appinfo_fallback_key("app-1", None)).is_err());
        assert_eq!(std::fs::read(bak_path(&path)).unwrap(), old);

        // Next boot reads the GetKey file directly and leaves the backup alone.
        let again = open_with(&agent, &path).await;
        assert!(again.is_transcribe_enabled("group.one"));
        assert_eq!(std::fs::read(&path).unwrap(), on_disk);
        assert_eq!(std::fs::read(bak_path(&path)).unwrap(), old);
    }

    #[tokio::test]
    async fn legacy_compose_hash_file_migrates_to_getkey() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        // Encrypted under the current compose hash ("hash-1" in the mock).
        std::fs::write(
            &path,
            one_group_blob(&appinfo_fallback_key("app-1", Some("hash-1"))),
        )
        .unwrap();

        let agent = agent(GetKeyBehavior::Derive([3; 32])).await;
        let store = open_with(&agent, &path).await;
        assert!(store.is_transcribe_enabled("group.one"));
        let tee_key = agent
            .client()
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .unwrap();
        assert!(decrypt_prefs_blob(&std::fs::read(&path).unwrap(), &tee_key).is_ok());
    }

    #[tokio::test]
    async fn getkey_file_is_never_overwritten_when_getkey_is_down() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let up = agent(GetKeyBehavior::Derive([3; 32])).await;
        let tee_key = up
            .client()
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .unwrap();
        let blob = one_group_blob(&tee_key);
        std::fs::write(&path, &blob).unwrap();

        let down = agent(GetKeyBehavior::Missing).await;
        let store = open_with(&down, &path).await;
        assert!(!store.is_transcribe_enabled("group.one"));

        let err = store.persist_now().await.unwrap_err();
        assert!(err.contains("not overwriting"), "{err}");
        store.set_transcribe_enabled("group.two", true);
        tokio::time::sleep(std::time::Duration::from_millis(50)).await;
        assert_eq!(std::fs::read(&path).unwrap(), blob);

        // A later boot with GetKey back sees the original data.
        let store = open_with(&up, &path).await;
        assert!(store.is_transcribe_enabled("group.one"));
    }

    #[tokio::test]
    async fn without_getkey_appinfo_file_loads_but_is_never_written_with_appinfo_key() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let blob = one_group_blob(&appinfo_fallback_key("app-1", None));
        std::fs::write(&path, &blob).unwrap();

        let down = agent(GetKeyBehavior::Missing).await;
        let store = open_with(&down, &path).await;
        assert!(store.is_transcribe_enabled("group.one"));
        let err = store.persist_now().await.unwrap_err();
        assert!(err.contains("without the TEE key"), "{err}");
        assert_eq!(std::fs::read(&path).unwrap(), blob);
        assert!(!bak_path(&path).exists());
    }

    #[tokio::test]
    async fn fresh_install_without_getkey_writes_nothing() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let down = agent(GetKeyBehavior::Missing).await;
        let store = open_with(&down, &path).await;
        assert!(store.persist_now().await.is_err());
        assert!(!path.exists());
    }

    #[tokio::test]
    async fn save_retries_getkey_after_a_transient_failure() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let flaky = agent(GetKeyBehavior::FailFirst(1, [3; 32])).await;
        let store = open_with(&flaky, &path).await;
        assert!(store.persist_now().await.is_err());
        assert!(!path.exists());
        store.persist_now().await.unwrap();
        let tee_key = flaky
            .client()
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .unwrap();
        assert!(decrypt_prefs_blob(&std::fs::read(&path).unwrap(), &tee_key).is_ok());
    }

    #[tokio::test]
    async fn boot_retries_load_while_getkey_is_starting() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let up = agent(GetKeyBehavior::Derive([3; 32])).await;
        let tee_key = up
            .client()
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .unwrap();
        std::fs::write(&path, one_group_blob(&tee_key)).unwrap();

        // Fails twice (fewer than the retry budget), then answers.
        let starting = agent(GetKeyBehavior::FailFirst(2, [3; 32])).await;
        let store = open_with(&starting, &path).await;
        assert!(store.is_transcribe_enabled("group.one"));
        store.persist_now().await.unwrap();

        // Down for good: stays blocked, file untouched.
        let blob = std::fs::read(&path).unwrap();
        let down_long = agent(GetKeyBehavior::Missing).await;
        let store = open_with(&down_long, &path).await;
        assert!(!store.is_transcribe_enabled("group.one"));
        assert!(store.persist_now().await.is_err());
        assert_eq!(std::fs::read(&path).unwrap(), blob);
    }

    #[tokio::test]
    async fn unreadable_file_blocks_writes() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        std::fs::write(&path, b"garbage that is longer than a nonce").unwrap();

        let up = agent(GetKeyBehavior::Derive([3; 32])).await;
        let store = open_with(&up, &path).await;
        assert!(store.load_now().await.is_err());
        assert!(store.persist_now().await.is_err());
        assert_eq!(
            std::fs::read(&path).unwrap(),
            b"garbage that is longer than a nonce"
        );
    }

    #[tokio::test]
    async fn fresh_install_writes_with_getkey() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let up = agent(GetKeyBehavior::Derive([3; 32])).await;
        let store = open_with(&up, &path).await;
        store.persist_now().await.unwrap();
        let tee_key = up
            .client()
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .unwrap();
        assert!(decrypt_prefs_blob(&std::fs::read(&path).unwrap(), &tee_key).is_ok());
        assert!(!bak_path(&path).exists());
    }

    fn get_key_calls(agent: &MockGuestAgent) -> usize {
        agent
            .requests()
            .iter()
            .filter(|(p, _)| p == "/GetKey")
            .count()
    }

    #[tokio::test]
    async fn undecryptable_file_does_not_stall_boot_when_getkey_answers() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        // Encrypted with a key nobody can derive here.
        std::fs::write(&path, one_group_blob(&[0xEE; 32])).unwrap();

        let up = agent(GetKeyBehavior::Derive([3; 32])).await;
        let store = open_with(&up, &path).await;
        assert_eq!(get_key_calls(&up), 1, "no boot retries");
        assert!(store.persist_now().await.is_err());
    }

    #[tokio::test]
    async fn background_retry_unblocks_saves_once_getkey_answers() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let tee_key = agent(GetKeyBehavior::Derive([3; 32]))
            .await
            .client()
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .unwrap();
        std::fs::write(&path, one_group_blob(&tee_key)).unwrap();

        // Fails through the boot retries (3 calls), then answers on a background retry.
        let slow = agent(GetKeyBehavior::FailFirst(5, [3; 32])).await;
        let store = open_with(&slow, &path).await;
        assert!(!store.is_transcribe_enabled("group.one"));
        for _ in 0..100 {
            if store.is_transcribe_enabled("group.one") {
                break;
            }
            tokio::time::sleep(std::time::Duration::from_millis(10)).await;
        }
        assert!(store.is_transcribe_enabled("group.one"));
        store.persist_now().await.unwrap();
    }

    #[tokio::test]
    async fn info_failure_keeps_the_getkey_candidate() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let up = agent(GetKeyBehavior::Derive([3; 32])).await;
        let tee_key = up
            .client()
            .get_encryption_key(KEY_DERIVATION_PATH)
            .await
            .unwrap();
        std::fs::write(&path, one_group_blob(&tee_key)).unwrap();

        let no_info = MockGuestAgent::start(MockGuestAgentConfig {
            info_fails: true,
            get_key: GetKeyBehavior::Derive([3; 32]),
            ..Default::default()
        })
        .await;
        let store = open_with(&no_info, &path).await;
        assert!(store.is_transcribe_enabled("group.one"));
        store.persist_now().await.unwrap();
    }

    #[tokio::test]
    async fn remigration_refreshes_the_backup() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let stable = appinfo_fallback_key("app-1", None);
        let up = agent(GetKeyBehavior::Derive([3; 32])).await;

        std::fs::write(&path, one_group_blob(&stable)).unwrap();
        open_with(&up, &path).await;

        // Rollback: an old image writes newer data with the AppInfo key. Re-upgrade.
        let v2 = one_group_blob(&stable);
        std::fs::write(&path, &v2).unwrap();
        open_with(&up, &path).await;
        assert_eq!(std::fs::read(bak_path(&path)).unwrap(), v2);
    }

    #[tokio::test]
    async fn expired_backup_is_deleted_and_fresh_one_kept() {
        let dir = tempdir().unwrap();
        let path = dir.path().join("group_prefs.enc");
        let up = agent(GetKeyBehavior::Derive([3; 32])).await;
        std::fs::write(&path, one_group_blob(&appinfo_fallback_key("app-1", None))).unwrap();
        open_with(&up, &path).await; // migrates, writes a fresh backup
        open_with(&up, &path).await;
        assert!(bak_path(&path).exists(), "fresh backup kept");

        let old = std::time::SystemTime::now() - BACKUP_RETENTION - Duration::from_secs(60);
        std::fs::File::options()
            .write(true)
            .open(bak_path(&path))
            .unwrap()
            .set_modified(old)
            .unwrap();
        open_with(&up, &path).await;
        assert!(!bak_path(&path).exists(), "expired backup deleted");
    }
}
