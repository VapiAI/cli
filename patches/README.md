# Vapi customizations to Fern CLI 0.71.3

Start with the [generation instructions](../DEVELOPMENT.md#generate). The
`cli-sdk` group in VapiAI/docs configures PKCE, profiles, command names,
wire tests and distribution. It supplies six columns for the board layout
example because the API requires exactly six. Keep examples in the source
so regeneration also fixes the negative wire tests.

Fern reapplies the following changes from `.fern/replay.lock` on top of the
generated code. The two patch files here are reference copies. Applying
them again would duplicate the changes.

| Area | Vapi behavior | Verification |
| --- | --- | --- |
| Schema discovery | Reuse definitions when expanding nested API types in schema and JSON help. | Run `scripts/check-performance.py` against a release build. |
| Attribution | Pass the parsed command to the HTTP client. The HTTP implementation itself is preserved by `.fernignore`. | Run `scripts/smoke-test.py` against the debug build. |
| OAuth | Accept a temporary `VAPI_TOKEN`, use Fern’s credential lock when saving logins and remove Fern branding from browser callbacks. | Run `cargo test --locked --lib auth::` and the smoke tests. |
| Publishing | Block public tags that still target staging and bundle both licenses and NOTICE in the six npm packages. | Run `python3 scripts/test-release.py` and `python3 scripts/test-packaging.py`. |

## Authentication

`VAPI_TOKEN` supplies an OAuth access token for headless commands without
saving it. The CLI ignores the old `VAPI_API_KEY` variable.

Fern 0.71.3 handles concurrent refreshes, logout and fresh credential reads.
It also generates the Windows tests with JSON-escaped file references and
native skill paths. Neither needs a Vapi lockfile implementation or test patch.

Fern checks for a changed credential before writing a refreshed token, but
login can still write between that check and the save. Vapi uses Fern's
`lock_credential` for the final login write (PKCE, device code, pasted token
and environment import). The browser and network calls stay outside the lock.
Remove these calls once Fern coordinates login writes too. A failed save
after rotation tells the user to unlock the store and sign in again.

## What to check on upgrades

Compare fresh output with the repository, including `src/http.rs`. Replay
rejects that file's embedded test certificate, so merge upstream changes to
it explicitly. Verify the retained changes after a second generation and
remove a patch when Fern provides equivalent behavior.

As of 0.71.3 Fern's own root help lists `VAPI_OUTPUT` and
`VAPI_USER_AGENT_SUFFIX`. Scoped help points to `vapi --help` and command
help names `VAPI_RETRIES`. We keep the generated help text. The bounded
schema renderer in `src/openapi/help.rs` still handles JSON discovery.
Machine-readable errors on stdout also come from Fern. Check the exit status
before consuming a command's output.

## Schema reference expansion (CLI generator 0.71.3)

`fern-cli-0.71.3-schema-refs.patch` fixes unbounded memory growth in scoped
schema discovery, including `vapi assistants list --schema` and
`vapi assistants create --schema`. The original renderer recursively inlines
every named reference. Its cycle guard prevents infinite recursion along one
path, but shared types are expanded again in every sibling branch. A small
schema graph can therefore produce an exponentially large output tree.

The patched renderer keeps the response root and input flag metadata inline.
Nested named types use local `$ref` URI fragments into a shared `$defs` table
at the operation document's root. An iterative worklist renders each reachable
named definition once, preserving recursive types without truncating them.
Consumers must resolve references against the complete returned document.
Root and group command catalogs retain their existing format.

The patch includes regressions for a shared acyclic graph, mutually recursive
request and response types, self-references, and escaping reference names. Run these checks.

```bash
cargo test --locked --lib openapi::help::tests
cargo build --locked
./target/debug/vapi assistants list --schema
./target/debug/vapi assistants create --schema
```

Schema discovery requires no login or API requests.

`python3 scripts/check-performance.py` checks the release CLI's schema discovery
time, OS-reported peak resident memory, and output size. Build with
`cargo build --release --locked` first. It runs in Linux CI and supports Linux
and macOS locally. These checks continue to apply after the patch is replaced
by an upstream fix.

## Vapi client attribution (CLI generator 0.71.3)

`fern-cli-0.71.3-vapi-client.patch` adds Vapi's first-party attribution to the
HTTP client for the `vapi` binary:

```text
X-Vapi-Client: cli/<version>; command=assistants_list[; ci]
User-Agent: vapi-cli/<version>
```

The version comes from `CARGO_PKG_VERSION`, keeping it synchronized with
`--version` without a second version constant. Command tokens are joined from
clap's resolved subcommand names with underscores; argument values are excluded.
The token is omitted if it does not meet the API's lowercase ASCII token and
64-character limit. A truthy `CI` variable (`1`, `true`, `yes`, or
`on`, case insensitive) adds the bare `ci` flag.

Fern still composes the User-Agent and optional downstream suffix. No
`X-Vapi-Source` header is added. This customization derives the header's version
and invocation metadata at runtime.
Replace it with generator configuration when that supports these values.

`scripts/smoke-test.py` checks the actual GET, POST, and DELETE request headers,
retry attribution, CI detection, and suffix precedence
against a local HTTP server.
