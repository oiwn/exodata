use leptos::prelude::*;
use leptos::server_fn::ServerFnError;
use leptos::server_fn::codec::GetUrl;

#[cfg(feature = "ssr")]
use crate::server::handlers::ApiState;

#[derive(
    Clone, Copy, Debug, PartialEq, Eq, serde::Deserialize, serde::Serialize,
)]
#[serde(rename_all = "snake_case")]
pub enum NewsKind {
    Weekly,
    Arxiv,
    Community,
}

impl NewsKind {
    pub const ALL: [Self; 3] = [Self::Weekly, Self::Arxiv, Self::Community];

    /// The value used in front matter and in the `kind` query parameter.
    pub fn as_str(self) -> &'static str {
        match self {
            Self::Weekly => "weekly",
            Self::Arxiv => "arxiv",
            Self::Community => "community",
        }
    }

    pub fn label(self) -> &'static str {
        match self {
            Self::Weekly => "Catalog updates",
            Self::Arxiv => "arXiv papers",
            Self::Community => "Community",
        }
    }

    pub fn parse(value: &str) -> Option<Self> {
        Self::ALL.into_iter().find(|kind| kind.as_str() == value)
    }
}

/// What the `/news` list shows for one article.
#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct NewsSummary {
    pub slug: String,
    pub title: String,
    /// Publication date, `YYYY-MM-DD`.
    pub date: String,
    pub kind: NewsKind,
    pub summary: String,
}

#[derive(Clone, Debug, PartialEq, serde::Deserialize, serde::Serialize)]
pub struct NewsArticle {
    pub summary: NewsSummary,
    /// Latest archive `releasedate` the article covers, `YYYY-MM-DD`.
    pub data_through: Option<String>,
    /// Exact catalog planet names.
    pub planets: Vec<String>,
    pub sources: Vec<String>,
    pub html: String,
}

/// All published articles, newest first.
#[server(input = GetUrl)]
pub async fn get_news_list() -> Result<Vec<NewsSummary>, ServerFnError> {
    let state = expect_context::<ApiState>();
    Ok(state
        .news
        .iter()
        .map(|article| article.summary.clone())
        .collect())
}

#[server(input = GetUrl)]
pub async fn get_news_article(
    slug: String,
) -> Result<Option<NewsArticle>, ServerFnError> {
    let state = expect_context::<ApiState>();
    Ok(state
        .news
        .iter()
        .find(|article| article.summary.slug == slug)
        .cloned())
}
