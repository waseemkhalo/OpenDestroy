//! On-screen context for a dictation, read locally at key-down.
//!
//! When the shortcut is pressed, Destroy reads the visible text of the
//! focused window through macOS Accessibility (the permission it already
//! uses for insertion), in the background so the hotkey is never delayed.
//! From that text it keeps only a bounded list of names and terms, such as
//! "Chen", "Kubernetes" or "GitHub". After transcription, words that sound
//! like one of those terms but were spelled differently are corrected to the
//! on-screen spelling.
//!
//! Everything stays on the Mac and in memory: the window text is discarded as
//! soon as the terms are extracted, and the terms are dropped with the
//! dictation session. Secure text fields are never read. The feature can be
//! turned off in Settings.

use serde::Serialize;
use std::collections::HashMap;
use std::sync::atomic::{AtomicBool, Ordering};
use std::sync::OnceLock;

/// Terms kept per dictation.
const MAX_TERMS: usize = 400;
/// Window text read per dictation, in characters.
const MAX_CONTEXT_CHARS: usize = 40_000;

/// The terms read from the focused window for one dictation.
#[derive(Debug, Clone, Default, PartialEq, Eq)]
pub struct ScreenContext {
    /// Where the terms came from, for the notch label (the app name).
    pub source: String,
    pub terms: Vec<String>,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
#[serde(rename_all = "camelCase")]
pub struct ContextSummary {
    pub source: String,
    pub terms: usize,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Correction {
    pub from: String,
    pub to: String,
}

#[derive(Debug, Clone, Serialize, PartialEq, Eq)]
pub struct Corrected {
    pub text: String,
    pub corrections: Vec<Correction>,
}

impl ScreenContext {
    pub fn summary(&self) -> Option<ContextSummary> {
        (!self.terms.is_empty()).then(|| ContextSummary {
            source: self.source.clone(),
            terms: self.terms.len(),
        })
    }
}

// --- Setting -----------------------------------------------------------------

static ENABLED: OnceLock<AtomicBool> = OnceLock::new();

fn setting_path() -> std::path::PathBuf {
    crate::app_identity::config_path().with_file_name("screen-context.json")
}

fn enabled_flag() -> &'static AtomicBool {
    ENABLED.get_or_init(|| {
        let saved = std::fs::read(setting_path())
            .ok()
            .and_then(|bytes| serde_json::from_slice::<serde_json::Value>(&bytes).ok())
            .and_then(|value| value["enabled"].as_bool());
        // On by default: it reads only what the focused window already shows,
        // keeps nothing, and sends nothing anywhere.
        AtomicBool::new(saved.unwrap_or(true))
    })
}

pub fn enabled() -> bool {
    enabled_flag().load(Ordering::Acquire)
}

pub fn set_enabled(value: bool) -> Result<(), String> {
    let path = setting_path();
    if let Some(parent) = path.parent() {
        std::fs::create_dir_all(parent).map_err(|_| "Cannot save the context setting")?;
    }
    std::fs::write(&path, serde_json::json!({ "enabled": value }).to_string())
        .map_err(|_| "Cannot save the context setting")?;
    enabled_flag().store(value, Ordering::Release);
    Ok(())
}

/// Forget the saved choice (used by reset), returning to the default.
pub fn clear_setting() {
    let _ = std::fs::remove_file(setting_path());
    enabled_flag().store(true, Ordering::Release);
}

#[tauri::command]
pub fn screen_context_enabled() -> bool {
    enabled()
}

#[tauri::command]
pub fn set_screen_context_enabled(enabled: bool) -> Result<bool, String> {
    set_enabled(enabled)?;
    Ok(enabled)
}

// --- Term extraction ---------------------------------------------------------

/// Frequent English words. They are never treated as names, and transcript
/// words in this list are never corrected, so "Can you…" never becomes "Cam".
const COMMON_WORDS: &[&str] = &[
    "about",
    "above",
    "after",
    "again",
    "against",
    "all",
    "also",
    "always",
    "and",
    "any",
    "are",
    "around",
    "ask",
    "back",
    "be",
    "because",
    "been",
    "before",
    "being",
    "below",
    "best",
    "better",
    "between",
    "big",
    "both",
    "but",
    "buy",
    "by",
    "call",
    "came",
    "can",
    "cannot",
    "case",
    "change",
    "check",
    "come",
    "could",
    "day",
    "days",
    "did",
    "do",
    "does",
    "done",
    "down",
    "each",
    "even",
    "every",
    "few",
    "find",
    "first",
    "for",
    "free",
    "from",
    "get",
    "give",
    "go",
    "going",
    "good",
    "got",
    "great",
    "had",
    "has",
    "have",
    "having",
    "he",
    "hello",
    "help",
    "her",
    "here",
    "hers",
    "hey",
    "hi",
    "high",
    "him",
    "his",
    "home",
    "how",
    "however",
    "if",
    "in",
    "into",
    "is",
    "it",
    "its",
    "just",
    "keep",
    "kind",
    "know",
    "last",
    "later",
    "least",
    "less",
    "let",
    "like",
    "little",
    "long",
    "look",
    "lot",
    "made",
    "make",
    "many",
    "may",
    "maybe",
    "me",
    "mean",
    "might",
    "more",
    "most",
    "much",
    "must",
    "my",
    "need",
    "never",
    "new",
    "next",
    "nice",
    "no",
    "not",
    "nothing",
    "now",
    "of",
    "off",
    "ok",
    "okay",
    "old",
    "on",
    "once",
    "one",
    "only",
    "open",
    "or",
    "other",
    "our",
    "out",
    "over",
    "own",
    "part",
    "people",
    "place",
    "please",
    "point",
    "put",
    "quite",
    "rather",
    "really",
    "right",
    "said",
    "same",
    "say",
    "says",
    "see",
    "seem",
    "send",
    "set",
    "she",
    "should",
    "show",
    "since",
    "small",
    "so",
    "some",
    "something",
    "soon",
    "sorry",
    "start",
    "still",
    "such",
    "sure",
    "take",
    "talk",
    "team",
    "tell",
    "than",
    "thank",
    "thanks",
    "that",
    "the",
    "their",
    "them",
    "then",
    "there",
    "these",
    "they",
    "thing",
    "things",
    "think",
    "this",
    "those",
    "though",
    "through",
    "time",
    "to",
    "today",
    "together",
    "tomorrow",
    "too",
    "try",
    "two",
    "under",
    "until",
    "up",
    "us",
    "use",
    "used",
    "very",
    "want",
    "was",
    "way",
    "we",
    "week",
    "well",
    "went",
    "were",
    "what",
    "when",
    "where",
    "which",
    "while",
    "who",
    "whole",
    "why",
    "will",
    "with",
    "without",
    "work",
    "would",
    "yes",
    "yesterday",
    "yet",
    "you",
    "your",
    "yours",
    "able",
    "add",
    "already",
    "another",
    "anything",
    "away",
    "before",
    "bring",
    "busy",
    "close",
    "cool",
    "copy",
    "date",
    "dear",
    "draft",
    "edit",
    "email",
    "end",
    "file",
    "files",
    "follow",
    "forward",
    "full",
    "hope",
    "idea",
    "image",
    "info",
    "issue",
    "item",
    "items",
    "join",
    "late",
    "link",
    "list",
    "live",
    "love",
    "mail",
    "meet",
    "meeting",
    "message",
    "move",
    "name",
    "note",
    "notes",
    "number",
    "page",
    "plan",
    "post",
    "ready",
    "reply",
    "read",
    "save",
    "search",
    "share",
    "sign",
    "sound",
    "sounds",
    "status",
    "stop",
    "sync",
    "task",
    "tasks",
    "text",
    "top",
    "update",
    "view",
    "wait",
    "watch",
    "who's",
    "write",
    "year",
    "years",
    "i'm",
    "i'll",
    "i've",
    "i'd",
    "don't",
    "can't",
    "won't",
    "it's",
    "that's",
    "there's",
    "let's",
    "you're",
    "we're",
    "they're",
    "didn't",
    "doesn't",
    "isn't",
    "wasn't",
    "aren't",
];

fn common_words() -> &'static std::collections::HashSet<&'static str> {
    static WORDS: OnceLock<std::collections::HashSet<&'static str>> = OnceLock::new();
    WORDS.get_or_init(|| COMMON_WORDS.iter().copied().collect())
}

fn is_common(word: &str) -> bool {
    common_words().contains(word.to_lowercase().as_str())
}

/// Split into words, keeping inner apostrophes and hyphens (O'Brien, Jean-Luc).
fn words(text: &str) -> impl Iterator<Item = &str> {
    text.split(|character: char| {
        !(character.is_alphanumeric() || character == '\'' || character == '’' || character == '-')
    })
    .map(|word| word.trim_matches(|character: char| matches!(character, '\'' | '’' | '-')))
    .filter(|word| !word.is_empty())
}

fn has_inner_capital(word: &str) -> bool {
    word.chars().skip(1).any(char::is_uppercase) && word.chars().any(char::is_lowercase)
}

/// A word written the way names, products and acronyms are written.
fn looks_like_term(word: &str) -> bool {
    let count = word.chars().count();
    if !(3..=40).contains(&count) || is_common(word) {
        return false;
    }
    if word.chars().all(|character| character.is_ascii_digit()) {
        return false;
    }
    let first_upper = word.chars().next().is_some_and(char::is_uppercase);
    let all_upper = word
        .chars()
        .filter(|character| character.is_alphabetic())
        .all(char::is_uppercase);
    has_inner_capital(word)
        || (first_upper && word.chars().any(char::is_lowercase))
        || (all_upper && count <= 6 && word.chars().any(char::is_alphabetic))
}

/// The most frequent name-like terms in the given text, in first-seen order
/// among equals.
pub fn extract_terms<'a>(texts: impl IntoIterator<Item = &'a str>) -> Vec<String> {
    let mut counts: HashMap<&str, (usize, usize)> = HashMap::new();
    let mut seen = 0;
    let mut budget = MAX_CONTEXT_CHARS;
    for text in texts {
        let text = match text.char_indices().nth(budget) {
            Some((end, _)) => &text[..end],
            None => text,
        };
        budget = budget.saturating_sub(text.chars().count());
        for word in words(text).filter(|word| looks_like_term(word)) {
            let entry = counts.entry(word).or_insert((0, seen));
            entry.0 += 1;
            seen += 1;
        }
        if budget == 0 {
            break;
        }
    }
    let mut terms: Vec<(&str, (usize, usize))> = counts.into_iter().collect();
    terms.sort_by(|a, b| b.1 .0.cmp(&a.1 .0).then(a.1 .1.cmp(&b.1 .1)));
    terms
        .into_iter()
        .take(MAX_TERMS)
        .map(|(word, _)| word.to_owned())
        .collect()
}

