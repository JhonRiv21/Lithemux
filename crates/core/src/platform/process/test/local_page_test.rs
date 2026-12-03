//! PLAN §3H: what goes to the user's browser is a web address only. `open`
//! would also open files and apps, so anything else is refused before it
//! is handed over. Only refusals are tested: an accepted address would
//! open the browser of whoever runs the tests.

use crate::platform::process::local_page::open_in_the_browser;

#[test]
fn only_web_addresses_go_to_the_browser() {
    for url in [
        "file:///etc/passwd",
        "/Applications/Calculator.app",
        "vscode://file/etc/passwd",
        "x-apple.systempreferences:com.apple.preference.security",
        "javascript:alert(1)",
        "ftp://example.com",
        "about:blank",
        "",
        "FILE:///etc/passwd",
        "HTTP://example.com",
        "Https://example.com",
        " http://example.com",
        "httpx://example.com",
    ] {
        assert!(open_in_the_browser(url).is_err(), "{url:?}");
    }
}
