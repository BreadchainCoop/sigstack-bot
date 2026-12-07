//! Plan SKU ↔ Stripe Price mapping.

use signal_bot::entitlements_store::PlanSku;

use crate::config::StripeConfig;

/// Every SKU the site can send to checkout (alpha is redeemed, never bought).
pub const CHECKOUT_SKUS: [PlanSku; 6] = [
    PlanSku::AllAccess3,
    PlanSku::AllAccess10,
    PlanSku::AllAccess3Yearly,
    PlanSku::AllAccess10Yearly,
    PlanSku::Lifetime3,
    PlanSku::Lifetime10,
];

pub fn parse_plan_sku(s: &str) -> Option<PlanSku> {
    let s = s.trim();
    CHECKOUT_SKUS
        .into_iter()
        .find(|sku| plan_sku_str(*sku) == s)
}

pub fn plan_sku_str(sku: PlanSku) -> &'static str {
    match sku {
        PlanSku::AllAccess3 => "all-access-3",
        PlanSku::AllAccess10 => "all-access-10",
        PlanSku::AllAccess3Yearly => "all-access-3-yearly",
        PlanSku::AllAccess10Yearly => "all-access-10-yearly",
        PlanSku::Lifetime3 => "lifetime-3",
        PlanSku::Lifetime10 => "lifetime-10",
        PlanSku::BundleAllAlpha => "bundle-all-alpha",
    }
}

pub fn price_id_for(sku: PlanSku, cfg: &StripeConfig) -> Result<&str, String> {
    let id = match sku {
        PlanSku::AllAccess3 => cfg.price_all_access_3.as_str(),
        PlanSku::AllAccess10 => cfg.price_all_access_10.as_str(),
        PlanSku::AllAccess3Yearly => cfg.price_all_access_3_yearly.as_str(),
        PlanSku::AllAccess10Yearly => cfg.price_all_access_10_yearly.as_str(),
        PlanSku::Lifetime3 => cfg.price_lifetime_3.as_str(),
        PlanSku::Lifetime10 => cfg.price_lifetime_10.as_str(),
        PlanSku::BundleAllAlpha => {
            return Err("alpha is not a Stripe checkout SKU".into());
        }
    };
    if id.is_empty() {
        return Err(format!(
            "Stripe Price ID not configured for {}",
            plan_sku_str(sku)
        ));
    }
    Ok(id)
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> StripeConfig {
        StripeConfig {
            price_all_access_3: "p3".into(),
            price_all_access_10: "p10".into(),
            price_all_access_3_yearly: "p3y".into(),
            price_all_access_10_yearly: "p10y".into(),
            price_lifetime_3: "pl3".into(),
            price_lifetime_10: String::new(),
            ..StripeConfig::default()
        }
    }

    #[test]
    fn parse_known_skus() {
        assert_eq!(parse_plan_sku("all-access-3"), Some(PlanSku::AllAccess3));
        assert_eq!(parse_plan_sku("all-access-10"), Some(PlanSku::AllAccess10));
        assert!(parse_plan_sku("bundle-all-alpha").is_none());
        assert!(parse_plan_sku("nope").is_none());
    }

    #[test]
    fn every_checkout_sku_round_trips() {
        for sku in CHECKOUT_SKUS {
            assert_eq!(parse_plan_sku(plan_sku_str(sku)), Some(sku));
        }
        assert_eq!(
            parse_plan_sku(" lifetime-10 "),
            Some(PlanSku::Lifetime10),
            "trims whitespace"
        );
    }

    #[test]
    fn price_ids_map_per_sku() {
        let c = cfg();
        assert_eq!(price_id_for(PlanSku::AllAccess3, &c), Ok("p3"));
        assert_eq!(price_id_for(PlanSku::AllAccess10, &c), Ok("p10"));
        assert_eq!(price_id_for(PlanSku::AllAccess3Yearly, &c), Ok("p3y"));
        assert_eq!(price_id_for(PlanSku::AllAccess10Yearly, &c), Ok("p10y"));
        assert_eq!(price_id_for(PlanSku::Lifetime3, &c), Ok("pl3"));
        let missing = price_id_for(PlanSku::Lifetime10, &c).unwrap_err();
        assert!(missing.contains("lifetime-10"), "{missing}");
        assert!(price_id_for(PlanSku::BundleAllAlpha, &c).is_err());
    }
}
