# Post-quantum cryptography standard

**Status:** adopted 2026-12-27. Register entry: `post_quantum_cryptography`.
The estate's
inventory is [`INVENTORY.md`](INVENTORY.md); the lint is [`pq_lint.py`](pq_lint.py).

This standard adopts NIST and IETF work; it invents no cryptography. Following `AGENTS.md`, every
primitive and protocol named here is a published standard in a maintained, reviewed library.
**Nobody on the estate writes a cryptographic primitive or protocol.**

## 1. What is known, and from where

Read on 2026-12-04. "Verified" means read at the primary source. "Press" means a news report of a
document that could not be read directly.

| Claim                                                                                                                                                                                                                                                                                        | Status                                                                              | Source                                                                                                 |
| -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- | ----------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------ |
| ONCD, NSA and CISA joint statement, 2026-12-02: AI companies disclosed discoveries that affect the security of some cryptographic systems; these do not present an immediate and widespread threat; accelerate the post-quantum transition (EO 14412, June 2026)                             | Verified (page read; summarised, not quoted at length)                              | cisa.gov/news-events/news/joint-statement-recent-advances-cryptographic-and-cybersecurity-capabilities |
| NSA advisory "Immediate Actions to Push Toward PQC" for national security systems: owners, operators and vendors to "immediately accelerate"                                                                                                                                                 | Press (the PDF returned 403)                                                        | The Record, therecord.media/cisa-oncd-nsa-cryptography-warnings-quantum-resistance-guidance            |
| Anthropic published four theoretical lattice papers on 2026-11-30, including a quantum, quasi-polynomial-time algorithm against some Module-LWE and Module-SIS problems; no improved classical attacks on mainstream lattice systems                                                         | Verified through the CIRG statement; Anthropic's own pages were not found by search | cirg.org/statements/1/; MIT Technology Review, 2026-12-01                                              |
| The Cryptography Incident Review Group (21 experts): the attack is "galactic", needs large-scale quantum computation, falls far short of compromising current NIST standards; even 2^1000 quantum operations is below its cost for ML-KEM-512 and ML-DSA-44; improvements are to be expected | Verified (CIRG statement)                                                           | cirg.org/statements/1/                                                                                 |
| CIRG recommends: keep migrating; choose the highest security level each application supports; use hybrids that combine different mathematical foundations; be crypto-agile; standardise more, differently designed public-key systems                                                        | Verified (CIRG statement)                                                           | cirg.org/statements/1/                                                                                 |
| NCSC (UK), 2026-12-01: significant theoretical work that does not threaten the standardised lattice schemes; advice and timelines unchanged                                                                                                                                                  | Search snippet only (the PDF returned 404 when fetched)                             | ncsc.gov.uk                                                                                            |
| Cloudflare moved its fully-post-quantum date from 2029 to 2027; first Merkle Tree Certificates early 2027; PQ JWT and PQ-authenticated TLS and SSH in Q2 2027; 73% of human traffic already PQ-encrypted                                                                                     | Verified as Cloudflare's own claims and commitments                                 | blog.cloudflare.com/project-quantum-leap/ and /pq-is-still-safe/                                       |
| No evidence that RSA, elliptic curves, AES or ChaCha20 are broken                                                                                                                                                                                                                            | No source read says otherwise; absence of evidence, not a proof                     | all of the above                                                                                       |
| NIST IR 8547: RSA, ECC, EdDSA and DH deprecated after 2030, disallowed after 2035                                                                                                                                                                                                            | Given by the owner; not re-read here                                                | csrc.nist.gov                                                                                          |
| Eight companies (Amazon, Anthropic, Apple, Cloudflare, Google, Microsoft, OpenAI, Oracle) support moving to NIST's PQ standards "as soon as possible"                                                                                                                                        | Press                                                                               | The Record                                                                                             |

The sources differ in tone: press says the NSA's own framing was stronger than the joint statement's,
and Anthropic says the work "lowers our long-term confidence in structured lattices" while still
ranking ML-KEM and ML-DSA among the strongest public-key options. Every source reaches the same
conclusion for this estate: **keep migrating, use hybrids, choose the highest level, stay
crypto-agile.**

## SiafuDB release requirements

