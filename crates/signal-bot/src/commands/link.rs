//! `!link <code>`, `!enable-sigstack`, `!disable-sigstack` and `!status` —
//! bind entitlements and manage the groups a plan covers.
//!
//! Group bind for all-access packs is `!enable-sigstack` (not `!claim-group`).
//!
//! Group names: the store keeps only Signal's opaque group ids. `!status` looks
//! names up live from Signal, shows them only in the owner's private chat and
//! only for groups the owner is still a member of, and never stores or logs them.
//! Paid pending tokens bind only after the checkout webhook records a successful payment
//! (`billing_payment_id`, or `billing_subscription_id` for subscriptions).

use crate::commands::CommandHandler;
use crate::entitlements_store::{
    is_reusable_alpha_code, EntitlementRecord, EntitlementSource, EntitlementStatus,
    EntitlementsStore, PlanSku, RedeemReuseError,
};
use crate::error::AppResult;
use async_trait::async_trait;
use chrono::{DateTime, Utc};
use signal_bot_core::{starts_with_word, strip_word_prefix};
use signal_client::{BotMessage, Group, SignalClient};
use std::collections::HashMap;
use std::sync::Arc;

const LINK_USAGE: &str = "Usage: !link <code>";
const LINK_GROUP_WARN: &str =
    "Tip: prefer DMing this bot with !link so your code is not visible in the group.";
const ALREADY_ACTIVE_MSG: &str = "You already have an active entitlement linked to this account.";
const WAIT_CHECKOUT: &str = "Checkout is not finished yet. Complete payment on the checkout page, wait a few seconds, then try !link again.";
const UNKNOWN_CODE_MSG: &str =
    "Unknown or already-used code. Check the code from your checkout or alpha email and try again.";
const ENABLE_SUCCESS: &str =
    "Sigstack is on in this group. Anyone here can use !help and the product commands.";
const STATUS_HINT: &str =
    "Send !status in a private chat with me any time to see your plan and groups.";
const STATUS_IN_GROUP: &str =
    "For your plan and the groups it covers, send !status in a private chat with me. Group names are only shown there.";
const DISABLE_DM_USAGE: &str = "Send !disable-sigstack in the group you want to turn off, or !disable-sigstack <number> here using the numbers from !status.";
const DISABLE_NUMBER_IN_GROUP: &str =
    "To free a slot by number, send !disable-sigstack <number> in a private chat with me.";
const LEFT_GROUP: &str = "A group you're no longer in";

pub struct LinkHandler {
    entitlements: Arc<EntitlementsStore>,
    signal: Arc<SignalClient>,
    bot_username: String,
}

/// Names of the groups the asker is a member of, keyed by both Signal ids
/// (`internal_id` and `group.…`). `None` when Signal could not be reached.
type GroupNames = Option<HashMap<String, String>>;

fn is_member(group: &Group, message: &BotMessage) -> bool {
    let me = [
        Some(message.source.trim()),
        message.source_number.as_deref(),
    ];
    group
        .members
        .iter()
        .any(|m| me.iter().flatten().any(|id| !id.is_empty() && m == id))
}

fn format_date(at: DateTime<Utc>) -> String {
    at.format("%-d %b %Y").to_string()
}

impl LinkHandler {
    pub fn new(
        entitlements: Arc<EntitlementsStore>,
        signal: Arc<SignalClient>,
        bot_username: String,
    ) -> Self {
        Self {
            entitlements,
            signal,
            bot_username,
        }
    }

    fn owner_key(message: &BotMessage) -> String {
        // Prefer envelope source (often UUID); phone is already in source when UUID absent.
        message.source.trim().to_string()
    }

    fn parse_link_code(text: &str) -> Option<&str> {
        Some(strip_word_prefix(text, "!link")?.trim())
    }

    fn enable_usage(&self) -> String {
        format!(
            "Run !enable-sigstack in a Signal group after inviting this bot (username: {}).",
            self.bot_username
        )
    }

