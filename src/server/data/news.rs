//! Load published news articles from the local news directory.
use std::{fs, path::Path};

use serde::Deserialize;

use crate::components::docs::render::render_markdown;
use crate::server::functions::{NewsArticle, NewsKind, NewsSummary};

const FRONT_MATTER_FENCE: &str = "+++";

#[derive(Deserialize)]
struct FrontMatter {
    title: String,
    date: String,
    kind: NewsKind,
    summary: String,
    data_through: Option<String>,
    #[serde(default)]
    planets: Vec<String>,
    #[serde(default)]
    sources: Vec<String>,
}

/// Read every `<slug>.md` directly inside `news_dir`, newest first.
/// Subdirectories such as `drafts/` are ignored, invalid files are logged and
/// skipped, and a missing directory yields no articles.
pub fn load_news(news_dir: &Path) -> Vec<NewsArticle> {
    let entries = match fs::read_dir(news_dir) {
        Ok(entries) => entries,
        Err(error) => {
            tracing::info!(
                "News unavailable at {}: {}",
                news_dir.display(),
                error
            );
            return Vec::new();
        }
    };
    let mut articles = Vec::new();
    for entry in entries.flatten() {
        let path = entry.path();
        if !path.is_file()
            || path.extension().is_none_or(|extension| extension != "md")
        {
            continue;
        }
        match load_article(&path) {
            Ok(article) => articles.push(article),
            Err(error) => {
                tracing::error!(
                    "Skipping news article {}: {error}",
                    path.display()
                );
            }
        }
    }
    articles.sort_by(|a, b| {
        b.summary
            .date
            .cmp(&a.summary.date)
            .then_with(|| b.data_through.cmp(&a.data_through))
            .then_with(|| a.summary.slug.cmp(&b.summary.slug))
    });
    articles
}

fn load_article(path: &Path) -> Result<NewsArticle, String> {
    let slug = path
        .file_stem()
        .and_then(|stem| stem.to_str())
        .ok_or("file name is not valid UTF-8")?;
    let source = fs::read_to_string(path).map_err(|e| e.to_string())?;
    parse_article(slug, &source)
}

fn parse_article(slug: &str, source: &str) -> Result<NewsArticle, String> {
    if !slug
        .bytes()
        .all(|b| b.is_ascii_lowercase() || b.is_ascii_digit() || b == b'-')
    {
        return Err(
            "file name must use lowercase letters, digits, and hyphens".into()
        );
    }
    let (front_matter, body) = split_front_matter(source)?;
    let front_matter: FrontMatter =
        toml::from_str(&front_matter).map_err(|e| e.to_string())?;
    validate_date("date", &front_matter.date)?;
    if let Some(data_through) = &front_matter.data_through {
        validate_date("data_through", data_through)?;
    }

    // The page renders the title as its only <h1>. Markdown headings carry no
    // attributes and code is escaped, so these strings only match headings.
    let html = render_markdown(&body)
        .replace("<h1>", "<h2>")
        .replace("</h1>", "</h2>");

    Ok(NewsArticle {
        summary: NewsSummary {
            slug: slug.to_string(),
            title: front_matter.title,
            date: front_matter.date,
            kind: front_matter.kind,
            summary: front_matter.summary,
        },
        data_through: front_matter.data_through,
        planets: front_matter.planets,
        sources: front_matter.sources,
        html,
    })
}

/// Split `+++` fenced TOML from the Markdown body.
fn split_front_matter(source: &str) -> Result<(String, String), String> {
    let mut lines = source.lines();
    if lines.next().map(str::trim_end) != Some(FRONT_MATTER_FENCE) {
        return Err("missing opening +++ line".into());
    }
    let mut front_matter = String::new();
    for line in lines.by_ref() {
        if line.trim_end() == FRONT_MATTER_FENCE {
            return Ok((front_matter, lines.collect::<Vec<_>>().join("\n")));
        }
        front_matter.push_str(line);
        front_matter.push('\n');
    }
    Err("missing closing +++ line".into())
}

fn validate_date(field: &str, value: &str) -> Result<(), String> {
    let format = time::macros::format_description!("[year]-[month]-[day]");
    time::Date::parse(value, format)
        .map(|_| ())
        .map_err(|_| format!("{field} `{value}` is not a YYYY-MM-DD date"))
}

