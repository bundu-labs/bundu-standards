"""Flag custom formats in a change to a data model or an API, before it is merged.

    python3 register/tools/custom_formats.py --root REPO --base REV \\
        --model 'schemas/model/*.yaml' --openapi 'src/namespaces/*/openapi.json'

    --base REV   compare with this commit: what was already there is never a finding
    --before DIR the same, with the earlier version of the files in DIR (for a contract that is generated)
    --all        no comparison: list everything that is ours today
    --block      exit 1 when there is a finding (the default only reports)
    --summary F  also write the report, as Markdown, to F
    --annotate   also print one GitHub Actions annotation, so the pull request shows it
    --json F     also write the findings, as JSON, to F

The rule it holds (AGENTS.md): if a published standard covers something, we use it;
if none does, we say so. So every new field either names the standard it follows or
gives the reason it has none, and a claim to follow a standard is held to the
register and to the standard's own list of names. A change says it like this.

In a LinkML model:

    slot_uri: schema:startDate            # or exact_mappings / close_mappings
    annotations: {additional_type: "https://vocab.bundu.org/Community"}  # on a class: Bundu's
                                          # word beside the schema.org one, where that has none
    annotations: {standard: iso_4217}     # a code list or a form, by register id
    annotations: {no_standard: "..."}     # why there is none; on a class it covers its fields

In an OpenAPI 3.1 schema, with keywords that already exist:

    "x-jsonld-type", "x-jsonld-context"   # what a record and its fields are, as JSON-LD
                                          # (IETF draft-polli-restapi-ld-keywords); null: no standard
    "externalDocs": {"url": "..."}        # OpenAPI's own: the standard's address in the register
    "$comment": "no standard: ..."        # JSON Schema's own: why there is none

An API field that carries a standard's own name (`startDate`) needs none of these.

What it finds:

    custom    ours, and nothing says why
    renamed   follows a standard's term, under a name of our own
    values    a closed list of the standard's, with values of our own
    unknown   claims a name that the standard does not have, or has replaced
    unlisted  names a standard that is not in the register

It reads files and Git, and nothing else: no network, no database. It cannot tell
whether a reason is a good one, so it prints every reason for a person to read.
"""

from __future__ import annotations

import argparse
import fnmatch
import json
import re
import subprocess
import sys
from collections import Counter
from dataclasses import asdict, dataclass, field
from pathlib import Path

import yaml

REGISTER = Path(__file__).resolve().parents[1]
MAPPINGS = ("exact_mappings", "close_mappings")
MIN_REASON = 15  # characters: "internal" alone explains nothing
NO_STANDARD = re.compile(r"^\s*no standard:\s*(.*)$", re.IGNORECASE | re.DOTALL)
# Names every API needs and no record is defined by: ids, links to another record, paging.
PLUMBING = {
    "id", "_id", "ids", "items", "count", "total", "limit", "offset", "page", "cursor", "next", "previous", "nextCursor", "next_cursor",
    "nextOffset", "next_offset", "after", "before", "dryRun", "dry_run", "hasMore", "has_more", "createdAt", "updatedAt", "created_at", "updated_at", "_schemaVersion", "schemaVersion", "@context", "@type", "@id", "@graph",
}  # fmt: skip
LINK = re.compile(r"(?:[a-z0-9](?:Id|Ids)|_ids?)$")
STATUS = re.compile(r"(?:^|_|[a-z])(?:[sS]tatus|[sS]tate)$")


# --- the register and its vocabularies ----------------------------------------


@dataclass
class Terms:
    known: set[str]
    superseded: set[str]
    values: dict[str, set[str]]


def read_terms(text: str) -> Terms:
    t = Terms(set(), set(), {})
    for line in text.splitlines():
        if not line.strip() or line.startswith("#"):
            continue
        name, _, values = line.partition(" = ")
        if name.startswith("-"):
            name = name[1:]
            t.superseded.add(name)
        t.known.add(name)
        if values:
            t.values[name] = set(values.split())
    return t


