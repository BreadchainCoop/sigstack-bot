//! `!link <code>` and `!enable-sigstack` — bind entitlements and unlock groups.
//!
//! Group bind for all-access packs is `!enable-sigstack` (not `!claim-group`).
//! Stripe pending tokens require `stripe_subscription_id` (post-checkout webhook) before bind.

use crate::commands::CommandHandler;
use crate::entitlements_store::{
    is_reusable_alpha_code, EntitlementSource, EntitlementsStore, PlanSku, RedeemReuseError,
};
use crate::error::AppResult;
use async_trait::async_trait;
use chrono::Utc;
use signal_bot_core::{starts_with_word, strip_word_prefix};
use signal_client::BotMessage;
use std::sync::Arc;

const LINK_USAGE: &str = "Usage: !link <code>";
const LINK_GROUP_WARN: &str =
    "Tip: prefer DMing this bot with !link so your code is not visible in the group.";
const ALREADY_ACTIVE_MSG: &str = "You already have an active entitlement linked to this account.";
const STRIPE_WAIT_CHECKOUT: &str = "Checkout is not finished yet. Complete payment on the Stripe page, wait a few seconds, then try !link again.";
const UNKNOWN_CODE_MSG: &str =
    "Unknown or already-used code. Check the code from your checkout or alpha email and try again.";
const NO_IDENTITY_MSG: &str = "Could not determine your Signal identity. Try again from Signal.";
const NO_ENTITLEMENT_MSG: &str =
    "No plan found. Run !enable-sigstack <code> in this group with your alpha or checkout code.";
const ENABLE_SUCCESS: &str =
    "Sigstack is on in this group. Anyone here can use !help and the product commands.";

pub struct LinkHandler {
    entitlements: Arc<EntitlementsStore>,
    bot_username: String,
}

impl LinkHandler {
    pub fn new(entitlements: Arc<EntitlementsStore>, bot_username: String) -> Self {
        Self {
            entitlements,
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
            "Invite this bot to a Signal group (username: {}), then run !enable-sigstack <code> there.",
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
            EntitlementSource::Stripe => "Stripe",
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
        if is_group {
            reply = format!("{LINK_GROUP_WARN}\n\n{reply}");
        }
        reply
    }

    fn owner_has_active_entitlement(&self, owner: &str) -> bool {
        self.entitlements.has_active_individual(owner, Utc::now())
    }

    /// Bind `code` to `owner`. Shared by `!link <code>` and `!enable-sigstack <code>`.
    /// `Err` carries the reply to send when the code cannot be linked.
    fn link_code(&self, owner: &str, code: &str) -> Result<LinkOutcome, String> {
        if is_reusable_alpha_code(code) {
            return match self.entitlements.redeem_reusable_alpha(owner.to_string()) {
                Ok(bound) => Ok(LinkOutcome::Bound(bound.plan_sku, bound.source)),
                Err(RedeemReuseError::AlreadyActive) => Ok(LinkOutcome::AlreadyActive),
                Err(RedeemReuseError::EmptyOwner) => Err(NO_IDENTITY_MSG.into()),
            };
        }

        let Some(pending) = self.entitlements.get_pending(code) else {
            if self.owner_has_active_entitlement(owner) {
                return Ok(LinkOutcome::AlreadyActive);
            }
            return Err(UNKNOWN_CODE_MSG.into());
        };

        if !pending.is_granting_at(Utc::now()) {
            let _ = self.entitlements.expire_due(Utc::now());
            return Err(match pending.source {
                EntitlementSource::Stripe => {
                    "That checkout code has expired. Start checkout again from the Plans page."
                        .into()
                }
                EntitlementSource::Alpha => {
                    "That code has expired. Ask for a new alpha code.".into()
                }
            });
        }

        // Stripe: require webhook fulfillment before bind (subscription id attached).
        if pending.source == EntitlementSource::Stripe
            && pending
                .stripe_subscription_id
                .as_deref()
                .unwrap_or("")
                .is_empty()
        {
            return Err(STRIPE_WAIT_CHECKOUT.into());
        }

        match self.entitlements.bind_link_token(code, owner.to_string()) {
            Ok(bound) => Ok(LinkOutcome::Bound(bound.plan_sku, bound.source)),
            Err(e) => Err(format!("Could not link that code: {e}")),
        }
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
            return Ok(NO_IDENTITY_MSG.into());
        }

        Ok(match self.link_code(&owner, code) {
            Ok(LinkOutcome::Bound(sku, source)) => self.linked_reply(sku, source, message.is_group),
            Ok(LinkOutcome::AlreadyActive) => ALREADY_ACTIVE_MSG.into(),
            Err(reply) => reply,
        })
    }

