//! What the address field makes of what is typed, and where a page may go
//! (PLAN §3H). No search engine: what is not an address is looked for on
//! `localhost`.

const BLANK: &str = "about:blank";

#[derive(Debug, Clone, PartialEq, Eq)]
pub enum AddressProblem {
    Empty,
    /// A scheme other than `http`, `https` or `about:blank`.
    NotAllowed(String),
}

/// What the address field and a new tab open: `http`, `https` or a blank
/// page.
pub fn may_open(url: &str) -> bool {
    url == BLANK || matches!(scheme_of(url).as_deref(), Some("http" | "https"))
}

/// What the page, or any frame in it, may load: what the bar opens, and
/// the documents a page makes for itself (an iframe's `srcdoc`, a `blob:`,
/// a `data:` URL), which stay in its sandbox and never reach the system.
pub fn may_load(url: &str) -> bool {
    may_open(url)
        || url == "about:srcdoc"
        || matches!(scheme_of(url).as_deref(), Some("blob" | "data"))
}

/// The scheme of an address that names one: letters first, then a colon
/// that is not the start of a port.
fn scheme_of(text: &str) -> Option<String> {
    let (scheme, rest) = text.split_once(':')?;
    let is_a_scheme = scheme
        .chars()
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic())
        && scheme
            .chars()
            .all(|c| c.is_ascii_alphanumeric() || matches!(c, '+' | '-' | '.'));
    let is_a_port = rest
        .split('/')
        .next()
        .is_some_and(|port| !port.is_empty() && port.chars().all(|c| c.is_ascii_digit()));
    (is_a_scheme && !is_a_port).then(|| scheme.to_ascii_lowercase())
}

/// The address to load for what was typed.
pub fn address_of(typed: &str) -> Result<String, AddressProblem> {
    let typed = typed.trim();
    if typed.is_empty() {
        return Err(AddressProblem::Empty);
    }
    if let Some(scheme) = scheme_of(typed) {
        return if may_open(typed) {
            Ok(typed.to_string())
        } else {
            Err(AddressProblem::NotAllowed(scheme))
        };
    }
    let typed = typed.replace(' ', "%20");
    if let Some(port) = typed.strip_prefix(':') {
        return Ok(format!("http://localhost:{port}"));
    }
    let host = typed.split('/').next().unwrap_or_default();
    let has_a_port = host.starts_with('[') || host.contains(':');
    let host_name = host.split(':').next().unwrap_or_default();
    if has_a_port || host_name.eq_ignore_ascii_case("localhost") || host_name.contains('.') {
        Ok(format!("http://{typed}"))
    } else {
        Ok(format!("http://localhost/{typed}"))
    }
}