TERM_ID = re.compile(r'^\s+id: "([^"]+)",$', re.MULTILINE)


def published(source: str) -> Terms:
    """The names our own vocabulary answers, read from the code that serves them (vocab.bundu.org)."""
    names = set(TERM_ID.findall(source))
    if not names:
        raise ValueError("no term found in the vocabulary's source: has its layout changed?")
    return Terms(names, set(), {})


class Register:
    """What is adopted, what is proposed, and which standard an address belongs to."""

    def __init__(self, root: Path = REGISTER):
        self.standards = {e["id"]: e for e in yaml.safe_load((root / "register.yaml").read_text())["standards"]}
        self.vocabularies = yaml.safe_load((root / "vocabularies.yaml").read_text())["vocabularies"]
        for v in self.vocabularies:
            if v.get("source"):
                v["terms"] = published((root.parent / v["source"]).read_text())
            else:
                v["terms"] = read_terms((root / "terms" / v["terms"]).read_text()) if v.get("terms") else None
        self.pages = {}
        for sid, e in self.standards.items():
            for key in ("url", "docs"):
                if e.get(key):
                    self.pages[e[key].rstrip("/")] = sid
        self.names = set().union(*(v["terms"].known - v["terms"].superseded for v in self.vocabularies if v.get("names")))
        self.names |= {n for v in self.vocabularies for n in v.get("fields") or []}

    def of(self, iri: str) -> tuple[dict, str] | None:
        for v in self.vocabularies:
            for ns in v["namespaces"]:
                if iri.startswith(ns):
                    return v, iri[len(ns) :]
        return None

    def problem(self, sid: str) -> str | None:
        return None if sid in self.standards else sid


# --- findings -------------------------------------------------------------------


@dataclass(frozen=True)
class Finding:
    kind: str  # custom | renamed | values | unknown | unlisted
    file: str
    record: str
    name: str
    detail: str = ""

    def key(self) -> tuple:
        return (self.kind, self.record, self.name, self.detail)


@dataclass
class Scan:
    """Everything one version of the files says."""

    findings: list[Finding] = field(default_factory=list)
    reasons: dict[tuple[str, str], str] = field(default_factory=dict)  # (record, field) -> why there is no standard
    claims: dict[str, str] = field(default_factory=dict)  # record -> the standard it names, not checked name by name
    records: dict[str, Counter] = field(default_factory=dict)  # record -> how many fields follow, are ours, have a reason
    shapes: dict[str, str] = field(default_factory=dict)  # record -> its definition, to see that it was touched
    known: set[str] = field(default_factory=set)  # model fields defined anywhere in this version

    def add(self, *args) -> None:
        self.findings.append(Finding(*args))

    def tally(self, record: str, what: str) -> None:
        self.records.setdefault(record, Counter())[what] += 1


def check_term(scan: Scan, reg: Register, iri: str, where: tuple[str, str, str]) -> tuple[bool, Terms | None, str]:
    """Is this the address of a real term? (it names a vocabulary, that vocabulary's terms, the term)"""
    hit = reg.of(iri)
    if hit is None:
        return False, None, ""
    v, term = hit
    if v["standard"] not in reg.standards:
        scan.add("unlisted", *where, v["standard"])
    if v["terms"] is not None:
        if term not in v["terms"].known:
            scan.add("unknown", *where, f"{v['standard']} has no {term}")
        elif term in v["terms"].superseded:
            scan.add("unknown", *where, f"{v['standard']} has replaced {term}")
    return True, v["terms"], term


def good_reason(text) -> str | None:
    text = " ".join(str(text or "").split())
    return text if len(text) >= MIN_REASON else None


# --- the model (LinkML) -----------------------------------------------------------


