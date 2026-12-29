# The check for custom formats

`register/tools/custom_formats.py` flags a field or a record that follows no
published standard, in the pull request that adds it. It holds the rule in
[AGENTS.md](../AGENTS.md): we use the standard that exists, and where none does,
we say so.

Where it runs (owner decision 2026-12-28):

| Repository                | What a finding does |
| ------------------------- | ------------------- |
| nyuchi/data-infra         | Blocks the merge    |
| nyuchi/nyuchi-servers-api | Is reported         |
| nyuchi/nyuchi-api         | Is reported         |

## What it compares

Only what a change adds. It reads the data model (LinkML) or the API contract
(OpenAPI 3.1) as it was and as it will be, and reports what is new. A gap that was
there before never stops anything. When a change edits a record that has old gaps,
the report shows how many, so that whoever is there can close them.

There is no list of exceptions to keep. The branch itself is the list.

## What it finds

| Finding    | Meaning                                                     | Example                               |
| ---------- | ----------------------------------------------------------- | ------------------------------------- |
| `custom`   | A field or record is ours, and nothing says why             | `mayEmail` on a consent answer        |
| `renamed`  | It follows a standard's term, under a name of our own       | `joinedAt` for schema.org `startDate` |
| `values`   | A status, or a closed list, holds values the standard lacks | `orderStatus: fulfilled`              |
| `unknown`  | It claims a name that the standard lacks, or has replaced   | `schema:MediaOrganization`            |
| `unlisted` | It names a standard that is not in the register             | a vocabulary nobody has proposed yet  |

## How to settle a finding

First look for a standard: the [register](../register/REGISTER.md), then
schema.org, W3C, IETF, ISO, OGC and WMO. Then do one of three things.

**Use the standard's name.** In an API, a field that carries a name of
schema.org, Activity Streams, the Data Privacy Vocabulary, Dublin Core, OpenID
Connect or OAuth needs nothing more.

**Name the standard.** In the model:

```yaml
slot_uri: schema:startDate # the term it is
annotations:
  standard: iso_4217 # or, for a code list or a form, the register id
```

In an OpenAPI schema, with keywords that exist already. `x-jsonld-type` and
`x-jsonld-context` come from the IETF draft
[REST API Linked Data Keywords](https://datatracker.ietf.org/doc/draft-polli-restapi-ld-keywords/),
and `externalDocs` from OpenAPI itself:

```json
{
  "x-jsonld-type": "schema:Event",
  "x-jsonld-context": { "schema": "http://schema.org/", "begins": "schema:startDate" },
  "properties": { "begins": { "type": "string", "format": "date-time" } }
}
```

```json
{ "externalDocs": { "url": "https://openid.net/specs/authorization-api-1_0.html" } }
```

The address in `externalDocs` must be the one the register gives. The report lists
such a claim as not checked field by field.

**Say why there is none.** In the model, on the field or on the whole record:

```yaml
annotations:
  no_standard: A lock our own job takes and drops. Nothing outside reads it.
```

In an OpenAPI schema, with JSON Schema's own `$comment`:

```json
{ "$comment": "no standard: how often our own cache was hit" }
```

A field that keeps an old name for live readers can say so in `naming_debt`
instead. Every reason is printed in the report, because the check cannot tell a
good reason from a poor one. A person reads them.

## What it cannot see

- Whether a reason is true, or whether the standard named is the right one.
- A database collection that is made outside the data model.
- The names inside a standard whose list of names we do not keep. The ones we keep
  are in `register/terms/`, and `register/vocabularies.yaml` says which is which.
  Bundu's own names are read from `src/terms.rs`, so a `bundu:` name passes once it
  is published there.
- The values in a field that is only text, and the names of query parameters.

## Running it

```sh
python3 register/tools/custom_formats.py --root ../data-infra --base origin/main --model 'schemas/model/*.yaml'
python3 register/tools/custom_formats.py --root ../some-api --all --openapi 'openapi/openapi.json'
```

In a workflow, use the action `.github/actions/custom-formats`, pinned to a
commit. It reports by default. `block: "true"` makes a finding fail the job.
