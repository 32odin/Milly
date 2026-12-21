# Installing plugins from GitHub

Settings → Plugins can install a `.millypack` directly from a GitHub Release.
The vault stays the source of truth: after installation the plugin runs offline
like any other vault pack.

## Installing

1. Open **Settings → Plugins → GitHub**.
2. Enter `owner/repo` or a URL such as
   `https://github.com/owner/repo`.
3. For a private repository, save a GitHub token in the masked field. A token is
   optional for public repositories. It is stored encrypted on this machine and
   never written to the vault.
4. Press **Check repository**. Milly selects the newest published release whose
   `.millypack` manifest accepts the current plugin API. If that release has no
   compatible package, the next older compatible release is offered and the
   skipped tag is shown.
5. If the release contains several `.millypack` files, choose one from the list.
6. Review the confirmation: repository, release, plugin id/name/version,
   permissions, SHA-256 and signature status. Press **Install from GitHub**.
   If the manifest requests dangerous permissions (`vault_write`, `network`,
   `filesystem`, `microphone`) the install (and any update adding them or
   missing a safe-mode grant) asks for one explicit danger confirmation; after
   confirmation safe-mode profiles grant the permissions in `vault.toml` and
   enable the pack. Permission-free packages install in one click.

Only GitHub **Releases** are used. Drafts, prereleases, arbitrary branches and
tags that are not releases are ignored.

## Signatures and trust

GitHub is a distribution source, not a trust authority. The package still has
to pass the same manifest, API-version, archive and atomic-install checks as a
catalog package.

- No signature file: the package is marked **Not signed** and requires explicit
  confirmation.
- A `<asset-name>.minisig` release asset is treated as a detached minisign
  signature over the raw `.millypack` bytes. If a trusted minisign key is
  configured in Settings, a matching signature is verified; a mismatching
  signature blocks installation.
- If a signature exists but no trusted key is configured, it is marked
  **Signature not verified** and requires explicit confirmation.

The **Require signatures** switch stays a policy for catalog packages. It does
not block GitHub releases; the GitHub confirmation always shows the actual
signature status.

## Updates and rollback

Installed GitHub plugins show **GitHub** as their source and link to the
repository. Open the plugin page and press **Check for updates**. A newer release
is shown only after an explicit check, and updating requires the same
confirmation as a fresh install. Milly never updates a plugin in the
background.

If a previous package is in the app cache, the plugin page also offers
**Roll back**. Rollback restores the complete pack, its assets and its GitHub
source metadata (repository, tag and commit).

## Publishing a pack

1. Build a portable `.millypack` containing `manifest.toml`, `main.lua` and
   `assets/**`.
2. Optionally sign the raw archive with minisign and attach the signature as
   `<name>.millypack.minisig`.
3. Create a GitHub Release and attach the `.millypack` (and optional signature
   file).
4. Keep `api_version` in the manifest compatible with the Milly version you
   support. Older releases are only used when newer ones are incompatible.

The manifest may include optional `author`, `repo`, `homepage` and
`funding_url` metadata (API v4). The installer records the GitHub repository,
release tag, resolved commit and asset SHA-256 in the vault's
`.milly/plugins.lock`.

## Caches and limits

- Release and commit JSON responses are cached with ETags in the app data
  directory; conditional requests avoid consuming GitHub API rate limit.
- The package cache keeps the current and one previous version for rollback.
- **Clear cache** clears both the package cache and the GitHub API cache.
- Without a token, GitHub allows only a small number of API requests per hour.
  When that limit is reached Milly shows an explicit message; adding a token
  raises the limit and is required for private repositories.

## Related

- [32odin/milly-extras](https://github.com/32odin/milly-extras) - official
  catalog, curated themes, presets and publishing tooling.
- [PLUGIN-CATALOG.md](PLUGIN-CATALOG.md) - catalog packages and installation.
- [LUA-PLUGINS.md](LUA-PLUGINS.md) - manifest, Lua API and pack assets.
- [ADR-0033](adr/ADR-0033-github-plugin-source.md) - GitHub source design.
