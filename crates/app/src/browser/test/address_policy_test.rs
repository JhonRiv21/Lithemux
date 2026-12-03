//! PLAN §3H, «Barra de la página»: «`localhost:3000`, `:3000` o
//! `127.0.0.1:8080` se completan a `http://`; un texto sin esquema ni punto
//! se busca como `http://localhost/…`, no en un buscador: no hay buscador
//! por defecto; solo `http`, `https` y `about:blank`; cualquier otro
//! esquema se abre con el sistema o se rechaza con un aviso».

use crate::browser::address_policy::{AddressProblem, address_of, may_load, may_open};

fn address(typed: &str) -> String {
    address_of(typed).unwrap_or_else(|problem| panic!("{typed:?}: {problem:?}"))
}

#[test]
fn a_local_server_is_completed_to_http() {
    assert_eq!(address("localhost:3000"), "http://localhost:3000");
    assert_eq!(address(":3000"), "http://localhost:3000");
    assert_eq!(address("127.0.0.1:8080"), "http://127.0.0.1:8080");
    assert_eq!(
        address("localhost:3000/api/docs"),
        "http://localhost:3000/api/docs"
    );
    assert_eq!(address("localhost"), "http://localhost");
}

#[test]
fn an_address_with_its_scheme_stays_as_it_is() {
    for typed in [
        "http://localhost:3000/",
        "https://docs.rs/wry",
        "HTTPS://Example.com/Path",
        "about:blank",
    ] {
        assert_eq!(address(typed), typed);
    }
}

// «no hay buscador por defecto»: what is typed is never sent to one.
#[test]
fn a_word_without_a_dot_is_looked_for_on_localhost() {
    assert_eq!(address("docs"), "http://localhost/docs");
    assert_eq!(address("api/users"), "http://localhost/api/users");
    assert_eq!(address("my docs"), "http://localhost/my%20docs");
}

#[test]
fn a_name_with_a_dot_is_a_host() {
    assert_eq!(address("example.com"), "http://example.com");
    assert_eq!(address("docs.rs/wry"), "http://docs.rs/wry");
    assert_eq!(address("  example.com  "), "http://example.com");
}

// «solo http, https y about:blank»
#[test]
fn any_other_scheme_is_refused() {
    for typed in [
        "file:///etc/passwd",
        "javascript:alert(1)",
        "mailto:someone@example.com",
        "ftp://example.com",
        "data:text/html,hi",
        "about:config",
    ] {
        assert!(
            matches!(address_of(typed), Err(AddressProblem::NotAllowed(_))),
            "{typed:?}"
        );
    }
}

#[test]
fn nothing_typed_is_no_address() {
    assert_eq!(address_of("   "), Err(AddressProblem::Empty));
}

// What a page may navigate to, by itself or by a link: the same three.
#[test]
fn a_page_may_only_go_to_http_https_or_a_blank_page() {
    for url in ["http://localhost:3000/", "https://docs.rs/", "about:blank"] {
        assert!(may_open(url), "{url}");
    }
    for url in [
        "file:///etc/passwd",
        "javascript:alert(1)",
        "about:config",
        "ws://localhost:3000",
        "localhost:3000",
    ] {
        assert!(!may_open(url), "{url}");
    }
}

// Audit of 3H, 11: a name with its port is a host, however it is written.
#[test]
fn a_host_with_its_port_is_a_host() {
    assert_eq!(address("devbox:3000"), "http://devbox:3000");
    assert_eq!(address("devbox:3000/api"), "http://devbox:3000/api");
    assert_eq!(address("[::1]:3000"), "http://[::1]:3000");
    assert_eq!(address("LOCALHOST:3000"), "http://LOCALHOST:3000");
    assert_eq!(address("Localhost"), "http://Localhost");
}

// Audit of 3H, 4: what a frame may load inside the page is wider than what
// the bar opens: an iframe's own document, a blob or a data URL stay in
// the page's sandbox and never reach the system.
#[test]
fn a_frame_may_load_its_own_documents_but_not_files_or_apps() {
    for url in [
        "http://localhost:3000/",
        "https://docs.rs/",
        "about:blank",
        "about:srcdoc",
        "blob:http://localhost:3000/5c1f",
        "data:text/html,hi",
    ] {
        assert!(may_load(url), "{url}");
    }
    for url in [
        "file:///etc/passwd",
        "javascript:alert(1)",
        "about:config",
        "vscode://open",
    ] {
        assert!(!may_load(url), "{url}");
    }
    assert!(!may_open("about:srcdoc"));
    assert!(!may_open("data:text/html,hi"));
}
