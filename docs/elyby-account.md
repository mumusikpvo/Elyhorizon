# Ely.by accounts

Settings → Account → **Sign in with Ely.by** opens the system browser. The launcher
uses Authorization Code with **S256 PKCE**, a random state, and an ephemeral
`http://127.0.0.1:<port>/oauth/ely` callback. It checks the exact callback path,
state and `iss=https://account.ely.by`, then sends the code and the private verifier
directly to Ely.by over HTTPS. Codes, verifiers and bearer tokens never follow
HTTP redirects. No hosted backend or client secret is used.

Credentials and two-factor codes stay on Ely.by. User access/refresh tokens are
kept by the existing account secret store. Cancelling, timeout and rejected
callbacks do not add or select an account. Microsoft sign-in is unchanged.

## Release maintainer: register a public Desktop application

1. Open https://account.ely.by/dev and create an application of type **Desktop application**.
2. Copy its public client ID. A Website registration such as the old `elyhorizon2`
   is confidential and still requires a secret; omitting that secret does not turn
   it into a public client. Create a Desktop registration instead.
3. In your GitHub repository, open **Settings → Secrets and variables → Actions → Variables**.
   Add `HORIZON_ELY_CLIENT_ID` with that public Desktop ID.
4. Run the ElyHorizon release workflow. It validates the live registration before
   building, compiles the public ID into the launcher and tests the installed EXE
   after removing the build environment and using an empty launcher home.

Only this public ID is distributed. **Do not set or embed HORIZON_ELY_CLIENT_SECRET**;
this launcher no longer reads it. No Ely.by secret belongs in Actions Secrets,
source, installers or release artifacts. Rotate previously disclosed Website
credentials in Ely.by and use the public Desktop registration for new releases.

Users of a correctly built release simply click Sign in with Ely.by; no developer
keychain, environment variables or application setup is required on their computer.

For source development, `HORIZON_ELY_CLIENT_ID` can be supplied when running Cargo
and will be compiled into that build. A runtime override takes precedence. The
optional `account ely-configure` command accepts public `client_id` and optional
loopback `redirect_uri` on stdin, refuses `client_secret`, and is not part of the
normal installed-user flow. Its port is replaced by an OS-assigned free port.
A legacy local application record is not needed by a configured release.

`horizon-launcher --json account ely-status` prints only the effective and bundled
public ID, PKCE method and flow. A missing ID reports a release configuration error;
`invalid_client` reports that the maintainer must use a public Desktop registration,
rather than asking the player for a secret. Provider error descriptions are never
reflected into diagnostics. A refresh failure preserves the existing selected
account; an invalid/expired grant asks the player to sign in again.

## Provider support and verification

