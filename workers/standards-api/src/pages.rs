//! The pages of standards.bundu.org, built as Mzizi Roots element trees and rendered on the
//! server, inside Mzizi's docs shell (through `bundu-site`). No UI framework.
//!
//! The page kinds, styled by `styles/site.css`. A standard's status is the Mzizi badge
//! (`mzizi-roots`), which carries the registry's `data-slot`; the site ships no Tailwind, so its
//! `.chip` rules give the badge its look.

use crate::register::{self, Register, Standard, SITE};
use bundu_site::html::{el, text, trusted, Node};
use bundu_site::{item, link, FooterColumn, SidebarGroup};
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
            index(),
            home_meta(),
            None,
            serde_json::from_str(&register::index_json(r, SITE)).ok(),
        )),
        "/register" => html(document(
            path,
            register_tab("adopted"),
            ("Register — Bundu standards".into(), TAB_DESCRIPTION.into()),
            Some(register::defined_term_set(r, SITE)),
            Some(register::tab_json(r, "adopted", SITE)),
        )),
        "/register/proposed" => html(document(
            path,
            register_tab("proposed"),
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
            accessibility(),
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
                standard_document(slug)?,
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
                standard_page(s),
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

/// The sidebar: the register's two tabs, our own standards, and the site's other pages.
fn sidebar(path: &str) -> Vec<SidebarGroup> {
    let r = &*REGISTER;
    let mut ours: Vec<(String, String)> = DOCUMENTS
        .iter()
        .filter_map(|(slug, doc)| {
            let s = r.get(doc["id"].as_str()?)?;
            Some((s.name.clone(), format!("/{slug}/")))
        })
        .collect();
    ours.sort();
    vec![
        SidebarGroup {
            label: "Register".into(),
            items: register::TABS
                .iter()
                .map(|(s, label, href)| item(path, &format!("{label} ({})", r.count(s)), href))
                .collect(),
        },
        SidebarGroup {
            label: "Our standards".into(),
            items: ours
                .iter()
                .map(|(name, href)| item(path, name, href))
                .collect(),
        },
        SidebarGroup {
            label: "This site".into(),
            items: vec![item(path, "Accessibility", "/accessibility/")],
        },
    ]
}

/// The site's own footer column: its data, for machines and other repositories.
fn footer_columns() -> Vec<FooterColumn> {
    vec![FooterColumn {
        title: "Data".into(),
        links: vec![
            link("Register as JSON", "/register/index.json"),
            link("OpenAPI description", OPENAPI_PATH),
            link("The site as text (llms.txt)", LLMS_PATH),
            link(
                "Source on GitHub",
                "https://github.com/bundu-labs/bundu-standards",
            ),
        ],
    }]
}

/// The whole document: the shared frame (`bundu-site`, Mzizi's docs shell) around `main`.
fn document(
    path: &str,
    main: Vec<Node>,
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
        sidebar: sidebar(path),
        footer_columns: footer_columns(),
        json_label: "JSON".into(),
        json_ld: json_ld.map(script),
        page_json: page_json.map(|v| ("application/json".to_owned(), script(v))),
    };
    // The OpenAPI description of every route here (RFC 8631 service-desc).
    let head = format!(
        r#"<link rel="service-desc" type="application/openapi+json" href="{OPENAPI_PATH}">"#
    );
    bundu_site::render(&page, &head, "The register is CC0.", main)
}

/// A standard's status: the Mzizi badge, read as "Status: adopted" by a screen reader.
fn status(status: &str) -> Node {
    let variant = if status == "adopted" {
        BadgeVariant::Default
    } else {
        BadgeVariant::Secondary
    };
    // The badge is unstyled and takes text only, so the screen-reader prefix sits beside it in a
    // wrapper; the wrapper carries `data-md`, which is what the Markdown view reads.
    let chip = badge::node(&badge::RenderProps {
        variant,
        class: format!("chip {status}"),
        text: status.to_owned(),
    });
    let md = format!(" ({status})");
    el(
        "span",
        &[("data-md", md.as_str())],
        vec![
            el("span", &[("class", "sr-only")], vec![text("Status: ")]),
            chip,
        ],
    )
}

fn a(href: &str, children: Vec<Node>) -> Node {
    el("a", &[("href", href)], children)
}

fn p(children: Vec<Node>) -> Node {
    el("p", &[], children)
}

fn index() -> Vec<Node> {
    let c = REGISTER.counts;
    vec![
        el("h1", &[], vec![text("Bundu standards")]),
        p(vec![text(
            "If a standard exists, we adopt it. If none exists, we build one and publish it.",
        )]),
        p(vec![text(
            "Data from a source that does not match a standard is converted at the edge, and only the standard form is stored or served.",
        )]),
        p(vec![
            text("The "),
            a("/register/", vec![text("register")]),
            text(format!(" lists {} standards: ", c.total)),
            a("/register/", vec![text(format!("{} adopted", c.adopted))]),
            text(" and "),
            a(
                "/register/proposed/",
                vec![text(format!("{} proposed", c.proposed))],
            ),
            text("."),
        ]),
        el("h2", &[], vec![text("For other repositories")]),
        p(vec![text(
            "Read the register at a commit, with no credential. Pin the sha256 of each file.",
        )]),
        el(
            "pre",
            &[
                ("tabindex", "0"),
                ("role", "region"),
                ("aria-label", "Example requests"),
            ],
            vec![text(
                "GET /register/latest\nGET /<commit>/register/register.yaml",
            )],
        ),
    ]
}

/// A paragraph's runs, with `code` in backticks shown as code.
fn runs(para: &str) -> Vec<Node> {
    register::code_spans(para)
        .into_iter()
        .map(|(is_code, run)| {
            if is_code {
                el("code", &[], vec![text(run)])
            } else {
                text(run)
            }
        })
        .collect()
}

/// A register field as paragraphs. Inline, the paragraphs run on in one line, for the
/// register's lists.
fn field(value: &str, inline: bool) -> Vec<Node> {
    let paras = register::paragraphs(value);
    if inline {
        let mut out = Vec::new();
        for (i, para) in paras.iter().enumerate() {
            if i > 0 {
                out.push(text(" "));
            }
            out.extend(runs(para));
        }
        out
    } else {
        paras.iter().map(|para| p(runs(para))).collect()
    }
}

/// One tab of the register: the tabs, then the standards of one status, grouped by domain.
fn register_tab(status_name: &str) -> Vec<Node> {
    let r = &*REGISTER;
    let domains = r.domains_with(status_name);
    let n = r.count(status_name);
    let lead = if status_name == "adopted" {
        format!("{n} adopted standards. The platform builds on these.")
    } else {
        let noun = if n == 1 { "standard" } else { "standards" };
        format!("{n} proposed {noun}, waiting for the owner's decision to adopt.")
    };
    let tabs = register::TABS
        .iter()
        .map(|(s, label, href)| {
            let mut attrs = vec![("href", *href)];
            if *s == status_name {
                attrs.push(("aria-current", "page"));
            }
            el(
                "li",
                &[],
                vec![el(
                    "a",
                    &attrs,
                    vec![text(format!("{label} ({})", r.count(s)))],
                )],
            )
        })
        .collect();
    let mut out = vec![
        el("h1", &[], vec![text("Register")]),
        el(
            "nav",
            &[
                ("class", "tabs"),
                ("aria-label", "Standards by status"),
                ("data-md-skip", ""),
            ],
            vec![el("ul", &[], tabs)],
        ),
        p(vec![text(lead)]),
    ];
    if domains.len() > 1 {
        out.push(el(
            "nav",
            &[("aria-labelledby", "on-this-page"), ("data-md-skip", "")],
            vec![
                el("h2", &[("id", "on-this-page")], vec![text("On this page")]),
                el(
                    "ul",
                    &[("class", "toc")],
                    domains
                        .iter()
                        .map(|d| {
                            let href = format!("#{}", d.key);
                            el("li", &[], vec![a(&href, vec![text(&d.title)])])
                        })
                        .collect(),
                ),
            ],
        ));
    }
    for d in &domains {
        let items = d
            .standards
            .iter()
            .map(|s| {
                let href = format!("/register/{}/", s.id);
                el(
                    "li",
                    &[],
                    vec![
                        a(&href, vec![text(&s.name)]),
                        text(" "),
                        status(&s.status),
                        el("div", &[("class", "muted")], field(&s.current, true)),
                    ],
                )
            })
            .collect();
        out.push(el(
            "section",
            &[("aria-labelledby", d.key.as_str())],
            vec![
                el(
                    "h2",
                    &[("id", d.key.as_str()), ("tabindex", "-1")],
                    vec![text(&d.title)],
                ),
                el("ul", &[("class", "list")], items),
            ],
        ));
    }
    out
}

/// The way back from a page, written "← <label>", the arrow hidden from screen readers.
fn back(href: &str, label: String) -> Node {
    a(
        href,
        vec![
            el("span", &[("aria-hidden", "true")], vec![text("← ")]),
            text(label),
        ],
    )
}

fn standard_page(s: &Standard) -> Vec<Node> {
    let (_, tab_label, tab_href) = register::tab_for(&s.status);
    let tab = tab_label.to_lowercase();
    let fields: Vec<(&str, String)> = [
        ("Governs", Some(s.governs.clone())),
        ("Current", Some(s.current.clone())),
        ("Commitment", Some(s.commitment.clone())),
        ("Steward", s.steward.clone()),
        ("Decided", Some(s.decided.clone())),
    ]
    .into_iter()
    .filter_map(|(k, v)| Some((k, v?)))
    .collect();
    let mut dl = Vec::new();
    for (k, v) in fields {
        dl.push(el("dt", &[], vec![text(k)]));
        dl.push(el("dd", &[], field(&v, false)));
    }
    dl.push(el("dt", &[], vec![text("Specification")]));
    dl.push(el("dd", &[], vec![p(vec![a(&s.url, vec![text(&s.url)])])]));
    if let Some(docs) = &s.docs {
        dl.push(el("dt", &[], vec![text("Documentation")]));
        dl.push(el("dd", &[], vec![p(vec![a(docs, vec![text(docs)])])]));
    }
    if let Some(notes) = &s.notes {
        dl.push(el("dt", &[], vec![text("Notes")]));
        dl.push(el("dd", &[], field(notes, false)));
    }
    vec![
        el(
            "nav",
            &[("aria-label", "Breadcrumb"), ("data-md-skip", "")],
            vec![p(vec![back(tab_href, format!("Register: {tab}"))])],
        ),
        el(
            "h1",
            &[],
            vec![text(format!("{} ", s.name)), status(&s.status)],
        ),
        el("dl", &[], dl),
    ]
}

/// One of our own standards, published here: its README as the page, then its files.
fn standard_document(slug: &str) -> Option<Vec<Node>> {
    let doc = DOCUMENTS.get(slug)?;
    let s = doc["id"].as_str().and_then(|id| REGISTER.get(id))?;
    let files: Vec<String> = doc["files"]
        .as_object()
        .map(|f| {
            f.keys()
                .filter(|k| k.as_str() != "README.md")
                .cloned()
                .collect()
        })
        .unwrap_or_default();
    // The README, rendered to HTML by `pulldown-cmark` in build.rs from this repository's own
    // `standards/<slug>/README.md`: trusted markup, written as it is.
    let html = doc["html"].as_str().unwrap_or_default();
    let mut out = vec![
        el(
            "nav",
            &[("aria-label", "Breadcrumb"), ("data-md-skip", "")],
            vec![p(vec![
                back(
                    &format!("/register/{}/", s.id),
                    format!("Register entry: {}", s.name),
                ),
                text(" "),
                status(&s.status),
            ])],
        ),
        el("div", &[("class", "document")], vec![trusted(html)]),
    ];
    if !files.is_empty() {
        let source =
            format!("https://github.com/bundu-labs/bundu-standards/tree/main/standards/{slug}");
        out.push(el(
            "section",
            &[("aria-labelledby", "files")],
            vec![
                el("h2", &[("id", "files")], vec![text("Files")]),
                el(
                    "ul",
                    &[("class", "files")],
                    files
                        .iter()
                        .map(|f| {
                            let href = format!("/{slug}/{f}");
                            el(
                                "li",
                                &[],
                                vec![a(&href, vec![el("code", &[], vec![text(f)])])],
                            )
                        })
                        .collect(),
                ),
                el(
                    "p",
                    &[("class", "muted")],
                    vec![
                        text("The source of these files, with their tests, is "),
                        a(&source, vec![text(format!("standards/{slug}/ on GitHub"))]),
                        text("."),
                    ],
                ),
            ],
        ));
    }
    Some(out)
}

fn kbd(key: &str) -> Node {
    el("kbd", &[], vec![text(key)])
}

fn em(value: &str) -> Node {
    el("em", &[], vec![text(value)])
}

fn li(children: Vec<Node>) -> Node {
    el("li", &[], children)
}

fn row(key: Vec<Node>, what: Vec<Node>) -> Node {
    el("tr", &[], vec![el("td", &[], key), el("td", &[], what)])
}

fn accessibility() -> Vec<Node> {
    let h2 = |id: &str, title: &str| el("h2", &[("id", id)], vec![text(title)]);
    let bullets = |items: &[&str]| {
        el(
            "ul",
            &[],
            items.iter().map(|i| li(vec![text(*i)])).collect(),
        )
    };
    vec![
        el("h1", &[], vec![text("Accessibility")]),
        p(vec![text(
            "The standards register and the Bundu vocabulary are public infrastructure, so everyone has to be able to use them. Both sites are built to the Web Content Accessibility Guidelines (WCAG) 2.2 at level AA, and to the Bundu floor, which goes further: body text at 7:1 contrast, text no smaller than 14px, and controls large enough to hit.",
        )]),
        h2("keyboard", "Using a keyboard"),
        p(vec![text(
            "Every page works with a keyboard alone. Nothing needs a mouse, and nothing traps the focus.",
        )]),
        el(
            "table",
            &[],
            vec![
                el("caption", &[], vec![text("Keys")]),
                el(
                    "thead",
                    &[],
                    vec![el(
                        "tr",
                        &[],
                        vec![
                            el("th", &[("scope", "col")], vec![text("Key")]),
                            el("th", &[("scope", "col")], vec![text("What it does")]),
                        ],
                    )],
                ),
                el(
                    "tbody",
                    &[],
                    vec![
                        row(
                            vec![kbd("Tab")],
                            vec![
                                text("Moves to the next link or control. The first stop on every page is "),
                                em("Skip to main content"),
                                text("."),
                            ],
                        ),
                        row(
                            vec![kbd("Shift"), text(" + "), kbd("Tab")],
                            vec![text("Moves back to the previous link or control.")],
                        ),
                        row(
                            vec![kbd("Enter")],
                            vec![text("Follows the focused link or presses the focused button.")],
                        ),
                        row(
                            vec![kbd("Space"), text(" or "), kbd("Page Down")],
                            vec![
                                text("Scrolls the page down; "),
                                kbd("Shift"),
                                text(" + "),
                                kbd("Space"),
                                text(" or "),
                                kbd("Page Up"),
                                text(" scrolls up."),
                            ],
                        ),
                        row(
                            vec![text("Arrow keys")],
                            vec![
                                text("Choose a format in "),
                                em("Copy this page as"),
                                text(", or scroll an example block sideways once it has the focus."),
                            ],
                        ),
                    ],
                ),
            ],
        ),
        p(vec![text("The focused item always shows a visible outline in copper.")]),
        p(vec![
            text("On a phone or a narrow window, the "),
            em("Menu"),
            text(" button at the top opens the list of pages; on a wide screen it sits down the left side. "),
            em("Escape"),
            text(" closes it."),
        ]),
        p(vec![
            text("The register has two tabs, "),
            em("Adopted"),
            text(" and "),
            em("Proposed"),
            text(". Each tab is a link, and the one you are on is announced as the current page. Within a tab, "),
            em("On this page"),
            text(" jumps straight to each group of standards."),
        ]),
        p(vec![
            text("At the top of every page, "),
            em("Copy this page as"),
            text(" copies the page as Markdown or, where the page has data, as JSON. Choose the format, then press "),
            em("Copy"),
            text("; a screen reader announces the result."),
        ]),
        h2("screen-readers", "Using a screen reader"),
        bullets(&[
            "Each page has one main region, a labelled main navigation and a footer, so landmark navigation works.",
            "Headings are in order: one level-one heading per page, then a level-two heading for each section.",
            "The page you are on is announced as the current page in the navigation.",
            "A standard's status is read as “Status: adopted” or “Status: proposed”, not as a colour.",
            "Links say where they go, including the ones in the footer, such as “Register as JSON” and “Source on GitHub”.",
            "Images that only decorate, such as the Bundu mark beside the site name, are hidden from screen readers.",
        ]),
        h2("vision", "Zoom, contrast and colour"),
        bullets(&[
            "Text can be zoomed to 400% and the page reflows to one column with no sideways scrolling.",
            "Light and dark themes follow your device setting. Both meet the contrast floor.",
            "Colour never carries meaning on its own: every status and every colour-scale band also has a text label. The coloured strip down the left edge only decorates, and is hidden from screen readers.",
            "The weather colour scales publish, for each band, where its label goes and which surfaces it needs an outline on, and the scales we designed stay distinguishable for people with red, green or blue colour blindness.",
        ]),
        h2("data", "Data without the pages"),
        p(vec![
            text("Everything on these pages is also available as data: the register as "),
            a("/register/index.json", vec![text("JSON")]),
            text(" and each vocabulary term as JSON-LD. Assistive tools and scripts can read it directly."),
        ]),
        p(vec![text(
            "Any page can also be copied as Markdown, which keeps its headings, lists, tables and links as plain text. Markdown is offered rather than HTML because it reads cleanly anywhere you paste it.",
        )]),
        h2("checked", "How this is checked"),
        p(vec![text(
            "Every change runs the site's tests, which fail if the skip link, the labelled navigation, the main region or a text label goes missing. The pages are also audited with axe-core against WCAG 2.2 AA in the light and dark themes; the last audit, on 15 November 2026, found no violations.",
        )]),
        h2("report", "Report a barrier"),
        p(vec![
            text("If something on these sites does not work for you, tell us. Open an issue at "),
            a(
                bundu_site::REPORT_URL,
                vec![text("github.com/bundu-labs/bundu-standards")],
            ),
            text(", saying which page, what you were trying to do and what you use (for example a screen reader or zoom). A barrier is treated as a bug, not a feature request."),
        ]),
    ]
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
            // Mzizi's docs shell: skip link first, the mineral strip, header, sidebar, main.
            assert!(
                html.contains(
                    r##"<a data-slot="skip-link" href="#main">Skip to main content</a><div data-slot="mineral-strip" aria-hidden="true">"##
                ),
                "{p}"
            );
            assert!(html.contains(r#"<header data-slot="docs-header">"#), "{p}");
            assert!(
                html.contains(r#"<nav data-slot="docs-sidebar" id="docs-sidebar" aria-label="Main" popover="auto">"#),
                "{p}"
            );
            assert!(
                html.contains(r#"<main data-slot="docs-main" id="main" tabindex="-1">"#),
                "{p}"
            );
            assert_eq!(html.matches("<h1").count(), 1, "{p}: one h1");
            assert!(
                html.contains(r#"<div class="copy" data-copy="" data-md-skip="" hidden="hidden">"#),
                "{p}: the copy control, hidden until its script runs"
            );
            assert!(html.contains(r#"<script src="/copy.js" defer"#), "{p}");
            assert!(!html.contains(r#"value="html""#), "{p}: Markdown, not HTML");
            assert!(
                html.contains(&format!(r#"<link rel="canonical" href="{SITE}{p}">"#)),
                "{p}"
            );
        }
    }

    #[test]
    fn the_current_page_is_marked_in_the_navigation() {
        let c = REGISTER.counts;
        let side = |label: &str, href: &str| {
            format!(
                r#"<a data-slot="sidebar-item" href="{href}" aria-current="page" data-state="active">{label}</a>"#
            )
        };
        assert!(
            page("/register/").contains(&side(&format!("Adopted ({})", c.adopted), "/register/"))
        );
        assert!(page("/accessibility/").contains(&side("Accessibility", "/accessibility/")));
        assert!(page("/ai-guardrails/").contains(r#"href="/ai-guardrails/" aria-current="page""#));
        // A register entry is inside a tab, not the tab's page.
        let id = &REGISTER.standards[0].id;
        assert!(!page(&format!("/register/{id}/")).contains(r#"href="/register/" aria-current"#));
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