def scan_model(files: dict[str, str], reg: Register) -> Scan:
    scan = Scan()
    prefixes, classes, slots, enums, types, home = {}, {}, {}, {}, {}, {}
    local: dict[tuple[str, str], dict] = {}  # a module's own slot wins over another module's of the same name
    for path, text in files.items():
        doc = yaml.safe_load(text) or {}
        prefixes.update({k: v if isinstance(v, str) else v.get("prefix_reference", "") for k, v in (doc.get("prefixes") or {}).items()})
        for part, into in (("classes", classes), ("slots", slots), ("enums", enums), ("types", types)):
            for name, body in (doc.get(part) or {}).items():
                into.setdefault(name, body or {})
                home.setdefault((part, name), path)
                if part == "slots":
                    local[(path, name)] = body or {}
    own = {str(prefixes.get("nyuchi", ""))} - {""}
    scan.known = set(slots)

    def expand(curie) -> str:
        prefix, _, local = str(curie or "").partition(":")
        return prefixes[prefix] + local if prefix in prefixes else str(curie or "")

    def chain(name: str) -> list[str]:
        out = []
        while name and name in classes and name not in out:
            out.append(name)
            name = classes[name].get("is_a")
        return out

    def annotations(body: dict) -> dict:
        raw = body.get("annotations") or {}
        return {k: v.get("value") if isinstance(v, dict) else v for k, v in raw.items()}

    def named(where: tuple, sid) -> bool:
        problem = reg.problem(str(sid))
        if problem:
            scan.add("unlisted", *where, problem)
        return True

    for cname, body in classes.items():
        if body.get("abstract") or body.get("mixin"):
            continue
        line, file = chain(cname), home[("classes", cname)]
        cann: dict = {}
        for c in reversed(line):
            cann.update(annotations(classes[c]))
        why = good_reason(cann.get("no_standard"))
        where = (file, cname, "")
        iri = expand(body.get("class_uri"))
        says = bool(iri) and not any(iri.startswith(o) for o in own) and check_term(scan, reg, iri, where)[0]
        says = says or any(reg.of(expand(m)) for k in MAPPINGS for m in body.get(k) or [])
        if cann.get("additional_type"):
            says = check_term(scan, reg, expand(cann["additional_type"]), where)[0] or says
        if cann.get("standard"):
            says = named(where, cann["standard"])
        if why:
            scan.reasons[(cname, "")] = why
        elif not says:
            scan.add("custom", *where, "the record itself names no standard")
        names, shape = [], [body]
        for c in reversed(line):
            for s in list(classes[c].get("slots") or []) + list(classes[c].get("attributes") or {}):
                if s not in names:
                    names.append(s)
        for s in names:
            uses = [local.get((file, s)) or slots.get(s) or {}] + [(classes[c].get("attributes") or {}).get(s) or {} for c in reversed(line)]
            uses += [(classes[c].get("slot_usage") or {}).get(s) or {} for c in reversed(line)]
            shape.append(uses)
            merged, sann, maps = {}, {}, []
            for u in uses:
                merged.update({k: v for k, v in u.items() if v is not None})
                sann.update(annotations(u))
                maps += [m for k in MAPPINGS for m in u.get(k) or []]
            rng = merged.get("range")
            where = (file, cname, s)
            stored = str(sann.get("mongo_name") or s)
            uri = expand(merged.get("slot_uri"))
            t = types.get(rng) or {}
            sid = sann.get("standard") or annotations(t).get("standard") or annotations(enums.get(rng) or {}).get("standard")
            reason = good_reason(sann.get("no_standard"))
            if uri and not any(uri.startswith(o) for o in own):
                ok, terms, term = check_term(scan, reg, uri, where)
                if ok:
                    debt = good_reason(sann.get("naming_debt"))
                    if debt and terms is not None and not _same_name(stored, term):
                        scan.reasons[(cname, s)] = debt
                    elif not sid and not reason and terms is not None and not LINK.search(stored) and not _same_name(stored, term):
                        scan.add("renamed", *where, f"stored as {stored}; the standard's name is {term}")
                    allowed = terms.values.get(term) if terms else None
                    if allowed and rng in enums and not reason:
                        extra = _own_values(enums[rng], allowed)
                        if extra:
                            scan.add("values", *where, f"{term} does not have: {', '.join(extra)}")
                    scan.tally(cname, "standard")
                    continue
            if sid:
                named(where, sid)
                scan.tally(cname, "standard")
            elif any(reg.of(expand(m)) for m in maps):
                scan.tally(cname, "standard")
            elif reason or why:
                if reason:
                    scan.reasons[(cname, s)] = reason
                scan.tally(cname, "explained")
            elif stored in PLUMBING or LINK.search(stored) or (rng in classes and not annotations(classes[rng]).get("embedded")):
                scan.tally(cname, "link")  # an id, or the id of another record: not a format
            else:
                scan.tally(cname, "ours")
                scan.add("custom", *where, "")
        scan.shapes[cname] = json.dumps(shape, sort_keys=True, default=str)
    return scan


