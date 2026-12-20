use std::time::Duration;

use anyhow::{Context, Result, anyhow, bail};
use quick_xml::escape::resolve_xml_entity;
use quick_xml::events::{BytesRef, BytesStart, Event};
use quick_xml::{Decoder, Reader};
use reqwest::Url;
use serde_json::{Value, json};

const API_URL: &str = "https://export.arxiv.org/api/query";
const MAX_RESULTS: usize = 2000;

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Entry {
    pub date: String,
    pub published: String,
    pub arxiv_id: String,
    pub main_category: String,
    pub title: String,
    pub authors: Vec<String>,
    pub abstract_text: String,
    pub comment: Option<String>,
    pub doi: Option<String>,
}

impl Entry {
    pub fn link(&self) -> String {
        format!("https://arxiv.org/abs/{}", self.arxiv_id)
    }

    pub fn row(&self) -> Value {
        json!({
            "date": self.date,
            "arxiv_id": self.arxiv_id,
            "main_category": self.main_category,
            "title": self.title,
            "link": self.link(),
            "authors": self.authors,
            "abstract": self.abstract_text,
            "comment": self.comment,
            "doi": self.doi,
        })
    }
}

pub fn columns() -> Vec<String> {
    ["date", "arxiv_id", "main_category", "title", "link"]
        .into_iter()
        .map(str::to_string)
        .collect()
}

pub fn rows(entries: &[Entry]) -> Vec<Value> {
    entries.iter().map(Entry::row).collect()
}

pub fn run(from: &str, to: &str, category: &str) -> Result<Vec<Entry>> {
    let url = request_url(from, to, category)?;
    let xml = fetch(&url)?;
    parse_response(&xml)
}

pub fn validate_range(from: &str, to: &str) -> Result<()> {
    validate_date(from, "--from")?;
    validate_date(to, "--to")?;
    if from > to {
        bail!("--from {from} is after --to {to}");
    }
    Ok(())
}

fn validate_date(value: &str, name: &str) -> Result<()> {
    let bytes = value.as_bytes();
    let valid_shape = bytes.len() == 10
        && bytes[4] == b'-'
        && bytes[7] == b'-'
        && bytes.iter().enumerate().all(|(index, byte)| {
            index == 4 || index == 7 || byte.is_ascii_digit()
        });
    if !valid_shape {
        bail!("{name} must be a date in YYYY-MM-DD format: {value:?}");
    }
    Ok(())
}

pub fn request_url(from: &str, to: &str, category: &str) -> Result<Url> {
    validate_range(from, to)?;
    let from_day = from.replace('-', "");
    let to_day = to.replace('-', "");
    let search_query = format!(
        "cat:{category} AND submittedDate:[{from_day}0000 TO {to_day}2359]"
    );
    let mut url = Url::parse(API_URL)?;
    url.query_pairs_mut()
        .append_pair("search_query", &search_query)
        .append_pair("start", "0")
        .append_pair("max_results", &MAX_RESULTS.to_string())
        .append_pair("sortBy", "submittedDate")
        .append_pair("sortOrder", "ascending");
    Ok(url)
}

pub fn fetch(url: &Url) -> Result<String> {
    let client = reqwest::blocking::Client::builder()
        .timeout(Duration::from_secs(60))
        .build()
        .context("failed to build arXiv HTTP client")?;
    let response = client
        .get(url.clone())
        .send()
        .context("failed to request arXiv API")?
        .error_for_status()
        .context("arXiv API request failed")?;
    response.text().context("failed to read arXiv API response")
}

#[derive(Default)]
struct RawEntry {
    id: Option<String>,
    published: Option<String>,
    title: Option<String>,
    summary: Option<String>,
    authors: Vec<String>,
    comment: Option<String>,
    doi: Option<String>,
    primary_category: Option<String>,
    first_category: Option<String>,
}

struct Capture {
    field: String,
    text: String,
}

#[derive(Default)]
struct FeedState {
    total_results: Option<String>,
    entries: Vec<Entry>,
    current: Option<RawEntry>,
    capture: Option<Capture>,
}

