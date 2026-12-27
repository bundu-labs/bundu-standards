"""Build the term lists in register/terms/ from a vocabulary's own published file.

    python3 register/tools/terms.py schema-org  schemaorg-current-http.jsonld > register/terms/schema-org-30.1.txt
    python3 register/tools/terms.py dpv         dpv.jsonld                    > register/terms/dpv-2.3.txt
    python3 register/tools/terms.py activitystreams activitystreams.jsonld    > register/terms/activitystreams-2.txt
    python3 register/tools/terms.py dcterms     dcterms.rdf                   > register/terms/dcterms-2020.txt

Each list starts with where the file came from. One name to a line:

    name            the standard defines it
    -name           it does, and has replaced it: nothing new may use it
    name = A B C    a property whose value must be one of A, B or C

Only names are kept, never a definition, so the lists carry no text of the standard.
"""

from __future__ import annotations

import json
import re
import sys
from pathlib import Path

HEADERS = {
    "schema-org": [
        "Schema.org 30.1: types, properties and enumeration members.",
        "Source: github.com/schemaorg/schemaorg, data/releases/30.1/schemaorg-current-http.jsonld.",
        "Schema.org is published under CC BY-SA 3.0.",
    ],
    "dpv": [
        "W3C Data Privacy Vocabulary 2.3: the core vocabulary.",
        "Source: github.com/w3c/dpv, 2.3/dpv/dpv.jsonld. Published under the W3C Software and Document License.",
    ],
    "activitystreams": [
        "Activity Streams 2.0: types and properties.",
        "Source: github.com/w3c/activitystreams, ns/activitystreams.jsonld. Published by the W3C.",
    ],
    "dcterms": [
        "DCMI Metadata Terms (http://purl.org/dc/terms/).",
        "Source: github.com/dcmi/vocabtool, build/dcterms.rdf. Published under CC BY 4.0.",
    ],
}


def _list(v) -> list:
    return v if isinstance(v, list) else [] if v is None else [v]


def schema_org(path: Path) -> list[str]:
    graph = json.loads(path.read_text())["@graph"]
    parents = {n["@id"]: [p["@id"] for p in _list(n.get("rdfs:subClassOf"))] for n in graph if "rdfs:Class" in _list(n["@type"])}

    def is_enum(c: str, seen: frozenset = frozenset()) -> bool:
        return c == "schema:Enumeration" or any(is_enum(p, seen | {c}) for p in parents.get(c, []) if p not in seen)

    enums = {c for c in parents if is_enum(c)}
    members = {c: sorted(n["@id"] for n in graph if c in _list(n["@type"])) for c in enums}
    out = []
    for n in graph:
        name = n["@id"].removeprefix("schema:")
        if ":" in name:
            continue
        if n.get("schema:supersededBy"):
            out.append(f"-{name}")
            continue
        ranges = [r["@id"] for r in _list(n.get("schema:rangeIncludes"))]
        listed = [r for r in ranges if r in enums]
        # A property that takes free text too (`serviceType`) is no closed list, unless it is a status.
        closed = listed and all(members[r] for r in listed) and (len(listed) == len(ranges) or name.endswith("Status"))
        values = sorted({m.removeprefix("schema:") for r in listed for m in members[r]}) if closed else []
        out.append(f"{name} = {' '.join(values)}" if values else name)
    return out


def dpv(path: Path) -> list[str]:
    base = "https://w3id.org/dpv#"
    doc = json.loads(path.read_text())
    nodes = doc["@graph"] if isinstance(doc, dict) else doc
    return [n["@id"][len(base) :] for n in nodes if str(n.get("@id", "")).startswith(base)]


def activitystreams(path: Path) -> list[str]:
    ctx = json.loads(path.read_text())["@context"]
    ids = [v if isinstance(v, str) else v.get("@id", "") for k, v in ctx.items() if not k.startswith("@")]
    return [i[3:] for i in ids if i.startswith("as:")]


def dcterms(path: Path) -> list[str]:
    return re.findall(r'rdf:about="http://purl\.org/dc/terms/(\w+)"', path.read_text())


READERS = {"schema-org": schema_org, "dpv": dpv, "activitystreams": activitystreams, "dcterms": dcterms}


def main(argv: list[str]) -> int:
    if len(argv) != 3 or argv[1] not in READERS:
        print(__doc__, file=sys.stderr)
        return 2
    names = sorted(set(READERS[argv[1]](Path(argv[2]))), key=lambda n: n.lstrip("-"))
    if not names:
        print(f"{argv[2]}: no terms found", file=sys.stderr)
        return 1
    print("\n".join([f"# {h}" for h in HEADERS[argv[1]]] + ["# Built by register/tools/terms.py. Never edit it by hand."] + names))
    return 0


if __name__ == "__main__":
    sys.exit(main(sys.argv))