// --- Name correction ---------------------------------------------------------

/// A rough sound-alike key: first sound, then consonant sounds, so "Chan" and
/// "Chen", "Sean" and "Shawn", "Brian" and "Bryan" share a key.
fn sound_key(word: &str) -> Option<String> {
    let letters: Vec<char> = word.to_lowercase().chars().collect();
    if letters.is_empty()
        || !letters
            .iter()
            .all(|character| character.is_ascii_alphabetic())
    {
        return None;
    }
    let normalize = |character: char| match character {
        'c' | 'k' | 'q' => Some('k'),
        's' | 'z' => Some('s'),
        'd' | 't' => Some('t'),
        'b' | 'p' => Some('p'),
        'f' | 'v' => Some('f'),
        'a' | 'e' | 'i' | 'o' | 'u' | 'y' | 'h' | 'w' => None,
        other => Some(other),
    };
    let mut key = String::new();
    // The first letter always counts, vowel or not; "ph" sounds like "f".
    let (first, rest) = if letters.starts_with(&['p', 'h']) {
        ('f', &letters[2..])
    } else {
        (normalize(letters[0]).unwrap_or(letters[0]), &letters[1..])
    };
    key.push(first);
    for &character in rest {
        if let Some(sound) = normalize(character) {
            if !key.ends_with(sound) {
                key.push(sound);
            }
        }
    }
    Some(key)
}

