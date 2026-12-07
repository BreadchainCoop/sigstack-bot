//! Plan SKU ↔ Dodo Payments product mapping.

use signal_bot::entitlements_store::PlanSku;

use crate::config::DodoConfig;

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

pub fn product_id_for(sku: PlanSku, cfg: &DodoConfig) -> Result<&str, String> {
    let id = match sku {
        PlanSku::AllAccess3 => cfg.product_all_access_3.as_str(),
        PlanSku::AllAccess10 => cfg.product_all_access_10.as_str(),
        PlanSku::AllAccess3Yearly => cfg.product_all_access_3_yearly.as_str(),
        PlanSku::AllAccess10Yearly => cfg.product_all_access_10_yearly.as_str(),
        PlanSku::Lifetime3 => cfg.product_lifetime_3.as_str(),
        PlanSku::Lifetime10 => cfg.product_lifetime_10.as_str(),
        PlanSku::BundleAllAlpha => {
            return Err("alpha is not a checkout SKU".into());
        }
    };
    if id.is_empty() {
        return Err(format!(
            "Dodo product ID not configured for {}",
            plan_sku_str(sku)
        ));
    }
    Ok(id)
}

/// The checkout SKU sold as this Dodo product, if any.
pub fn sku_for_product(product_id: &str, cfg: &DodoConfig) -> Option<PlanSku> {
    let product_id = product_id.trim();
    if product_id.is_empty() {
        return None;
    }
    CHECKOUT_SKUS
        .into_iter()
        .find(|sku| product_id_for(*sku, cfg).is_ok_and(|id| id == product_id))
}

#[cfg(test)]
mod tests {
    use super::*;

    fn cfg() -> DodoConfig {
        DodoConfig {
            product_all_access_3: "p3".into(),
            product_all_access_10: "p10".into(),
            product_all_access_3_yearly: "p3y".into(),
            product_all_access_10_yearly: "p10y".into(),
            product_lifetime_3: "pl3".into(),
            product_lifetime_10: String::new(),
            ..DodoConfig::default()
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
    fn product_ids_map_per_sku() {
        let c = cfg();
        assert_eq!(product_id_for(PlanSku::AllAccess3, &c), Ok("p3"));
        assert_eq!(product_id_for(PlanSku::AllAccess10, &c), Ok("p10"));
        assert_eq!(product_id_for(PlanSku::AllAccess3Yearly, &c), Ok("p3y"));
        assert_eq!(product_id_for(PlanSku::AllAccess10Yearly, &c), Ok("p10y"));
        assert_eq!(product_id_for(PlanSku::Lifetime3, &c), Ok("pl3"));
        let missing = product_id_for(PlanSku::Lifetime10, &c).unwrap_err();
        assert!(missing.contains("lifetime-10"), "{missing}");
        assert!(product_id_for(PlanSku::BundleAllAlpha, &c).is_err());
    }

    #[test]
    fn product_ids_map_back_to_skus() {
        let c = cfg();
        assert_eq!(
            sku_for_product("p10y", &c),
            Some(PlanSku::AllAccess10Yearly)
        );
        assert_eq!(sku_for_product("pl3", &c), Some(PlanSku::Lifetime3));
        assert_eq!(sku_for_product("unknown", &c), None);
        assert_eq!(sku_for_product("", &c), None);
    }
}
