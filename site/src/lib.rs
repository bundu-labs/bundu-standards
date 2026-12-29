//! The page frame, stylesheet and accessibility audit that standards.bundu.org and
//! vocab.bundu.org share, so the two sites look and behave the same, and the same as the other
//! Bundu technical sites (Bundu docs, the living lab).
//!
//! The frame is Mzizi's docs shell (`mzizi_roots::components::docs_shell`): the skip link, the one
//! vertical mineral strip, the header, the sidebar, `main` and the footer, built on the Mzizi Roots
//! element tree with no UI framework. [`render`] wraps a page's content in it, with the head, the
//! copy control and the footer's keyboard help. The stylesheet is [`CSS`], served by each site at
//! [`CSS_PATH`]: the page styles, the Mzizi tokens and the docs shell's look, all vendored from
//! mzizi-registry. [`audit`] checks a rendered page against the accessibility rules both sites
//! keep, and `css_audit` (feature `audit`) checks the stylesheet itself: no literal value in the
//! page styles, and the Bundu floor on the resolved tokens. Each site runs both in `cargo test`.

pub mod audit;
pub mod components;
#[cfg(feature = "audit")]
pub mod css_audit;
pub mod html;
pub mod ops;

use html::{el, escape, Node};
pub use mzizi_roots::components::docs_shell::{
    self, FooterColumn, ShellLink, SidebarGroup, SidebarItem,
};
use mzizi_roots::components::docs_shell::{Accent, Brand, RenderProps};

/// The stylesheet both sites serve: `styles/page.css` bundled with the tokens and the docs shell's
/// look and minified by Lightning CSS in `build.rs`.
pub const CSS: &str = include_str!(concat!(env!("OUT_DIR"), "/site.css"));
/// Its entity tag: a hash of the bytes, so a changed sheet is a changed tag.
pub const CSS_ETAG: &str = include_str!(concat!(env!("OUT_DIR"), "/site.css.etag"));
pub const CSS_PATH: &str = "/styles/site.css";

/// Where the accessibility statement of both sites is.
pub const ACCESSIBILITY_URL: &str = "https://standards.bundu.org/accessibility/";
/// Where a barrier is reported.
pub const REPORT_URL: &str =
    "https://github.com/bundu-labs/bundu-standards/issues/new?title=Accessibility%3A%20";

/// The Bundu technical sites, in the header of each one (the site itself left out: its brand
/// links home) and in the footer's Ecosystem column.
pub const FAMILY: [(&str, &str); 4] = [
    ("Docs", "https://docs.bundu.org/"),
    ("Standards", "https://standards.bundu.org/"),
    ("Vocabulary", "https://vocab.bundu.org/"),
    ("Living lab", "https://lab.bundu.org/"),
];

/// What a site tells the frame about a page.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct Page {
    /// The path, for `aria-current` and the canonical link.
    pub path: String,
    /// Whether the page has a canonical URL. A page without one (an error page) is `noindex`.
    pub canonical: bool,
    /// The site's origin, no trailing slash (`https://standards.bundu.org`).
    pub origin: String,
    pub title: String,
    pub description: String,
    /// The brand beside the mark.
    pub brand: String,
    /// The sidebar: the site's own pages, in labelled groups. Use [`item`] to build an entry, so
    /// the one for this page is marked current.
    pub sidebar: Vec<SidebarGroup>,
    /// The site's own footer columns, before the shared Ecosystem column.
    pub footer_columns: Vec<FooterColumn>,
    /// "JSON" or "JSON-LD", for the copy control.
    pub json_label: String,
    /// Structured data for the page, as a JSON string with `<` already escaped.
    pub json_ld: Option<String>,
    /// The data the copy control offers as JSON, with its script type.
    pub page_json: Option<(String, String)>,
}

/// `aria-current` for a link on the page at `path`: `page` for the page itself, `location`
/// for a page inside the section the link leads to. Links to other sites have none.
pub fn current(path: &str, href: &str) -> Option<&'static str> {
    if !href.starts_with('/') {
        return None;
    }
    let norm = |s: &str| s.trim_end_matches('/').to_owned();
    let (path, href) = (norm(path), norm(href));
    if href.is_empty() {
        return path.is_empty().then_some("page");
    }
    if path == href {
        Some("page")
    } else if path.starts_with(&format!("{href}/")) {
        Some("location")
    } else {
        None
    }
}

/// A sidebar entry for the page at `path`: current when it is that page.
#[must_use]
pub fn item(path: &str, label: &str, href: &str) -> SidebarItem {
    SidebarItem {
        label: label.to_owned(),
        href: href.to_owned(),
        current: current(path, href) == Some("page"),
        children: Vec::new(),
    }
}