/// Damerau-Levenshtein (optimal string alignment) distance, case-insensitive.
fn edit_distance(a: &str, b: &str) -> usize {
    let a: Vec<char> = a.to_lowercase().chars().collect();
    let b: Vec<char> = b.to_lowercase().chars().collect();
    let mut rows = vec![vec![0usize; b.len() + 1]; a.len() + 1];
    for (i, row) in rows.iter_mut().enumerate() {
        row[0] = i;
    }
    for j in 0..=b.len() {
        rows[0][j] = j;
    }
    for i in 1..=a.len() {
        for j in 1..=b.len() {
            let cost = usize::from(a[i - 1] != b[j - 1]);
            let mut best = (rows[i - 1][j] + 1)
                .min(rows[i][j - 1] + 1)
                .min(rows[i - 1][j - 1] + cost);
            if i > 1 && j > 1 && a[i - 1] == b[j - 2] && a[i - 2] == b[j - 1] {
                best = best.min(rows[i - 2][j - 2] + 1);
            }
            rows[i][j] = best;
        }
    }
    rows[a.len()][b.len()]
}

/// The on-screen spelling for a transcript word, if one clearly fits.
fn best_term<'a>(word: &str, terms: &'a [String]) -> Option<&'a str> {
    let count = word.chars().count();
    if count < 3 || is_common(word) || word.chars().any(|character| character.is_ascii_digit()) {
        return None;
    }
    // Already spelled like something on screen.
    if let Some(term) = terms.iter().find(|term| term.eq_ignore_ascii_case(word)) {
        // Restore distinctive casing ("github" → "GitHub"), but never
        // capitalize an ordinary lowercase word just because it is on screen.
        return (term != word && has_inner_capital(term)).then_some(term.as_str());
    }
    // Sound-alike fixes are only for words the model already wrote as a
    // name; ordinary lowercase words are left alone.
    if !word.chars().next().is_some_and(char::is_uppercase) {
        return None;
    }
    let key = sound_key(word)?;
    let mut best: Option<(&str, usize)> = None;
    let mut tied = false;
    for term in terms {
        let term_count = term.chars().count();
        if term_count.abs_diff(count) > 2 || sound_key(term).as_deref() != Some(key.as_str()) {
            continue;
        }
        let distance = edit_distance(word, term);
        let longest = count.max(term_count);
        // Close in spelling as well as sound: at most one edit for short
        // words, two for longer ones.
        if distance == 0 || distance > if longest <= 5 { 1 } else { 2 } {
            continue;
        }
        match best {
            Some((_, current)) if distance > current => {}
            Some((_, current)) if distance == current => tied = true,
            _ => {
                best = Some((term, distance));
                tied = false;
            }
        }
    }
    if tied {
        return None;
    }
    best.map(|(term, _)| term)
}

