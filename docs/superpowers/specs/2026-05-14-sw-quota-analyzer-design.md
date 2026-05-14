# SW-Quota-Analyzer MVP Design

## Goal

Build a conservative end-to-end MVP for analyzing Microsoft Edge Service Worker
and storage quota usage.

The tool must collect read-only browser-internal snapshots, parse them into a
normalized model, correlate quota usage with Service Worker and extension data,
and print a terminal report with cleanup suggestions. It must not clear data,
modify browser state, or run destructive Chrome DevTools Protocol commands.

## Scope

The MVP includes:

- A Bash driver that orchestrates environment checks, collection, and analysis.
- A Node.js collector using `playwright-core` and a persistent Edge context.
- A Rust analysis engine that reads `raw.json`, parses captured DOM snapshots,
  normalizes storage usage, correlates records, detects risks, and prints a CLI
  report.
- A checked-in fixture for offline parser and analysis tests.

The MVP excludes:

- Automatic profile copying.
- Automatic data cleanup.
- Direct CDP write operations.
- Browser support beyond Microsoft Edge-compatible Chromium internals.
- A graphical interface.

## Architecture

The implementation is split into three runtime layers plus test fixtures:

- `bin/sw-quota-analyzer`: Bash entrypoint.
- `collector/collect.mjs`: Playwright-based snapshot collector.
- `engine/`: Rust CLI crate for parsing, analysis, and reporting.
- `fixtures/raw.json`: representative captured data for offline tests.

Data flows in one direction:

1. The Bash driver prepares an output directory and validates arguments.
2. The Node collector writes `out/raw.json`.
3. The Rust engine reads `out/raw.json` and writes a terminal report.

The collector and engine communicate only through JSON. This keeps privileged
browser access isolated from parsing and analysis logic.

## CLI Behavior

The main command is:

```bash
bin/sw-quota-analyzer --profile /path/to/Edge/User\ Data --out out
```

Supported MVP options:

- `--profile <path>`: required for real collection.
- `--out <dir>`: optional, defaults to `out`.
- `--top <n>`: optional, defaults to `10`.
- `--threshold <bytes|MiB|GiB>`: optional bloat threshold, defaults to `500MiB`.
- `--skip-collect`: run the Rust engine against an existing `raw.json`.
- `--dry-run`: validate collector launch arguments without opening Edge pages.

If Edge appears to be running against the same profile, the Bash driver prints a
warning and exits before collection. The MVP does not force-close processes and
does not automatically copy the profile.

## Collection Design

The collector uses `playwright-core` and `launchPersistentContext` with the
provided Edge user data directory.

Runtime choices:

- `headless: false`, because Chromium internal pages can restrict headless
  access.
- `ignoreDefaultArgs: ['--disable-extensions']`, so extension-related data can
  be visible.
- Browser executable is discovered from common Edge paths or accepted through an
  environment variable later if needed.

Captured tasks:

- `edge://quota-internals`: capture the full DOM and attempt to read structured
  in-page data if available.
- `edge://serviceworker-internals`: capture the full DOM of registrations and
  statuses.
- `edge://extensions`: capture the full DOM for extension ID-to-name mapping.

Each page wait uses content-based readiness checks, such as waiting for known
table text or non-empty body content. If structured extraction fails, DOM capture
still succeeds so the Rust parser can operate on snapshots.

The collector writes one JSON file:

```json
{
  "capturedAt": "2026-05-14T00:00:00.000Z",
  "browser": "edge",
  "pages": {
    "quotaInternals": { "url": "edge://quota-internals", "html": "..." },
    "serviceWorkerInternals": { "url": "edge://serviceworker-internals", "html": "..." },
    "extensions": { "url": "edge://extensions", "html": "..." }
  }
}
```

## Parsing Design

The Rust engine parses `raw.json` with `serde` and DOM snapshots with `scraper`.

The parser produces normalized records:

- `QuotaRecord`
  - `storage_key`
  - `origin`
  - `usage_bytes`
  - `cache_storage_bytes`
  - `raw_source`
- `ServiceWorkerRecord`
  - `scope`
  - `origin`
  - `status`
  - `is_active`
- `ExtensionRecord`
  - `id`
  - `name`

Normalization rules:

- Usage values are converted to bytes.
- Binary units use powers of 1024 when parsing `KiB`, `MiB`, and `GiB`.
- Decimal units use powers of 1000 when parsing `KB`, `MB`, and `GB`.
- Origins are derived from URLs when possible and represented as
  `scheme://host[:port]`.
- `chrome-extension://<id>` records are classified as extensions.
- `http://` and `https://` records are classified as websites.

When a DOM shape is unknown, the parser keeps enough raw text in diagnostics to
explain what could not be parsed, but the report continues with any records that
were parsed successfully.

## Analysis Design

The engine correlates records by normalized origin or storage key.

Risk rules:

- Orphaned storage: `usage_bytes > 0` and no active matching Service Worker.
- Bloat risk: `cache_storage_bytes / usage_bytes > 0.90` and
  `usage_bytes >= threshold`.
- Extension residue: an extension-origin quota record whose extension ID is not
  present in the captured extension map.

The analyzer is intentionally heuristic. The report must label findings as
"risk" or "candidate" instead of proving that data is safe to delete.

## Reporting Design

The Rust CLI prints:

- Summary counts and total parsed usage.
- Top N storage consumers.
- Orphaned storage candidates.
- Cache bloat risk candidates.
- Extension residue candidates.
- Cleanup guidance as text.

Cleanup suggestions are documentation only. A suggestion may include an example
CDP-style expression or browser settings path, but the MVP never executes it.

Example guidance format:

```text
Suggested action: inspect and clear site data for https://example.com from Edge settings.
CDP reference only: Storage.clearDataForOrigin(origin: "https://example.com", storageTypes: "all")
```

## Error Handling

The Bash driver handles:

- Missing `node`, `npm`, or Rust binary.
- Missing profile path.
- Edge process lock warnings.
- Collector or engine non-zero exits.

The collector handles:

- Missing Edge executable.
- Navigation or readiness timeout per internal page.
- Partial page capture.

The engine handles:

- Invalid JSON.
- Missing page snapshots.
- Unrecognized DOM tables.
- Invalid or unsupported units.

Errors that prevent useful output exit non-zero. Partial parse failures are
reported as warnings and do not stop analysis if at least one useful record is
available.

## Testing

Rust tests cover:

- Unit conversion.
- Origin normalization.
- Extension ID parsing.
- Orphaned storage rule.
- Bloat ratio rule.
- Fixture-based `raw.json` parsing.

Collector testing is limited in the MVP because it depends on local Edge state.
The collector must support `--dry-run` so argument handling and environment
validation can be exercised without opening browser pages.

## Safety Constraints

The MVP must remain read-only:

- No profile deletion.
- No cache deletion.
- No direct cleanup command execution.
- No force-kill of Edge processes.
- No automatic profile cloning.

If future versions add cleanup automation, that must be designed and reviewed as
a separate feature.

## Acceptance Criteria

- Running with `--skip-collect` against `fixtures/raw.json` prints a report.
- Rust tests pass.
- The Bash driver can call the collector and engine in sequence.
- Collector output conforms to the documented `raw.json` shape.
- Report includes Top N, orphaned storage candidates, bloat risk candidates, and
  extension residue candidates.
- No command path performs destructive browser operations.