impl FeedState {
    fn start(
        &mut self,
        element: &BytesStart<'_>,
        decoder: Decoder,
    ) -> Result<()> {
        let name = local_name(element.local_name().as_ref());
        match name.as_str() {
            "entry" => self.current = Some(RawEntry::default()),
            "primary_category" | "category" => {
                if let Some(term) = attribute(element, b"term", decoder)?
                    && let Some(raw) = self.current.as_mut()
                {
                    if name == "primary_category" {
                        raw.primary_category = Some(term);
                    } else if raw.first_category.is_none() {
                        raw.first_category = Some(term);
                    }
                }
            }
            "totalResults" => {
                self.capture = Some(Capture {
                    field: name,
                    text: String::new(),
                });
            }
            "id" | "published" | "title" | "summary" | "comment" | "doi"
            | "name"
                if self.current.is_some() =>
            {
                self.capture = Some(Capture {
                    field: name,
                    text: String::new(),
                });
            }
            _ => {}
        }
        Ok(())
    }

    fn end(&mut self, element_name: &str) -> Result<()> {
        if element_name == "entry" {
            if let Some(raw) = self.current.take() {
                self.entries.push(finalize_entry(raw)?);
            }
            self.capture = None;
            return Ok(());
        }
        if self
            .capture
            .as_ref()
            .is_some_and(|capture| capture.field == element_name)
        {
            let capture = self.capture.take().expect("capture matched");
            let value = capture.text;
            if element_name == "totalResults" {
                self.total_results = Some(value.trim().to_string());
            } else if let Some(raw) = self.current.as_mut() {
                match element_name {
                    "id" => raw.id = Some(value.trim().to_string()),
                    "published" => raw.published = Some(value.trim().to_string()),
                    "title" => raw.title = Some(collapse_whitespace(&value)),
                    "summary" => raw.summary = Some(collapse_whitespace(&value)),
                    "name" => {
                        let name = collapse_whitespace(&value);
                        if !name.is_empty() {
                            raw.authors.push(name);
                        }
                    }
                    "comment" => raw.comment = Some(collapse_whitespace(&value)),
                    "doi" => raw.doi = Some(collapse_whitespace(&value)),
                    _ => {}
                }
            }
        }
        Ok(())
    }
}

pub fn parse_response(xml: &str) -> Result<Vec<Entry>> {
    let mut reader = Reader::from_str(xml);
    let decoder = reader.decoder();
    let mut state = FeedState::default();
    loop {
        let event = reader
            .read_event()
            .context("failed to parse arXiv XML response")?;
        match event {
            Event::Start(element) => {
                state.start(&element, decoder)?;
            }
            Event::Empty(element) => {
                state.start(&element, decoder)?;
            }
            Event::End(element) => {
                let name = local_name(element.local_name().as_ref());
                state.end(&name)?;
            }
            Event::Text(text) => {
                if let Some(capture) = state.capture.as_mut() {
                    let decoded = text.decode().map_err(|error| {
                        anyhow!("invalid arXiv XML text: {error}")
                    })?;
                    capture.text.push_str(&decoded);
                }
            }
            Event::GeneralRef(reference) => {
                if let Some(capture) = state.capture.as_mut() {
                    capture.text.push_str(&reference_text(&reference)?);
                }
            }
            Event::CData(data) => {
                if let Some(capture) = state.capture.as_mut() {
                    let decoded = data.decode().map_err(|error| {
                        anyhow!("invalid arXiv XML data: {error}")
                    })?;
                    capture.text.push_str(&decoded);
                }
            }
            Event::Eof => break,
            _ => {}
        }
    }

    let total_results = state
        .total_results
        .as_deref()
        .ok_or_else(|| anyhow!("arXiv response missing totalResults"))?
        .trim()
        .parse::<usize>()
        .context("arXiv response has invalid totalResults")?;
    if total_results > state.entries.len() {
        bail!(
            "arXiv reported {total_results} results but returned {}; refusing to drop papers (single request max_results={MAX_RESULTS})",
            state.entries.len()
        );
    }

    let mut entries = state.entries;
    entries.sort_by(|left, right| {
        left.published
            .cmp(&right.published)
            .then_with(|| left.arxiv_id.cmp(&right.arxiv_id))
    });
    Ok(entries)
}