def _same_name(stored: str, term: str) -> bool:
    """`organizerId` holds the id of an `organizer`; `_id` and `id` are an identifier; the rest is the term itself."""
    s, t = stored.lstrip("_").lower(), term.lower()
    return s.startswith(t) or t in ("identifier", "additionaltype") or s.rstrip("s") == t.rstrip("s")


def _own_values(enum: dict, allowed: set[str]) -> list[str]:
    out = []
    for value, body in (enum.get("permissible_values") or {}).items():
        names = {str(value).rsplit("/", 1)[-1], str((body or {}).get("meaning") or "").rsplit(":", 1)[-1].rsplit("/", 1)[-1]}
        if not names & allowed:
            out.append(str(value))
    return out


# --- APIs (OpenAPI 3.1, which is JSON Schema) ---------------------------------------


def scan_openapi(files: dict[str, str], reg: Register) -> Scan:
    scan = Scan()
    for path, text in files.items():
        doc = json.loads(text)
        for name, schema in ((doc.get("components") or {}).get("schemas") or {}).items():
            _walk(scan, reg, path, name, schema, {}, False)
        for route, item in (doc.get("paths") or {}).items():
            for method, op in item.items():
                if not isinstance(op, dict):
                    continue
                for part, body in [("request", op.get("requestBody") or {})] + [(str(c), r) for c, r in (op.get("responses") or {}).items()]:
                    for media in (body.get("content") or {}).values():
                        _walk(scan, reg, path, f"{method.upper()} {route} {part}", media.get("schema") or {}, {}, False)
    return scan


def _context(raw, inherited: dict) -> dict:
    """The part of a JSON-LD context that says what each name is: {name: IRI or None}."""
    out = dict(inherited)
    for part in raw if isinstance(raw, list) else [raw]:
        if isinstance(part, dict):
            out.update({k: v.get("@id") if isinstance(v, dict) else v for k, v in part.items()})
    return out


def _resolve(name: str, ctx: dict) -> tuple[bool, str | None]:
    """(the context speaks of this name, its IRI)"""
    prefix, _, local = name.partition(":")
    if local and isinstance(ctx.get(prefix), str) and not local.startswith("//"):
        return True, ctx[prefix] + local
    if name not in ctx:
        return (True, ctx["@vocab"] + name) if ctx.get("@vocab") and ":" not in name else (False, None)
    iri = ctx[name]
    if iri is None:
        return True, None
    prefix, _, local = str(iri).partition(":")
    if isinstance(ctx.get(prefix), str) and not local.startswith("//"):
        return True, ctx[prefix] + local
    if ":" not in str(iri) and not str(iri).startswith("@"):
        return True, str(ctx.get("@vocab") or "") + str(iri)
    return True, str(iri)


