# Post-quantum inventory

**As of 2026-12-04.** Read-only scan of the local clones of the eight organisations (skipping
`siafuDB/siafudb-kuzu` and `shamwari-ai/librechat`), plus the sources named in
[`README.md`](README.md). Classes: **A** already hybrid, **B** symmetric or hash only, **C**
upgradeable now, **D** needs ecosystem support later, **E** vendor-controlled.

"By dependency" means read from `Cargo.toml` and `Cargo.lock`, not asserted by a handshake test. A
handshake test is the only thing that counts as verified. Running servers, DNS and vendor settings
were not touched or queried.

## Summary

<!-- counts are checked by test_inventory.py -->

| Class | Count | Meaning                                                  |
| ----- | ----- | -------------------------------------------------------- |
| A     | 11    | Already post-quantum hybrid                              |
| B     | 4     | Symmetric or hash only                                   |
| C     | 14    | Upgradeable now (8 have a pull request open)             |
| D     | 12    | Needs ecosystem support later (signatures, certificates) |
| E     | 13    | Vendor-controlled                                        |

## Inventory

| #   | Where                                                                        | What                                                                                          | Class | Status and action                                                                                                              |
| --- | ---------------------------------------------------------------------------- | --------------------------------------------------------------------------------------------- | ----- | ------------------------------------------------------------------------------------------------------------------------------ |
| 1   | `nyuchi/aragorn` HTTPS listener                                              | Pingora with the `openssl` feature, which vendors OpenSSL 3.6.3 (not the system libssl)       | A     | Offers `X25519MLKEM768` first. Test added in aragorn#11. No change to the running server.                                      |
| 2   | `nyuchi/aragorn` backend and Cloudflare API client                           | Pingora upstream and `reqwest` with `native-tls` on the same vendored OpenSSL                 | A     | By dependency.                                                                                                                 |
| 3   | `nyuchi/aragorn` ACME client                                                 | `instant-acme` with `ring`                                                                    | C     | aragorn#11 moves it to `aws-lc-rs`. Takes effect on the next deploy.                                                           |
| 4   | `bundu-labs/durin` broker and client                                         | rustls, TLS 1.3 only, mTLS, `ring`                                                            | C     | durin#8: `aws-lc-rs`, handshake test, `ring` banned in cargo-deny.                                                             |
| 5   | `nyuchi/nyuchi-infra` upstream clients                                       | reqwest 0.12 and rustls with `ring`                                                           | C     | nyuchi-infra#10: reqwest 0.13, `aws-lc-rs`, handshake test, CI guard.                                                          |
| 6   | `mukoko-dev/nyuchi-identity` outbound HTTPS (WorkOS and others)              | reqwest 0.12 `rustls-tls` (`ring`)                                                            | C     | nyuchi-identity#125: reqwest 0.13, handshake test.                                                                             |
| 7   | `nyuchi/coolify-exporter`                                                    | reqwest 0.12 `rustls-tls`                                                                     | C     | coolify-exporter#7.                                                                                                            |
| 8   | `nyuchi/cloudflare-edge-exporter`                                            | reqwest 0.12 `rustls-tls`                                                                     | C     | cloudflare-edge-exporter#7.                                                                                                    |
| 9   | `nyuchi/maps-region-builder`                                                 | reqwest 0.12 `rustls-tls`                                                                     | C     | maps-region-builder#5.                                                                                                         |
| 10  | `nyuchi/nyuchi-platform` console backend                                     | reqwest 0.12 `rustls-tls` (off Workers)                                                       | C     | nyuchi-platform#577.                                                                                                           |
| 11  | `nyuchi/nyuchi-api` and `api-gateway` Rust crates                            | reqwest 0.13 `rustls`, `aws-lc-rs`, `jsonwebtoken` `aws_lc_rs`                                | A     | By dependency. Add the handshake test (copy `tests/pq_tls.rs` from `nyuchi/coolify-exporter`).                                 |
| 12  | `nyuchi/nyuchi-servers-api` Rust origin                                      | reqwest 0.13, rustls 0.23, `aws-lc-rs`, `tokio-postgres-rustls`                               | A     | By dependency. Same follow-up as row 11.                                                                                       |
| 13  | `bundu-labs/bundu-standards` and `identity` standards-api                    | reqwest 0.13 `rustls`                                                                         | A     | By dependency.                                                                                                                 |
| 14  | `mzizi-dev/mzizi-cli`                                                        | reqwest 0.13 `rustls`                                                                         | A     | By dependency.                                                                                                                 |
| 15  | `nyuchi-identity-r2` (AWS SDK)                                               | `aws-smithy-http-client` with `aws-lc-rs` and `prefer-post-quantum`                           | A     | By dependency (seen in the resolved tree).                                                                                     |
| 16  | `nyuchi-servers-api` and `nyuchi-identity` MongoDB driver                    | `mongodb` with `rustls-tls`                                                                   | E     | The driver chooses its provider. Ask upstream or watch its release notes. Atlas must also accept the group.                    |
| 17  | `bryanfawcett/agentgateway` (upstream project clone)                         | Rust with `aws-lc-rs` and rustls 0.23; Go control plane                                       | E     | Third-party project. Check its release notes; not ours to patch.                                                               |
| 18  | `bryanfawcett/weatherkit-rust`                                               | reqwest 0.11 with the platform TLS                                                            | E     | Stale personal repository; the operating system's TLS decides.                                                                 |
| 19  | Node services and Workers build tooling                                      | CI runs Node 22 (98 uses) more than Node 24 (39); Dockerfiles use Node 23.11 (2), 24 (4), 26 (2); `engines.node` floors from 14 to 22 | C     | Node 22 bundles OpenSSL 3.0, which has no ML-KEM; Node 24 does. Raise the CI and `engines` floor to 24 repo by repo, and replace `node:23.11.0` (end of life). Not mass-changed: each needs its own test run. `pq_lint.py` lists 32 floors in `nyuchi` alone. |
| 20  | Go services (`agentgateway` controller, ledger builders)                     | Go 1.24 to 1.26                                                                               | A     | Go 1.24 and later offer `X25519MLKEM768` by default. Keep `go.mod` at 1.24 or later.                                           |
| 21  | Python services (`nyuchi-api` gateway, `mukoko-home`, `mukoko-lingo`)        | `python:3.11`, `3.12`, `3.13` and `3.15` slim images on Debian bookworm (OpenSSL 3.0)         | C     | Move to the trixie variants (OpenSSL 3.5) after each service's tests pass; owner-run deploy.                                   |
| 22  | Ledger Postgres (`nyuchi/data-infra`, `postgres:17.6-bookworm`)              | `ssl_min_protocol_version = TLSv1.3`, self-signed P-256 certificate                           | C     | The TLS floor is right. The key exchange needs an image with OpenSSL 3.5 (trixie) and a Postgres group setting; owner-run deploy. |
| 23  | `nyuchiGOV/zimbabwe-arrival-card` API                                        | sqlx and reqwest 0.12 built with no TLS feature; JWKS and Postgres reached on the compose network | C     | Plain HTTP and plain Postgres inside one compose network. Confirm the database never leaves that network; if it does, enable `tls-rustls-aws-lc-rs`. |
| 24  | `openNTL/ntl`                                                                | `pqcrypto-kyber 0.8`, `pqcrypto-dilithium 0.5` (pre-standard names), Ed25519, X25519, AES-GCM | C     | Move to `ml-kem` and `ml-dsa` (FIPS 203, 204) in hybrid with X25519 and Ed25519. Issue filed; not changed here.                |
| 25  | Cloudflare Workers (about 65 `wrangler` configs, compatibility dates 2025 to 2026-09)       | Inbound TLS and `fetch()` egress                                                              | E     | Ask Cloudflare whether Worker `fetch()` offers the hybrid group. Cloudflare says visitor connections are post-quantum since 2022. |
| 26  | Cloudflare edge to browsers                                                  | Hybrid by default (Cloudflare claim, 73% of human traffic)                                    | E     | Owner can read the share per domain in the dashboard (Radar).                                                                  |
| 27  | Cloudflare to origin (aragorn, Fly, Vercel origins)                          | Cloudflare says post-quantum to origin is supported                                           | E     | Owner steps below.                                                                                                             |
| 28  | Cloudflare Tunnel (`cloudflared`)                                            | Tunnel transport                                                                              | E     | Cloudflare says PQ-encrypted now, PQ authentication "soon".                                                                    |
| 29  | Cloudflare Access                                                            | RS256 JWTs, optional mTLS                                                                     | E     | Cloudflare commits to PQ client certificates; ask for a date.                                                                  |
| 30  | Vercel and Fly.io edges                                                      | TLS termination                                                                               | E     | Ask each vendor in writing whether hybrid KEX is offered; record the answer here.                                              |
| 31  | WorkOS AuthKit                                                               | RS256 tokens, sessions, passkeys                                                              | E     | Ask WorkOS for its PQ plan, including WebAuthn.                                                                                |
| 32  | Managed data (Supabase, MongoDB Atlas, R2, Redpanda Cloud)                   | TLS to our clients                                                                            | E     | Ask each vendor.                                                                                                               |
| 33  | Owner SSH client                                                             | `KexAlgorithms ^mlkem768x25519-sha256` in `~/.ssh/config`                                     | A     | Done (the config line was read). The Proxmox host negotiates it, per the owner.                                                |
| 34  | `sshd` on aragorn, gondor, palantir                                          | Version and `KexAlgorithms` not read (no SSH, by instruction)                                 | C     | Owner step: confirm OpenSSH 10.0 or later, or 9.9 with `mlkem768x25519-sha256` enabled.                                        |
| 35  | `age-hybrid`, `erebor` family                                                | ML-KEM-768 with X25519 (C2SP `mlkem768x25519`), ChaCha20-Poly1305                             | A     | Done. No ML-KEM-1024 recipient exists in the age specification, so none is built.                                             |
| 36  | `siafuDB/siafudb-gsp`                                                        | Operation signatures: Ed25519 with ML-DSA-65 (optional, default-on feature)                   | A     | `ml-dsa` is 0.1.x and unaudited by its own notes; keep the hybrid, review before relying on it.                                |
| 37  | HMAC webhooks and edge proofs (PayPal, MongoDB, workspace-tools, aragorn)    | HMAC-SHA-256                                                                                  | B     | Fine against quantum attackers.                                                                                                |
| 38  | Sealed cookies and sessions (`nyuchi-identity` seal, arrival-card crypto)    | AES-256-GCM, HKDF, random nonces                                                              | B     | Fine. Identity's 256-bit key was read; confirm the arrival card and the Workers' `aes-gcm` keys are 32 bytes.                  |
| 39  | HS256 secrets (`nyuchi-identity` legacy, `api-gateway` platform JWT default) | HMAC-SHA-256 JWTs                                                                             | B     | Identity refuses secrets under 32 bytes in code. The `api-gateway` secret is the Supabase JWT secret; confirm its length.      |
| 40  | `age` and Durin payloads                                                     | ChaCha20-Poly1305, SHA-256                                                                    | B     | Fine.                                                                                                                          |
| 41  | Platform JWTs: `api-gateway` and `nyuchi-identity`                           | ES256, JWKS at `/.well-known/jwks.json`, `kid`                                                | D     | Crypto-agile already (algorithm per key). Add ML-DSA when JOSE support lands.                                                  |
| 42  | `mukoko-dev/mukoko-auth` OIDC issuer                                         | RS256 (RSASSA-PKCS1-v1_5)                                                                     | D     | Modulus size not found in source; confirm 3072 or more at the next key rotation, and move to ES256 or ML-DSA when possible.   |
| 43  | WorkOS RS256 verifiers (nhimbe, nyuchi-servers-api, workspace-tools, fly-mcp, mcp-data-infra) | Verify only; WorkOS signs                                                    | D     | Follows WorkOS (row 31).                                                                                                       |
| 44  | Cloudflare Access JWT verifiers (fly-mcp, mcp-data-infra)                    | RS256 verify only                                                                             | D     | Follows Cloudflare (row 29).                                                                                                   |
| 45  | Arrival-card staff tokens                                                    | ES256 verify against a JWKS                                                                   | D     | Follows the issuer.                                                                                                            |
| 46  | Git commit signing                                                           | SSH Ed25519 (`gpg.format = ssh`, read from `~/.gitconfig`)                                    | D     | No post-quantum option exists yet. See the README plan.                                                                        |
| 47  | SSH host and user keys                                                       | Ed25519                                                                                       | D     | Same.                                                                                                                          |
| 48  | Package provenance and release signing (25 workflows)                        | npm provenance, GitHub attestations, SLSA, Sigstore (ECDSA)                                   | D     | Follows Sigstore. Nothing to change in our workflows.                                                                          |
| 49  | Container image signing and crates.io publishing                             | cosign and trusted publishing                                                                 | D     | Follows Sigstore and crates.io.                                                                                                |
| 50  | Certificates: ACME (aragorn), Durin mTLS CA, ledger Postgres, edge           | ECDSA P-256 and RSA                                                                           | D     | Private CAs first, when Merkle Tree Certificates or ML-DSA certificates are issuable.                                          |
| 51  | `siafudb`, `cell` Ed25519 identities                                         | `ed25519-dalek` 3                                                                             | D     | Follow the gsp hybrid design.                                                                                                  |
| 52  | GitHub deploy keys and GitHub App private keys                               | RSA (GitHub-issued), App JWT RS256 minted by `nyuchi/github-app`                              | D     | GitHub controls the algorithm. Ask GitHub; nothing to change in our code.                                                      |
| 53  | WebAuthn and passkeys                                                        | Through WorkOS                                                                                | E     | Row 31.                                                                                                                        |
| 54  | Apple WeatherKit tokens                                                      | ES256 as Apple defines                                                                        | E     | Apple controls the algorithm.                                                                                                  |

