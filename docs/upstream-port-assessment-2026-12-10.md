# Horizon upstream port assessment

Assessment date: 2026-12-10

## Revisions

- Elyhorizon base: `faf034f0b769d1967316fb52a381799413618c6a`
- Horizon upstream: `6e51d0376a684b3b24d0e4e933ef45720230c31a`
- Work branch: `update/horizon-2026-12-10`

## Important result

This is not a safe fast-forward or routine merge. The fork and upstream have diverged substantially. The comparison reports 12 fork-only commits and 35,412 upstream commits since the merge base `97937bcf858d317eb14f243139dfb467feacdada`. The compare endpoint only exposes a bounded file list, so this count must not be interpreted as a complete list of individually reviewed commits.

Several core files have been substantially reworked:

| File | Elyhorizon bytes | Upstream bytes |
|---|---:|---:|
| `Cargo.toml` | 3,400 | 6,584 |
| `Cargo.lock` | 127,711 | 204,000 |
| `launcher/Cargo.toml` | 5,483 | 8,071 |
| `launcher/src/account.rs` | 92,265 | 111,022 |
| `launcher/src/backend.rs` | 219,489 | 362,651 |
| `launcher/src/main.rs` | 218,196 | 46,164 |
| `crates/horizon-client-render/src/auth.rs` | 38,211 | 37,699 |
| `crates/horizon-client-render/src/skins.rs` | 62,516 | 118,653 |

The current upstream no longer contains `launcher/src/account/ely.rs` or `launcher/src/account/ely/oauth.rs`. Those are Elyhorizon-specific modules and need to be adapted to the current account architecture rather than copied blindly.

## Verified account compatibility findings

- Upstream `launcher/src/account.rs` still models Microsoft sign-in and the Microsoft ownership gate. It does not expose an Ely.by provider module.
- Upstream `crates/horizon-client-render/src/auth.rs` parses the short-lived game session as a Microsoft (`msa`) session and rejects a different explicit `user_type`. Ely.by must therefore continue through its own Yggdrasil/authlib-injector path; it must not be disguised as an MSA session.
- The fork's Ely.by provider code relies on extra account-secret state (including provider type and OAuth-vs-Yggdrasil mode) and on provider-specific refresh/invalidate behavior. Upstream's current `Secrets` model does not have those fields. The provider cannot be enabled by adding only `pub mod ely;`.
- The fork's Ely.by UI is a launcher-binary module (`ely_page.rs`) and relies on sign-in states and account helpers that are not all part of the upstream public API. UI porting must follow the upstream account sheet and launch flow, not just copy the old module declaration.
- Upstream's skin resolver now owns texture URI discovery, memoization, and downloading. The old Ely.by URL acceptance and texture parsing need to be integrated at that boundary and tested against the new resolver.

## Elyhorizon functionality to preserve

- Ely.by browser OAuth with PKCE and loopback callback.
- Ely.by profile lookup and token refresh.
- Separate provider identity and UUID handling.
- Ely.by skin/texture loading.
- Authlib-injector integration for Java instances.
- Elyhorizon release packaging and platform-specific installers.
- Ely.by localization and account UI.

## Port sequence

1. Map upstream's current account model, account UI, persistence, and launch-session handoff.
2. Port Ely.by account/provider state into the new account model without changing Microsoft account behavior.
3. Port OAuth configuration, PKCE callback validation, refresh, and secret storage; retain tests for token secrecy, callback validation, identity mismatch, and transient failures.
4. Reconnect Ely.by textures to the upstream skin resolver/downloader APIs, which have changed substantially.
5. Reapply Java authlib-injector and per-instance launch integration.
6. Rebase packaging/release workflows onto current upstream CI and artifact naming.
7. Regenerate Cargo.lock using the upstream workspace and run formatting, clippy, Rust tests, Python packaging/OAuth checks, and platform builds.

## Safety status

- This branch was created from the existing Elyhorizon `main`.
- The existing `main` branch was not changed.
- No upstream merge or force-push was performed.
- No successful build or runtime verification is claimed by this assessment.
- Do not publish a release until Ely.by OAuth preflight and real browser sign-in pass, and Windows/Linux/macOS packaging is verified.

