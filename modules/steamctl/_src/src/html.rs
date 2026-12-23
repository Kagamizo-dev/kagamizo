//! Steam's store answers carry HTML in their text fields (languages,
//! requirements, categories). This turns that into plain lines, so the JSON an
//! agent indexes holds text, not markup.

/// Tags removed, a few entities decoded, whitespace collapsed.
pub fn strip_tags(html: &str) -> String {
    let mut out = String::new();
    let mut in_tag = false;
    for c in html.chars() {
        match c {
            '<' => in_tag = true,
            '>' => {
                in_tag = false;
                out.push(' ');
            }
            _ if !in_tag => out.push(c),
            _ => {}
        }
    }
    decode(&out)
        .split_whitespace()
        .collect::<Vec<_>>()
        .join(" ")
}

fn decode(text: &str) -> String {
    text.replace("&amp;", "&")
        .replace("&lt;", "<")
        .replace("&gt;", ">")
        .replace("&quot;", "\"")
        .replace("&#39;", "'")
        .replace("&apos;", "'")
        .replace("&nbsp;", " ")
}

/// A list item per `<li>`, tags removed: Steam's minimum and recommended
/// specifications as lines ("OS: Windows 10 64-bit").
pub fn list_items(html: &str) -> Vec<String> {
    html.split("<li>")
        .skip(1)
        .map(strip_tags)
        .map(|line| line.trim().trim_end_matches("Minimum:").trim_end_matches("Recommended:").trim().to_owned())
        .filter(|line| !line.is_empty())
        .collect()
}

/// A language entry: its name and whether Steam marks it as full audio.
pub fn languages(html: &str) -> Vec<(String, bool)> {
    let list = html.split("<br>").next().unwrap_or("");
    list.split(',')
        .filter_map(|entry| {
            let full_audio = entry.contains('*');
            let name = strip_tags(entry).replace('*', "").trim().to_owned();
            if name.is_empty() {
                None
            } else {
                Some((name, full_audio))
            }
        })
        .collect()
}

/// A Steam Deck test token (`#SteamDeckVerified_TestResult_DefaultController
/// ConfigurationFullyFunctional`) as words.
pub fn humanize_token(token: &str) -> String {
    let tail = token.rsplit("TestResult_").next().unwrap_or(token);
    let mut out = String::new();
    let mut prev_lower = false;
    for c in tail.chars() {
        if c.is_uppercase() && prev_lower {
            out.push(' ');
        }
        prev_lower = c.is_lowercase() || c.is_ascii_digit();
        out.push(c);
    }
    out.to_lowercase()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn strips_tags_and_decodes() {
        assert_eq!(strip_tags("<strong>a</strong> &amp; b"), "a & b");
    }

    #[test]
    fn reads_languages_and_full_audio() {
        let html = "English<strong>*</strong>, French, German<br><strong>*</strong>languages with full audio support";
        let langs = languages(html);
        assert_eq!(langs[0], ("English".to_string(), true));
        assert_eq!(langs[1], ("French".to_string(), false));
        assert_eq!(langs.len(), 3);
    }

    #[test]
    fn reads_requirement_lines() {
        let html = "<strong>Minimum:</strong><br><ul><li>OS: Windows 10</li><li>Memory: 8 GB RAM</li></ul>";
        assert_eq!(list_items(html), vec!["OS: Windows 10".to_string(), "Memory: 8 GB RAM".to_string()]);
    }

    #[test]
    fn humanizes_deck_tokens() {
        assert_eq!(
            humanize_token("#SteamDeckVerified_TestResult_DefaultConfigurationIsPerformant"),
            "default configuration is performant"
        );
    }
}
