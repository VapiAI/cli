# Releasing

The replacement targets `1.0.0`, a breaking major over the Go CLI's 0.2.x
releases. Once automatic tagging is configured, merging a new Cargo version
to `main` queues a release after verification passes.
The agreed direction is **OAuth authentication and Fern-managed publishing**.
There is no repository-owned npm/release workflow fallback.

## OAuth setup and release gate

The shared `cli-sdk` group uses CLI generator 0.71.3 to generate
public-client authorization-code login with PKCE and automatic refresh.
`auth-schemes`, `api.auth`, and the matching OAuth OpenAPI security scheme are
configured together; no handwritten Rust auth or embedded client secret is used.

The production WorkOS application is **CLI PKCE**, a public first-party client.
Its issuer is shared with MCP. The CLI signs in directly using its own client ID
and a PKCE challenge. It does not use the MCP exchange client or its secret.

| Setting | Production value |
| --- | --- |
| Public client ID | `client_01M8SKAN9YC64JF3R6HT78MAXA` |
| Issuer | `https://auth.mcp.vapi.ai` |
| Authorize / token | Issuer plus `/oauth2/authorize` / `/oauth2/token` |
| Requested scopes | `openid offline_access` |
| API resource and default API | `https://api.vapi.ai` |
| Callbacks | `http://127.0.0.1:8484/callback`, `:8485/callback`, `:8486/callback` |

Keep the public client in sync with the API's `WORKOS_CONNECT_CLI_CLIENT_ID`.
When rotating registrations, update both Fern input files, regenerate, and verify
the new production values before changing the release guard.

Before release, validate login, org selection, authorized reads, automatic refresh,
logout, wrong audience/client, permission denial and org isolation. Track evidence
on [PAL-1311](https://linear.app/vapi/issue/PAL-1311/replace-the-vapi-cli-with-a-fern-generated-oauth-beta).

## Fern-managed distribution

The publishing preview succeeded after Fern organization access and the Fern
GitHub App installation for `VapiAI/cli` were approved. The current preview uses Fern CLI 5.235.0 and generator 0.71.3.

| File | Behavior |
| --- | --- |
| `.github/workflows/ci.yml` | Checks builds on pushes; version tags build and publish five npm platform packages, then the launcher |
| `.github/workflows/release.yml` | Plans releases on PRs; version tags build archives/installers, create or update the GitHub Release, and update Homebrew for stable releases |
| `dist-workspace.toml` | cargo-dist targets, installers, Homebrew tap and formula |

The npm launcher and platform package manifests are generated inside `ci.yml`
at release time. They are not separate checked-in npm package files. npm Linux
packages use musl; GitHub Release artifacts include both GNU and musl builds.

Generation is configured in the `cli-sdk` group of
[`VapiAI/docs`](https://github.com/VapiAI/docs/blob/main/fern/apis/cli/generators.yml),
alongside the server SDKs. Run its **Release CLI** workflow with a version to
open a generated pull request here. It refreshes runtime and publishing files;
Fern Replay preserves the runtime and publishing customizations.
`.fernignore` retains request attribution and the repository-owned docs and checks. No CLI-specific API snapshots are needed.

For a local publishing preview, run from the docs checkout:

```bash
fern generate --api cli --group cli-sdk --version 1.0.0 --preview
```

Keep `verify.yml` for repository checks and automatic tagging, and keep Fern's
generated publishing workflows. Complete the release gates before merging a
generation PR that changes the Cargo version.

### Release gates

Both generated tag workflows run `python3 scripts/check-release.py` before
publishing. Run it locally and verify the compiled binary with `vapi --spec-raw`.
The guard checks the production client, issuer endpoints, resource on each OAuth
step and embedded API configuration. Verify Linux, macOS and Windows CI on the
release commit.

1. Complete live OAuth acceptance above. Before
   switching an installed beta from staging to production, run `vapi auth logout`
   for every saved profile: credential slots are profile-scoped, not keyed by
   issuer/client. Logout removes local credentials; it does not revoke the
   authorization remotely. Test refresh with a locked/denied credential store:
   a rotated token that cannot be saved requires unlocking it and logging in
   again; the CLI must show that recovery path without printing tokens.
2. Resolve the generated publishing credential boundary before enabling npm
   trusted publishing. In `ci.yml`, the platform publish jobs grant
   `id-token: write` during Rust compilation; they also execute third-party
   setup actions and, for stable releases, `npx semver`. This does not preserve
   PR #18's separation of build/packing from a minimal privileged publisher.
   The generated release workflow also grants write permissions to planning
   and build jobs. Review these permissions before tagging.
3. Bootstrap the five npm platform packages if still absent, then configure
   trusted publishing for all six packages. The public registry currently has
   `@vapi-ai/cli` at `latest: 0.2.1`; the five platform names returned 404.
   Their names are `@vapi-ai/cli-{linux-x64,linux-arm64,darwin-x64,darwin-arm64,win32-x64}`.
   Use owner `VapiAI`, repository `cli`, workflow `ci.yml`, and no environment
   for the workflow as currently generated. Recheck these values after the
   credential-boundary fix. Creating packages is a publishing action; this
   preview did not do it.
4. Configure `HOMEBREW_TAP_TOKEN` with tap write access, or configure Fern's
   GitHub App distribution option and regenerate. Reconcile the tap's old
   formula/cask entries with `Formula/vapi-cli.rb` before the stable rollout.
5. Before the first stable tag, update and verify the hosted `install.sh` and
   `install.ps1`, the old npm launcher's `install.js`, and the old `vapi update`
   path. They use `releases/latest` and Go-era `cli_<OS>_<arch>` asset names;
   cargo-dist uses different asset names. A stable release changes that latest
   pointer and can break existing installers. Beta prereleases do not replace
   it. The installer/tap transition is separate release work, not implemented
   by this generated preview.
6. Validate release builds on the target runners. npm and cargo-dist build
   independently; cargo-dist enables `rustls` explicitly while the npm build
   uses target defaults, so matching profile names alone do not establish
   byte-identical artifacts. macOS signing in `release.yml` requires all three
   `CODESIGN_*` secrets; without them those artifacts stay unsigned.

### Automatic release tags

After completing the release gates, add `VapiAI/cli` to the SDK release
GitHub App installation. Make the `SDK_RELEASE_APP_ID` and
`SDK_RELEASE_APP_PRIVATE_KEY` Actions secrets available to this repository.
The app needs Contents read and write and permission to create version tags
under the repository's rules. The workflow requests a short-lived token
scoped to the CLI repository. GitHub suppresses downstream tag-push workflows
when the push uses the default `GITHUB_TOKEN`.

On pushes to `main`, `verify.yml` compares the `[package].version` in
`Cargo.toml` before and after the push. After verification passes, it runs the
production release guard and pushes `v<version>` at the verified commit if the
version changed and has no existing tag. That push starts the GitHub Release
and npm publishing workflows. The release app must be configured before an
automatic release can create a tag.

For a version already on `main` when this automation is enabled, push the
matching tag manually at the verified release commit after completing the
gates. If publishing fails after the tag exists, rerun the failed publishing
workflow jobs.

The beta's npm dist-tag is `beta`, so it does not replace `latest`. Stable
backports use `backport`; other prereleases use their first identifier.
Homebrew skips prereleases. No package, tag or GitHub release was published
while preparing this draft.

See [Fern publishing](https://buildwithfern.com/learn/cli-generator/get-started/publishing)
and [Fern OAuth support](https://buildwithfern.com/learn/cli-generator/get-started/authentication).