The older [OAuth guide](https://docs.ely.by/en/oauth.html) describes Website clients
and is incomplete for Desktop apps. The live
[discovery document](https://account.ely.by/.well-known/openid-configuration)
advertises S256 and token authentication method `none`.

We inspected the official Apache-2.0 Ely.by implementations as protocol references,
not as copied implementation code:

- [accounts at d4b7f3e](https://github.com/elyby/accounts/tree/d4b7f3eff3572de5f917968321ddc6c007474da0): public Desktop client authentication, loopback redirects, discovery and PKCE tests.
- [accounts-frontend at 7ab69d0c](https://github.com/elyby/accounts-frontend/tree/7ab69d0c7d258538f8560df7ad209fe8becd0620): forwarding authorization parameters, including PKCE, through browser validation/completion.
- [RFC 7636](https://www.rfc-editor.org/rfc/rfc7636): S256 algorithm and independent test vector.

`python tools/check_ely_oauth.py` checks discovery, rejects a registration that does
not require PKCE, verifies S256/loopback authorization validation, checks that `plain`
is rejected, and submits an intentionally invalid code to check secret-free client
authentication. It never requests or receives a real user token. This preflight is
**not an interactive end-to-end sign-in test**. Before calling a release verified,
install its actual setup EXE on clean Windows, complete browser consent, check the
selected profile, restart the launcher and verify refresh. The maintainer must
perform that check with their registered Desktop ID and a real test account.

## Automatic installation and file sources

Ely.by authenticates the player identity and supplies the session and skin
for compatible multiplayer servers. A fresh successful Ely.by sign-in can
authorize the launcher to fetch missing game files from the official Minecraft
URLs. A remembered/offline Ely.by session is enough to play an installed game,
but it never authorizes a new download. This is a provider authentication
decision, not a claim that the Ely.by account owns a Microsoft Minecraft
licence.

Minecraft files come from the official URLs in the version manifest; Java
comes from the configured official runtime sources. The publicly documented
Ely API does not expose a complete Minecraft distribution mirror. The launcher
does not label Mojang downloads as Ely.by downloads or invent replacement CDN
endpoints.

The updated Horizon Rust client reads Ely.by sessions directly through its
provider-specific authentication discovery endpoints. It validates Ely.by
texture hosts separately from Mojang texture hosts. No authlib-injector Java
agent is required for the Rust client. Keep the matching updated client beside
the launcher; an older upstream client without Ely.by session support cannot
authenticate an Ely.by account.

Imported Minecraft: Java Edition instances still use the separately verified
authlib-injector 1.2.8 Java agent, and the launcher adds it only when an Ely.by
account is selected. A fresh Ely.by sign-in can also authorize the download of
missing files from the official Minecraft manifest; an offline token cannot.

To build and publish the Windows launcher and matching client from your fork,
use the [ElyHorizon GitHub Actions release workflow](elyhorizon-releases.md).

## Accounts, servers and CLI

The account switcher supports Microsoft and Ely.by together. `accounts.json`
uses `ely:<undashed UUID>` for an Ely launcher's identity; games receive the real
UUID. The `owner` flag continues to mean Microsoft ownership, not Ely sign-in.
Old Ely Yggdrasil sessions remain refreshable; re-signing uses browser OAuth.

`horizon-launcher account ely-sign-in` prints the authorization URL and waits
for the browser. Existing `account select`, `refresh`, `session` and `sign-out`
commands accept the namespaced account ID. CLI/MCP account lists expose only
public provider, UUID and authentication status, never tokens.

Sign out removes local credentials even while offline. Ely does not document
OAuth token revocation; revoke the app in your Ely account's applications page
to end its remote access. Legacy Yggdrasil sessions use `/auth/invalidate`.

Ely accounts join servers configured for Ely.by, rather than Microsoft-only
online servers. For a Horizon server set `HORIZON_AUTH_PROVIDER=elyby`, keep
`online-mode=true`, and set `enforce-secure-profile=false`: Ely does not issue
Mojang secure-chat certificates. Authentication never falls back between
identity providers.

Protocol references (documentation only):

- https://docs.ely.by/en/oauth.html
- https://docs.ely.by/en/minecraft-auth.html
- https://docs.ely.by/en/skins-system.html
- https://docs.ely.by/en/authlib-injector.html

## Diagnostics and clean-install checks

See [the 0.2.2 stabilization report and verification checklist](elyhorizon-0.2.2-verification.md).
The configured public ID for new builds is `elyhorizondesktop`, supplied through the existing
Actions Variable `HORIZON_ELY_CLIENT_ID`. On 2026-11-08 the provider rejected that exact ID
with HTTP 401 `invalid_client`; this is distinct from the older spelling used in the historical
verification above. No fallback to another application's ID or secret is performed.

A callback now receives **Login successful! Returning to ElyHorizon...** only after token exchange,
profile validation, expected-account checks and account persistence succeed. The GUI restores its
existing window once for the completed Ely login. Windows uses `ShowWindowAsync`,
`SetForegroundWindow` and taskbar attention without input simulation; macOS/Linux use the window
backend's activation/attention APIs. OS/compositor focus restrictions still apply, especially under
Wayland. A failed callback, declined login or failed save does not request activation.

The profile parser accepts the documented `uuid` and `username` fields, including existing
one/two-character Minecraft names. Malformed profiles, HTTP errors, interrupted responses and
network failures have separate diagnostics. Untrusted response bodies and secret URL parameters
are never copied into error messages. OAuth token POSTs are not automatically replayed.
