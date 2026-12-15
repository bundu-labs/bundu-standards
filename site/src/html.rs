//! Small helpers for building pages as Mzizi Roots element trees.
//!
//! [`el`] and [`text`] are shorthands for [`Node::element`] and [`Node::text`]: every text node and
//! attribute value is escaped when the tree is rendered, so nothing a page builds this way can
//! write markup.
//!
//! [`trusted`] is the one way to put ready-made HTML into a tree: the README of one of our own
//! standards (rendered by `pulldown-cmark` at build time), the vocabulary's pages (written as HTML
//! in this repository), the Mzizi badge (rendered by `mzizi-roots`) and the footer's keyboard help.
//! Roots has no raw node on purpose, so the HTML travels as a marker text node (the private-use
//! character U+E000 around the bytes in hex, none of which escaping touches) and [`finish`] swaps
//! each marker for its HTML after rendering. Only HTML this repository wrote or built goes
//! through it: never a reader's input.

pub use mzizi_roots::node::{escape, render_to_string, Node};

const MARK: char = '\u{E000}';

/// An element: a tag, its attributes and its children.
#[must_use]
pub fn el(tag: &'static str, attrs: &[(&str, &str)], children: Vec<Node>) -> Node {
    Node::element(tag, attrs, children)
}

/// A text node.
#[must_use]
pub fn text(value: impl Into<String>) -> Node {
    Node::text(value)
}

/// The marker string for `html`, for a place that takes text (the shell's legal line).
#[must_use]
pub fn trusted_marker(html: &str) -> String {
    let mut out = String::with_capacity(html.len() * 2 + 6);
    out.push(MARK);
    for b in html.bytes() {
        out.push_str(&format!("{b:02x}"));
    }
    out.push(MARK);
    out
}

/// HTML this repository wrote or built, carried through a tree unescaped (see the module docs).
#[must_use]
pub fn trusted(html: &str) -> Node {
    Node::text(trusted_marker(html))
}

/// Replace every [`trusted`] marker in rendered markup with its HTML.
#[must_use]
pub fn finish(rendered: &str) -> String {
    let mut out = String::with_capacity(rendered.len());
    let mut rest = rendered;
    while let Some(start) = rest.find(MARK) {
        out.push_str(&rest[..start]);
        let after = &rest[start + MARK.len_utf8()..];
        let Some(end) = after.find(MARK) else {
            out.push_str(&rest[start..]);
            return out;
        };
        let hex = &after[..end];
        let bytes: Option<Vec<u8>> = (0..hex.len())
            .step_by(2)
            .map(|i| {
                hex.get(i..i + 2)
                    .and_then(|h| u8::from_str_radix(h, 16).ok())
            })
            .collect();
        match bytes.and_then(|b| String::from_utf8(b).ok()) {
            Some(html) => out.push_str(&html),
            None => out.push_str(&rest[start..start + MARK.len_utf8() * 2 + end]),
        }
        rest = &after[end + MARK.len_utf8()..];
    }
    out.push_str(rest);
    out
}

/// Render nodes and swap in their trusted HTML.
#[must_use]
pub fn render(nodes: &[Node]) -> String {
    finish(&render_to_string(nodes))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_is_escaped_and_trusted_html_is_not() {
        let html = render(&[el(
            "p",
            &[("title", "a \"b\"")],
            vec![text("<x>"), trusted("<kbd>Tab</kbd> & é")],
        )]);
        assert_eq!(
            html,
            "<p title=\"a &#34;b&#34;\">&#60;x&#62;<kbd>Tab</kbd> & é</p>"
        );
    }

    #[test]
    fn a_lone_marker_is_left_as_it_is() {
        assert_eq!(finish("a\u{E000}zz"), "a\u{E000}zz");
    }
}