/// Correct names in `text` to the spelling found on screen.
pub fn correct_names(text: &str, terms: &[String]) -> Corrected {
    if terms.is_empty() {
        return Corrected {
            text: text.to_owned(),
            corrections: Vec::new(),
        };
    }
    let mut corrections: Vec<Correction> = Vec::new();
    let mut output = String::with_capacity(text.len());
    let mut rest = text;
    while !rest.is_empty() {
        // Copy separators through unchanged.
        let separator_end = rest
            .char_indices()
            .find(|(_, character)| character.is_alphanumeric())
            .map_or(rest.len(), |(index, _)| index);
        output.push_str(&rest[..separator_end]);
        rest = &rest[separator_end..];
        if rest.is_empty() {
            break;
        }
        let word_end = rest
            .char_indices()
            .find(|(index, character)| {
                !(character.is_alphanumeric()
                    || ((*character == '\'' || *character == '’' || *character == '-')
                        && rest[index + character.len_utf8()..]
                            .chars()
                            .next()
                            .is_some_and(char::is_alphanumeric)))
            })
            .map_or(rest.len(), |(index, _)| index);
        let word = &rest[..word_end];
        match best_term(word, terms) {
            Some(term) => {
                output.push_str(term);
                if !corrections.iter().any(|c| c.from == word && c.to == term) {
                    corrections.push(Correction {
                        from: word.to_owned(),
                        to: term.to_owned(),
                    });
                }
            }
            None => output.push_str(word),
        }
        rest = &rest[word_end..];
    }
    Corrected {
        text: output,
        corrections,
    }
}