## Source revisions

- Elyhorizon: https://github.com/kkerneldev/Elyhorizon/tree/faf034f0b769d1967316fb52a381799413618c6a
- Horizon: https://github.com/horizon-rust/horizon/tree/6e51d0376a684b3b24d0e4e933ef45720230c31a


## Reassessment against the supplied Horizon source archive

The user supplied `horizon-main.zip` (13,880 archive entries). Its ZIP archive comment identifies the exact upstream commit as `6e51d0376a684b3b24d0e4e933ef45720230c31a`; its root is `horizon-main/`. The README identifies Minecraft 26.3 and the GitLab-hosted Horizon project.

The current snapshot confirms the account architecture has moved further than the earlier GitHub-era comparison:

- `launcher/src/account.rs` is now a single large account module (about 111 KB); `launcher/src/account/ely.rs` and `launcher/src/ely_page.rs` do not exist.
- `launcher/src/account/session.rs` contains the one-time game-session handoff and Microsoft account flow. The account UI and sign-in lifecycle must be mapped inside the current `account.rs` / launcher UI structure.
- `crates/horizon-client-render/src/auth.rs` accepts a session file with the Microsoft `msa` user type; it does not currently accept `elyby`.
- The current game auth layer calls the Minecraft services discovery/session endpoints. The fork's Ely.by-specific Yggdrasil endpoints and provider-specific behavior are absent from this snapshot.
- The README and LICENSE explicitly identify the current original Horizon work as GNU LGPL-3.0-or-later; pre-move code remains MIT and dependencies retain their own licenses. Any port must preserve those distinctions and third-party notices.

This archive is therefore useful as the current source baseline, but not as a Git revision identifier. Before claiming a completed upstream sync, obtain the corresponding GitLab commit SHA or compare the archive's file contents against a pinned GitLab commit.

### Implementation status after archive inspection

A local, reviewable first-stage patch has now been prepared against the supplied `6e51d0376a684b3b24d0e4e933ef45720230c31a` source snapshot. It changes five files in `crates/horizon-client-render`: provider-aware session parsing (`msa` versus `elyby`), Ely.by's `/session/join` endpoint, Ely.by profile texture retrieval with an HTTPS host allowlist, and guards around Microsoft-only social, chat-key, and abuse-report services. Four focused provider/texture tests were added. The patch passes `git apply --check` against a fresh extraction of the supplied archive and `git diff --check` locally.

The patch is not yet committed to the GitHub work branch, and it is only the game-client side of the integration. The current launcher still lacks Ely.by account creation/refresh, UI wiring, provider-aware secret persistence, and Java authlib-injector launch arguments. No Rust build or tests were run because this environment has no `cargo`/`rustc` toolchain. No installer or release artifact has been produced. Do not treat this partial patch as a completed Elyhorizon update.


### Implementation status after stage 2 (2026-12-11)

A second local patch now ports the launcher side as well as the game-client provider handling. It adds Ely.by browser OAuth authorization-code flow with S256 PKCE and loopback callback validation; stores provider tokens through the existing secret store; namespaces Ely.by profile UUIDs; refreshes Ely.by tokens without sending them to Microsoft services; adds Ely.by sign-in and re-sign-in UI; routes Java launches through the pinned, SHA-256-verified authlib-injector; and updates session status, Ely.by session joins, and the download path for a selected Ely.by account. A short provider integration note is added under `docs/elyby-account.md`.

The stage-2 patch touches 22 paths (19 modified files and 3 new files). On 2026-12-11 it passed `git apply --check` and `git diff --check` against a newly extracted copy of the supplied archive. `launcher/Cargo.toml` and `launcher/Cargo.lock` also parse as TOML. This confirms patch applicability and whitespace hygiene only; it does not prove Rust compilation. The patch remains a local artifact, not a source commit on this GitHub branch. No Rust compilation, Rust tests, browser OAuth preflight, or game launch was run because this environment has no `cargo` or `rustc` toolchain. The build also needs a registered public Ely.by Desktop OAuth application ID supplied as `HORIZON_ELY_CLIENT_ID`; no ID has been configured in this environment. No EXE or installer is available yet.
