#!/usr/bin/env python3
"""Lint a repository's dependency manifests against the Bundu post-quantum standard.

    python3 pq_lint.py PATH [--allow RULE ...]

Scans every Cargo.toml and package.json under PATH (skipping target/, node_modules/, .git/).
Exits 1 when a FAIL finding is present, 0 otherwise. WARN findings never fail the run.

Rules (see README.md, "Enforcement"):
  ring-provider    FAIL  a TLS crate selects the `ring` provider, which has no ML-KEM hybrid
  reqwest-ring     FAIL  reqwest <= 0.12 with `rustls-tls` (ring); use reqwest 0.13 `rustls`
  pre-standard-pq  FAIL  pqcrypto-kyber / pqcrypto-dilithium (pre-FIPS 203/204 names and wire formats)
  wildcard-pq      WARN  ml-kem / ml-dsa / slh-dsa pinned with `*`
  sqlx-ring        WARN  sqlx `runtime-*-rustls` / `tls-rustls` / `tls-rustls-ring` (ring in sqlx 0.8)
  node-floor       WARN  package.json engines.node allows a Node older than 24 (OpenSSL older than 3.5)

`--allow RULE` waives a rule for the whole run; record the reason in the pull request.
"""

from __future__ import annotations

import argparse
import json
import re
import sys
import tomllib
from pathlib import Path

SKIP = {"target", "node_modules", ".git", ".venv", "vendor"}
TLS_CRATES = {"rustls", "tokio-rustls", "rcgen", "instant-acme", "hyper-rustls", "tokio-postgres-rustls"}
PRE_STANDARD = {"pqcrypto-kyber", "pqcrypto-dilithium"}
WILDCARD_PQ = {"ml-kem", "ml-dsa", "slh-dsa"}


def _deps(doc: dict):
    """Yield (name, spec) for every dependency table in a Cargo manifest."""
    tables = ["dependencies", "dev-dependencies", "build-dependencies"]
    containers = [doc, doc.get("workspace", {})]
    for target in doc.get("target", {}).values():
        containers.append(target)
    for c in containers:
        for t in tables:
            yield from (c.get(t) or {}).items()


def _features(spec) -> list[str]:
    return list(spec.get("features", [])) if isinstance(spec, dict) else []


def _version(spec) -> str:
    if isinstance(spec, str):
        return spec
    return str(spec.get("version", "")) if isinstance(spec, dict) else ""


def _minor_le(version: str, major: int, minor: int) -> bool:
    m = re.search(r"(\d+)\.(\d+)", version)
    return bool(m) and (int(m.group(1)), int(m.group(2))) <= (major, minor)


def lint_cargo(path: Path) -> list[tuple[str, str, str]]:
    out = []
    doc = tomllib.loads(path.read_text())
    for name, spec in _deps(doc):
        feats = _features(spec)
        if name in TLS_CRATES and "ring" in feats:
            out.append(("FAIL", "ring-provider", f"{name} selects the ring provider"))
        if name == "rcgen" and "ring" in feats:
            pass  # reported above
        if name == "tokio-rustls" and "ring" in feats:
            pass
        if name == "reqwest" and "rustls-tls" in feats and _minor_le(_version(spec), 0, 12):
            out.append(("FAIL", "reqwest-ring", "reqwest <= 0.12 `rustls-tls` uses ring; move to reqwest 0.13 `rustls`"))
        if name == "sqlx" and any(f.startswith("runtime-") and f.endswith("rustls") or f in {"tls-rustls", "tls-rustls-ring"} for f in feats):
            out.append(("WARN", "sqlx-ring", "sqlx selects a ring-based rustls feature; use `tls-rustls-aws-lc-rs`"))
        if name in PRE_STANDARD:
            out.append(("FAIL", "pre-standard-pq", f"{name} is pre-standard; use ml-kem / ml-dsa (FIPS 203 / 204)"))
        if name in WILDCARD_PQ and _version(spec).strip() == "*":
            out.append(("WARN", "wildcard-pq", f"{name} is pinned with `*`"))
    return out


def lint_package(path: Path) -> list[tuple[str, str, str]]:
    doc = json.loads(path.read_text())
    node = (doc.get("engines") or {}).get("node")
    if not node:
        return []
    floors = [int(m) for m in re.findall(r"(?:>=|>|\^|~)?\s*(\d+)", node)]
    if floors and min(floors) < 24:
        return [("WARN", "node-floor", f'engines.node "{node}" allows Node older than 24 (OpenSSL older than 3.5, no ML-KEM)')]
    return []


def scan(root: Path, allow: set[str]) -> list[tuple[str, str, str, str]]:
    findings = []
    for p in sorted(root.rglob("*")):
        if any(part in SKIP for part in p.relative_to(root).parts):
            continue
        try:
            if p.name == "Cargo.toml":
                found = lint_cargo(p)
            elif p.name == "package.json":
                found = lint_package(p)
            else:
                continue
        except (ValueError, OSError) as e:  # unreadable manifest: say so, do not hide it
            found = [("WARN", "unreadable", str(e))]
        for level, rule, msg in found:
            if rule not in allow:
                findings.append((level, rule, str(p.relative_to(root)), msg))
    return findings


def main(argv: list[str] | None = None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("path", type=Path)
    ap.add_argument("--allow", action="append", default=[], metavar="RULE")
    args = ap.parse_args(argv)
    findings = scan(args.path, set(args.allow))
    for level, rule, where, msg in findings:
        print(f"{level} {rule} {where}: {msg}")
    fails = sum(1 for f in findings if f[0] == "FAIL")
    print(f"pq-lint: {fails} fail, {len(findings) - fails} warn")
    return 1 if fails else 0


if __name__ == "__main__":
    sys.exit(main())