    /// `!enable-sigstack` or `!enable-sigstack <code>` in a group. With a code, links it
    /// first, so a new user needs no DM.
    async fn handle_enable_sigstack(&self, message: &BotMessage) -> AppResult<String> {
        if let Err(e) = self.entitlements.reload_if_stale().await {
            tracing::warn!("entitlements reload before !enable-sigstack failed: {e}");
        }
        let Some(group_id) = message.group_id.as_deref() else {
            return Ok(self.enable_usage());
        };
        let owner = Self::owner_key(message);
        if owner.is_empty() {
            return Ok(NO_IDENTITY_MSG.into());
        }

        let code = strip_word_prefix(&message.text, "!enable-sigstack")
            .map(str::trim)
            .filter(|c| !c.is_empty());
        let mut linked_plan = None;
        if let Some(code) = code {
            match self.link_code(&owner, code) {
                Ok(LinkOutcome::Bound(sku, source)) => linked_plan = Some((sku, source)),
                Ok(LinkOutcome::AlreadyActive) => {}
                Err(reply) => return Ok(reply),
            }
        }

        if !self.entitlements.has_active_individual(&owner, Utc::now()) {
            return Ok(NO_ENTITLEMENT_MSG.into());
        }

        let outcome = match self
            .entitlements
            .enable_sigstack(&owner, group_id.to_string())
        {
            Ok(_) => ENABLE_SUCCESS.to_string(),
            Err(e) => format!("Could not enable Sigstack in this group: {e}"),
        };

        // The code is spent once linked, so say so even when enabling failed; otherwise a
        // retry reports "already-used code" and the user thinks the code was bad.
        Ok(match linked_plan {
            Some((sku, source)) => format!(
                "Linked. Plan: {} ({}).\n\n{outcome}",
                Self::plan_label(sku),
                Self::source_label(source)
            ),
            None => outcome,
        })
    }
}

/// Result of binding a code to a Signal owner.
enum LinkOutcome {
    Bound(PlanSku, EntitlementSource),
    AlreadyActive,
}

#[async_trait]
impl CommandHandler for LinkHandler {
    fn matches(&self, message: &BotMessage) -> bool {
        starts_with_word(&message.text, "!link")
            || starts_with_word(&message.text, "!enable-sigstack")
    }

