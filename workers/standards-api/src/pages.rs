//! The pages of standards.bundu.org, rendered on the server with Dioxus (Mzizi Roots).
//!
//! The pages: the layout and its page kinds, styled by `styles/site.css`. A standard's status is the Mzizi
//! badge (`mzizi-roots`), which carries the registry's `data-slot` and `data-portal`; the
//! site ships no Tailwind, so its `.chip` rules give the badge its look.

use crate::register::{self, Register, Standard, SITE};
use bundu_site::NavLink;
use dioxus::prelude::*;
use mzizi_roots::components::badge::{self, BadgeVariant};
use std::sync::LazyLock;

/// The register, parsed once per isolate from the JSON `build.rs` wrote.
pub static REGISTER: LazyLock<Register> = LazyLock::new(|| {
    Register::parse(include_str!(concat!(env!("OUT_DIR"), "/register.json")))
        .expect("checked by build.rs")
});

/// Our own standards' documents and data, by slug: built by `build.rs` from
/// `standards/<slug>/` for every register entry whose url is a page on this site.
pub static DOCUMENTS: LazyLock<serde_json::Map<String, serde_json::Value>> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/documents.json")))
        .expect("written by build.rs")
});

/// The content type a standard's file is served with.
fn file_type(name: &str) -> &'static str {
    match name.rsplit('.').next() {
        Some("json") => "application/json; charset=utf-8",
        Some("jsonld") => "application/ld+json; charset=utf-8",
        Some("ndjson") => "application/x-ndjson; charset=utf-8",
        _ => "text/markdown; charset=utf-8",
    }
}

/// The data a standard's page offers to copy as JSON: its main JSON file.
fn primary_json(files: &serde_json::Map<String, serde_json::Value>) -> Option<serde_json::Value> {
    let name = files
        .keys()
        .find(|k| k.ends_with(".schema.json"))
        .or_else(|| {
            files
                .keys()
                .find(|k| !k.contains('/') && k.ends_with(".json"))
        })?;
    serde_json::from_str(files[name].as_str()?).ok()
}

/// The stylesheet (`site/styles/page.css`, built by Lightning CSS), served at [`CSS_PATH`].
pub use bundu_site::{CSS, CSS_PATH};
/// Where the OpenAPI description is served; also at `/.well-known/openapi.json`.
pub const OPENAPI_PATH: &str = "/openapi.json";
/// Where the index of the pages, for machines that read the site as text, is served
/// (llmstxt.org); [`LLMS_FULL_PATH`] is every page in full.
pub const LLMS_PATH: &str = "/llms.txt";
/// Where every page is served as one text file (`crate::llms`).
pub const LLMS_FULL_PATH: &str = "/llms-full.txt";

/// A rendered page or document.
pub struct Page {
    pub content_type: &'static str,
    pub body: String,
}

/// The page for `path`, or `None` when this module has no page there. Trailing slashes are
/// optional, as the site always did.
pub fn render(path: &str) -> Option<Page> {
    let trimmed = path.trim_end_matches('/');
    let r = &*REGISTER;
    let html = |body: String| {
        Some(Page {
            content_type: "text/html; charset=utf-8",
            body,
        })
    };
    match trimmed {
        "" => html(document(
            path,
            rsx! { Index {} },
            home_meta(),
            None,
            serde_json::from_str(&register::index_json(r, SITE)).ok(),
        )),
        "/register" => html(document(
            path,
            rsx! { RegisterTab { status: "adopted" } },
            ("Register — Bundu standards".into(), TAB_DESCRIPTION.into()),
            Some(register::defined_term_set(r, SITE)),
            Some(register::tab_json(r, "adopted", SITE)),
        )),
        "/register/proposed" => html(document(
            path,
            rsx! { RegisterTab { status: "proposed" } },
            (
                "Proposed register — Bundu standards".into(),
                TAB_DESCRIPTION.into(),
            ),
            None,
            Some(register::tab_json(r, "proposed", SITE)),
        )),
        "/register/index.json" => Some(Page {
            content_type: "application/json; charset=utf-8",
            body: register::index_json(r, SITE),
        }),
        // This host's OpenAPI description, for API clients and schema validators.
        OPENAPI_PATH | "/.well-known/openapi.json" => Some(Page {
            content_type: "application/json",
            body: crate::openapi::OPENAPI.to_owned(),
        }),
        // The site as text, for machines that read it (`crate::llms`).
        LLMS_PATH => Some(Page {
            content_type: crate::llms::CONTENT_TYPE,
            body: crate::llms::INDEX.clone(),
        }),
        LLMS_FULL_PATH => Some(Page {
            content_type: crate::llms::CONTENT_TYPE,
            body: crate::llms::FULL.clone(),
        }),
        "/accessibility" => html(document(
            path,
            rsx! { Accessibility {} },
            accessibility_meta(),
            None,
            None,
        )),
        _ if !trimmed.starts_with("/register/") => {
            let rest = trimmed.strip_prefix('/')?;
            let (slug, file) = rest.split_once('/').unwrap_or((rest, ""));
            let doc = DOCUMENTS.get(slug)?;
            let files = doc["files"].as_object()?;
            if !file.is_empty() {
                return Some(Page {
                    content_type: file_type(file),
                    body: files.get(file)?.as_str()?.to_owned(),
                });
            }
            let s = r.get(doc["id"].as_str()?)?;
            html(document(
                path,
                rsx! { StandardDocument { slug: slug.to_owned() } },
                (
                    format!("{} — Bundu standards", s.name),
                    register::one_line(&s.governs).replace('`', ""),
                ),
                None,
                primary_json(files),
            ))
        }
        _ => {
            let id = trimmed.strip_prefix("/register/")?;
            let s = r.get(id)?;
            html(document(
                path,
                rsx! { StandardPage { id: s.id.clone() } },
                (
                    format!("{} — Bundu standards", s.name),
                    register::one_line(&s.governs).replace('`', ""),
                ),
                Some(register::defined_term_page(s, SITE)),
                register::standard_json(r, id, SITE),
            ))
        }
    }
}

