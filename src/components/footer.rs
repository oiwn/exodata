use leptos::prelude::*;

use crate::i18n::*;

const APP_VERSION: &str = env!("CARGO_PKG_VERSION");
const BUILD_TIMESTAMP: &str = match option_env!("BUILD_TIMESTAMP") {
    Some(value) => value,
    None => "unknown",
};

#[component]
pub fn VersionFooter() -> impl IntoView {
    let i18n = use_i18n();
    view! {
        <footer class="site-footer">
            <div class="site-footer__inner">
                <span class="site-footer__pill--version">
                    <span class="text-slate-400">{t!(i18n, footer.version)}</span>
                    <span class="font-semibold text-cyan-300">{APP_VERSION}</span>
                </span>
                <span class="site-footer__pill--updated">
                    <span class="text-slate-400">{t!(i18n, footer.updated)}</span>
                    <span class="font-semibold text-slate-200">{BUILD_TIMESTAMP}</span>
                </span>
                <a
                    href="https://www.imscraping.ninja"
                    target="_blank"
                    rel="noopener noreferrer"
                    class="site-footer__link"
                >
                    {t!(i18n, footer.developed_by)}
                </a>
            </div>
        </footer>
    }
}