def _holds_records(schema: dict) -> bool:
    """`events: [...]`: a field that only holds other records. They are read on their own, so its name says nothing."""
    inner = schema.get("items") if isinstance(schema.get("items"), dict) else schema
    options = [inner] + [o for k in ("anyOf", "oneOf", "allOf") for o in inner.get(k) or [] if isinstance(o, dict)]
    return any("$ref" in o or isinstance(o.get("properties"), dict) for o in options)


def _walk(scan: Scan, reg: Register, file: str, record: str, schema, ctx: dict, explained: bool) -> None:
    if not isinstance(schema, dict):
        return
    if "x-jsonld-context" in schema:
        ctx = _context(schema["x-jsonld-context"], ctx)
    where = (file, record, "")
    if schema.get("x-jsonld-type"):
        kind = str(schema["x-jsonld-type"])
        spoken, iri = _resolve(kind, ctx)
        if not check_term(scan, reg, iri if spoken and iri else kind, where)[0]:
            scan.add("unlisted", *where, kind)
    m = NO_STANDARD.match(str(schema.get("$comment") or ""))
    if m and good_reason(m.group(1)):
        scan.reasons[(record, "")] = good_reason(m.group(1))
        explained = True
    page = str((schema.get("externalDocs") or {}).get("url") or "").rstrip("/")
    if page:
        if page in reg.pages:
            scan.claims[record] = reg.pages[page]
            explained = True
        elif "x-jsonld-type" not in schema:
            scan.add("unlisted", *where, page)
    props = schema.get("properties")
    if isinstance(props, dict):
        for name, sub in props.items():
            sub = sub if isinstance(sub, dict) else {}
            at = (file, record, name)
            spoken, iri = _resolve(name, ctx)
            fm = NO_STANDARD.match(str(sub.get("$comment") or ""))
            freason = good_reason(fm.group(1)) if fm else None
            fpage = str((sub.get("externalDocs") or {}).get("url") or "").rstrip("/")
            if freason:
                scan.reasons[(record, name)] = freason
                scan.tally(record, "explained")
            elif spoken and iri and not iri.startswith("@") and check_term(scan, reg, iri, at)[0]:
                scan.tally(record, "standard")
            elif spoken and iri and iri.startswith("@") or fpage in reg.pages or explained:
                scan.tally(record, "standard" if not explained else "explained")
            elif name in PLUMBING or name.isdigit() or LINK.search(name) or _holds_records(sub):
                scan.tally(record, "link")
            elif name in reg.names:
                scan.tally(record, "standard")
            else:
                scan.tally(record, "ours")
                scan.add("custom", *at, "said to have no standard, without the reason" if spoken and iri is None else "")
            allowed = next((v["terms"].values[name] for v in reg.vocabularies if v["terms"] and name in v["terms"].values), None)
            # A `status` with words of our own is a format of our own, whoever else has a field called that.
            if allowed is None and STATUS.search(name):
                allowed = reg.names
            if allowed and isinstance(sub.get("enum"), list) and not freason and not explained:
                extra = [str(v) for v in sub["enum"] if v is not None and str(v).rsplit("/", 1)[-1] not in allowed]
                if extra:
                    scan.add("values", *at, f"{'no standard has' if allowed is reg.names else name + ' does not have'}: {', '.join(extra)}")
            _walk(scan, reg, file, f"{record}.{name}", {k: v for k, v in sub.items() if k != "$comment"}, ctx, explained)
        scan.shapes[record] = json.dumps(props, sort_keys=True)
    for key in ("items", "additionalProperties"):
        _walk(scan, reg, file, record, schema.get(key), ctx, explained)
    for key in ("anyOf", "oneOf", "allOf"):
        for sub in schema.get(key) or []:
            _walk(scan, reg, file, record, sub, ctx, explained)


# --- reading the files, now and before -----------------------------------------------


def _git(root: Path, *args: str, feed: str | None = None) -> bytes:
    return subprocess.run(["git", "-C", str(root), *args], check=True, capture_output=True, input=feed and feed.encode()).stdout