// --- Reading the focused window ----------------------------------------------

/// Read the focused window of the app with `expected_bundle_id`. Returns
/// `None` when that app is no longer in front or Accessibility is unavailable.
#[cfg(target_os = "macos")]
#[allow(unsafe_code, clippy::too_many_lines)]
pub fn capture(expected_bundle_id: &str) -> Option<ScreenContext> {
    use core_foundation::array::CFArray;
    use core_foundation::base::{CFType, CFTypeRef, TCFType};
    use core_foundation::string::{CFString, CFStringRef};
    use objc2_app_kit::NSWorkspace;
    use std::ffi::c_void;
    use std::time::{Duration, Instant};

    type AXUIElementRef = *const std::ffi::c_void;
    #[link(name = "ApplicationServices", kind = "framework")]
    extern "C" {
        fn AXUIElementCreateApplication(pid: i32) -> AXUIElementRef;
        fn AXUIElementCopyAttributeValue(
            element: AXUIElementRef,
            attribute: CFStringRef,
            value: *mut CFTypeRef,
        ) -> i32;
        fn AXUIElementSetMessagingTimeout(element: AXUIElementRef, seconds: f32) -> i32;
    }

    /// Bounds for one read: an unresponsive app cannot stall the session.
    const DEADLINE: Duration = Duration::from_millis(350);
    const MAX_NODES: usize = 3_000;
    const MAX_DEPTH: usize = 60;
    const PER_CALL_TIMEOUT_SECONDS: f32 = 0.1;

    // SAFETY: the element is owned by `CFType` for the whole call.
    unsafe fn copy(element: &CFType, name: &CFString) -> Option<CFType> {
        let mut value: CFTypeRef = std::ptr::null();
        let status = AXUIElementCopyAttributeValue(
            element.as_CFTypeRef(),
            name.as_concrete_TypeRef(),
            &raw mut value,
        );
        if value.is_null() {
            return None;
        }
        let owned = CFType::wrap_under_create_rule(value);
        (status == 0).then_some(owned)
    }
    unsafe fn text(element: &CFType, name: &CFString) -> Option<String> {
        copy(element, name)?
            .downcast::<CFString>()
            .map(|value| value.to_string())
            .filter(|value| !value.trim().is_empty())
    }

    let workspace = NSWorkspace::sharedWorkspace();
    let app = workspace.frontmostApplication()?;
    let bundle_id = app.bundleIdentifier().map(|value| value.to_string())?;
    if bundle_id != expected_bundle_id || crate::app_identity::is_own_bundle_id(&bundle_id) {
        return None;
    }
    let source = app
        .localizedName()
        .map(|value| value.to_string())
        .unwrap_or_default();
    let pid = app.processIdentifier();

    // SAFETY: every element is created or copied by AX and owned by `CFType`.
    unsafe {
        let application = AXUIElementCreateApplication(pid);
        if application.is_null() {
            return None;
        }
        let application = CFType::wrap_under_create_rule(application);
        AXUIElementSetMessagingTimeout(application.as_CFTypeRef(), PER_CALL_TIMEOUT_SECONDS);
        let window = copy(&application, &CFString::new("AXFocusedWindow"))?;

        let role_attr = CFString::new("AXRole");
        let subrole_attr = CFString::new("AXSubrole");
        let children_attr = CFString::new("AXChildren");
        let value_attr = CFString::new("AXValue");
        let title_attr = CFString::new("AXTitle");
        let description_attr = CFString::new("AXDescription");

        let started = Instant::now();
        let mut texts: Vec<String> = Vec::new();
        let mut chars = 0usize;
        if let Some(title) = text(&window, &title_attr) {
            chars += title.chars().count();
            texts.push(title);
        }
        let mut stack: Vec<(CFType, usize)> = vec![(window, 0)];
        let mut visited = 0usize;
        while let Some((element, depth)) = stack.pop() {
            if visited >= MAX_NODES || chars >= MAX_CONTEXT_CHARS || started.elapsed() >= DEADLINE {
                break;
            }
            visited += 1;
            AXUIElementSetMessagingTimeout(element.as_CFTypeRef(), PER_CALL_TIMEOUT_SECONDS);
            let role = text(&element, &role_attr).unwrap_or_default();
            let subrole = text(&element, &subrole_attr).unwrap_or_default();
            // Never read secure fields, or anything inside them.
            if role == "AXSecureTextField" || subrole == "AXSecureTextField" {
                continue;
            }
            let content = match role.as_str() {
                "AXStaticText" | "AXTextArea" | "AXTextField" | "AXHeading" | "AXCell" => {
                    text(&element, &value_attr)
                }
                "AXLink" | "AXImage" => {
                    text(&element, &title_attr).or_else(|| text(&element, &description_attr))
                }
                _ => None,
            };
            if let Some(content) = content {
                chars += content.chars().count();
                texts.push(content);
            }
            if depth >= MAX_DEPTH || matches!(role.as_str(), "AXMenuBar" | "AXMenu") {
                continue;
            }
            if let Some(children) = copy(&element, &children_attr) {
                if let Some(array) = children.downcast::<CFArray<*const c_void>>() {
                    // Push in reverse so the window reads top to bottom.
                    for index in (0..array.len()).rev() {
                        if let Some(child) = array.get(index) {
                            if child.is_null() {
                                continue;
                            }
                            // The array owns its items; retain each child we keep.
                            let child = CFType::wrap_under_get_rule(*child as CFTypeRef);
                            stack.push((child, depth + 1));
                        }
                    }
                }
            }
        }
        let terms = extract_terms(texts.iter().map(String::as_str));
        Some(ScreenContext { source, terms })
    }
}

