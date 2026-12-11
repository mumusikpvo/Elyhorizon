# Ely.by integration design for current Horizon

Date: 2026-12-10
Target upstream: `horizon-rust/horizon` at `6e51d0376a684b3b24d0e4e933ef45720230c31a`
Work branch: `update/horizon-2026-12-10`

## Scope

Bring the Elyhorizon provider features forward without weakening Horizon's Microsoft account security, secret handling, ownership checks, or session-file guarantees. Ely.by is an additional Java authentication provider, not a Microsoft account and not an ownership bypass.

## Verified upstream boundaries

- The shared account implementation is `launcher/src/account.rs`, exported by `launcher/src/lib.rs`.
- The GUI is a separate binary in `launcher/src/main.rs`; the account UI is now in `launcher/src/glass_account.rs` and the Microsoft sign-in UI in `launcher/src/microsoft.rs`.
- Upstream `Account` contains only profile UUID, name, skin and cape.
- Upstream `Secrets` is private-field, Microsoft-specific state: refresh token, Microsoft/Minecraft access token, expiry, XUID and cached Minecraft ownership answer.
- `Accounts::add`, `remove`, `launch`, `launch_for_game` and `write_session_file` are centralized in `launcher/src/account.rs`.
- `write_session_file` currently writes `user_type: "msa"` and the game-side session parser validates that provider.
- `launcher/src/launch.rs` and the Java launch path own process argument preparation. The current upstream account module does not expose a generic external Yggdrasil session.
- The upstream skin resolver in `crates/horizon-client-render/src/skins.rs` has changed substantially from the fork's implementation.

## Existing Elyhorizon behavior to port

The fork's `launcher/src/account/ely.rs` implements Ely.by Yggdrasil authenticate/refresh/invalidate, profile texture parsing, provider-prefixed UUIDs, and a pinned authlib-injector download with SHA-256 verification. The fork's `launcher/src/account/ely/oauth.rs` implements browser OAuth with PKCE. The fork's `launcher/src/ely_page.rs` owns the old account UI.

## Required architecture

1. **Provider identity:** introduce an explicit provider discriminator (Microsoft vs Ely.by) in the persisted public account record, with a backwards-compatible serde default of Microsoft for existing `accounts.json`. Keep Ely.by UUIDs namespaced internally so they cannot collide with Microsoft UUIDs.
2. **Provider-specific secrets:** keep Ely.by access/refresh/client tokens in the same `SecretStore` abstraction as Microsoft credentials. Do not add token fields to `Account`, `accounts.json`, logs, CLI output or MCP output. Use a tagged, versioned secret payload so old Microsoft secret JSON remains readable.
3. **Separate authorization semantics:** Microsoft retains its ownership gate and `msa` session. Ely.by must not set `owns=true` or pass the Microsoft ownership gate. Its Java launch path must use the Yggdrasil/authlib-injector flow and the provider's own session semantics.
4. **Java-only launch routing:** choose the provider before assembling the Java command. For Ely.by, verify/download the pinned authlib-injector JAR, append the Java agent argument safely, and pass only the required Yggdrasil session values through the launcher's protected session channel. Never place bearer tokens on the process command line.
5. **Identity validation:** refresh must verify that the returned provider UUID matches the account being refreshed. Sign-in-again flows must also verify the expected provider and UUID before replacing a stored account.
6. **Textures:** validate texture URLs against the explicit Ely.by/Minecraft host allowlist, then feed accepted URLs into the current skin resolver rather than restoring the old downloader wholesale.
7. **UI:** port the Ely.by browser sign-in action into `glass_account.rs` using the new account operations and progress states. Keep Microsoft sign-in unchanged.
8. **Tests:** provider isolation for identical UUIDs; no Microsoft ownership bypass; token secrecy in serialized accounts and logs; OAuth state/PKCE/callback checks; refresh identity mismatch; authlib-injector checksum failure; rejected texture hosts; launch command contains the agent but not tokens; existing Microsoft account migration.

## Migration and compatibility constraints

- Existing accounts without a provider field must deserialize as Microsoft.
- Existing Ely.by account identifiers from the fork must remain stable or be migrated deterministically without overwriting a Microsoft account.
- Existing Ely.by OAuth refresh tokens must remain usable; do not silently downgrade OAuth accounts to password/Yggdrasil accounts.
- Do not change the semantics of Microsoft ownership checks or the game's `msa` session parser to accommodate Ely.by.
- Do not copy the fork's old `main.rs`, `account.rs`, `backend.rs`, or skin resolver over the current upstream files.

## Current implementation status

A local stage-two source patch has been prepared against the supplied Horizon archive. It now covers the browser OAuth/PKCE flow, provider-specific token refresh and identity checks, secret-store persistence, the account UI, the Java authlib-injector launch argument, session-file provider type, Ely.by game-session joins, and the download path for a selected Ely.by account. The shared client patch handles the `elyby` session type and avoids Microsoft-only social/report calls for those sessions.

The patch is available as a local artifact and has been verified to apply cleanly to a fresh extraction of the supplied archive. It has **not** been committed as source code to this GitHub branch. No Rust build, unit tests, OAuth preflight, or game launch has been verified because the current environment has no Rust toolchain. A release also needs a registered public Ely.by Desktop OAuth application ID supplied as `HORIZON_ELY_CLIENT_ID`.
