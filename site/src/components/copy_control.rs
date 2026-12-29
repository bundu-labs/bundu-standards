//! `copy_control`: "Copy this page as" Markdown or JSON, driven by `/copy.js`.
//!
//! CONTRACT (for upstreaming):
//! - A `div.copy[data-copy][hidden]`: hidden until the script runs and unhides it, so no reader
//!   meets a button that does nothing.
//! - A labelled `select` (`label for="copy-format"`), a `button type="button"` and a
//!   `span[role=status]` that announces the result.
//! - The formats are Markdown and the page's data (`json_label`: "JSON" or "JSON-LD"); never HTML.
//! - The select and the button are full hit regions (`min-height: var(--target-floor)`).
//! - `data-md-skip` keeps the control itself out of the Markdown it produces.

use mzizi_roots::node::Node;

/// The control as a Mzizi Roots node.
#[must_use]
pub fn copy_control(json_label: &str) -> Node {
    Node::element(
        "div",
        &[
            ("class", "copy"),
            ("data-copy", ""),
            ("data-md-skip", ""),
            ("hidden", "hidden"),
        ],
        vec![
            Node::element(
                "label",
                &[("for", "copy-format")],
                vec![Node::text("Copy this page as")],
            ),
            Node::element(
                "select",
                &[("id", "copy-format")],
                vec![
                    Node::element(
                        "option",
                        &[("value", "markdown")],
                        vec![Node::text("Markdown")],
                    ),
                    Node::element("option", &[("value", "json")], vec![Node::text(json_label)]),
                ],
            ),
            Node::element("button", &[("type", "button")], vec![Node::text("Copy")]),
            Node::element(
                "span",
                &[("class", "copy-status"), ("role", "status")],
                vec![],
            ),
        ],
    )
}