#[cfg(not(target_os = "macos"))]
pub fn capture(_expected_bundle_id: &str) -> Option<ScreenContext> {
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    fn terms(text: &str) -> Vec<String> {
        extract_terms([text])
    }

    #[test]
    fn extracts_names_products_and_acronyms_but_not_common_words() {
        let found = terms(
            "Hi Amy, thanks! The Kubernetes rollout on GitHub is done. \
             Can you ask Priya Raman? NASA called. This is ok.",
        );
        for expected in ["Amy", "Kubernetes", "GitHub", "Priya", "Raman", "NASA"] {
            assert!(
                found.contains(&expected.to_owned()),
                "{expected} in {found:?}"
            );
        }
        for unexpected in ["Hi", "The", "Can", "This", "thanks", "rollout", "ok", "is"] {
            assert!(
                !found.contains(&unexpected.to_owned()),
                "{unexpected} in {found:?}"
            );
        }
    }

    #[test]
    fn keeps_the_most_frequent_terms_first_and_bounds_the_list() {
        let found = terms("Zed Alpha Alpha Bravo Alpha Bravo");
        assert_eq!(found, vec!["Alpha", "Bravo", "Zed"]);
        let many: String = (0..1_000).map(|index| format!("Name{index}x ")).collect();
        assert_eq!(terms(&many).len(), MAX_TERMS);
    }

    #[test]
    fn keeps_inner_apostrophes_and_hyphens() {
        let found = terms("Ask O'Brien and Jean-Luc.");
        assert!(found.contains(&"O'Brien".to_owned()));
        assert!(found.contains(&"Jean-Luc".to_owned()));
    }

    #[test]
    fn sound_keys_match_common_spelling_variants() {
        for (a, b) in [
            ("Chan", "Chen"),
            ("Sean", "Shawn"),
            ("Brian", "Bryan"),
            ("Kristen", "Kirsten"),
            ("Philip", "Filip"),
        ] {
            assert_eq!(sound_key(a), sound_key(b), "{a} / {b}");
        }
        assert_ne!(sound_key("Chen"), sound_key("Shen"));
        assert_eq!(sound_key("Zoë"), None);
    }

    #[test]
    fn corrects_a_name_to_its_on_screen_spelling() {
        let screen = terms("Amy Chen replied: ship it Friday. — Priya");
        let corrected = correct_names("Thanks Amy Chan, I'll tell Pria.", &screen);
        assert_eq!(corrected.text, "Thanks Amy Chen, I'll tell Priya.");
        assert_eq!(
            corrected.corrections,
            vec![
                Correction {
                    from: "Chan".into(),
                    to: "Chen".into()
                },
                Correction {
                    from: "Pria".into(),
                    to: "Priya".into()
                },
            ]
        );
    }

    #[test]
    fn restores_distinctive_casing_but_not_ordinary_words() {
        let screen = terms("Open the GitHub issue. Apple Park. Mark said hi.");
        let corrected = correct_names("check github and grab an apple, mark it done", &screen);
        assert_eq!(
            corrected.text,
            "check GitHub and grab an apple, mark it done"
        );
    }

    #[test]
    fn never_corrects_common_words_or_ambiguous_matches() {
        // "Can" is a common word, so it is never turned into "Cam".
        let screen = terms("Cam Jon");
        assert_eq!(
            correct_names("Can you call Jan", &screen).text,
            "Can you call Jon"
        );
        // "Kora" is one edit from both "Kara" and "Cora": too close to call.
        let tied = terms("Kara Cora");
        assert_eq!(correct_names("Ask Kora", &tied).text, "Ask Kora");
    }

    #[test]
    fn leaves_text_alone_without_context_or_close_matches() {
        assert_eq!(correct_names("Hello Bob", &[]).text, "Hello Bob");
        let screen = terms("Bartholomew Kubernetes");
        assert_eq!(correct_names("Hello Bob", &screen).text, "Hello Bob");
        assert_eq!(correct_names("", &screen).text, "");
    }

    #[test]
    fn preserves_spacing_punctuation_and_unicode() {
        let screen = terms("Chen");
        assert_eq!(
            correct_names("  Chan—Chan!  café… Chan's", &screen).text,
            "  Chen—Chen!  café… Chan's"
        );
    }

    #[test]
    fn summary_reports_source_and_term_count() {
        let context = ScreenContext {
            source: "Slack".into(),
            terms: vec!["Amy".into(), "Chen".into()],
        };
        assert_eq!(
            context.summary(),
            Some(ContextSummary {
                source: "Slack".into(),
                terms: 2
            })
        );
        assert_eq!(ScreenContext::default().summary(), None);
    }

    #[test]
    fn edit_distance_counts_transpositions_once() {
        assert_eq!(edit_distance("Kirsten", "Kristen"), 1);
        assert_eq!(edit_distance("Chan", "Chen"), 1);
        assert_eq!(edit_distance("abc", "abc"), 0);
    }
}