    fn plan_label(sku: PlanSku) -> &'static str {
        match sku {
            PlanSku::AllAccess3 => "All-access · 3 groups",
            PlanSku::AllAccess10 => "All-access · 10 groups",
            PlanSku::AllAccess3Yearly => "All-access · 3 groups · yearly",
            PlanSku::AllAccess10Yearly => "All-access · 10 groups · yearly",
            PlanSku::Lifetime3 => "Lifetime · 3 groups",
            PlanSku::Lifetime10 => "Lifetime · 10 groups",
            PlanSku::BundleAllAlpha => "Alpha all-access",
        }
    }

    fn source_label(source: EntitlementSource) -> &'static str {
        match source {
            EntitlementSource::Paid => "paid",
            EntitlementSource::Alpha => "alpha",
        }
    }

    fn linked_reply(
        &self,
        bound_sku: PlanSku,
        bound_source: EntitlementSource,
        is_group: bool,
    ) -> String {
        let mut reply = format!(
            "Linked. Plan: {} ({}).",
            Self::plan_label(bound_sku),
            Self::source_label(bound_source)
        );
        if bound_sku.is_group_claimable() {
            let slots = match bound_sku.max_groups() {
                Some(n) => format!("Up to {n} Signal groups"),
                None => "Uncapped Signal groups (alpha)".into(),
            };
            reply.push_str(&format!(
                "\n\n{slots}. Create a Signal group with this bot, or open an existing group and invite it — username: {}\n\nThen in that group run !enable-sigstack so everyone there can use Sigstack.",
                self.bot_username
            ));
        }
        reply.push_str(&format!("\n\n{STATUS_HINT}"));
        if is_group {
            reply = format!("{LINK_GROUP_WARN}\n\n{reply}");
        }
        reply
    }

    /// Look up names for the groups the asker belongs to. Names stay in memory
    /// for this one reply; they are never stored or logged.
    async fn member_group_names(&self, message: &BotMessage) -> GroupNames {
        let groups = match self.signal.list_groups(&message.receiving_account).await {
            Ok(groups) => groups,
            Err(e) => {
                tracing::warn!("listing groups for !status failed: {e}");
                return None;
            }
        };
        let mut names = HashMap::new();
        for group in groups.iter().filter(|g| is_member(g, message)) {
            let name = if group.name.trim().is_empty() {
                "Unnamed group".to_string()
            } else {
                group.name.trim().to_string()
            };
            names.insert(group.internal_id.clone(), name.clone());
            names.insert(group.id.clone(), name);
        }
        Some(names)
    }

    fn group_label(names: &GroupNames, group_id: &str) -> String {
        match names {
            Some(map) => map
                .get(group_id)
                .cloned()
                .unwrap_or_else(|| LEFT_GROUP.to_string()),
            None => "Group (name unavailable right now)".to_string(),
        }
    }

    fn plan_state(record: &EntitlementRecord) -> String {
        match (record.status, record.expires_at) {
            (EntitlementStatus::PastDue, Some(until)) => format!(
                "payment overdue; access continues until {} while the payment is retried",
                format_date(until)
            ),
            (EntitlementStatus::PastDue, None) => {
                "payment overdue; access continues while the payment is retried".to_string()
            }
            (_, Some(until)) => format!("active until {}", format_date(until)),
            (_, None) if record.plan_sku.is_one_time() => "active, paid once".to_string(),
            (_, None) => "active, renews automatically".to_string(),
        }
    }

    async fn handle_status(&self, message: &BotMessage) -> AppResult<String> {
        if let Err(e) = self.entitlements.reload_if_stale().await {
            tracing::warn!("entitlements reload before !status failed: {e}");
        }
        if message.is_group {
            return Ok(STATUS_IN_GROUP.into());
        }
        let owner = Self::owner_key(message);
        let now = Utc::now();
        let records = self.entitlements.get_individual(&owner);
        let granting: Vec<&EntitlementRecord> =
            records.iter().filter(|r| r.is_granting_at(now)).collect();
        if granting.is_empty() {
            return Ok(if records.is_empty() {
                "No plan linked yet. Get a plan or an alpha code on the Plans page, then send !link <code> here.".into()
            } else {
                "Your plan has ended. Renew on the Plans page, then send !link with the new code."
                    .into()
            });
        }

        let mut reply = String::new();
        for record in &granting {
            reply.push_str(&format!(
                "Plan: {} ({}), {}.\n",
                Self::plan_label(record.plan_sku),
                Self::source_label(record.source),
                Self::plan_state(record)
            ));
        }

        let groups = self.entitlements.sponsored_groups(&owner, now);
        let cap = self
            .entitlements
            .enable_slots(&owner, now)
            .and_then(|(sku, _)| sku.max_groups());
        reply.push_str(&match cap {
            Some(max) => format!("\nGroups: {} of {max} in use", groups.len()),
            None => format!("\nGroups: {} in use (no limit)", groups.len()),
        });
        if groups.is_empty() {
            reply.push_str(&format!(
                ".\n\nInvite me to a Signal group (username: {}) and send !enable-sigstack there.",
                self.bot_username
            ));
            return Ok(reply);
        }
        reply.push_str(":\n");
        let names = self.member_group_names(message).await;
        for (i, gid) in groups.iter().enumerate() {
            reply.push_str(&format!("{}. {}\n", i + 1, Self::group_label(&names, gid)));
        }
        reply.push_str("\nTo free a slot, send !disable-sigstack in that group, or !disable-sigstack <number> here.");
        Ok(reply)
    }

    async fn handle_disable_sigstack(&self, message: &BotMessage) -> AppResult<String> {
        if let Err(e) = self.entitlements.reload_if_stale().await {
            tracing::warn!("entitlements reload before !disable-sigstack failed: {e}");
        }
        let owner = Self::owner_key(message);
        if owner.is_empty() {
            return Ok("Could not determine your Signal identity.".into());
        }
        let now = Utc::now();
        let arg = strip_word_prefix(&message.text, "!disable-sigstack")
            .map(str::trim)
            .unwrap_or("");

        if message.is_group {
            if !arg.is_empty() {
                return Ok(DISABLE_NUMBER_IN_GROUP.into());
            }
            let Some(group_id) = message.group_id.as_deref() else {
                return Ok(DISABLE_DM_USAGE.into());
            };
            if self.entitlements.disable_sigstack(&owner, group_id) {
                return Ok(if self.entitlements.is_group_enabled(group_id, now) {
                    "Your plan no longer covers this group and its slot is free. Another member's plan still covers it, so Sigstack stays on here.".into()
                } else {
                    "Sigstack is off in this group and its slot on your plan is free.".into()
                });
            }
            return Ok(if self.entitlements.is_group_enabled(group_id, now) {
                "Another member turned Sigstack on here, so only they can turn it off.".into()
            } else {
                "Sigstack is not on in this group.".into()
            });
        }

        if arg.is_empty() {
            return Ok(DISABLE_DM_USAGE.into());
        }
        let groups = self.entitlements.sponsored_groups(&owner, now);
        let Some(group_id) = arg
            .parse::<usize>()
            .ok()
            .and_then(|n| n.checked_sub(1))
            .and_then(|i| groups.get(i))
        else {
            return Ok(format!(
                "There is no group number {arg}. Send !status to see your groups."
            ));
        };
        let names = self.member_group_names(message).await;
        let label = Self::group_label(&names, group_id);
        self.entitlements.disable_sigstack(&owner, group_id);
        Ok(format!(
            "Freed slot {arg} ({label}). Your plan no longer covers that group."
        ))
    }

    /// Reply for `!enable-sigstack` when the plan is full. It is sent to the
    /// group, so it names no groups; `!status` in a DM lists them.
    fn limit_reached_reply(max: usize) -> String {
        let bigger = if max < 10 {
            " or switch to the 10-group plan on the Plans page"
        } else {
            ""
        };
        format!(
            "Your plan covers {max} groups and all {max} are in use. Send !status in a private chat with me to see them, then free one with !disable-sigstack{bigger}."
        )
    }

    fn owner_has_active_entitlement(&self, owner: &str) -> bool {
        self.entitlements.has_active_individual(owner, Utc::now())
    }

    async fn handle_link(&self, message: &BotMessage) -> AppResult<String> {
        if let Err(e) = self.entitlements.reload_if_stale().await {
            tracing::warn!("entitlements reload before !link failed: {e}");
        }
        let Some(code) = Self::parse_link_code(&message.text) else {
            return Ok(LINK_USAGE.into());
        };
        if code.is_empty() {
            return Ok(format!("Code cannot be empty.\n{LINK_USAGE}"));
        }

        let owner = Self::owner_key(message);
        if owner.is_empty() {
            return Ok("Could not determine your Signal identity. Try again from Signal.".into());
        }

        if is_reusable_alpha_code(code) {
            return match self.entitlements.redeem_reusable_alpha(owner) {
                Ok(bound) => Ok(self.linked_reply(bound.plan_sku, bound.source, message.is_group)),
                Err(RedeemReuseError::AlreadyActive) => Ok(ALREADY_ACTIVE_MSG.into()),
                Err(RedeemReuseError::EmptyOwner) => {
                    Ok("Could not determine your Signal identity. Try again from Signal.".into())
                }
            };
        }

        let pending = match self.entitlements.get_pending(code) {
            Some(p) => p,
            None => {
                if self.owner_has_active_entitlement(&owner) {
                    return Ok(ALREADY_ACTIVE_MSG.into());
                }
                return Ok(UNKNOWN_CODE_MSG.into());
            }
        };

        if !pending.is_granting_at(Utc::now()) {
            let _ = self.entitlements.expire_due(Utc::now());
            return Ok(match pending.source {
                EntitlementSource::Paid => {
                    "That checkout code has expired. Start checkout again from the Plans page."
                        .into()
                }
                EntitlementSource::Alpha => {
                    "That code has expired. Ask for a new alpha code.".into()
                }
            });
        }

        // Paid: bind only after the webhook records a successful payment. One-time
        // purchases (lifetime) have a payment id but never a subscription id.
        let has_id = |id: &Option<String>| id.as_deref().is_some_and(|s| !s.is_empty());
        if pending.source == EntitlementSource::Paid
            && !has_id(&pending.billing_payment_id)
            && !has_id(&pending.billing_subscription_id)
        {
            return Ok(WAIT_CHECKOUT.into());
        }

        match self.entitlements.bind_link_token(code, owner.clone()) {
            Ok(bound) => Ok(self.linked_reply(bound.plan_sku, bound.source, message.is_group)),
            Err(e) => Ok(format!("Could not link that code: {e}")),
        }
    }

    async fn handle_enable_sigstack(&self, message: &BotMessage) -> AppResult<String> {
        if let Err(e) = self.entitlements.reload_if_stale().await {
            tracing::warn!("entitlements reload before !enable-sigstack failed: {e}");
        }
        let Some(group_id) = message.group_id.as_deref() else {
            return Ok(self.enable_usage());
        };
        let owner = Self::owner_key(message);
        if owner.is_empty() {
            return Ok("Could not determine your Signal identity.".into());
        }

        if !self.entitlements.has_active_individual(&owner, Utc::now()) {
            return Ok(
                "No entitlement found. Link a plan with !link <code> first (checkout code or alpha)."
                    .into(),
            );
        }

        let now = Utc::now();
        if !self.entitlements.is_group_enabled(group_id, now) {
            if let Some((sku, used)) = self.entitlements.enable_slots(&owner, now) {
                if let Some(max) = sku.max_groups() {
                    if used.len() >= max && !used.iter().any(|g| g == group_id) {
                        return Ok(Self::limit_reached_reply(max));
                    }
                }
            }
        }

        match self
            .entitlements
            .enable_sigstack(&owner, group_id.to_string())
        {
            Ok(_) => Ok(ENABLE_SUCCESS.into()),
            Err(e) => Ok(format!("Could not enable Sigstack in this group: {e}")),
        }
    }
}

