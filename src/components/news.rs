use leptos::prelude::*;
use leptos_meta::{Link, Meta, Title};
use leptos_router::LazyRoute;
use leptos_router::components::A;
use leptos_router::hooks::{use_params_map, use_query_map};
use leptos_router::lazy_route;

use crate::error_template::{AppError, app_error_view};
use crate::i18n::*;
use crate::locale::localized_path;
use crate::metadata_helpers::{
    canonical_url, encode_path_segment, title_with_site,
};
use crate::server::functions::{
    NewsArticle, NewsKind, NewsSummary, get_news_article, get_news_list,
};

#[derive(Clone)]
pub struct NewsLazy;

#[lazy_route]
impl LazyRoute for NewsLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <NewsPage/> }.into_any()
    }
}

#[derive(Clone)]
pub struct NewsArticleLazy;

#[lazy_route]
impl LazyRoute for NewsArticleLazy {
    fn data() -> Self {
        Self
    }

    fn view(_this: Self) -> AnyView {
        view! { <NewsArticlePage/> }.into_any()
    }
}

/// Articles are English on every locale route, so only the English URL is
/// canonical and indexable.
#[component]
fn NewsMeta(
    #[prop(into)] title: String,
    #[prop(into)] description: String,
    #[prop(into)] path: String,
    locale: Locale,
) -> impl IntoView {
    let noindex = !matches!(locale, Locale::en);
    view! {
        <Title text=title_with_site(&title)/>
        <Meta name="description" content=description/>
        <Link rel="canonical" href=canonical_url(&path)/>
        <Link rel="alternate" type_="application/atom+xml" href="/news/feed.xml" title="Exodata news"/>
        {noindex.then(|| view! { <Meta name="robots" content="noindex"/> })}
    }
}

#[component]
fn NewsFeedButton() -> impl IntoView {
    view! {
        <a href="/news/feed.xml" rel="external" class="news-feed-button">
            <svg
                class="news-feed-button__icon"
                viewBox="0 0 24 24"
                fill="currentColor"
                aria-hidden="true"
                focusable="false"
                xmlns="http://www.w3.org/2000/svg"
            >
                <path d="M6.18 15.64a2.18 2.18 0 0 1 2.18 2.18C8.36 19 7.38 20 6.18 20C5 20 4 19 4 17.82a2.18 2.18 0 0 1 2.18-2.18M4 4.44A15.56 15.56 0 0 1 19.56 20h-2.83A12.73 12.73 0 0 0 4 7.27V4.44m0 5.66a9.9 9.9 0 0 1 9.9 9.9h-2.83A7.07 7.07 0 0 0 4 12.93V10.1Z"/>
            </svg>
            <span>"RSS feed"</span>
        </a>
    }
}

#[component]
pub fn NewsPage() -> impl IntoView {
    let locale = use_i18n().get_locale_untracked();
    let query = use_query_map();
    let kind = Memo::new(move |_| {
        query
            .read()
            .get("kind")
            .and_then(|value| NewsKind::parse(&value))
    });
    let news = Resource::new(|| (), |_| get_news_list());

    view! {
        <NewsMeta
            title="Exoplanet News"
            description="New planets in the NASA Exoplanet Archive, a weekly list of recent exoplanet papers, and notable discoveries, explained with catalog data."
            path="/news"
            locale
        />

        <div class="news-page">
            <div class="news-page__container">
                <header class="news-header news-header--with-feed">
                    <h1 class="news-header__title">"Exoplanet news"</h1>
                    <p class="news-header__lead">
                        "What changed in the catalog, which papers are worth reading, and why it matters."
                    </p>
                    <div class="news-feed">
                        <NewsFeedButton/>
                        <p class="news-feed__hint">"Follow new articles in any feed reader."</p>
                    </div>
                </header>

                <nav class="news-filters" aria-label="Filter news">
                    <NewsFilter label="All" value=None kind locale/>
                    {NewsKind::ALL.into_iter().map(|value| view! {
                        <NewsFilter label=value.label() value=Some(value) kind locale/>
                    }).collect::<Vec<_>>()}
                </nav>

                <Suspense fallback=|| view! { <p class="news-empty">"Loading news…"</p> }>
                    {move || news.get().map(|result| match result {
                        Ok(articles) => {
                            let shown: Vec<_> = articles
                                .into_iter()
                                .filter(|article| kind.get().is_none_or(|kind| article.kind == kind))
                                .collect();
                            if shown.is_empty() {
                                view! { <p class="news-empty">"No articles here yet."</p> }.into_any()
                            } else {
                                view! {
                                    <ul class="news-list">
                                        {shown.into_iter().map(|article| view! {
                                            <li><NewsCard article locale/></li>
                                        }).collect::<Vec<_>>()}
                                    </ul>
                                }.into_any()
                            }
                        }
                        Err(_) => view! { <p class="news-empty">"News is temporarily unavailable."</p> }.into_any(),
                    })}
                </Suspense>
            </div>
        </div>
    }
}