fn finalize_entry(raw: RawEntry) -> Result<Entry> {
    let raw_id = raw.id.unwrap_or_default();
    let title = raw.title.unwrap_or_default();
    let summary = raw.summary.unwrap_or_default();
    if raw_id.contains("/api/errors") || title.eq_ignore_ascii_case("error") {
        let detail = if summary.is_empty() { title } else { summary };
        bail!("arXiv API error: {detail}");
    }
    let arxiv_id = strip_version(strip_abs_prefix(&raw_id));
    if arxiv_id.is_empty() {
        bail!("arXiv entry missing id");
    }
    let published = raw.published.ok_or_else(|| {
        anyhow!("arXiv entry {arxiv_id} missing published date")
    })?;
    let date = published.split('T').next().unwrap_or_default().to_string();
    validate_date(&date, "arXiv published date")?;
    let main_category = raw
        .primary_category
        .or(raw.first_category)
        .ok_or_else(|| anyhow!("arXiv entry {arxiv_id} missing category"))?;
    Ok(Entry {
        date,
        published,
        arxiv_id: arxiv_id.to_string(),
        main_category,
        title,
        authors: raw.authors,
        abstract_text: summary,
        comment: raw.comment,
        doi: raw.doi,
    })
}

fn strip_abs_prefix(raw: &str) -> &str {
    if let Some((_, id)) = raw.split_once("/abs/") {
        id
    } else {
        raw.strip_prefix("arxiv:").unwrap_or(raw)
    }
}

fn strip_version(id: &str) -> &str {
    if let Some(position) = id.rfind('v') {
        let suffix = &id[position + 1..];
        if !suffix.is_empty() && suffix.bytes().all(|byte| byte.is_ascii_digit())
        {
            return &id[..position];
        }
    }
    id
}