/// A footer or header link. Links to other sites open in the same tab: they are one family.
#[must_use]
pub fn link(label: &str, href: &str) -> ShellLink {
    ShellLink {
        label: label.to_owned(),
        href: href.to_owned(),
        external: false,
        current: false,
    }
}

/// The official Bundu mark (copper), as shipped by www.bundu.org: a light-surface and a
/// dark-surface image, picked by the colour scheme. Never redrawn. `alt=""`: the brand's name is
/// beside it, and the shell hides the mark from the accessibility tree.
fn bundu_mark() -> Vec<Node> {
    vec![
        el(
            "img",
            &[
                ("class", "mark-light"),
                ("src", "/favicon-32x32.png"),
                ("alt", ""),
                ("width", "24"),
                ("height", "24"),
            ],
            vec![],
        ),
        el(
            "img",
            &[
                ("class", "mark-dark"),
                ("src", "/favicon-32x32-dark.png"),
                ("alt", ""),
                ("width", "24"),
                ("height", "24"),
            ],
            vec![],
        ),
    ]
}

fn head(page: &Page, head_html: &str) -> String {
    let e = |s: &str| escape(s);
    let mut h = String::from(
        "<head><meta charset=\"utf-8\"><meta name=\"viewport\" content=\"width=device-width, initial-scale=1\">",
    );
    h.push_str(&format!("<title>{}</title>", e(&page.title)));
    h.push_str(&format!(
        "<meta name=\"description\" content=\"{}\">",
        e(&page.description)
    ));
    if page.canonical {
        h.push_str(&format!(
            "<link rel=\"canonical\" href=\"{}\">",
            e(&format!("{}{}", page.origin, page.path))
        ));
    } else {
        h.push_str("<meta name=\"robots\" content=\"noindex\">");
    }
    // The official Bundu mark (copper): a light-surface and a dark-surface pair.
    h.push_str(concat!(
        "<link rel=\"icon\" type=\"image/png\" sizes=\"32x32\" href=\"/favicon-32x32.png\" media=\"(prefers-color-scheme: light)\">",
        "<link rel=\"icon\" type=\"image/png\" sizes=\"16x16\" href=\"/favicon-16x16.png\" media=\"(prefers-color-scheme: light)\">",
        "<link rel=\"icon\" type=\"image/png\" sizes=\"32x32\" href=\"/favicon-32x32-dark.png\" media=\"(prefers-color-scheme: dark)\">",
        "<link rel=\"icon\" type=\"image/png\" sizes=\"16x16\" href=\"/favicon-16x16-dark.png\" media=\"(prefers-color-scheme: dark)\">",
        "<link rel=\"apple-touch-icon\" sizes=\"180x180\" href=\"/apple-touch-icon.png\">",
        "<meta name=\"theme-color\" content=\"#fbfaf7\" media=\"(prefers-color-scheme: light)\">",
        "<meta name=\"theme-color\" content=\"#141412\" media=\"(prefers-color-scheme: dark)\">",
    ));
    h.push_str(&format!("<link rel=\"stylesheet\" href=\"{CSS_PATH}\">"));
    h.push_str(head_html);
    // The JSON below has every `<` written as < by the caller, so `</script>` cannot occur.
    if let Some(ld) = &page.json_ld {
        h.push_str(&format!(
            "<script type=\"application/ld+json\">{ld}</script>"
        ));
    }
    // The data the copy control offers as JSON; pages without it offer Markdown only.
    if let Some((kind, data)) = &page.page_json {
        h.push_str(&format!(
            "<script type=\"{}\" id=\"page-json\">{data}</script>",
            e(kind)
        ));
    }
    h.push_str("<script src=\"/copy.js\" defer=\"defer\"></script></head>");
    h
}

/// The footer's legal line: the site's own line (`footer_html`), the estate's line, and the
/// keyboard help every page carries (the audit requires it), with the accessibility statement.
fn legal_html(footer_html: &str) -> String {
    format!(
        "{footer_html}{sep}© 2026 Bundu Foundation · Stewarded with Nyuchi Africa. Every page works with a keyboard alone: <kbd>Tab</kbd> moves forward, <kbd>Shift</kbd>+<kbd>Tab</kbd> moves back, <kbd>Enter</kbd> follows a link. Read the <a href=\"{ACCESSIBILITY_URL}\">accessibility statement</a> or <a href=\"{report}\">report a barrier</a>.",
        sep = if footer_html.is_empty() { "" } else { " " },
        report = escape(REPORT_URL),
    )
}