#[component]
fn NewsFilter(
    label: &'static str,
    value: Option<NewsKind>,
    kind: Memo<Option<NewsKind>>,
    locale: Locale,
) -> impl IntoView {
    let path = localized_path("/news", locale);
    let href = match value {
        Some(value) => format!("{path}?kind={}", value.as_str()),
        None => path,
    };
    let is_active = move || kind.get() == value;

    view! {
        <A
            href=href
            attr:class=move || {
                if is_active() { "news-filter news-filter--active" } else { "news-filter" }
            }
        >
            {label}
        </A>
    }
}

#[component]
fn NewsCard(article: NewsSummary, locale: Locale) -> impl IntoView {
    let href = localized_path(&format!("/news/{}", article.slug), locale);
    view! {
        <A href=href attr:class="news-card">
            <p class="news-meta">
                <time datetime=article.date.clone()>{article.date.clone()}</time>
                <span>{article.kind.label()}</span>
            </p>
            <h2 class="news-card__title">{article.title}</h2>
            <p class="news-card__summary">{article.summary}</p>
        </A>
    }
}

#[component]
pub fn NewsArticlePage() -> impl IntoView {
    let params = use_params_map();
    let locale = use_i18n().get_locale_untracked();
    let article = Resource::new(
        move || params.read().get("slug").unwrap_or_default(),
        get_news_article,
    );

    view! {
        <Suspense fallback=|| view! {
            <div class="news-page">
                <div class="news-page__container">
                    <p class="news-empty">"Loading article…"</p>
                </div>
            </div>
        }>
            {move || article.get().map(|result| match result {
                Ok(Some(article)) => view! { <NewsArticleView article locale/> }.into_any(),
                Ok(None) => app_error_view(AppError::NotFound),
                Err(_) => app_error_view(AppError::InternalServerError),
            })}
        </Suspense>
    }
}

#[component]
fn NewsArticleView(article: NewsArticle, locale: Locale) -> impl IntoView {
    let NewsArticle {
        summary,
        data_through,
        planets,
        sources,
        html,
    } = article;

    view! {
        <NewsMeta
            title=summary.title.clone()
            description=summary.summary.clone()
            path=format!("/news/{}", summary.slug)
            locale
        />

        <div class="news-page">
            <article class="news-page__container">
                <p class="news-back">
                    <A href=localized_path("/news", locale)>"← All news"</A>
                </p>
                <header class="news-header">
                    <p class="news-meta">
                        <time datetime=summary.date.clone()>{summary.date.clone()}</time>
                        <span>{summary.kind.label()}</span>
                        {data_through.map(|date| view! {
                            <span>{format!("Archive data through {date}")}</span>
                        })}
                    </p>
                    <h1 class="news-header__title">{summary.title}</h1>
                    <p class="news-header__lead">{summary.summary}</p>
                </header>

                <div class="docs-content" inner_html=html></div>

                {(!planets.is_empty()).then(|| view! {
                    <section class="news-aside">
                        <h2 class="news-aside__title">"Planets in this article"</h2>
                        <ul class="news-planets">
                            {planets.into_iter().map(|name| {
                                let href = localized_path(
                                    &format!("/exoplanets/{}", encode_path_segment(&name)),
                                    locale,
                                );
                                view! {
                                    <li><A href=href attr:class="news-planets__link">{name}</A></li>
                                }
                            }).collect::<Vec<_>>()}
                        </ul>
                    </section>
                })}

                {(!sources.is_empty()).then(|| view! {
                    <section class="news-aside">
                        <h2 class="news-aside__title">"Sources"</h2>
                        <ul class="news-sources">
                            {sources.into_iter().map(|url| view! {
                                <li>
                                    <a href=url.clone() class="news-sources__link" rel="noopener noreferrer">
                                        {url.clone()}
                                    </a>
                                </li>
                            }).collect::<Vec<_>>()}
                        </ul>
                    </section>
                })}

                <div class="news-feed news-feed--article">
                    <NewsFeedButton/>
                </div>
            </article>
        </div>
    }
}
