/// A parsed archive reference anchor: safe HTTP(S) destination plus visible text.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ReferenceLink {
    pub href: String,
    pub label: String,
}

pub fn is_reference_column(column: &str) -> bool {
    matches!(
        column,
        "pl_refname" | "disc_refname" | "st_refname" | "sy_refname"
    )
}

/// Parse an archive reference snippet such as
/// `<a refstr=... href=https://... target=ref>Author et al. 2020</a>`.
///
/// Returns `None` for plain text, malformed anchors, missing hrefs, and
/// non-HTTP(S) destinations such as `javascript:` or `data:`.
pub fn parse_reference_link(raw: &str) -> Option<ReferenceLink> {
    let raw = raw.trim();
    if !raw.starts_with('<') {
        return None;
    }
    let open_end = raw.find('>')?;
    let open_tag = &raw[1..open_end];
    if !is_anchor_open_tag(open_tag) {
        return None;
    }
    let rest = &raw[open_end + 1..];
    let close_start = find_closing_anchor(rest)?;
    if !rest[close_start + 4..].trim().is_empty() {
        return None;
    }
    let inner = &rest[..close_start];
    let href = decode_html_entities(extract_attribute(open_tag, "href")?.trim());
    if !is_safe_http_url(&href) {
        return None;
    }
    let label = visible_text(inner);
    let label = if label.is_empty() {
        href.clone()
    } else {
        label
    };
    Some(ReferenceLink { href, label })
}

fn is_anchor_open_tag(tag: &str) -> bool {
    let tag = tag.trim_start();
    let Some(first) = tag.chars().next() else {
        return false;
    };
    if !first.eq_ignore_ascii_case(&'a') {
        return false;
    }
    let after = &tag[first.len_utf8()..];
    after.is_empty()
        || after
            .chars()
            .next()
            .is_some_and(|ch| ch.is_whitespace() || ch == '/')
}

fn find_closing_anchor(value: &str) -> Option<usize> {
    let bytes = value.as_bytes();
    if bytes.len() < 4 {
        return None;
    }
    (0..=bytes.len() - 4).find(|&index| {
        bytes[index] == b'<'
            && bytes[index + 1] == b'/'
            && (bytes[index + 2] == b'a' || bytes[index + 2] == b'A')
            && bytes[index + 3] == b'>'
    })
}

fn extract_attribute(tag: &str, target: &str) -> Option<String> {
    let bytes = tag.as_bytes();
    let mut index = 0;
    while index < bytes.len()
        && !bytes[index].is_ascii_whitespace()
        && bytes[index] != b'/'
    {
        index += 1;
    }

    while index < bytes.len() {
        while index < bytes.len()
            && (bytes[index].is_ascii_whitespace() || bytes[index] == b'/')
        {
            index += 1;
        }
        if index >= bytes.len() {
            break;
        }
        let name_start = index;
        while index < bytes.len()
            && !bytes[index].is_ascii_whitespace()
            && bytes[index] != b'='
            && bytes[index] != b'/'
            && bytes[index] != b'>'
        {
            index += 1;
        }
        let name = &tag[name_start..index];
        while index < bytes.len() && bytes[index].is_ascii_whitespace() {
            index += 1;
        }
        let value = if index < bytes.len() && bytes[index] == b'=' {
            index += 1;
            while index < bytes.len() && bytes[index].is_ascii_whitespace() {
                index += 1;
            }
            if index >= bytes.len() {
                break;
            }
            let quote = bytes[index];
            if quote == b'"' || quote == b'\'' {
                index += 1;
                let value_start = index;
                while index < bytes.len() && bytes[index] != quote {
                    index += 1;
                }
                if index >= bytes.len() {
                    break;
                }
                let value = &tag[value_start..index];
                index += 1;
                Some(value)
            } else {
                let value_start = index;
                while index < bytes.len()
                    && !bytes[index].is_ascii_whitespace()
                    && bytes[index] != b'>'
                {
                    index += 1;
                }
                Some(&tag[value_start..index])
            }
        } else {
            None
        };

        if name.eq_ignore_ascii_case(target)
            && let Some(value) = value
        {
            return Some(value.to_string());
        }
        if name.is_empty() && value.is_none() {
            index += 1;
        }
    }
    None
}