## Weaknesses found

Searched all first-party source for TLS 1.0 and 1.1, SHA-1 and MD5, ECB, RC4, DES, static IVs,
128-bit AES, RSA below 2048, verification switched off and short HS256 secrets.

| Finding                                                                                                                                | Severity | Action                                                                                                       |
| -------------------------------------------------------------------------------------------------------------------------------------- | -------- | ------------------------------------------------------------------------------------------------------------ |
| `nyuchi/zti-app/scripts/run-seed.mjs` connects to Postgres with `rejectUnauthorized: false`                                            | Medium   | Owner: supply the database's CA certificate, then set `rejectUnauthorized: true` with `ca`. Not changed.      |
| `bryanfawcett/unifi mcp and dashboard` sets `rejectUnauthorized: false` for a local controller                                         | Low      | Pin the controller's certificate instead. Personal repository; not changed.                                  |
| `api-gateway` mints HS256 by default (`PLATFORM_JWT_SIGNING_ALG` unset)                                                                | Medium   | Owner: set `PLATFORM_JWT_SIGNING_ALG=ES256` once the key is configured, and confirm the HS256 secret is 32 bytes or more. |
| Node 23.11.0 base images (end of life) and Node 22 CI                                                                                  | Low      | Row 19.                                                                                                      |
| `openNTL/ntl` uses pre-standard `pqcrypto-kyber` and `pqcrypto-dilithium`                                                               | Medium   | Row 24.                                                                                                      |
| `siafudb/docs/spike/probes/pq` pins `ml-kem = "*"` and `ml-dsa = "*"`                                                                   | Low      | Documentation probe only; pin versions if it is reused.                                                      |
| SHA-1 and MD5 appear only as query-language built-ins (siafudb SPARQL, the agentgateway CEL editor) and in a Zenodo checksum           | None     | Not security uses.                                                                                           |
| aragorn's older `tests/tls.rs` generates RSA 2048 test certificates                                                                    | None     | Test fixtures only; the new test uses P-256.                                                                 |