fn collapse_whitespace(text: &str) -> String {
    text.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn local_name(name: &[u8]) -> String {
    String::from_utf8_lossy(name).into_owned()
}

fn attribute(
    element: &BytesStart<'_>,
    name: &[u8],
    decoder: Decoder,
) -> Result<Option<String>> {
    for attribute in element.attributes() {
        let attribute =
            attribute.context("invalid attribute in arXiv XML response")?;
        if attribute.key.local_name().as_ref() == name {
            let value = attribute
                .decode_and_unescape_value(decoder)
                .context("invalid attribute value in arXiv XML response")?;
            return Ok(Some(value.into_owned()));
        }
    }
    Ok(None)
}

fn reference_text(reference: &BytesRef<'_>) -> Result<String> {
    if let Some(character) = reference
        .resolve_char_ref()
        .map_err(|error| anyhow!("invalid XML character reference: {error}"))?
    {
        return Ok(character.to_string());
    }
    let name = reference
        .decode()
        .map_err(|error| anyhow!("invalid XML entity reference: {error}"))?;
    resolve_xml_entity(&name)
        .map(str::to_string)
        .ok_or_else(|| anyhow!("unknown XML entity &{name};"))
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;

    const SAMPLE: &str = include_str!("../tests/fixtures/arxiv-week.xml");

    #[test]
    fn parses_sample_feed_fields_and_order() {
        let entries = parse_response(SAMPLE).unwrap();
        assert_eq!(entries.len(), 3);
        assert_eq!(entries[0].arxiv_id, "2612.10001");
        assert_eq!(entries[0].date, "2026-12-14");
        assert_eq!(entries[0].main_category, "astro-ph.EP");
        assert_eq!(entries[0].title, "First paper on & exoplanets");
        assert_eq!(entries[0].abstract_text, "Line one line two with spaces.");
        assert_eq!(entries[0].authors, ["Ada Lovelace", "Grace Hopper"]);
        assert_eq!(entries[0].comment, None);
        assert_eq!(entries[0].doi, None);
        assert_eq!(entries[1].arxiv_id, "2612.10002");
        assert_eq!(entries[1].date, "2026-12-16");
        assert_eq!(entries[1].main_category, "astro-ph.SR");
        assert_eq!(entries[1].comment.as_deref(), Some("12 pages, 4 figures"));
        assert_eq!(entries[1].doi.as_deref(), Some("10.1000/example.2"));
        assert_eq!(entries[2].arxiv_id, "2612.10003");
        assert_eq!(entries[2].date, "2026-12-19");

        let rows = rows(&entries);
        assert_eq!(rows[0]["link"], "https://arxiv.org/abs/2612.10001");
        assert_eq!(rows[0]["authors"], json!(["Ada Lovelace", "Grace Hopper"]));
        assert!(rows[0]["comment"].is_null());
        assert_eq!(rows[1]["comment"], "12 pages, 4 figures");
        assert_eq!(rows[1]["doi"], "10.1000/example.2");
        assert_eq!(
            columns(),
            ["date", "arxiv_id", "main_category", "title", "link"]
        );
    }

    #[test]
    fn request_url_encodes_range_category_and_sort() {
        let url = request_url("2026-12-14", "2026-12-20", "astro-ph.EP").unwrap();
        assert_eq!(
            url.as_str().split('?').next(),
            Some("https://export.arxiv.org/api/query")
        );
        let query = url.query().unwrap();
        assert!(!query.contains(' '));
        assert!(!query.contains('['));
        assert!(!query.contains(']'));
        assert!(query.contains("%3A"));
        let pairs: HashMap<String, String> = url
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect();
        assert_eq!(
            pairs["search_query"],
            "cat:astro-ph.EP AND submittedDate:[202612140000 TO 202612202359]"
        );
        assert_eq!(pairs["start"], "0");
        assert_eq!(pairs["max_results"], "2000");
        assert_eq!(pairs["sortBy"], "submittedDate");
        assert_eq!(pairs["sortOrder"], "ascending");

        let custom =
            request_url("2026-12-14", "2026-12-20", "astro-ph.SR").unwrap();
        let pairs: HashMap<String, String> = custom
            .query_pairs()
            .map(|(key, value)| (key.into_owned(), value.into_owned()))
            .collect();
        assert!(pairs["search_query"].starts_with("cat:astro-ph.SR AND "));
    }

    #[test]
    fn parses_empty_week() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xmlns:opensearch="http://a9.com/-/spec/opensearch/1.1/">
  <title>ArXiv Query: empty</title>
  <opensearch:totalResults>0</opensearch:totalResults>
</feed>"#;
        let entries = parse_response(xml).unwrap();
        assert!(entries.is_empty());
        assert!(rows(&entries).is_empty());
    }

    #[test]
    fn fails_when_total_results_exceeds_entries() {
        let xml = SAMPLE.replace(
            "<opensearch:totalResults>3</opensearch:totalResults>",
            "<opensearch:totalResults>4</opensearch:totalResults>",
        );
        let error = parse_response(&xml).unwrap_err().to_string();
        assert!(error.contains("reported 4"));
        assert!(error.contains("returned 3"));
    }

    #[test]
    fn fails_on_arxiv_error_entry() {
        let xml = r#"<?xml version="1.0" encoding="UTF-8"?>
<feed xmlns="http://www.w3.org/2005/Atom" xmlns:opensearch="http://a9.com/-/spec/opensearch/1.1/">
  <title>ArXiv Query: bad</title>
  <opensearch:totalResults>0</opensearch:totalResults>
  <entry>
    <id>http://arxiv.org/api/errors#bad_query</id>
    <title>Error</title>
    <summary>malformed query</summary>
  </entry>
</feed>"#;
        let error = parse_response(xml).unwrap_err().to_string();
        assert!(error.contains("arXiv API error"));
        assert!(error.contains("malformed query"));
    }

    #[test]
    fn rejects_bad_dates_and_reversed_range() {
        for bad in [
            "2026-12-1",
            "2026/12/14",
            "2026-12-14T00:00:00Z",
            "2026-12-XX",
        ] {
            assert!(
                request_url(bad, "2026-12-20", "astro-ph.EP").is_err(),
                "accepted bad date {bad}"
            );
            assert!(
                request_url("2026-12-14", bad, "astro-ph.EP").is_err(),
                "accepted bad date {bad}"
            );
        }
        let error = request_url("2026-12-20", "2026-12-14", "astro-ph.EP")
            .unwrap_err()
            .to_string();
        assert!(error.contains("after"));
        assert!(validate_range("2026-12-14", "2026-12-14").is_ok());
    }
}
