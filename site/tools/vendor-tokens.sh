#!/usr/bin/env bash
# Vendors the Mzizi token layer and the docs shell's look into site/tokens/, never by hand.
#
#   site/tools/vendor-tokens.sh            fetch the pinned file and write it
#   site/tools/vendor-tokens.sh --check    fail if the committed file differs from the pinned one
#   site/tools/vendor-tokens.sh --update   re-pin to the head of mzizi-dev/mzizi-registry main, then write
#
# The sources are styles/pattern/tokens.css of mzizi-dev/mzizi-registry, generated there from the
# palette and the floor (`pnpm pattern:generate`), and styles/pattern/docs-shell.css, the look of
# the Roots docs shell the pages are framed in. Both come from the same commit as the crate. The commit is pinned in site/tokens/PIN so a
# build never changes under us; CI runs --check. A value this site needs that the file lacks is
# proposed upstream, not typed into page CSS.
set -euo pipefail
cd "$(dirname "$0")/.."
REPO=mzizi-dev/mzizi-registry
# "<path in mzizi-registry> <path here>", one per line.
FILES="styles/pattern/tokens.css tokens/tokens.css
styles/pattern/docs-shell.css tokens/docs-shell.css"

if [ "${1:-}" = "--update" ]; then
  sha=$(git ls-remote "https://github.com/$REPO.git" refs/heads/main | cut -f1)
  [ -n "$sha" ] || { echo "cannot read the head of $REPO main" >&2; exit 1; }
  echo "$sha" > tokens/PIN
fi
sha=$(tr -d '[:space:]' < tokens/PIN)
echo "$sha" | grep -Eq '^[0-9a-f]{40}$' || { echo "tokens/PIN is not a 40-hex commit" >&2; exit 1; }
tmp=$(mktemp)
trap 'rm -f "$tmp"' EXIT
status=0
while read -r src out; do
  curl -fsSL --retry 3 "https://raw.githubusercontent.com/$REPO/$sha/$src" -o "$tmp"
  if [ "${1:-}" = "--check" ]; then
    if cmp -s "$tmp" "$out"; then
      echo "site/$out matches $REPO@${sha:0:12}"
    else
      echo "site/$out has drifted from $REPO@${sha:0:12}: run site/tools/vendor-tokens.sh" >&2
      status=1
    fi
  else
    cp "$tmp" "$out"
    echo "wrote site/$out from $REPO@${sha:0:12}"
  fi
done <<< "$FILES"
exit "$status"