fn is_safe_http_url(href: &str) -> bool {
    if href.is_empty()
        || href.chars().any(|ch| ch.is_control() || ch.is_whitespace())
    {
        return false;
    }
    let lower = href.to_ascii_lowercase();
    if let Some(rest) = lower.strip_prefix("https://") {
        !rest.is_empty()
    } else if let Some(rest) = lower.strip_prefix("http://") {
        !rest.is_empty()
    } else {
        false
    }
}

fn visible_text(html: &str) -> String {
    let mut out = String::with_capacity(html.len());
    let mut in_tag = false;
    for ch in html.chars() {
        match ch {
            '<' => in_tag = true,
            '>' if in_tag => in_tag = false,
            _ if !in_tag => out.push(ch),
            _ => {}
        }
    }
    let decoded = decode_html_entities(&out);
    decoded.split_whitespace().collect::<Vec<_>>().join(" ")
}

fn decode_html_entities(value: &str) -> String {
    let mut out = String::with_capacity(value.len());
    let mut rest = value;
    while let Some(index) = rest.find('&') {
        out.push_str(&rest[..index]);
        let after = &rest[index..];
        let Some(semi) = after.find(';') else {
            out.push('&');
            rest = &after[1..];
            continue;
        };
        let entity = &after[1..semi];
        let decoded = match entity {
            "amp" => Some('&'),
            "lt" => Some('<'),
            "gt" => Some('>'),
            "quot" => Some('"'),
            "apos" | "#39" | "#x27" | "#X27" => Some('\''),
            "nbsp" => Some(' '),
            _ if entity.starts_with("#x") || entity.starts_with("#X") => {
                u32::from_str_radix(&entity[2..], 16)
                    .ok()
                    .and_then(char::from_u32)
            }
            _ if entity.starts_with('#') => {
                entity[1..].parse::<u32>().ok().and_then(char::from_u32)
            }
            _ => None,
        };
        if let Some(ch) = decoded {
            out.push(ch);
            rest = &after[semi + 1..];
        } else {
            out.push('&');
            rest = &after[1..];
        }
    }
    out.push_str(rest);
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn parses_valid_archive_anchor() {
        let raw = r#"<a refstr=2020ApJ...900L..10A href=https://iopscience.iop.org/article/10.3847/2041-8213/abb608 target=ref>Author et al. 2020</a>"#;
        assert_eq!(
            parse_reference_link(raw),
            Some(ReferenceLink {
                href:
                    "https://iopscience.iop.org/article/10.3847/2041-8213/abb608"
                        .to_string(),
                label: "Author et al. 2020".to_string(),
            })
        );

        let quoted = r#"<a href="http://example.org/ref?a=1&amp;b=2" target=ref><b>Author</b> &amp; Co</a>"#;
        assert_eq!(
            parse_reference_link(quoted),
            Some(ReferenceLink {
                href: "http://example.org/ref?a=1&b=2".to_string(),
                label: "Author & Co".to_string(),
            })
        );
    }

    #[test]
    fn rejects_missing_href() {
        let raw =
            r#"<a refstr=2020ApJ...900L..10A target=ref>Author et al. 2020</a>"#;
        assert_eq!(parse_reference_link(raw), None);
        assert_eq!(parse_reference_link("<a href= target=ref>Author</a>"), None);
    }

    #[test]
    fn rejects_javascript_and_other_non_http_hrefs() {
        for raw in [
            r#"<a href="javascript:alert(1)" target=ref>Click</a>"#,
            r#"<a href='JaVaScRiPt:alert(1)'>Click</a>"#,
            r#"<a href="data:text/html,<script>alert(1)</script>">Click</a>"#,
            r#"<a href="vbscript:msgbox(1)">Click</a>"#,
            r#"<a href="//example.org/ref">Protocol relative</a>"#,
            r#"<a href="https://example.org/a b">Space</a>"#,
        ] {
            assert_eq!(parse_reference_link(raw), None, "{raw}");
        }
    }

    #[test]
    fn plain_text_is_not_a_reference_link() {
        for raw in [
            "",
            "Author et al. 2020",
            "Kepler-10 b",
            "A",
            "<b>not an anchor</b>",
            "<a href=https://example.org/ref>unclosed",
        ] {
            assert_eq!(parse_reference_link(raw), None, "{raw}");
        }
    }

    #[test]
    fn reference_columns_are_detected() {
        for column in ["pl_refname", "disc_refname", "st_refname", "sy_refname"] {
            assert!(is_reference_column(column));
        }
        assert!(!is_reference_column("pl_name"));
        assert!(!is_reference_column("refname"));
    }
}
