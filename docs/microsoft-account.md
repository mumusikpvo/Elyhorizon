# Microsoft account sign-in (retired)

Microsoft sign-in and the Microsoft ownership gate have been removed from Elyhorizon.

New launches use one of two independent identity modes selected in **Settings → Account**:

- **Ely.by** — browser OAuth 2.0 with PKCE and Ely.by session authentication.
- **Offline Mode** — a local player name and deterministic offline UUID, with no account or token.

Legacy Microsoft account records and secret-store migration code remain temporarily for compatibility with older installations. They are not used to authorize or launch games. The old `account sign-in` CLI command is hidden and disabled, and the release workflow no longer requires `HORIZON_MSA_CLIENT_ID`.

See [Ely.by and Offline Mode](elyby-account.md) for current setup and behavior.
