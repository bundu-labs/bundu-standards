# bundu-site

The page frame, stylesheet and accessibility audit that standards.bundu.org and
vocab.bundu.org share, so the two sites look and behave the same, and the same as the other
Bundu technical sites (Bundu docs, the living lab). No Tailwind, no JavaScript runtime and no UI
framework: Mzizi Roots element trees rendered on the server, framed in Mzizi's docs shell
(`mzizi_roots::components::docs_shell`: skip link, the vertical mineral strip, header, sidebar,
footer), one `styles/site.css` served by both at `/styles/site.css`.

- `render` / `render_html`: the head, then the docs shell around `main` (the copy control first),
  with the Bundu mark, the copper accent, the family links in the header, the site's sidebar and
  footer columns, the shared Ecosystem column, and the footer's keyboard help.
- `html`: `el` and `text` to build Roots trees, and `trusted` for HTML this repository wrote or
  built (a standard's README, the vocabulary's pages), carried through the tree unescaped.

- `audit::audit(html)`: the rules both sites keep on every rendered page (`lang`, skip link
  first, one `main`, one banner, one footer, labelled navigation, one `h1` and no skipped
  heading level inside `main` (the shell's sidebar and footer are navigation landmarks with their own group headings), names for links, buttons and fields, `alt` on images, unique ids and
  resolvable references, header cells with `scope`, keyboard help in the footer of every page
  (Tab, Shift+Tab, Enter, a link to the accessibility statement, no `accesskey`), no zoom lock, no inline style, handler or
  script, because the CSP allows none).
- `css_audit` (feature `audit`, for tests): parses the stylesheet with `lightningcss`. It lints
  `styles/page.css` as written (a literal colour, length, time or bare number fails; page CSS
  declares no token), and holds the bundle's resolved tokens, in both themes and both pointer
  tiers, to the Bundu floor: APCA Lc 75 for text (30 for a control's edge and the focus ring) and
  WCAG 7:1 / 3:1, the hit region (45px touch from `mzizi-tokens`, 24px fine pointer), 9px between
  controls, 17px page edge, 17/15px body, 14px captions, 1.5 leading, a visible `:focus-visible`
  ring, forced colours, reduced motion, wrapping, `.sr-only`.

`mzizi-roots` is pinned to the commit of mzizi-dev/mzizi-registry PR 803 (the docs shell) until it
is released; the vendored `tokens/docs-shell.css` and `tokens/tokens.css` come from the same
commit (`tokens/PIN`).

## Styles: tokens only

Every value in `styles/page.css` is `var(--token)`. The token layer is `tokens/tokens.css`, the
Mzizi tokens (`styles/pattern/tokens.css` of mzizi-dev/mzizi-registry), and the frame's look is
`tokens/docs-shell.css` (`styles/pattern/docs-shell.css` there), both vendored by
`tools/vendor-tokens.sh` at the commit pinned in `tokens/PIN`; CI runs `--check` and fails on
drift, and `--update` re-pins to the head of main. A value Mzizi has no token for is proposed upstream (the nine chrome tokens
were, and are in the pinned file), never typed into page CSS.

`build.rs` bundles page CSS and the token file with Lightning CSS (`lightningcss`
`=1.0.0-alpha.72`, `default-features = false`: the crate, version, features and browser targets of mzizi-registry's
`mzizi-css`: Chrome and Edge 111, Firefox 113, Safari 16.2), drops every custom property no rule
uses, and minifies. Rust only, no JavaScript. The sites serve the result at `/styles/site.css`
with an `ETag` (a hash of the bytes).

Each site runs both audits over every page it renders in `cargo test`.

## To go upstream (mzizi-registry)

| Module                       | What it is                                                                |
| ---------------------------- | ------------------------------------------------------------------------- |
| `components/copy_control.rs` | `copy_control`: "Copy this page as" Markdown or JSON, hidden until script |
| `css_audit.rs` `apca`        | APCA-W3 0.1.9, for `mzizi-tokens`                                         |

The skip link, the header and the page frame that used to be here are now Mzizi's docs shell.
The status badge is `mzizi-roots`' `Badge`; no other primitive is used.
