use crate::{DEFAULTS, Quote, Tier, dom::*, quote};
use std::cell::RefCell;
use wasm_bindgen::prelude::*;

thread_local! {
    static TIERS: RefCell<Vec<Tier>> = RefCell::new(load("tiers", DEFAULTS.to_vec()));
}

fn current() -> Quote {
    TIERS.with_borrow(|tiers| quote(tiers, num("price"), num("qty")))
}

fn render() {
    let q = current();
    let Tier { from, pct } = q.tier;
    let label = if from <= 1. && pct == 0. {
        "Lẻ (0%)".to_owned()
    } else {
        format!("Từ {from} cái · -{pct}%")
    };
    text("tier", label);
    text("unit", vnd(q.unit));
    text("total", vnd(q.total));
    text(
        "save",
        format!("Khách tiết kiệm {} so với mua lẻ.", vnd(q.saved)),
    );
}

#[wasm_bindgen(start)]
pub fn start() {
    TIERS.with_borrow(|tiers| {
        let fields:String = tiers.iter().enumerate().map(|(i,t)| format!(r#"
            <div class="field"><label for="from-{i}">Bậc {} — từ (cái)</label>
            <input id="from-{i}" type="number" min="1" value="{}" data-i="{i}" data-k="from"></div>
            <div class="field"><label for="pct-{i}">Giảm (%)</label>
            <input id="pct-{i}" type="number" min="0" max="90" value="{}" data-i="{i}" data-k="pct"></div><div></div>"#,i+1,t.from,t.pct)).collect();
        html("tiers",fields);
    });
    on("tiers", "input", |event| {
        let Some(i) = data(&event, "i").and_then(|s| s.parse::<usize>().ok()) else {
            return;
        };
        TIERS.with_borrow_mut(|tiers| {
            let Some(tier) = tiers.get_mut(i) else {
                return;
            };
            match data(&event, "k").as_deref() {
                Some("from") => tier.from = num(&format!("from-{i}")),
                Some("pct") => tier.pct = num(&format!("pct-{i}")),
                _ => return,
            }
            save("tiers", tiers);
        });
        render();
    });
    for id in ["price", "qty"] {
        on(id, "input", |_| render());
    }
    on("btn-copy", "click", |_| {
        let q = current();
        copy(format!(
            "Báo giá: {} cái, đơn giá {} (giảm {}%), tổng {}.",
            q.quantity,
            vnd(q.unit),
            q.tier.pct,
            vnd(q.total)
        ));
    });
    render();
}
