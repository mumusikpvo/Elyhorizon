# Upstream relocation and migration gate

Assessment date: 2026-12-10

## Canonical upstream has moved

The current Horizon project is now hosted at:

- https://gitlab.com/horizon-rust/horizon
- GitLab project ID: `89912221`
- Project creation date shown by GitLab: 2026-12-04
- Main was actively changing on 2026-12-10; the repository page showed commit `9d34ec81` and merge request `!21417` as the latest update when checked.

The old GitHub repository is not a reliable canonical source for current development. GitLab's main tree shows active work in `launcher/`, `crates/`, `packaging/`, and `tests/`, including recent changes to signed release installation and launcher behavior.

## License consequence

The current upstream README and LICENSE state that Horizon's original work is now GNU LGPL-3.0-or-later. Code merged before the move from MIT remains available under MIT; dependencies retain their own licenses.

A port that imports post-move upstream code must preserve the applicable license notices and cannot simply keep treating all imported code as MIT. Before publishing a rebased Elyhorizon distribution, review the exact source history and update license/third-party notices accordingly.

## What was rechecked in this fork

The current `mumusikpvo/Elyhorizon` main branch still contains Ely.by-specific code, including:

- `launcher/src/account/ely.rs`
- `launcher/src/account/ely/oauth.rs`
- `launcher/src/ely_page.rs`
- Ely.by session handling in `crates/horizon-client-render/src/auth.rs`

The existing integration design remains relevant as a description of the old GitHub-era upstream API, but its references to the old upstream account UI and session implementation must be revalidated against GitLab main before any source port.

## Blocking condition

The available GitHub connection can read and write the user's GitHub fork, but it cannot fetch GitLab repository files. The current execution environment also cannot resolve `gitlab.com` for a source checkout. The public GitLab project page and indexed repository metadata are visible, but that is not enough to safely edit Rust files or compile against the current APIs.

Therefore:

- Do not merge the old GitHub upstream ref into the fork.
- Do not copy the old account, backend, main, auth, or skin files wholesale.
- Do not claim a source port or working build based on documentation or search snippets.
- Keep the existing work branch isolated and `main` untouched until a complete GitLab source checkout is available.

## Next safe implementation gate

Obtain a complete checkout of `https://gitlab.com/horizon-rust/horizon` at a recorded main commit, then:

1. Compare the old fork's Ely.by implementation against the exact GitLab source.
2. Port account persistence and secret storage with backward-compatible Microsoft migration.
3. Port Ely.by OAuth, account UI, Java session handoff, and authlib-injector launch integration.
4. Port textures through the current skin resolver and its URL validation boundary.
5. Reconcile licensing and packaging workflows.
6. Run formatting, clippy, Rust tests, and Windows/Linux/macOS release checks before publishing.

## Status

This file records a newly discovered upstream-host and licensing change. It does not represent a source-code integration. No build or runtime verification is claimed.