    fn label(&self) -> &'static str {
        "link"
    }

    async fn execute(&self, message: &BotMessage) -> AppResult<String> {
        if starts_with_word(&message.text, "!enable-sigstack") {
            return self.handle_enable_sigstack(message).await;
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
        LinkHandler::new(store, TEST_BOT_USERNAME.into())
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
    async fn link_rejects_expired_stripe() {
        let store = EntitlementsStore::new_in_memory();
        let past = Utc::now() - Duration::days(1);
        store
            .create_pending(
                "expired-stripe".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Stripe,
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
    async fn stripe_link_requires_subscription_id() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-unpaid".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Stripe,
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
    async fn stripe_link_then_enable_within_cap() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-paid".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Stripe,
                Some(Utc::now() + Duration::hours(48)),
                None,
                None,
            )
            .unwrap();
        store
            .attach_stripe_ids_to_pending(
                "tok-paid",
                Some("cus_test".into()),
                Some("sub_test".into()),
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
        assert!(link_reply.contains("Stripe"), "{link_reply}");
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
        assert!(over.contains("covers up to 3 groups"), "{over}");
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
        let handler = handler(store.clone());
        let reply = handler
            .execute(&group_msg("!enable-sigstack", "uuid-bob", "group.main"))
            .await
            .unwrap();
        assert!(reply.contains("!enable-sigstack <code>"), "{reply}");
        assert!(store.get_group("group.main").is_empty());
    }

    #[tokio::test]
    async fn enable_with_alpha_code_links_and_enables_without_dm() {
        let store = EntitlementsStore::new_in_memory();
        let codes = store.mint_alpha_codes(1, 90).unwrap();
        let handler = handler(store.clone());

        let reply = handler
            .execute(&group_msg(
                &format!("!enable-sigstack {}", codes[0]),
                "uuid-ada",
                "group.main",
            ))
            .await
            .unwrap();
        assert!(reply.contains("Linked"), "{reply}");
        assert!(reply.contains("Alpha all-access"), "{reply}");
        assert!(reply.contains("Sigstack is on"), "{reply}");
        assert!(!reply.contains("prefer DMing"), "{reply}");
        assert_eq!(store.get_individual("uuid-ada").len(), 1);
        assert_eq!(store.get_group("group.main").len(), 1);
        assert!(store.get_pending(&codes[0]).is_none());
    }

    #[tokio::test]
    async fn enable_with_reusable_code_then_again_in_second_group() {
        let store = EntitlementsStore::new_in_memory();
        let handler = handler(store.clone());
        let cmd = format!("!enable-sigstack {REUSABLE_ALPHA_CODE}");

        let first = handler
            .execute(&group_msg(&cmd, "uuid-ada", "group.a"))
            .await
            .unwrap();
        assert!(first.contains("Linked"), "{first}");

        // Already linked: the code is accepted again and just enables the group.
        let second = handler
            .execute(&group_msg(&cmd, "uuid-ada", "group.b"))
            .await
            .unwrap();
        assert_eq!(second, ENABLE_SUCCESS);
        assert_eq!(store.get_group("group.a").len(), 1);
        assert_eq!(store.get_group("group.b").len(), 1);
    }

    #[tokio::test]
    async fn enable_with_unknown_code_does_not_enable() {
        let store = EntitlementsStore::new_in_memory();
        let handler = handler(store.clone());
        let reply = handler
            .execute(&group_msg(
                "!enable-sigstack not-a-real-code",
                "uuid-bob",
                "group.main",
            ))
            .await
            .unwrap();
        assert_eq!(reply, UNKNOWN_CODE_MSG);
        assert!(store.get_group("group.main").is_empty());
    }

    #[tokio::test]
    async fn enable_with_unfinished_stripe_code_waits() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-unpaid".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Stripe,
                Some(Utc::now() + Duration::hours(48)),
                Some("cus_a".into()),
                None,
            )
            .unwrap();
        let handler = handler(store.clone());
        let reply = handler
            .execute(&group_msg(
                "!enable-sigstack tok-unpaid",
                "uuid-ada",
                "group.main",
            ))
            .await
            .unwrap();
        assert_eq!(reply, STRIPE_WAIT_CHECKOUT);
        assert!(store.get_group("group.main").is_empty());
    }

    #[tokio::test]
    async fn enable_with_code_reports_link_when_enable_fails() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-three".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Stripe,
                Some(Utc::now() + Duration::hours(48)),
                Some("cus_a".into()),
                Some("sub_a".into()),
            )
            .unwrap();
        store
            .bind_link_token("tok-three", "uuid-ada".into())
            .unwrap();
        for g in ["g1", "g2", "g3"] {
            store.enable_sigstack("uuid-ada", g.into()).unwrap();
        }
        let handler = handler(store.clone());

        // The alpha code links, but enabling still hits the full 3-group plan.
        let reply = handler
            .execute(&group_msg(
                &format!("!enable-sigstack {REUSABLE_ALPHA_CODE}"),
                "uuid-ada",
                "g4",
            ))
            .await
            .unwrap();
        assert!(
            reply.starts_with("Linked. Plan: Alpha all-access"),
            "{reply}"
        );
        assert!(reply.contains("Could not enable Sigstack"), "{reply}");
        assert!(store.get_group("g4").is_empty());
    }

    #[tokio::test]
    async fn enable_with_paid_code_links_and_enables() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-paid".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Stripe,
                Some(Utc::now() + Duration::hours(48)),
                Some("cus_a".into()),
                Some("sub_a".into()),
            )
            .unwrap();
        let handler = handler(store.clone());
        let reply = handler
            .execute(&group_msg(
                "!enable-sigstack tok-paid",
                "uuid-ada",
                "group.main",
            ))
            .await
            .unwrap();
        assert!(reply.contains("All-access · 3 groups (Stripe)"), "{reply}");
        assert_eq!(store.get_group("group.main").len(), 1);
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

    /// Alpha redeem must not be blocked by an unpaid Stripe pending for a different token.
    #[tokio::test]
    async fn coexist_alpha_link_while_unpaid_stripe_pending_exists() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-unpaid-other".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Stripe,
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
        // Unpaid Stripe pending untouched.
        assert!(store.get_pending("tok-unpaid-other").is_some());
    }

    /// Same owner: alpha first, then paid Stripe bind after webhook attach.
    #[tokio::test]
    async fn coexist_alpha_then_stripe_link_same_owner() {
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
                EntitlementSource::Stripe,
                Some(Utc::now() + Duration::hours(48)),
                None,
                None,
            )
            .unwrap();
        store
            .attach_stripe_ids_to_pending(
                "tok-paid-both",
                Some("cus_both".into()),
                Some("sub_both".into()),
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
    async fn coexist_stripe_token_and_alpha_code_are_distinct() {
        let store = EntitlementsStore::new_in_memory();
        store
            .create_pending(
                "tok-stripe-a".into(),
                PlanSku::AllAccess3,
                EntitlementSource::Stripe,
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
        assert!(stripe.contains("Stripe"), "{stripe}");

        let alpha = handler
            .execute(&dm(&format!("!link {}", alpha_codes[0]), "uuid-a"))
            .await
            .unwrap();
        assert!(alpha.contains("Alpha"), "{alpha}");
        assert_eq!(store.get_individual("uuid-s").len(), 1);
        assert_eq!(store.get_individual("uuid-a").len(), 1);
    }
}
