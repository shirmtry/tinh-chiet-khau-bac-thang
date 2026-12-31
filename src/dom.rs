use wasm_bindgen::prelude::*;
use web_sys::{Event, HtmlElement};

pub fn window() -> web_sys::Window {
    web_sys::window().unwrap_throw()
}

pub fn el(id: &str) -> HtmlElement {
    window()
        .document()
        .unwrap_throw()
        .get_element_by_id(id)
        .unwrap_or_else(|| wasm_bindgen::throw_str(&format!("Thiếu phần tử #{id}")))
        .unchecked_into()
}

pub fn value(id: &str) -> String {
    field_value(&el(id))
}

pub fn field_value(field: &web_sys::Element) -> String {
    if let Some(input) = field.dyn_ref::<web_sys::HtmlInputElement>() {
        input.value()
    } else if let Some(select) = field.dyn_ref::<web_sys::HtmlSelectElement>() {
        select.value()
    } else {
        field
            .unchecked_ref::<web_sys::HtmlTextAreaElement>()
            .value()
    }
}

pub fn num(id: &str) -> f64 {
    value(id)
        .parse::<f64>()
        .ok()
        .filter(|n| n.is_finite())
        .unwrap_or_default()
}

pub fn text(id: &str, content: impl AsRef<str>) {
    el(id).set_text_content(Some(content.as_ref()));
}

pub fn html(id: &str, content: impl AsRef<str>) {
    el(id).set_inner_html(content.as_ref());
}

/// One listener per control, kept for the page's lifetime. Dynamic rows use delegation.
pub fn on(id: &str, event: &str, handler: impl FnMut(Event) + 'static) {
    let callback = Closure::<dyn FnMut(Event)>::new(handler);
    el(id)
        .add_event_listener_with_callback(event, callback.as_ref().unchecked_ref())
        .unwrap_throw();
    callback.forget();
}

pub fn closest(event: &Event, selector: &str) -> Option<web_sys::Element> {
    event
        .target()?
        .dyn_into::<web_sys::Element>()
        .ok()?
        .closest(selector)
        .ok()?
}

pub fn data(event: &Event, key: &str) -> Option<String> {
    let attribute = format!("data-{key}");
    closest(event, &format!("[{attribute}]"))?.get_attribute(&attribute)
}

pub fn vnd(amount: f64) -> String {
    // Math.round rounds halfway values toward +infinity, including losses.
    let rounded = js_sys::Math::round(amount);
    let whole = if rounded == 0.0 { 0.0 } else { rounded };
    let localized = js_sys::Number::from(whole).to_locale_string("vi-VN");
    format!("{}₫", String::from(localized))
}

pub fn toast(message: impl AsRef<str>) {
    let node = el("toast");
    node.set_text_content(Some(message.as_ref()));
    node.set_class_name("toast");
    // Restart the CSS timer when actions happen in quick succession.
    let _ = node.offset_width();
    node.set_class_name("toast show");
}

pub fn copy(message: String) {
    use wasm_bindgen_futures::{JsFuture, spawn_local};
    let clipboard = window().navigator().clipboard();
    const MANUAL: &str = "Không copy tự động được — hãy bôi đen và copy thủ công";
    if clipboard.is_undefined() || clipboard.is_null() {
        toast(MANUAL);
        return;
    }
    let pending = clipboard.write_text(&message);
    spawn_local(async move {
        if JsFuture::from(pending).await.is_ok() {
            toast("Đã copy!");
        } else {
            toast(MANUAL);
        }
    });
}

/// Read the pre-migration storage key. Never overwrite malformed data.
pub fn load<T: serde::de::DeserializeOwned>(key: &str, fallback: T) -> T {
    let stored = window()
        .local_storage()
        .ok()
        .flatten()
        .and_then(|db| db.get_item(&format!("tool:{key}")).ok().flatten());
    if let Some(raw) = stored.filter(|s| s != "null") {
        if let Ok(parsed) = serde_json::from_str(&raw) {
            return parsed;
        }
        READ_ONLY.with(|state| state.set(true));
        storage_error(
            "Không đọc được dữ liệu cũ. Để bảo vệ bản gốc, các thay đổi chỉ được giữ trong tab này.",
        );
    }
    fallback
}

thread_local! {
    static READ_ONLY: std::cell::Cell<bool> = const { std::cell::Cell::new(false) };
}

fn storage_error(message: &str) {
    let notice = el("storage-warning");
    notice.set_text_content(Some(message));
    notice.set_hidden(false);
}

pub fn save<T: serde::Serialize + ?Sized>(key: &str, data: &T) {
    if READ_ONLY.with(|state| state.get()) {
        return;
    }
    let saved = window().local_storage().ok().flatten().and_then(|db| {
        let json = serde_json::to_string(data).ok()?;
        db.set_item(&format!("tool:{key}"), &json).ok()
    });
    if saved.is_none() {
        storage_error(
            "Không lưu được dữ liệu trên trình duyệt. Hãy giữ tab này mở và kiểm tra dung lượng hoặc quyền lưu trữ.",
        );
    } else {
        el("storage-warning").set_hidden(true);
    }
}