const TAB_DESCRIPTION: &str =
    "Every external standard the platform adopts or proposes, and its status.";

fn home_meta() -> (String, String) {
    (
        "Bundu standards".into(),
        "The open standards the Bundu, Mukoko and Nyuchi platform builds on.".into(),
    )
}

fn accessibility_meta() -> (String, String) {
    (
        "Accessibility — Bundu standards".into(),
        "How standards.bundu.org and vocab.bundu.org work for everyone, with a keyboard, a screen reader, zoom or colour-blind vision, and how to report a barrier.".into(),
    )
}

/// The whole document: the shared shell (`bundu-site`) around `main`.
fn document(
    path: &str,
    main: Element,
    (title, description): (String, String),
    json_ld: Option<serde_json::Value>,
    page_json: Option<serde_json::Value>,
) -> String {
    // `</script>` cannot appear inside the JSON: every `<` is written as <.
    let script = |v: serde_json::Value| v.to_string().replace('<', "\\u003c");
    let page = bundu_site::Page {
        path: path.to_owned(),
        canonical: true,
        origin: SITE.to_owned(),
        title,
        description,
        brand: "Bundu standards".into(),
        links: vec![
            NavLink::new("Register", "/register/"),
            NavLink::new("JSON", "/register/index.json").hint("the register as JSON data"),
            NavLink::new("Source", "https://github.com/bundu-labs/bundu-standards")
                .hint("code on GitHub"),
            NavLink::new("Accessibility", "/accessibility/"),
        ],
        json_label: "JSON".into(),
        json_ld: json_ld.map(script),
        page_json: page_json.map(|v| ("application/json".to_owned(), script(v))),
    };
    let head = rsx! {
        // The OpenAPI description of every route here (RFC 8631 service-desc).
        link { rel: "service-desc", r#type: "application/openapi+json", href: OPENAPI_PATH }
    };
    let footer = rsx! {
        p {
            "Published by the "
            a { href: "https://www.bundu.org", "Bundu Foundation" }
            ". The register is CC0."
        }
        p {
            "Every page works with a keyboard alone: "
            kbd { "Tab" }
            " moves forward, "
            kbd { "Shift" }
            "+"
            kbd { "Tab" }
            " moves back, "
            kbd { "Enter" }
            " follows a link. Read the "
            a { href: "/accessibility/", "accessibility statement" }
            " or "
            a { href: "https://github.com/bundu-labs/bundu-standards/issues/new?title=Accessibility%3A%20", "report a barrier" }
            "."
        }
    };
    bundu_site::render(page, head, footer, main)
}

/// A standard's status: the Mzizi badge, read as "Status: adopted" by a screen reader.
#[component]
fn Status(status: String) -> Element {
    let variant = if status == "adopted" {
        BadgeVariant::Default
    } else {
        BadgeVariant::Secondary
    };
    // The badge is unstyled and takes text only, so the screen-reader prefix sits beside it in a
    // wrapper; the wrapper carries `data-md`, which is what the Markdown view reads.
    let chip = badge::render(&badge::RenderProps {
        variant,
        class: format!("chip {status}"),
        text: status.clone(),
    });
    let inner = format!(r#"<span class="sr-only">Status: </span>{chip}"#);
    rsx! {
        span { "data-md": " ({status})", dangerous_inner_html: "{inner}" }
    }
}

#[component]
fn Index() -> Element {
    let c = REGISTER.counts;
    rsx! {
        h1 { "Bundu standards" }
        p { "If a standard exists, we adopt it. If none exists, we build one and publish it." }
        p {
            "Data from a source that does not match a standard is converted at the edge, and only the standard form is stored or served."
        }
        p {
            "The "
            a { href: "/register/", "register" }
            " lists {c.total} standards: "
            a { href: "/register/", "{c.adopted} adopted" }
            " and "
            a { href: "/register/proposed/", "{c.proposed} proposed" }
            "."
        }
        h2 { "For other repositories" }
        p { "Read the register at a commit, with no credential. Pin the sha256 of each file." }
        pre { tabindex: "0", role: "region", "aria-label": "Example requests",
            "GET /register/latest\nGET /<commit>/register/register.yaml"
        }
    }
}

/// A register field as paragraphs, with `code` in backticks shown as code. Inline, the
/// paragraphs run on in one line, for the register's lists.
#[component]
fn Text(text: String, inline: bool) -> Element {
    let paras = register::paragraphs(&text);
    if inline {
        rsx! {
            for (i, para) in paras.iter().enumerate() {
                if i > 0 { " " }
                for (is_code, run) in register::code_spans(para) {
                    if is_code { code { "{run}" } } else { "{run}" }
                }
            }
        }
    } else {
        rsx! {
            for para in paras.iter() {
                p {
                    for (is_code, run) in register::code_spans(para) {
                        if is_code { code { "{run}" } } else { "{run}" }
                    }
                }
            }
        }
    }
}

/// One tab of the register: the tabs, then the standards of one status, grouped by domain.
#[component]
fn RegisterTab(status: String) -> Element {
    let r = &*REGISTER;
    let domains = r.domains_with(&status);
    let n = r.count(&status);
    let lead = if status == "adopted" {
        format!("{n} adopted standards. The platform builds on these.")
    } else {
        let noun = if n == 1 { "standard" } else { "standards" };
        format!("{n} proposed {noun}, waiting for the owner's decision to adopt.")
    };
    rsx! {
        h1 { "Register" }
        nav { class: "tabs", "aria-label": "Standards by status", "data-md-skip": "",
            ul {
                for (s, label, href) in register::TABS {
                    li {
                        a { href, "aria-current": (s == status).then_some("page"),
                            "{label} ({r.count(s)})"
                        }
                    }
                }
            }
        }
        p { "{lead}" }
        if domains.len() > 1 {
            nav { "aria-labelledby": "on-this-page", "data-md-skip": "",
                h2 { id: "on-this-page", "On this page" }
                ul { class: "toc",
                    for d in domains.iter() {
                        li { a { href: "#{d.key}", "{d.title}" } }
                    }
                }
            }
        }
        for d in domains.iter() {
            section { "aria-labelledby": "{d.key}",
                h2 { id: "{d.key}", tabindex: "-1", "{d.title}" }
                ul { class: "list",
                    for s in d.standards.iter() {
                        li {
                            a { href: "/register/{s.id}/", "{s.name}" }
                            " "
                            Status { status: s.status.clone() }
                            div { class: "muted", Text { text: s.current.clone(), inline: true } }
                        }
                    }
                }
            }
        }
    }
}

#[component]
fn StandardPage(id: String) -> Element {
    let Some(s): Option<&Standard> = REGISTER.get(&id) else {
        return rsx! {};
    };
    let (_, tab_label, tab_href) = register::tab_for(&s.status);
    let tab = tab_label.to_lowercase();
    let text: Vec<(&str, String)> = [
        ("Governs", Some(s.governs.clone())),
        ("Current", Some(s.current.clone())),
        ("Commitment", Some(s.commitment.clone())),
        ("Steward", s.steward.clone()),
        ("Decided", Some(s.decided.clone())),
    ]
    .into_iter()
    .filter_map(|(k, v)| Some((k, v?)))
    .collect();
    rsx! {
        nav { "aria-label": "Breadcrumb", "data-md-skip": "",
            p { a { href: tab_href, span { "aria-hidden": "true", "← " } "Register: {tab}" } }
        }
        h1 { "{s.name} " Status { status: s.status.clone() } }
        dl {
            for (k, v) in text {
                dt { "{k}" } dd { Text { text: v, inline: false } }
            }
            dt { "Specification" } dd { p { a { href: "{s.url}", "{s.url}" } } }
            if let Some(docs) = &s.docs {
                dt { "Documentation" } dd { p { a { href: "{docs}", "{docs}" } } }
            }
            if let Some(notes) = &s.notes {
                dt { "Notes" } dd { Text { text: notes.clone(), inline: false } }
            }
        }
    }
}

/// One of our own standards, published here: its README as the page, then its files.
#[component]
fn StandardDocument(slug: String) -> Element {
    let Some(doc) = DOCUMENTS.get(&slug) else {
        return rsx! {};
    };
    let Some(s) = doc["id"].as_str().and_then(|id| REGISTER.get(id)) else {
        return rsx! {};
    };
    let files: Vec<String> = doc["files"]
        .as_object()
        .map(|f| {
            f.keys()
                .filter(|k| k.as_str() != "README.md")
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    let html = doc["html"].as_str().unwrap_or_default().to_owned();
    rsx! {
        nav { "aria-label": "Breadcrumb", "data-md-skip": "",
            p {
                a { href: "/register/{s.id}/", span { "aria-hidden": "true", "← " } "Register entry: {s.name}" }
                " "
                Status { status: s.status.clone() }
            }
        }
        div { class: "document", dangerous_inner_html: "{html}" }
        if !files.is_empty() {
            section { "aria-labelledby": "files",
                h2 { id: "files", "Files" }
                ul { class: "files",
                    for f in files.iter() {
                        li { a { href: "/{slug}/{f}", code { "{f}" } } }
                    }
                }
                p { class: "muted",
                    "The source of these files, with their tests, is "
                    a { href: "https://github.com/bundu-labs/bundu-standards/tree/main/standards/{slug}", "standards/{slug}/ on GitHub" }
                    "."
                }
            }
        }
    }
}

#[component]
fn Accessibility() -> Element {
    rsx! {
        h1 { "Accessibility" }
        p {
            "The standards register and the Bundu vocabulary are public infrastructure, so everyone has to be able to use them. Both sites are built to the Web Content Accessibility Guidelines (WCAG) 2.2 at level AA, and to the Bundu floor, which goes further: body text at 7:1 contrast, text no smaller than 14px, and controls large enough to hit."
        }
        h2 { id: "keyboard", "Using a keyboard" }
        p { "Every page works with a keyboard alone. Nothing needs a mouse, and nothing traps the focus." }
        table {
            caption { "Keys" }
            thead {
                tr { th { scope: "col", "Key" } th { scope: "col", "What it does" } }
            }
            tbody {
                tr { td { kbd { "Tab" } } td { "Moves to the next link or control. The first stop on every page is " em { "Skip to main content" } "." } }
                tr { td { kbd { "Shift" } " + " kbd { "Tab" } } td { "Moves back to the previous link or control." } }
                tr { td { kbd { "Enter" } } td { "Follows the focused link or presses the focused button." } }
                tr { td { kbd { "Space" } " or " kbd { "Page Down" } } td { "Scrolls the page down; " kbd { "Shift" } " + " kbd { "Space" } " or " kbd { "Page Up" } " scrolls up." } }
                tr { td { "Arrow keys" } td { "Choose a format in " em { "Copy this page as" } ", or scroll an example block sideways once it has the focus." } }
            }
        }
        p { "The focused item always shows a visible outline in copper." }
        p {
            "The register has two tabs, "
            em { "Adopted" }
            " and "
            em { "Proposed" }
            ". Each tab is a link, and the one you are on is announced as the current page. Within a tab, "
            em { "On this page" }
            " jumps straight to each group of standards."
        }
        p {
            "At the top of every page, "
            em { "Copy this page as" }
            " copies the page as Markdown or, where the page has data, as JSON. Choose the format, then press "
            em { "Copy" }
            "; a screen reader announces the result."
        }
        h2 { id: "screen-readers", "Using a screen reader" }
        ul {
            li { "Each page has one main region, a labelled main navigation and a footer, so landmark navigation works." }
            li { "Headings are in order: one level-one heading per page, then a level-two heading for each section." }
            li { "The page you are on is announced as the current page in the navigation." }
            li { "A standard's status is read as “Status: adopted” or “Status: proposed”, not as a colour." }
            li { "Links say where they go, including the ones whose visible text is short, such as “JSON” and “Source”." }
            li { "Images that only decorate, such as the Bundu mark beside the site name, are hidden from screen readers." }
        }
        h2 { id: "vision", "Zoom, contrast and colour" }
        ul {
            li { "Text can be zoomed to 400% and the page reflows to one column with no sideways scrolling." }
            li { "Light and dark themes follow your device setting. Both meet the contrast floor." }
            li { "Colour never carries meaning on its own: every status and every colour-scale band also has a text label." }
            li { "The weather colour scales publish, for each band, where its label goes and which surfaces it needs an outline on, and the scales we designed stay distinguishable for people with red, green or blue colour blindness." }
        }
        h2 { id: "data", "Data without the pages" }
        p {
            "Everything on these pages is also available as data: the register as "
            a { href: "/register/index.json", "JSON" }
            " and each vocabulary term as JSON-LD. Assistive tools and scripts can read it directly."
        }
        p {
            "Any page can also be copied as Markdown, which keeps its headings, lists, tables and links as plain text. Markdown is offered rather than HTML because it reads cleanly anywhere you paste it."
        }
        h2 { id: "checked", "How this is checked" }
        p {
            "Every change runs the site's tests, which fail if the skip link, the labelled navigation, the main region or a text label goes missing. The pages are also audited with axe-core against WCAG 2.2 AA in the light and dark themes; the last audit, on 15 November 2026, found no violations."
        }
        h2 { id: "report", "Report a barrier" }
        p {
            "If something on these sites does not work for you, tell us. Open an issue at "
            a { href: "https://github.com/bundu-labs/bundu-standards/issues/new?title=Accessibility%3A%20", "github.com/bundu-labs/bundu-standards" }
            ", saying which page, what you were trying to do and what you use (for example a screen reader or zoom). A barrier is treated as a bug, not a feature request."
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page(path: &str) -> String {
        render(path)
            .unwrap_or_else(|| panic!("no page at {path}"))
            .body
    }

    /// Every page the site renders, register entries and our own standards included.
    fn all_paths() -> Vec<String> {
        let mut paths = vec![
            "/".to_owned(),
            "/register/".into(),
            "/register/proposed/".into(),
            "/accessibility/".into(),
        ];
        paths.extend(
            REGISTER
                .standards
                .iter()
                .map(|s| format!("/register/{}/", s.id)),
        );
        paths.extend(DOCUMENTS.keys().map(|slug| format!("/{slug}/")));
        paths
    }

    /// The shared accessibility audit (`bundu-site`): lang, skip link first, landmarks,
    /// labelled navigation, heading order, names for links and fields, alt text, captions,
    /// unique ids, no inline style or script (the CSP), no zoom lock.
    #[test]
    fn every_page_passes_the_shared_accessibility_audit() {
        for p in all_paths() {
            let problems = bundu_site::audit::audit(&page(&p));
            assert!(problems.is_empty(), "{p}: {problems:#?}");
        }
    }

    /// The stylesheet both sites serve: APCA and WCAG contrast from its own tokens in both
    /// themes, focus, hit regions, spacing floors, reduced motion.
    #[test]
    fn the_stylesheet_passes_the_shared_accessibility_audit() {
        assert_eq!(bundu_site::css_audit::audit_shipped(), Vec::<String>::new());
    }

    /// Status is text, never colour alone: every badge carries "Status: " for a screen reader.
    #[test]
    fn status_is_text_never_colour_alone() {
        for p in ["/register/", "/register/proposed/"] {
            let html = page(p);
            assert!(
                html.contains(r#"<span class="sr-only">Status: </span>"#),
                "{p}"
            );
        }
        let s = &REGISTER.standards[0];
        assert!(page(&format!("/register/{}/", s.id))
            .contains(r#"<span class="sr-only">Status: </span>"#));
    }

    /// The copy control: Markdown and JSON (never HTML), hidden until its script runs, with a
    /// status announced; and the script that shows it is the one served.
    #[test]
    fn the_copy_control_is_hidden_until_its_script_runs_and_announces() {
        let html = page("/");
        assert!(html.contains(r#"<div class="copy" data-copy="" data-md-skip="" hidden="hidden">"#));
        assert!(html.contains(r#"<label for="copy-format">Copy this page as</label>"#));
        assert!(html.contains(r#"<option value="markdown">Markdown</option>"#));
        assert!(html.contains(r#"<option value="json">JSON</option>"#));
        assert!(!html.to_lowercase().contains(r#"value="html""#));
        assert!(html.contains(r#"role="status""#));
        assert!(html.contains(r#"<script src="/copy.js" defer="defer">"#));
        let js = String::from_utf8(crate::assets::find("/copy.js").unwrap().to_vec()).unwrap();
        assert!(js.contains("root.hidden = false"));
        assert!(js.contains(r#"getElementById("page-json")"#));
    }

    /// The accessibility statement: keyboard help, a way to report a barrier, captioned tables,
    /// and a link to it from every page's footer.
    #[test]
    fn the_accessibility_statement_has_keyboard_help_and_a_way_to_report() {
        let html = page("/accessibility/");
        for s in [
            "<kbd>Tab</kbd>",
            "<kbd>Shift</kbd>",
            "<kbd>Enter</kbd>",
            "report a barrier",
            "<caption",
        ] {
            assert!(html.contains(s), "{s}");
        }
        assert!(page("/").contains(r#"href="/accessibility/""#));
    }

    #[test]
    fn every_page_keeps_the_accessibility_landmarks() {
        let mut paths = vec![
            "/".to_owned(),
            "/register/".into(),
            "/register/proposed/".into(),
            "/accessibility/".into(),
        ];
        paths.extend(
            REGISTER
                .standards
                .iter()
                .map(|s| format!("/register/{}/", s.id)),
        );
        for p in paths {
            let html = page(&p);
            assert!(html.starts_with("<!doctype html><html lang=\"en\">"), "{p}");
            assert!(
                html.contains(r##"<a class="skip" href="#main">Skip to main content</a>"##),
                "{p}"
            );
            assert!(html.contains(r#"<nav aria-label="Main">"#), "{p}");
            assert!(html.contains(r#"<main id="main" tabindex="-1">"#), "{p}");
            assert_eq!(html.matches("<h1").count(), 1, "{p}: one h1");
            assert!(
                html.contains(r#"<div class="copy" data-copy="" data-md-skip="" hidden="hidden">"#),
                "{p}: the copy control, hidden until its script runs"
            );
            assert!(html.contains(r#"<script src="/copy.js" defer"#), "{p}");
            assert!(!html.contains(r#"value="html""#), "{p}: Markdown, not HTML");
            assert!(
                html.contains(&format!(r#"<link rel="canonical" href="{SITE}{p}"/>"#)),
                "{p}"
            );
        }
    }

    #[test]
    fn the_current_page_is_marked_in_the_navigation() {
        assert!(page("/").contains(r#"<a class="brand" href="/" aria-current="page">"#));
        assert!(page("/register/").contains(r#"<a href="/register/" aria-current="page">"#));
        let id = &REGISTER.standards[0].id;
        assert!(page(&format!("/register/{id}/"))
            .contains(r#"<a href="/register/" aria-current="location">"#));
        assert!(!page("/accessibility/").contains(r#"href="/register/" aria-current"#));
    }

    #[test]
    fn a_status_is_a_mzizi_badge_with_a_text_label() {
        let html = page("/register/");
        assert!(html.contains(r#"data-slot="badge""#));
        assert!(html.contains(r#"<span class="sr-only">Status: </span><span data-slot="badge""#));
        let c = REGISTER.counts;
        assert_eq!(html.matches(r#"data-slot="badge""#).count(), c.adopted);
        assert!(html.contains(&format!("<p>{} adopted standards.", c.adopted)));
    }

    #[test]
    fn text_is_escaped_and_json_ld_cannot_close_its_script() {
        let home = page("/");
        assert!(home.contains("GET /&#60;commit&#62;/register/register.yaml"));
        let reg = page("/register/");
        let start = reg.find(r#"<script type="application/ld+json">"#).unwrap();
        let ld = &reg[start..reg[start..].find("</script>").unwrap() + start];
        assert!(!ld[1..].contains('<'));
        assert!(ld.contains(r#""@type":"DefinedTermSet""#));
    }

    #[test]
    fn unknown_paths_have_no_page() {
        assert!(render("/register/not-a-standard/").is_none());
        assert!(render("/nope").is_none());
        assert!(render("/register/latest").is_none());
    }

    #[test]
    fn the_index_json_lists_every_standard() {
        let p = render("/register/index.json").unwrap();
        assert_eq!(p.content_type, "application/json; charset=utf-8");
        let v: serde_json::Value = serde_json::from_str(&p.body).unwrap();
        assert_eq!(
            v["standards"].as_array().unwrap().len(),
            REGISTER.counts.total
        );
    }

    #[test]
    fn the_register_has_adopted_and_proposed_tabs() {
        let c = REGISTER.counts;
        let adopted = page("/register/");
        let proposed = page("/register/proposed/");
        assert!(adopted.contains(&format!(
            r#"<a href="/register/" aria-current="page">Adopted ({})</a>"#,
            c.adopted
        )));
        assert!(adopted.contains(&format!(
            r#"<a href="/register/proposed/">Proposed ({})</a>"#,
            c.proposed
        )));
        assert!(proposed.contains(&format!(
            r#"<a href="/register/proposed/" aria-current="page">Proposed ({})</a>"#,
            c.proposed
        )));
        assert_eq!(proposed.matches(r#"data-slot="badge""#).count(), c.proposed);
        assert!(REGISTER.get("proposed").is_none(), "the tab's path is free");
    }

    #[test]
    fn every_page_with_data_carries_it_for_the_copy_control() {
        let id = &REGISTER.standards[0].id;
        let html = page(&format!("/register/{id}/"));
        let start = html
            .find(r#"<script type="application/json" id="page-json">"#)
            .unwrap();
        let end = html[start..].find("</script>").unwrap() + start;
        let json = &html[start..end];
        assert!(json.contains(&format!(r#""id":"{id}""#)));
        assert!(json.contains(r#""decided":"#), "the whole record");
        assert!(!page("/accessibility/").contains(r#"id="page-json""#));
    }

    #[test]
    fn long_fields_are_paragraphs_and_backticks_are_code() {
        let html = page("/register/h3/");
        assert!(html.contains("<code>*_by_cell_*</code>"));
        let notes = &html[html.find("<dt>Notes</dt>").unwrap()..];
        assert!(notes.matches("<p>").count() > 1);
    }

    #[test]
    fn the_footer_and_home_page_keep_their_spaces() {
        let home = page("/");
        assert!(home.contains("accessibility statement</a> or <a"));
        assert!(home.contains(" adopted</a> and <a"));
    }

    #[test]
    fn every_register_link_to_this_site_has_a_page() {
        for s in &REGISTER.standards {
            if let Some(path) = s.url.strip_prefix(SITE) {
                let html = page(path);
                assert_eq!(html.matches("<h1").count(), 1, "{path}: one h1");
                assert!(
                    html.contains(&format!(r#"href="/register/{}/""#, s.id)),
                    "{path}"
                );
                assert!(html.contains(r#"<div class="copy" data-copy="""#), "{path}");
            }
        }
        assert!(DOCUMENTS.contains_key("weather-colour-scales"));
        assert!(DOCUMENTS.contains_key("conversation-interchange"));
        for slug in [
            "ai-guardrails",
            "harness-checklist",
            "bundu-floor",
            "bundu-order",
        ] {
            assert!(DOCUMENTS.contains_key(slug), "{slug}");
        }
    }

    /// The text of a standard's file, as published.
    fn file(slug: &str, name: &str) -> String {
        render(&format!("/{slug}/{name}")).unwrap().body
    }

    #[test]
    fn bags_is_published_here_with_every_rule_of_its_data() {
        let json = file("ai-guardrails", "bags-1.0.0.json");
        assert_eq!(
            json,
            include_str!("../../../standards/ai-guardrails/bags-1.0.0.json"),
            "the data is served as it is"
        );
        assert_eq!(
            render("/ai-guardrails/bags-1.0.0.json")
                .unwrap()
                .content_type,
            "application/json; charset=utf-8"
        );
        let v: serde_json::Value = serde_json::from_str(&json).unwrap();
        // The page is written from the data; this holds the two together, word for word.
        let readme = file("ai-guardrails", "README.md");
        for key in ["untrustedContentPreamble", "refusalStyle"] {
            assert!(readme.contains(v[key].as_str().unwrap()), "{key}");
        }
        let rules = v["rules"].as_array().unwrap();
        assert_eq!(rules.len(), 12);
        for r in rules {
            let code = r["ruleCode"].as_str().unwrap();
            for key in ["name", "intent", "explanation", "category"] {
                assert!(
                    readme.contains(r[key].as_str().unwrap()),
                    "{code} {key} differs from the data"
                );
            }
            match (
                r["guidancePublished"].as_bool(),
                r["promptGuidance"].as_str(),
            ) {
                (Some(true), Some(g)) => assert!(readme.contains(g), "{code} guidance"),
                _ => assert!(
                    readme.contains(&format!("### {code}:")),
                    "{code} is listed, its wording withheld"
                ),
            }
        }
        let html = page("/ai-guardrails/");
        assert!(html.contains(r#"href="/register/bags/""#));
        assert!(html.contains(r#"href="bags-1.0.0.json""#));
        assert!(
            html.contains(r#""ruleCode":"BAGS-12""#),
            "the copy control offers the data"
        );
    }

    /// The Bundu Order's rule of measure, as `order.json` states it.
    struct Measure {
        multiples: Vec<u64>,
        primes: bool,
        seven: u64,
    }

    impl Measure {
        fn of(order: &serde_json::Value) -> Self {
            let m = &order["measure"];
            Measure {
                multiples: numbers(&m["multiplesOf"]),
                primes: m["primes"].as_bool().unwrap(),
                seven: m["layout"]["multipleOf"].as_u64().unwrap(),
            }
        }

        fn allowed(&self, n: u64) -> bool {
            self.multiples.iter().any(|m| n.is_multiple_of(*m))
                || (self.primes
                    && n > 1
                    && (2..n)
                        .take_while(|i| i * i <= n)
                        .all(|i| !n.is_multiple_of(i)))
        }

        fn round_up(&self, n: u64) -> u64 {
            (n..).find(|n| self.allowed(*n)).unwrap()
        }
    }

    fn order() -> serde_json::Value {
        serde_json::from_str(&file("bundu-order", "order.json")).unwrap()
    }

    fn numbers(v: &serde_json::Value) -> Vec<u64> {
        let all = v.as_array().unwrap().iter();
        all.map(|n| n.as_u64().unwrap()).collect()
    }

    /// The cells of the Markdown table under `heading`, without its header rows.
    fn table(readme: &str, heading: &str) -> Vec<Vec<String>> {
        let at = readme.find(&format!("{heading}\n")).expect(heading);
        readme[at..]
            .lines()
            .skip_while(|l| !l.starts_with('|'))
            .take_while(|l| l.starts_with('|'))
            .skip(2)
            .map(|l| {
                let cells = l.trim_matches('|').split('|');
                cells.map(|c| c.trim().to_owned()).collect()
            })
            .collect()
    }

    #[test]
    fn the_bundu_order_keeps_its_own_rule() {
        let v = order();
        let rule = Measure::of(&v);
        let m = &v["measure"];
        let readme = file("bundu-order", "README.md");

        let radii = numbers(&m["radiusPx"]);
        assert_eq!(radii, [5, 7, 12, 14, 17], "the owner's set, 2026-12-22");
        assert!(radii.iter().all(|r| rule.allowed(*r)));

        // Page margins step on the seven, apart from the exception the standard names.
        let exceptions = numbers(
            &m["exceptions"]
                .as_array()
                .unwrap()
                .iter()
                .map(|e| e["px"].clone())
                .collect(),
        );
        assert_eq!(exceptions, [1, 17]);
        for (screen, px) in m["pageMarginPx"].as_object().unwrap() {
            let px = px.as_u64().unwrap();
            assert!(rule.allowed(px), "{screen}: {px}");
            assert!(
                px.is_multiple_of(rule.seven) || exceptions.contains(&px),
                "{screen}: {px}"
            );
        }
        assert!(!rule.allowed(1), "the hairline is an exception");
        assert!(
            !rule.allowed(4) && !rule.allowed(40),
            "counts, never sizes (owner, 2026-12-22)"
        );

        // Control heights as drawn (owner, 2026-12-22). The tap area is the floor's.
        let heights = |on: &str| -> Vec<u64> {
            let set = m["controlPx"][on].as_object().unwrap();
            let mut px: Vec<u64> = set.values().map(|v| v.as_u64().unwrap()).collect();
            px.sort_unstable();
            px
        };
        assert_eq!(heights("touch"), [42, 45, 49, 56]);
        assert_eq!(heights("mouse"), [28, 33, 36, 42]);
        for on in ["touch", "mouse", "drafted"] {
            assert!(heights(on).iter().all(|px| rule.allowed(*px)), "{on}");
        }

        // The rounding table: computed, and the same on the page as in the data.
        let rows: Vec<Vec<String>> = m["roundUp"]
            .as_array()
            .unwrap()
            .iter()
            .map(|r| {
                let usual = r["usual"].as_u64().unwrap();
                assert_eq!(r["allowed"], rule.round_up(usual), "{usual}");
                assert_eq!(
                    r["layout"],
                    usual.next_multiple_of(rule.seven),
                    "{usual} on the seven"
                );
                ["usual", "allowed", "layout"]
                    .map(|k| r[k].to_string())
                    .to_vec()
            })
            .collect();
        assert_eq!(
            table(&readme, "### Common sizes and what they become"),
            rows
        );

        // The seven numbers and their domains are the page's.
        let domains: Vec<Vec<String>> = v["number"]["domains"]
            .as_array()
            .unwrap()
            .iter()
            .map(|d| {
                vec![
                    d["number"].to_string(),
                    d["domain"].as_str().unwrap().into(),
                ]
            })
            .collect();
        let on_page: Vec<Vec<String>> = table(&readme, "## The rule of number")
            .into_iter()
            .map(|r| r[..2].to_vec())
            .collect();
        assert_eq!(on_page, domains);
        assert!(readme.contains(&format!(
            "{} of the whole numbers from 1 to 100",
            (1..=100).filter(|n| rule.allowed(*n)).count()
        )));
        assert!(readme.contains(&format!(
            "**Version {}, {}.**",
            v["version"].as_str().unwrap(),
            v["status"].as_str().unwrap()
        )));
    }

    #[test]
    fn every_length_in_the_bundu_floor_keeps_the_bundu_order() {
        let v: serde_json::Value =
            serde_json::from_str(&file("bundu-floor", "floor.json")).unwrap();
        // The floor holds no copy of the rule: it names the standard that does.
        assert_eq!(v["numberRule"]["standard"], "bundu_order");
        let rule = Measure::of(&order());
        let sevens: Vec<String> = v["numberRule"]["multipleOf7"]
            .as_array()
            .unwrap()
            .iter()
            .map(|s| s.as_str().unwrap().to_owned())
            .collect();
        fn walk(
            v: &serde_json::Value,
            at: &str,
            rule: &Measure,
            sevens: &[String],
            seen: &mut Vec<u64>,
        ) {
            let Some(m) = v.as_object() else { return };
            if let Some(px) = m.get("px").and_then(|p| p.as_u64()) {
                assert!(
                    rule.allowed(px),
                    "{at}: {px} is not a size the Bundu Order allows"
                );
                if let Some(r) = m.get("recommended").and_then(|r| r.as_u64()) {
                    assert!(px >= r, "{at}: {px} is below the recommended {r}");
                }
                if sevens.iter().any(|s| at.starts_with(s.as_str())) {
                    assert_eq!(px % rule.seven, 0, "{at}: this layer steps on the seven");
                }
                seen.push(px);
            }
            for (k, x) in m {
                let path = if at.is_empty() {
                    k.clone()
                } else {
                    format!("{at}.{k}")
                };
                walk(x, &path, rule, sevens, seen);
            }
        }
        let mut seen = Vec::new();
        walk(&v, "", &rule, &sevens, &mut seen);
        assert!(seen.len() > 30, "the walk found the values");
        // The owner's values of 2026-11-19.
        assert_eq!(v["hitArea"]["touch"]["px"], 45);
        assert_eq!(v["hitArea"]["finePointer"]["px"], 24);
        assert_eq!(v["controlHeight"]["small"]["px"], 33);
        assert_eq!(v["controlHeight"]["large"]["px"], 41);
        assert_eq!(v["spacing"]["page"]["edge"]["default"]["px"], 17);
        assert_eq!(v["spacing"]["control"]["between"]["dense"]["px"], 9);
        assert!(!rule.allowed(44) && !rule.allowed(16) && rule.allowed(45) && rule.allowed(17));
    }

    #[test]
    fn the_site_keeps_the_hit_areas_of_the_floor() {
        // The Mzizi floor token, 45px (2.8125rem) on touch and 24px (1.5rem) with a fine pointer.
        assert!(CSS.contains("--target-floor:2.8125rem"));
        assert!(CSS.contains("--target-floor:1.5rem"));
        assert!(
            !CSS.contains("--hit:"),
            "the old hand-made hit token is gone"
        );
    }

    #[test]
    fn a_standards_files_are_served_with_their_types_and_nothing_else() {
        let scales = render("/weather-colour-scales/scales.json").unwrap();
        assert_eq!(scales.content_type, "application/json; charset=utf-8");
        let v: serde_json::Value = serde_json::from_str(&scales.body).unwrap();
        assert_eq!(v["version"], "1.0.0");
        assert_eq!(
            render("/conversation-interchange/context.jsonld")
                .unwrap()
                .content_type,
            "application/ld+json; charset=utf-8"
        );
        assert!(render("/conversation-interchange/examples/minimal.ndjson").is_some());
        assert!(render("/weather-colour-scales/results.md").is_some());
        // Tools, tests and anything outside the folder are not published.
        assert!(render("/weather-colour-scales/scales.py").is_none());
        assert!(render("/weather-colour-scales/test_scales.py").is_none());
        assert!(render("/weather-colour-scales/../register/register.yaml").is_none());
        assert!(render("/not-a-standard/").is_none());
    }

    #[test]
    fn a_standards_page_copies_its_data_as_json() {
        let html = page("/weather-colour-scales/");
        let start = html
            .find(r#"<script type="application/json" id="page-json">"#)
            .unwrap();
        assert!(html[start..].contains(r#""uv_index""#));
        assert!(page("/conversation-interchange/").contains(r#"id="page-json""#));
        assert!(html.contains("<table>"), "Markdown tables render");
    }
}