These requirements take precedence over migration allowances below. Apply them
to new writes, replication, identity and recovery, including API and database
entry points. Reject unsupported builds before opening a writable session.
Use ML-KEM-768 with X25519 for key establishment and Ed25519 with ML-DSA-65
for author, authority transition and durable commit signatures. Verify both
signatures against trusted keys, scope and current epoch. Require TLS 1.3 with
X25519MLKEM768 on TLS links and check peer authentication independently.
Keep classical-only operations isolated to test controls and offline historical
imports. Preserve existing data and require explicit migration before writing.

Block promotion on unknown suites, missing components, classical negotiation
or absent evidence. Exercise both entry points with identical fixtures, compare
acceptance and reopened state, and require zero durable effects on rejection.
Verify stale epochs and revoked authors fail and retries commit once. Record
build features, algorithms, versions and outcomes. BL-004 covers recipient
rotation and file interoperability only. A passing lint or enabled feature
alone cannot qualify a runtime.

## 2. The rules

Each rule has an enforcement. A rule with no check is a wish.

1. **Require hybrid key exchange for new services.** Hybrid means a classical and a
   post-quantum algorithm combined in a published protocol.

   | Protocol | Required                                                                                          |
   | -------- | ------------------------------------------------------------------------------------------------- |
   | TLS      | `X25519MLKEM768` (ML-KEM-768, FIPS 203, with X25519), required for new services, no classical fallback |
   | SSH      | `mlkem768x25519-sha256` preferred                                                                 |
   | age      | `mlkem768x25519` recipients (`age1pq1...`)                                                        |

2. **Highest security level each application supports.** ML-KEM-1024 or ML-DSA-87 where a
   standardised hybrid and a maintained library exist for that protocol. Today a TLS library that
   offers `SecP384r1MLKEM1024` (OpenSSL 3.5 and later) may use it between two peers we run; the
   interoperable default stays `X25519MLKEM768`. For age there is **no** ML-KEM-1024 recipient type
   in the C2SP specification (read 2026-12-04), so none is built; we do not invent one.
3. **TLS 1.3 minimum for new services.** TLS 1.2 only for a named peer that cannot do 1.3, with the
   reason in the repository. Nothing below 1.2, ever.
4. **Asymmetric keys.** New RSA keys are 3072 bits or more. ECDSA P-256 or P-384 and Ed25519 are
   acceptable until the 2030 deprecation and are the classical half of hybrid signatures. No SHA-1
   or MD5 for any security purpose.
5. **Symmetric keys and hashes.** 256-bit keys (AES-256-GCM, ChaCha20-Poly1305), SHA-2 or SHA-3,
   HMAC-SHA-256 or stronger. Grover's algorithm halves symmetric strength, so 256-bit keys stay
   adequate. A 128-bit key at rest is a finding (TLS 1.3 may still negotiate
   `TLS_AES_128_GCM_SHA256` for transport; that is accepted). HMAC secrets, including HS256 JWT
   secrets, are 32 random bytes or more. Nonces are never static and never reused.
6. **Crypto-agility.**
   - Every wire or storage format that carries a cryptographic object names its algorithm with a
     versioned identifier (a JOSE `alg` and `kid`, an age stanza type, a versioned key id).
   - No algorithm is hard-coded in a format. A verifier takes an allow-list of algorithms from
     configuration, picks the key by `kid`, and never lets the token choose an algorithm outside
     the list (no `alg: none`, no HS256 verified with a public key).
   - Keys are published in sets (JWKS) so two algorithms can be live at once during a migration.
   - A format can carry more than one signature, so a hybrid (classical plus post-quantum) can be
     added without a flag day.
7. **Libraries, not code.** TLS: `rustls` with the `aws-lc-rs` provider and `prefer-post-quantum`,
   OpenSSL 3.5 or later, Go 1.24 or later, Node 24 or later. KEMs and signatures in application
   code: RustCrypto `ml-kem` and `ml-dsa` (FIPS 203, 204), `slh-dsa` (FIPS 205), `aws-lc-rs`, or
   `liboqs` through a reviewed binding. Pre-standard crates (`pqcrypto-kyber`,
   `pqcrypto-dilithium`) are not used.
8. **Know where we use encryption.** `INVENTORY.md` is refreshed at least quarterly and on every
   new service. Each entry carries a class (section 3). Ask each vendor and record the answer.

### Enforcement

