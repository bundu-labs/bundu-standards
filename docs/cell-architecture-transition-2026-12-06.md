# Cell architecture transition — 2026-12-06

Owner-directed terminology migration; #183 supersedes #107 and updates #105/#106. Engineering source: <https://github.com/siafuDB/cell/issues/33> and its dated architecture baseline (PR #43). This is a transition record, not an adopted wire standard.

Cell: complete user-associated data structure with mandatory default entity and optional additional entity relationships. Family is first-class. Domain records inside Cell are immutable; deletion is whole-cell. Pod terminology is retired. Rust-native implementation; local file, database or distributed Nyuchi Honeycomb persistence. Liveliness every five years; limbo years 5–12 with proof-based reclaim/archive/delete; archive at 12 years or verified death. Eligible non-PII metadata can become Memory for open data and generational Honeycomb growth. Inactivity is not death; privacy, consent, proof and publication policy remain research.

Update canonical vocabulary and register only after checking existing standards and obtaining adoption approval. Propagate approved definitions to downstream consumers. Do not describe planned capabilities as live.
