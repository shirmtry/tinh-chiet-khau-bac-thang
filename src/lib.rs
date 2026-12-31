#[cfg(target_arch = "wasm32")]
mod dom;
#[cfg(target_arch = "wasm32")]
mod web;

use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq)]
pub struct Tier {
    pub from: f64,
    pub pct: f64,
}

pub const DEFAULTS: [Tier; 3] = [
    Tier { from: 1., pct: 0. },
    Tier { from: 10., pct: 5. },
    Tier {
        from: 50.,
        pct: 12.,
    },
];

#[derive(Debug, PartialEq)]
pub struct Quote {
    pub tier: Tier,
    pub quantity: f64,
    pub unit: f64,
    pub total: f64,
    pub saved: f64,
}

/// A single rate applies to the whole order. Ties go to the last matching row.
pub fn quote(tiers: &[Tier], price: f64, quantity: f64) -> Quote {
    let price = price.max(0.);
    let quantity = quantity.max(1.);
    let tier = tiers
        .iter()
        .copied()
        .filter(|t| t.from >= 1. && t.from <= quantity)
        .max_by(|a, b| a.from.total_cmp(&b.from))
        .unwrap_or(DEFAULTS[0]);
    let unit = price * (1. - tier.pct / 100.);
    let total = unit * quantity;
    Quote {
        tier,
        quantity,
        unit,
        total,
        saved: price * quantity - total,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn threshold_is_inclusive_for_all_units() {
        assert_eq!(quote(&DEFAULTS, 120_000., 9.).tier.pct, 0.);
        assert_eq!(quote(&DEFAULTS, 120_000., 10.).saved, 60_000.);
        let q = quote(&DEFAULTS, 120_000., 50.);
        assert_eq!((q.unit, q.total), (105_600., 5_280_000.));
    }
    #[test]
    fn legacy_storage_can_be_unsorted_with_duplicate_thresholds() {
        let tiers: Vec<Tier> =
            serde_json::from_str(r#"[{"from":10,"pct":5},{"from":2,"pct":3},{"from":10,"pct":8}]"#)
                .unwrap();
        assert_eq!(quote(&tiers, 100., 20.).tier.pct, 8.);
        assert_eq!(quote(&tiers, 100., 4.).tier.pct, 3.);
    }
    #[test]
    fn invalid_or_empty_tiers_fall_back_to_retail() {
        assert_eq!(
            quote(
                &[Tier {
                    from: 0.,
                    pct: 100.
                }],
                10.,
                0.
            )
            .total,
            10.
        );
        assert_eq!(quote(&[], -25., 10.).total, 0.);
    }
}