No first-party TLS 1.0 or 1.1, ECB, RC4, DES, 128-bit AES key or static IV was found.

## Owner steps (nothing here was done)

1. **Cloudflare, origin.** In the Cloudflare dashboard, read SSL/TLS and the post-quantum page
   (`developers.cloudflare.com/ssl/post-quantum-cryptography`) for the zone serving aragorn, and
   enable post-quantum to origin where it is a setting. aragorn already accepts the hybrid group.
2. **Cloudflare, browsers.** Read the post-quantum share per domain in the dashboard and in Radar;
   record it in row 26.
3. **Deploy aragorn** after aragorn#11 merges. This changes only the ACME client. Verify with
   `openssl s_client -connect HOST:443 -groups X25519MLKEM768 -tls1_3 </dev/null` using OpenSSL 3.5
   or later; the output should show `Negotiated TLS1.3 group: X25519MLKEM768`.
4. **sshd on aragorn, gondor, palantir.** Run `ssh -V` and `sshd -T | grep -i kexalgorithms` on each.
   If OpenSSH is older than 9.9, upgrade the package. If it is 9.9 or later and the list lacks
   `mlkem768x25519-sha256`, add `KexAlgorithms mlkem768x25519-sha256,sntrup761x25519-sha512,curve25519-sha256`
   to `/etc/ssh/sshd_config.d/10-pq.conf`, run `sshd -t`, then reload. Keep an open session while
   you do it.