#[cfg(test)]
mod tests {
    use super::*;

    const BODY: &str = "# Heading\n\n> Quote\n\n<https://example.com/paper>\n";

    fn article(front_matter: &str) -> String {
        format!("+++\n{front_matter}\n+++\n{BODY}")
    }

    fn front_matter(date: &str) -> String {
        format!(
            "title = \"T\"\ndate = \"{date}\"\nkind = \"weekly\"\nsummary = \"S\""
        )
    }

    #[test]
    fn parses_metadata_and_renders_body() {
        let source = article(&format!(
            "{}\ndata_through = \"2026-12-17\"\nplanets = [\"PDS 70 e\"]\nsources = [\"https://example.com\"]",
            front_matter("2026-12-20")
        ));
        let parsed = parse_article("gaia-dr4", &source).unwrap();
        assert_eq!(parsed.summary.slug, "gaia-dr4");
        assert_eq!(parsed.summary.kind, NewsKind::Weekly);
        assert_eq!(parsed.data_through.as_deref(), Some("2026-12-17"));
        assert_eq!(parsed.planets, ["PDS 70 e"]);
        assert_eq!(parsed.sources, ["https://example.com"]);
        assert!(parsed.html.contains("<h2>Heading</h2>"));
        assert!(!parsed.html.contains("<h1>"));
        assert!(parsed.html.contains("<blockquote>"));
        assert!(parsed.html.contains("href=\"https://example.com/paper\""));
    }

    #[test]
    fn rejects_invalid_articles() {
        let valid = article(&front_matter("2026-12-20"));
        assert!(parse_article("ok", &valid).is_ok());
        assert!(parse_article("Not A Slug", &valid).is_err());
        assert!(parse_article("ok", "No front matter").is_err());
        assert!(parse_article("ok", "+++\ntitle = \"T\"").is_err());
        assert!(
            parse_article("ok", &article(&front_matter("2026-13-40"))).is_err()
        );
        assert!(parse_article("ok", &valid.replace("weekly", "other")).is_err());
        assert!(
            parse_article("ok", &valid.replace("summary = \"S\"", "")).is_err()
        );
    }

    #[test]
    fn loads_published_articles_newest_first() {
        let directory = std::env::temp_dir()
            .join(format!("exodata-news-{}", std::process::id()));
        let _ = fs::remove_dir_all(&directory);
        fs::create_dir_all(directory.join("drafts")).unwrap();
        let article_with_data_through =
            |date: &str, data_through: Option<&str>| {
                let mut front_matter = front_matter(date);
                if let Some(data_through) = data_through {
                    front_matter.push_str(&format!(
                        "\ndata_through = \"{data_through}\""
                    ));
                }
                article(&front_matter)
            };
        for (name, source) in [
            ("older.md", article_with_data_through("2026-12-13", None)),
            (
                "newer.md",
                article_with_data_through("2026-12-21", Some("2026-12-17")),
            ),
            (
                "a-bulletin.md",
                article_with_data_through("2026-12-20", Some("2026-12-17")),
            ),
            (
                "weekly-digest.md",
                article_with_data_through("2026-12-20", Some("2026-12-17")),
            ),
            (
                "archive-update.md",
                article_with_data_through("2026-12-20", Some("2026-12-03")),
            ),
            ("undated.md", article_with_data_through("2026-12-20", None)),
            (
                "drafts/draft.md",
                article_with_data_through("2026-12-27", None),
            ),
            ("notes.txt", article_with_data_through("2026-12-27", None)),
        ] {
            fs::write(directory.join(name), source).unwrap();
        }
        fs::write(directory.join("broken.md"), "No front matter").unwrap();

        let slugs: Vec<_> = load_news(&directory)
            .into_iter()
            .map(|article| article.summary.slug)
            .collect();
        assert_eq!(
            slugs,
            [
                "newer",
                "a-bulletin",
                "weekly-digest",
                "archive-update",
                "undated",
                "older"
            ]
        );
        assert!(load_news(&directory.join("absent")).is_empty());
        fs::remove_dir_all(&directory).unwrap();
    }
}