def files_now(root: Path, patterns: list[str]) -> dict[str, str]:
    return {str(p.relative_to(root)): p.read_text() for pat in patterns for p in sorted(root.glob(pat))}


def files_at(root: Path, rev: str, patterns: list[str]) -> dict[str, str]:
    paths = _git(root, "ls-tree", "-r", "--name-only", "-z", rev).decode().split("\0")
    # fnmatch lets `*` cross a `/`; a glob does not, so the depth must match too.
    wanted = [p for p in paths if any(fnmatch.fnmatch(p, pat) and p.count("/") == pat.count("/") for pat in patterns)]
    if not wanted:
        return {}
    out, raw = {}, _git(root, "cat-file", "--batch", feed="".join(f"{rev}:{p}\n" for p in wanted))
    for p in wanted:  # each is "<sha> blob <size>\n<content>\n"
        head, _, raw = raw.partition(b"\n")
        size = int(head.split()[-1])
        out[p], raw = raw[:size].decode(), raw[size + 1 :]
    return out


# --- comparing and reporting ----------------------------------------------------------


@dataclass
class Report:
    new: list[Finding]  # this change brings it
    reused: list[Finding]  # a new record that takes a field of ours from before
    touched: dict[str, int]  # records this change edits that already had gaps: how many
    reasons: dict[str, str]  # new "there is no standard" reasons, for a person to read
    claims: dict[str, str]  # new claims to follow a whole standard
    before: int  # findings that were there already
    records: int


def compare(head: Scan, base: Scan | None) -> Report:
    if base is None:
        return Report(_once(head.findings, head.known), [], {}, _flat(head.reasons), dict(head.claims), 0, len(head.records))
    old = {f.key() for f in base.findings}
    fresh = [f for f in head.findings if f.key() not in old]
    # A field defined once and used by many records is ours from before when a new record takes it.
    reused = [f for f in fresh if f.name in base.known and f.name and f.kind == "custom"]
    new = _once([f for f in fresh if f not in reused], head.known)
    touched = Counter(f.record for f in head.findings if f.key() in old and base.shapes.get(f.record) != head.shapes.get(f.record))
    reasons = {k: v for k, v in head.reasons.items() if base.reasons.get(k) != v}
    claims = {k: v for k, v in head.claims.items() if base.claims.get(k) != v}
    return Report(new, reused, dict(touched), _flat(reasons), claims, len(head.findings) - len(fresh), len(head.records))


def _once(findings: list[Finding], slots: set[str]) -> list[Finding]:
    """A field that many records inherit, and a standard that many fields name, are one thing to settle."""
    out, seen = [], set()
    for f in findings:
        if f.kind == "unlisted":
            key = (f.kind, f.detail)
        elif f.name in slots:
            key = (f.kind, f.file, f.name, f.detail)
        else:
            key = f.key()
        if key not in seen:
            seen.add(key)
            out.append(f)
    return out


def _flat(reasons: dict[tuple[str, str], str]) -> dict[str, str]:
    return {f"{r}.{n}" if n else r: why for (r, n), why in reasons.items()}


SAYS = {
    "custom": "names no standard",
    "renamed": "uses our name for a standard's term",
    "values": "uses values the standard does not have",
    "unknown": "claims a name the standard does not have",
    "unlisted": "names a standard that is not in the register",
}