#[async_trait]
impl CommandHandler for LinkHandler {
    fn matches(&self, message: &BotMessage) -> bool {
        starts_with_word(&message.text, "!link")
            || starts_with_word(&message.text, "!enable-sigstack")
            || starts_with_word(&message.text, "!disable-sigstack")
            || starts_with_word(&message.text, "!status")
    }

    fn label(&self) -> &'static str {
        "link"
    }

    async fn execute(&self, message: &BotMessage) -> AppResult<String> {
        if starts_with_word(&message.text, "!enable-sigstack") {
            return self.handle_enable_sigstack(message).await;
        }
        if starts_with_word(&message.text, "!disable-sigstack") {
            return self.handle_disable_sigstack(message).await;
        }
        if starts_with_word(&message.text, "!status") {
            return self.handle_status(message).await;
        }
        if starts_with_word(&message.text, "!link") {
            return self.handle_link(message).await;
        }
        Ok(LINK_USAGE.into())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::entitlements_store::REUSABLE_ALPHA_CODE;
    use chrono::Duration;

    const TEST_BOT_USERNAME: &str = "sigstack.test";

    fn handler(store: Arc<EntitlementsStore>) -> LinkHandler {
        LinkHandler::new(
            store,
            Arc::new(SignalClient::new("http://127.0.0.1:9").unwrap()),
            TEST_BOT_USERNAME.into(),
        )
    }

    fn dm(text: &str, source: &str) -> BotMessage {
        BotMessage {
            source: source.into(),
            source_number: Some("+15551234567".into()),
            source_name: Some("Ada".into()),
            text: text.into(),
            timestamp: 1,
            message_timestamp: 1,
            is_group: false,
            group_id: None,
            group_name: None,
            receiving_account: "+15550000000".into(),
            attachments: vec![],
            quote: None,
        }
    }

    fn group_msg(text: &str, source: &str, group_id: &str) -> BotMessage {
        let mut m = dm(text, source);
        m.is_group = true;
        m.group_id = Some(group_id.into());
        m
    }

    #[tokio::test]
    async fn link_binds_pending_alpha() {
        let store = EntitlementsStore::new_in_memory();
        let codes = store.mint_alpha_codes(1, 90).unwrap();
        let handler = handler(store.clone());

        let reply = handler
            .execute(&dm(&format!("!link {}", codes[0]), "uuid-ada"))
            .await
            .unwrap();
        assert!(reply.contains("Linked"), "{reply}");
        assert!(reply.contains("Alpha all-access"), "{reply}");
        assert!(reply.contains("Uncapped"), "{reply}");
        assert!(reply.contains("Create a Signal group"), "{reply}");
        assert!(reply.contains(TEST_BOT_USERNAME), "{reply}");
        assert!(reply.contains("!enable-sigstack"), "{reply}");
        assert!(!reply.to_lowercase().contains("access through"), "{reply}");
        assert_eq!(store.get_individual("uuid-ada").len(), 1);
        assert!(store.get_pending(&codes[0]).is_none());
    }

    #[tokio::test]
    async fn link_rejects_unknown_code() {
        let store = EntitlementsStore::new_in_memory();
        let handler = handler(store);
        let reply = handler
            .execute(&dm("!link not-a-real-code", "uuid-ada"))
            .await
            .unwrap();
        assert!(reply.contains("Unknown"), "{reply}");
        assert!(!reply.contains("ask for a new alpha"), "{reply}");
    }

    #[tokio::test]
    async fn link_rejects_expired_alpha() {
        let store = EntitlementsStore::new_in_memory();
        let past = Utc::now() - Duration::days(1);
        store
            .create_pending(
                "expired-code".into(),
                PlanSku::BundleAllAlpha,
                EntitlementSource::Alpha,
                Some(past),
                None,
                None,
            )
            .unwrap();
        let handler = handler(store);
        let reply = handler
            .execute(&dm("!link expired-code", "uuid-ada"))
            .await
            .unwrap();
        assert!(reply.to_lowercase().contains("expired"), "{reply}");
        assert!(reply.contains("alpha"), "{reply}");
    }

    #[tokio::test]
    async fn link_rejects_expired_paid() {
        let store = EntitlementsStore::new_in_memory();
        let past = Utc::now() - Duration::days(1);
        store
            .create_pending(
                "expired-stripe".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Paid,
                Some(past),
                None,
                None,
            )
            .unwrap();
        let handler = handler(store);
        let reply = handler
            .execute(&dm("!link expired-stripe", "uuid-ada"))
            .await
            .unwrap();
        assert!(reply.to_lowercase().contains("expired"), "{reply}");
        assert!(reply.contains("Plans"), "{reply}");
    }

    #[tokio::test]
    async fn paid_link_requires_successful_payment() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-unpaid".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Paid,
                Some(Utc::now() + Duration::hours(48)),
                None,
                None,
            )
            .unwrap();
        let handler = handler(store.clone());
        let reply = handler
            .execute(&dm("!link tok-unpaid", "uuid-ada"))
            .await
            .unwrap();
        assert!(reply.contains("Checkout is not finished"), "{reply}");
        assert!(store.get_pending("tok-unpaid").is_some());
        assert!(store.get_individual("uuid-ada").is_empty());
    }

    #[tokio::test]
    async fn lifetime_links_after_one_time_payment_without_subscription() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-life".into(),
                PlanSku::Lifetime3,
                EntitlementSource::Paid,
                Some(Utc::now() + Duration::hours(48)),
                None,
                None,
            )
            .unwrap();
        store
            .attach_billing_ids_to_pending(
                "tok-life",
                Some("cus_life".into()),
                None,
                Some("pay_life".into()),
            )
            .unwrap();
        let reply = handler(store.clone())
            .execute(&dm("!link tok-life", "uuid-life"))
            .await
            .unwrap();
        assert!(reply.contains("Linked"), "{reply}");
        assert!(reply.contains("Lifetime · 3 groups"), "{reply}");
        let bound = &store.get_individual("uuid-life")[0];
        assert!(bound.expires_at.is_none());
    }

    #[tokio::test]
    async fn paid_link_then_enable_within_cap() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-paid".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Paid,
                Some(Utc::now() + Duration::hours(48)),
                None,
                None,
            )
            .unwrap();
        store
            .attach_billing_ids_to_pending(
                "tok-paid",
                Some("cus_test".into()),
                Some("sub_test".into()),
                Some("pay_test".into()),
            )
            .unwrap();

        let handler = handler(store.clone());
        let link_reply = handler
            .execute(&dm("!link tok-paid", "uuid-ada"))
            .await
            .unwrap();
        assert!(link_reply.contains("Linked"), "{link_reply}");
        assert!(link_reply.contains("All-access · 3 groups"), "{link_reply}");
        assert!(link_reply.contains("Up to 3"), "{link_reply}");
        assert!(link_reply.contains("(paid)"), "{link_reply}");
        assert!(store.get_pending("tok-paid").is_none());
        assert_eq!(store.get_individual("uuid-ada").len(), 1);

        for (i, gid) in ["g1", "g2", "g3"].iter().enumerate() {
            let reply = handler
                .execute(&group_msg("!enable-sigstack", "uuid-ada", gid))
                .await
                .unwrap();
            assert!(reply.contains("Sigstack is on"), "group {i}: {reply}");
        }
        let over = handler
            .execute(&group_msg("!enable-sigstack", "uuid-ada", "g4"))
            .await
            .unwrap();
        assert!(over.contains("all 3 are in use"), "{over}");
        assert!(over.contains("10-group plan"), "{over}");
        assert!(store.get_group("g4").is_empty());
    }

    #[tokio::test]
    async fn enable_sigstack_after_link() {
        let store = EntitlementsStore::new_in_memory();
        let codes = store.mint_alpha_codes(1, 90).unwrap();
        let handler = handler(store.clone());
        handler
            .execute(&dm(&format!("!link {}", codes[0]), "uuid-ada"))
            .await
            .unwrap();

        let reply = handler
            .execute(&group_msg("!enable-sigstack", "uuid-ada", "group.main"))
            .await
            .unwrap();
        assert!(reply.contains("Sigstack is on"), "{reply}");
        assert_eq!(store.get_group("group.main").len(), 1);
    }

    #[tokio::test]
    async fn enable_sigstack_dm_usage_includes_username() {
        let store = EntitlementsStore::new_in_memory();
        let handler = handler(store);
        let reply = handler
            .execute(&dm("!enable-sigstack", "uuid-ada"))
            .await
            .unwrap();
        assert!(reply.contains("!enable-sigstack"), "{reply}");
        assert!(reply.contains(TEST_BOT_USERNAME), "{reply}");
    }

    #[tokio::test]
    async fn enable_sigstack_multiple_groups() {
        let store = EntitlementsStore::new_in_memory();
        let handler = handler(store.clone());
        handler
            .execute(&dm(&format!("!link {REUSABLE_ALPHA_CODE}"), "uuid-ada"))
            .await
            .unwrap();

        handler
            .execute(&group_msg("!enable-sigstack", "uuid-ada", "group.a"))
            .await
            .unwrap();
        handler
            .execute(&group_msg("!enable-sigstack", "uuid-ada", "group.b"))
            .await
            .unwrap();
        assert_eq!(store.get_group("group.a").len(), 1);
        assert_eq!(store.get_group("group.b").len(), 1);
    }

    #[tokio::test]
    async fn enable_sigstack_requires_link() {
        let store = EntitlementsStore::new_in_memory();
        let handler = handler(store);
        let reply = handler
            .execute(&group_msg("!enable-sigstack", "uuid-bob", "group.main"))
            .await
            .unwrap();
        assert!(reply.contains("!link"), "{reply}");
    }

    #[tokio::test]
    async fn reusable_bread_grants_two_owners() {
        let store = EntitlementsStore::new_in_memory();
        let handler = handler(store.clone());

        let a = handler
            .execute(&dm(&format!("!link {REUSABLE_ALPHA_CODE}"), "uuid-a"))
            .await
            .unwrap();
        assert!(a.contains("Linked"), "{a}");
        let b = handler.execute(&dm("!link Bread", "uuid-b")).await.unwrap();
        assert!(b.contains("Linked"), "{b}");
        assert_eq!(store.get_individual("uuid-a").len(), 1);
        assert_eq!(store.get_individual("uuid-b").len(), 1);

        let again = handler
            .execute(&dm(&format!("!link {REUSABLE_ALPHA_CODE}"), "uuid-a"))
            .await
            .unwrap();
        assert!(again.contains("already have an active"), "{again}");
    }

    #[tokio::test]
    async fn minted_single_use_still_consumed() {
        let store = EntitlementsStore::new_in_memory();
        let codes = store.mint_alpha_codes(1, 90).unwrap();
        let handler = handler(store.clone());
        handler
            .execute(&dm(&format!("!link {}", codes[0]), "uuid-one"))
            .await
            .unwrap();
        assert!(store.get_pending(&codes[0]).is_none());
        let second = handler
            .execute(&dm(&format!("!link {}", codes[0]), "uuid-two"))
            .await
            .unwrap();
        assert!(second.contains("Unknown"), "{second}");
    }

    #[test]
    fn matches_link_and_enable() {
        let handler = handler(EntitlementsStore::new_in_memory());
        assert!(handler.matches(&dm("!link abc", "u")));
        assert!(handler.matches(&dm("!enable-sigstack", "u")));
        assert!(!handler.matches(&dm("!claim-group", "u")));
        assert!(!handler.matches(&dm("!help", "u")));
    }

    /// Alpha redeem must not be blocked by an unpaid paid pending for a different token.
    #[tokio::test]
    async fn coexist_alpha_link_while_unpaid_paid_pending_exists() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-unpaid-other".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Paid,
                Some(Utc::now() + Duration::hours(48)),
                None,
                None,
            )
            .unwrap();
        let codes = store.mint_alpha_codes(1, 90).unwrap();
        let handler = handler(store.clone());

        let reply = handler
            .execute(&dm(&format!("!link {}", codes[0]), "uuid-alpha"))
            .await
            .unwrap();
        assert!(reply.contains("Linked"), "{reply}");
        assert!(reply.contains("Alpha"), "{reply}");
        assert_eq!(store.get_individual("uuid-alpha").len(), 1);
        // Unpaid paid pending untouched.
        assert!(store.get_pending("tok-unpaid-other").is_some());
    }

    /// Same owner: alpha first, then paid bind after webhook attach.
    #[tokio::test]
    async fn coexist_alpha_then_paid_link_same_owner() {
        let store = EntitlementsStore::new_in_memory();
        let handler = handler(store.clone());
        handler
            .execute(&dm(&format!("!link {REUSABLE_ALPHA_CODE}"), "uuid-both"))
            .await
            .unwrap();

        store
            .create_pending(
                "tok-paid-both".into(),
                PlanSku::AllAccess10,
                EntitlementSource::Paid,
                Some(Utc::now() + Duration::hours(48)),
                None,
                None,
            )
            .unwrap();
        store
            .attach_billing_ids_to_pending(
                "tok-paid-both",
                Some("cus_both".into()),
                Some("sub_both".into()),
                Some("pay_both".into()),
            )
            .unwrap();

        let paid = handler
            .execute(&dm("!link tok-paid-both", "uuid-both"))
            .await
            .unwrap();
        assert!(paid.contains("Linked"), "{paid}");
        assert!(paid.contains("All-access · 10 groups"), "{paid}");
        assert_eq!(store.get_individual("uuid-both").len(), 2);
        assert!(store.get_pending("tok-paid-both").is_none());
    }

    #[tokio::test]
    async fn coexist_paid_token_and_alpha_code_are_distinct() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-stripe-a".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Paid,
                Some(Utc::now() + Duration::hours(48)),
                Some("cus_a".into()),
                Some("sub_a".into()),
            )
            .unwrap();
        let alpha_codes = store.mint_alpha_codes(1, 90).unwrap();
        let handler = handler(store.clone());

        let stripe = handler
            .execute(&dm("!link tok-stripe-a", "uuid-s"))
            .await
            .unwrap();
        assert!(stripe.contains("(paid)"), "{stripe}");

        let alpha = handler
            .execute(&dm(&format!("!link {}", alpha_codes[0]), "uuid-a"))
            .await
            .unwrap();
        assert!(alpha.contains("Alpha"), "{alpha}");
        assert_eq!(store.get_individual("uuid-s").len(), 1);
        assert_eq!(store.get_individual("uuid-a").len(), 1);
    }

    /// A linked paid 3-group plan for `owner`, sponsoring `groups`.
    async fn paid_owner(store: &Arc<EntitlementsStore>, owner: &str, groups: &[&str]) {
        let token = format!("tok-{owner}");
        store
            .create_pending(
                token.clone(),
                PlanSku::AllAccess3,
                EntitlementSource::Paid,
                None,
                None,
                None,
            )
            .unwrap();
        store
            .attach_billing_ids_to_pending(&token, None, Some(format!("sub-{owner}")), None)
            .unwrap();
        store.bind_link_token(&token, owner.into()).unwrap();
        for g in groups {
            store.enable_sigstack(owner, (*g).into()).unwrap();
        }
    }

    fn handler_with_signal(store: Arc<EntitlementsStore>, uri: &str) -> LinkHandler {
        LinkHandler::new(
            store,
            Arc::new(SignalClient::new(uri).unwrap()),
            TEST_BOT_USERNAME.into(),
        )
    }

    /// Signal lists two groups: "Book club" with Ada in it, and "Old team"
    /// without her. A third enabled group is missing from Signal entirely.
    async fn signal_with_groups() -> wiremock::MockServer {
        use wiremock::matchers::{method, path_regex};
        let mock = wiremock::MockServer::start().await;
        wiremock::Mock::given(method("GET"))
            .and(path_regex("^/v1/groups/"))
            .respond_with(
                wiremock::ResponseTemplate::new(200).set_body_json(serde_json::json!([
                    { "name": "Book club", "id": "group.Ym9vaw==", "internal_id": "g-book",
                      "members": ["+15551234567", "uuid-bob"] },
                    { "name": "Old team", "id": "group.b2xk", "internal_id": "g-old",
                      "members": ["uuid-bob"] }
                ])),
            )
            .mount(&mock)
            .await;
        mock
    }

    #[tokio::test]
    async fn status_without_a_plan_explains_linking() {
        let store = EntitlementsStore::new_in_memory();
        let reply = handler(store)
            .execute(&dm("!status", "uuid-new"))
            .await
            .unwrap();
        assert!(reply.contains("No plan linked yet"), "{reply}");
    }

    #[tokio::test]
    async fn status_after_plan_ends_points_to_renewal() {
        let store = EntitlementsStore::new_in_memory();
        paid_owner(&store, "uuid-ada", &[]).await;
        store
            .update_by_subscription("sub-uuid-ada", EntitlementStatus::Canceled, Some(None))
            .unwrap();
        let reply = handler(store)
            .execute(&dm("!status", "uuid-ada"))
            .await
            .unwrap();
        assert!(reply.contains("Your plan has ended"), "{reply}");
    }

    #[tokio::test]
    async fn status_in_a_group_shows_no_names() {
        let store = EntitlementsStore::new_in_memory();
        paid_owner(&store, "uuid-ada", &["g-book"]).await;
        let reply = handler(store)
            .execute(&group_msg("!status", "uuid-ada", "g-book"))
            .await
            .unwrap();
        assert_eq!(reply, STATUS_IN_GROUP);
    }

    #[tokio::test]
    async fn status_names_only_groups_the_owner_is_in() {
        let store = EntitlementsStore::new_in_memory();
        paid_owner(&store, "uuid-ada", &["g-book", "g-old"]).await;
        let mock = signal_with_groups().await;
        let reply = handler_with_signal(store, &mock.uri())
            .execute(&dm("!status", "uuid-ada"))
            .await
            .unwrap();
        assert!(
            reply.contains("All-access · 3 groups (paid), active, renews automatically"),
            "{reply}"
        );
        assert!(reply.contains("2 of 3 in use"), "{reply}");
        assert!(reply.contains("1. Book club"), "{reply}");
        assert!(reply.contains(&format!("2. {LEFT_GROUP}")), "{reply}");
        assert!(!reply.contains("Old team"), "{reply}");
        assert!(reply.contains("!disable-sigstack <number>"), "{reply}");
    }

    #[tokio::test]
    async fn status_without_groups_explains_enabling() {
        let store = EntitlementsStore::new_in_memory();
        let codes = store.mint_alpha_codes(1, 90).unwrap();
        store.bind_link_token(&codes[0], "uuid-ada".into()).unwrap();
        let reply = handler(store)
            .execute(&dm("!status", "uuid-ada"))
            .await
            .unwrap();
        assert!(
            reply.contains("Alpha all-access (alpha), active until"),
            "{reply}"
        );
        assert!(reply.contains("0 in use (no limit)"), "{reply}");
        assert!(reply.contains(TEST_BOT_USERNAME), "{reply}");
    }

    #[tokio::test]
    async fn status_still_lists_groups_when_signal_is_down() {
        let store = EntitlementsStore::new_in_memory();
        paid_owner(&store, "uuid-ada", &["g-book"]).await;
        let reply = handler(store)
            .execute(&dm("!status", "uuid-ada"))
            .await
            .unwrap();
        assert!(
            reply.contains("1. Group (name unavailable right now)"),
            "{reply}"
        );
    }

    #[test]
    fn plan_state_describes_each_case() {
        let store = EntitlementsStore::new_in_memory();
        let mut record = store
            .create_pending(
                "t".into(),
                PlanSku::Lifetime3,
                EntitlementSource::Paid,
                None,
                None,
                None,
            )
            .unwrap();
        assert_eq!(LinkHandler::plan_state(&record), "active, paid once");
        let until = Utc::now() + Duration::days(3);
        record.expires_at = Some(until);
        assert!(LinkHandler::plan_state(&record).starts_with("active until"));
        record.status = EntitlementStatus::PastDue;
        assert!(LinkHandler::plan_state(&record).contains(&format_date(until)));
        record.expires_at = None;
        assert!(LinkHandler::plan_state(&record).starts_with("payment overdue"));
    }

    #[tokio::test]
    async fn disable_in_group_frees_the_slot() {
        let store = EntitlementsStore::new_in_memory();
        paid_owner(&store, "uuid-ada", &["g1", "g2", "g3"]).await;
        let handler = handler(store.clone());

        let full = handler
            .execute(&group_msg("!enable-sigstack", "uuid-ada", "g4"))
            .await
            .unwrap();
        assert!(full.contains("all 3 are in use"), "{full}");

        let off = handler
            .execute(&group_msg("!disable-sigstack", "uuid-ada", "g2"))
            .await
            .unwrap();
        assert!(off.contains("Sigstack is off in this group"), "{off}");
        assert!(store.get_group("g2").is_empty());

        let on = handler
            .execute(&group_msg("!enable-sigstack", "uuid-ada", "g4"))
            .await
            .unwrap();
        assert!(on.contains("Sigstack is on"), "{on}");
    }

    #[tokio::test]
    async fn disable_in_group_respects_other_sponsors() {
        let store = EntitlementsStore::new_in_memory();
        paid_owner(&store, "uuid-ada", &["g1"]).await;
        // Bob's enable in a group that is already on uses none of his slots.
        paid_owner(&store, "uuid-bob", &["g1"]).await;
        assert!(store.sponsored_groups("uuid-bob", Utc::now()).is_empty());
        let handler = handler(store.clone());

        let not_mine = handler
            .execute(&group_msg("!disable-sigstack", "uuid-bob", "g1"))
            .await
            .unwrap();
        assert!(not_mine.contains("only they can turn it off"), "{not_mine}");

        // Rows written by older versions can have two plans covering one group.
        let mut bob = store.get_individual("uuid-bob").remove(0);
        bob.enabled_group_ids.push("g1".into());
        store.upsert(bob).unwrap();
        let shared = handler
            .execute(&group_msg("!disable-sigstack", "uuid-ada", "g1"))
            .await
            .unwrap();
        assert!(shared.contains("stays on here"), "{shared}");
        assert!(store.is_group_enabled("g1", Utc::now()));

        let off = handler
            .execute(&group_msg("!disable-sigstack", "uuid-ada", "g-none"))
            .await
            .unwrap();
        assert!(off.contains("not on in this group"), "{off}");

        let numbered = handler
            .execute(&group_msg("!disable-sigstack 1", "uuid-bob", "g1"))
            .await
            .unwrap();
        assert_eq!(numbered, DISABLE_NUMBER_IN_GROUP);
    }

    #[tokio::test]
    async fn disable_by_number_in_a_private_chat() {
        let store = EntitlementsStore::new_in_memory();
        paid_owner(&store, "uuid-ada", &["g-book", "g-old"]).await;
        let mock = signal_with_groups().await;
        let handler = handler_with_signal(store.clone(), &mock.uri());

        let usage = handler
            .execute(&dm("!disable-sigstack", "uuid-ada"))
            .await
            .unwrap();
        assert_eq!(usage, DISABLE_DM_USAGE);
        for bad in ["0", "3", "two"] {
            let reply = handler
                .execute(&dm(&format!("!disable-sigstack {bad}"), "uuid-ada"))
                .await
                .unwrap();
            assert!(reply.contains("no group number"), "{bad}: {reply}");
        }

        let freed = handler
            .execute(&dm("!disable-sigstack 1", "uuid-ada"))
            .await
            .unwrap();
        assert!(freed.contains("Freed slot 1 (Book club)"), "{freed}");
        assert!(store.get_group("g-book").is_empty());
        assert_eq!(
            store.sponsored_groups("uuid-ada", Utc::now()),
            vec!["g-old"]
        );
    }

    #[tokio::test]
    async fn enable_in_a_group_someone_else_enabled_skips_the_limit() {
        let store = EntitlementsStore::new_in_memory();
        paid_owner(&store, "uuid-ada", &["g1", "g2", "g3"]).await;
        paid_owner(&store, "uuid-bob", &["g-bob"]).await;
        let reply = handler(store)
            .execute(&group_msg("!enable-sigstack", "uuid-ada", "g-bob"))
            .await
            .unwrap();
        assert!(reply.contains("Sigstack is on"), "{reply}");
    }

    #[test]
    fn ten_group_limit_message_has_no_upgrade() {
        let reply = LinkHandler::limit_reached_reply(10);
        assert!(reply.contains("all 10 are in use"), "{reply}");
        assert!(!reply.contains("10-group plan"), "{reply}");
    }

    #[test]
    fn matches_status_and_disable() {
        let h = handler(EntitlementsStore::new_in_memory());
        assert!(h.matches(&dm("!status", "u")));
        assert!(h.matches(&dm("!disable-sigstack 2", "u")));
        assert!(!h.matches(&dm("!statuses", "u")));
    }
}