/// Render a page to a whole HTML document: `<!doctype html>`, the head, and Mzizi's docs shell
/// around `main` (the copy control, then `main`'s nodes). `head_html` is more `<head>` elements
/// (a `service-desc` link, say) and `footer_html` the site's own line in the footer, inline HTML;
/// both are the caller's own markup, written as they are.
#[must_use]
pub fn render(page: &Page, head_html: &str, footer_html: &str, main: Vec<Node>) -> String {
    let mut content = vec![components::copy_control::copy_control(&page.json_label)];
    content.extend(main);
    let nav = FAMILY
        .iter()
        .filter(|(_, href)| !href.starts_with(&page.origin))
        .map(|(label, href)| link(label, href))
        .collect();
    let mut footer_columns = page.footer_columns.clone();
    footer_columns.push(FooterColumn {
        title: "Ecosystem".into(),
        links: FAMILY
            .iter()
            .map(|(label, href)| link(label, href))
            .chain([
                link("Bundu Foundation", "https://www.bundu.org/"),
                link("GitHub", "https://github.com/bundu-labs"),
            ])
            .collect(),
    });
    let props = RenderProps {
        brand: Brand {
            name: page.brand.clone(),
            href: "/".into(),
            mark: bundu_mark(),
        },
        accent: Some(Accent::Copper),
        nav,
        actions: Vec::new(),
        sidebar: page.sidebar.clone(),
        content,
        footer_columns,
        tagline: String::new(),
        legal: html::trusted_marker(&legal_html(footer_html)),
        skip_label: "Skip to main content".into(),
        menu_label: "Menu".into(),
    };
    let body = html::finish(&docs_shell::render(&props));
    format!(
        "<!doctype html><html lang=\"en\">{}<body>{body}</body></html>",
        head(page, head_html)
    )
}

/// [`render`] for a site whose page body is HTML it already has (the vocabulary's pages are
/// written as HTML). It goes in as it is, unescaped: the caller owns its safety.
#[must_use]
pub fn render_html(page: &Page, head_html: &str, footer_html: &str, body_html: &str) -> String {
    render(page, head_html, footer_html, vec![html::trusted(body_html)])
}

#[cfg(test)]
mod tests {
    use super::*;

    fn page() -> Page {
        Page {
            path: "/register/".into(),
            canonical: true,
            origin: "https://standards.bundu.org".into(),
            title: "Register — Bundu standards".into(),
            description: "d".into(),
            brand: "Bundu standards".into(),
            sidebar: vec![SidebarGroup {
                label: "Register".into(),
                items: vec![
                    item("/register/", "Adopted", "/register/"),
                    item("/register/", "Proposed", "/register/proposed/"),
                ],
            }],
            footer_columns: vec![],
            json_label: "JSON".into(),
            json_ld: None,
            page_json: None,
        }
    }

    #[test]
    fn the_page_is_framed_in_the_mzizi_docs_shell() {
        let html = render(
            &page(),
            "",
            "",
            vec![el("h1", &[], vec![html::text("Register")])],
        );
        assert!(html.starts_with("<!doctype html><html lang=\"en\"><head>"));
        assert!(html.contains("data-slot=\"docs-shell\" data-accent=\"copper\""));
        assert!(html.contains("data-slot=\"mineral-strip\""));
        assert!(html.contains("<main data-slot=\"docs-main\" id=\"main\" tabindex=\"-1\">"));
        // The site itself is left out of the family links in its header.
        let header =
            &html[html.find("data-slot=\"docs-header\"").unwrap()..html.find("</header>").unwrap()];
        assert!(!header.contains("https://standards.bundu.org/"));
        assert!(header.contains("https://vocab.bundu.org/"));
        // The current page is marked in the sidebar, and only it.
        assert_eq!(html.matches("aria-current=\"page\"").count(), 1);
        assert!(audit::audit(&html).is_empty(), "{:#?}", audit::audit(&html));
    }

    #[test]
    fn current_marks_the_page_and_the_section() {
        assert_eq!(current("/register/", "/register/"), Some("page"));
        assert_eq!(current("/register", "/register/"), Some("page"));
        assert_eq!(current("/register/x/", "/register/"), Some("location"));
        assert_eq!(current("/registers/", "/register/"), None);
        assert_eq!(current("/", "/"), Some("page"));
        assert_eq!(current("/x/", "/"), None);
        assert_eq!(current("/", "https://x.org/"), None);
    }

    #[test]
    fn the_head_escapes_what_a_site_passes() {
        let mut p = page();
        p.title = "A <b> \"title\"".into();
        let html = render(&p, "", "", vec![]);
        assert!(html.contains("<title>A &#60;b&#62; &#34;title&#34;</title>"));
    }
}
