//! Small client-only browser bridges for table view downloads and clipboard.

#[cfg(all(feature = "hydrate", target_arch = "wasm32"))]
mod platform {
    use wasm_bindgen::prelude::*;

    #[wasm_bindgen(inline_js = r#"
export function exodata_download(filename, mime, content) {
    const blob = new Blob([content], { type: mime });
    const url = URL.createObjectURL(blob);
    const anchor = document.createElement("a");
    anchor.href = url;
    anchor.download = filename;
    anchor.rel = "noopener";
    anchor.style.display = "none";
    document.body.appendChild(anchor);
    anchor.click();
    anchor.remove();
    setTimeout(() => URL.revokeObjectURL(url), 0);
}

export function exodata_copy_text(text) {
    if (navigator.clipboard && window.isSecureContext) {
        navigator.clipboard.writeText(text).catch(() => {});
        return true;
    }
    const textarea = document.createElement("textarea");
    textarea.value = text;
    textarea.setAttribute("readonly", "");
    textarea.style.position = "fixed";
    textarea.style.opacity = "0";
    document.body.appendChild(textarea);
    textarea.select();
    let ok = false;
    try {
        ok = document.execCommand("copy");
    } catch (_) {
        ok = false;
    }
    textarea.remove();
    return ok;
}

export function exodata_current_url() {
    return window.location.href;
}
"#)]
    extern "C" {
        #[wasm_bindgen(js_name = exodata_download)]
        fn js_download(filename: &str, mime: &str, content: &str);

        #[wasm_bindgen(js_name = exodata_copy_text)]
        fn js_copy_text(text: &str) -> bool;

        #[wasm_bindgen(js_name = exodata_current_url)]
        fn js_current_url() -> String;
    }

    pub fn download_file(filename: &str, mime: &str, content: &str) {
        js_download(filename, mime, content);
    }

    pub fn copy_text(text: &str) -> bool {
        js_copy_text(text)
    }

    pub fn current_url() -> String {
        js_current_url()
    }
}

#[cfg(not(all(feature = "hydrate", target_arch = "wasm32")))]
mod platform {
    pub fn download_file(_filename: &str, _mime: &str, _content: &str) {}

    pub fn copy_text(_text: &str) -> bool {
        false
    }

    pub fn current_url() -> String {
        String::new()
    }
}

pub use platform::{copy_text, current_url, download_file};