| Rule | Check                                                                                                                                                                                                                                                                                        |
| ---- | -------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------------- |
| 1, 7 | A loopback handshake test in each Rust service asserts the negotiated group is `X25519MLKEM768`. `pq_lint.py` fails a repository whose manifests select the `ring` provider, reqwest 0.12 `rustls-tls` or pre-standard PQ crates. `cargo-deny` bans the `ring` crate where nothing needs it. |
| 3, 4 | The same tests keep the TLS floor (aragorn refuses 1.1 and 1.0; durin accepts only 1.3). Review rejects RSA below 3072 in new keys.                                                                                                                                                          |
| 5    | `INVENTORY.md` flags every 128-bit and HS256 use; the identity service refuses HS256 secrets under 32 bytes in code.                                                                                                                                                                         |
| 6    | Review: a new token or file format without an algorithm identifier is rejected.                                                                                                                                                                                                              |

```sh
python3 standards/post-quantum/pq_lint.py path/to/repo
python3 -m unittest discover standards/post-quantum
```

## 3. Classes used in the inventory

| Class | Meaning                                                            |
| ----- | ------------------------------------------------------------------ |
| A     | Already post-quantum hybrid                                        |
| B     | Symmetric or hash only: safe against quantum attackers at 256 bits |
| C     | Upgradeable now by a configuration or dependency change            |
| D     | Needs ecosystem support later (signatures, certificates)           |
| E     | Vendor-controlled: ask the vendor                                  |

## 4. Signature migration plan

Signatures protect against forgery in the future, not against harvesting today, so they can wait
for ecosystem support, but the formats must be ready (rule 6). ML-DSA (FIPS 204) and SLH-DSA
(FIPS 205) are the targets. In every case the first step is a **hybrid** signature (classical plus
post-quantum); the classical signature is dropped only after the 2035 disallowance date or a clear
need.

| Surface                                     | Today                                                  | Trigger to start                                                                                  | First step                                                                                                          |
| ------------------------------------------- | ------------------------------------------------------ | ------------------------------------------------------------------------------------------------- | ------------------------------------------------------------------------------------------------------------------- |
| Git commit signing                          | SSH Ed25519                                            | Git and OpenSSH ship a post-quantum signature type                                                | Add a second signing key; keep Ed25519 as the pair                                                                  |
| npm provenance, GitHub attestations, cosign | Sigstore, ECDSA P-256                                  | Sigstore announces post-quantum or hybrid certificates                                            | Nothing to change in our workflows; upgrade the actions                                                             |
| crates.io publishing                        | Trusted publishing (OIDC)                              | crates.io or its index signs with a post-quantum algorithm                                        | Upgrade cargo                                                                                                       |
| JWT and JWS                                 | ES256 (own issuers), RS256 (WorkOS, Cloudflare Access) | A JOSE `alg` for ML-DSA reaches a stable specification and a maintained library                   | Publish an ML-DSA key beside the ES256 key in the JWKS; verifiers accept both; issue hybrid or double-signed tokens |
| WebAuthn and passkeys                       | Vendor (WorkOS)                                        | A post-quantum COSE algorithm in WebAuthn and the authenticators                                  | Vendor-led; ask WorkOS                                                                                              |
| TLS certificates                            | ACME ECDSA P-256 and RSA                               | Public CAs issue post-quantum certificates (Cloudflare says Merkle Tree Certificates, early 2027) | Private mTLS CAs first (Durin), then the public edge                                                                |
| Container image signing                     | cosign (ECDSA)                                         | cosign moves with Sigstore                                                                        | Upgrade cosign                                                                                                      |
| SSH host and user keys                      | Ed25519                                                | OpenSSH ships a post-quantum signature type                                                       | Add a second host key                                                                                               |
| siafudb-gsp operation signatures            | Ed25519 and ML-DSA-65 hybrid (optional feature)        | `ml-dsa` leaves 0.1.x and is audited                                                              | Make the hybrid the default                                                                                         |

### Monitoring plan

On the first working day of each month, re-read the CIRG statements, the NIST PQC pages, the NCSC
and CISA pages and the Cloudflare blog, and record the date in `INVENTORY.md`. Watch the release
notes of OpenSSH, Git, rustls, aws-lc-rs, OpenSSL, Node, Go, WorkOS and Cloudflare for the triggers
above. On a credible break of a hybrid component the response is the crypto-agility rule: change
the allow-list, publish the new key, rotate.

## 5. Adding a service

1. Pick a provider from rule 7. 2. Write the handshake test (copy `tests/pq.rs` from
   `nyuchi/aragorn` or `crates/bundu-durin-client/tests/pq.rs` from `bundu-labs/durin`). 3. Run
   `pq_lint.py`. 4. Add a row to `INVENTORY.md`.
