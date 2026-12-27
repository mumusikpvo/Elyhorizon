# Ely.by and Offline Mode in Elyhorizon

Elyhorizon has two independent game identity modes:

- **Ely.by** — sign in from Settings → Account. The launcher opens the browser using OAuth 2.0 with PKCE and the local callback `http://127.0.0.1:38467/oauth/ely`. The built-in Horizon client uses Ely.by's session service. External Java Edition instances use the pinned authlib-injector 1.2.8 Java agent, downloaded on first launch and checked against its pinned SHA-256 digest.
- **Offline Mode** — choose a local player name (1–16 ASCII letters, numbers or underscores). No account or authentication token is required. If the game files are not already installed, their first download still needs an internet connection. The launcher generates the same deterministic offline UUID format used by vanilla Minecraft.

Mojang's public game metadata and game files can be downloaded in either mode. Offline Mode cannot join servers that require authenticated accounts. Ely.by can join servers configured for Ely.by authentication; vanilla Mojang-authenticated servers may require a matching authentication setup.

A release build needs only the public Ely.by Desktop application ID in `HORIZON_ELY_CLIENT_ID`, with the redirect address `http://127.0.0.1:38467/oauth/ely`. No Microsoft application ID or client secret is required.