5. **Ledger Postgres image.** Build `nyuchi/data-infra/ledger` on a Debian trixie Postgres image,
   test, then redeploy on Fly. Confirm with `psql "sslmode=require host=... "` that `\conninfo`
   shows TLS 1.3.
6. **Python images.** Move each service's Dockerfile base from `-slim` (bookworm) to `-slim-trixie`
   after its tests pass.
7. **Secrets and keys.** Set `PLATFORM_JWT_SIGNING_ALG=ES256` on the API gateway when ready; confirm
   the HS256 secret length; confirm the `mukoko-auth` RSA modulus; supply the database CA for
   `zti-app`.
8. **Vendors.** Ask in writing, and record the reply in this file: WorkOS (PQ plan, WebAuthn),
   Cloudflare (Worker `fetch()` egress groups, Access PQ client certificates, date), Vercel,
   Fly.io, Supabase, MongoDB Atlas (hybrid KEX on their TLS endpoints), GitHub (deploy and App
   key algorithms).
9. **Merge the open pull requests** listed in rows 3 to 10 once CI is green. Each builds
   `aws-lc-sys`; the Docker and musl release jobs are the first real test of that.

## Cannot be done yet

Post-quantum signatures: Git and SSH signing, npm, crates.io, Sigstore and cosign, JWT, WebAuthn and
TLS certificates all wait for ecosystem support (rows 41 to 54). The README's migration plan and
monthly monitoring cover them. A hybrid ML-KEM-1024 recipient for age is not specified, so
none is built.