def render(report: Report, block: bool) -> str:
    out = ["## Custom formats", ""]
    records = {(f.file, f.record) for f in report.new}
    if not report.new:
        out += ["Nothing new here is a format of our own.", ""]
    else:
        verb = "must be settled before this merges" if block else "to settle; this does not stop the merge"
        out += [f"{len(report.new)} new in {len(records)} record(s), {verb}.", ""]
        for file, record in sorted(records):
            out.append(f"- **{record}** (`{file}`)")
            mine = [f for f in report.new if (f.file, f.record) == (file, record)]
            for kind, says in SAYS.items():
                group = [f for f in mine if f.kind == kind]
                plain = [f"`{f.name}`" for f in group if not f.detail and f.name]
                if plain:
                    out.append(f"  - {says}: {', '.join(plain)}")
                out += [f"  - {says}: {f'`{f.name}`, ' if f.name else ''}{f.detail}" for f in group if f.detail or not f.name]
        out += [
            "",
            "To settle one: use the standard's name, name the standard, or say why there is none: "
            + "[how](https://github.com/bundu-labs/bundu-standards/blob/main/docs/custom-formats.md).",
            "",
        ]
    for title, body in (
        ("Reasons given for having no standard, for a person to judge", [f"- `{k}`: {v}" for k, v in sorted(report.reasons.items())]),
        ("Say they follow a whole standard (not checked field by field)", [f"- `{k}`: {v}" for k, v in sorted(report.claims.items())]),
        ("New records that take a field of ours from before", [f"- `{f.record}.{f.name}`" for f in report.reused]),
        ("Records changed here that already had formats of our own", [f"- `{k}`: {n}" for k, n in sorted(report.touched.items())]),
    ):
        if body:
            out += [f"<details><summary>{title} ({len(body)})</summary>", "", *body, "", "</details>", ""]
    out.append(f"There before this change: {report.before}, in all {report.records} records. They stop nothing.")
    return "\n".join(out) + "\n"


def run(root: Path, base: str | None, model: list[str], openapi: list[str], reg: Register, before: Path | None = None) -> Report:
    reports = []
    for patterns, scan in ((model, scan_model), (openapi, scan_openapi)):
        if not patterns:
            continue
        now = files_now(root, patterns)
        if not now:
            raise SystemExit(f"custom_formats: no file matches {patterns}")
        then = files_now(before, patterns) if before else files_at(root, base, patterns) if base else None
        reports.append(compare(scan(now, reg), None if then is None else scan(then, reg)))
    merged = reports[0]
    for r in reports[1:]:
        merged = Report(
            merged.new + r.new, merged.reused + r.reused, merged.touched | r.touched, merged.reasons | r.reasons,
            merged.claims | r.claims, merged.before + r.before, merged.records + r.records,
        )  # fmt: skip
    return merged


def main(argv=None) -> int:
    ap = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    ap.add_argument("--root", type=Path, default=Path("."))
    ap.add_argument("--base")
    ap.add_argument("--before", type=Path)
    ap.add_argument("--all", action="store_true")
    ap.add_argument("--model", action="append", default=[])
    ap.add_argument("--openapi", action="append", default=[])
    ap.add_argument("--block", action="store_true")
    ap.add_argument("--annotate", action="store_true")
    ap.add_argument("--summary", type=Path)
    ap.add_argument("--json", type=Path)
    args = ap.parse_args(argv)
    if not args.model and not args.openapi:
        ap.error("give --model or --openapi")
    if sum(map(bool, (args.base, args.before, args.all))) != 1:
        ap.error("give one of --base REV, --before DIR and --all")
    report = run(args.root.resolve(), args.base, args.model, args.openapi, Register(), args.before and args.before.resolve())
    text = render(report, args.block)
    print(text)
    if args.annotate and report.new:
        names = sorted({f.record for f in report.new})
        more = f" and {len(names) - 5} more" if len(names) > 5 else ""
        level = "error" if args.block else "warning"
        print(f"::{level} title=Custom formats::{len(report.new)} new, in {', '.join(names[:5])}{more}. The job summary lists them.")
    if args.summary:
        with args.summary.open("a") as f:
            f.write(text)
    if args.json:
        args.json.write_text(json.dumps([asdict(f) for f in report.new], indent=2) + "\n")
    return 1 if args.block and report.new else 0


if __name__ == "__main__":
    sys.exit(main())
