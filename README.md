# Service Worker Storage X-ray

Read-only MVP for analyzing Microsoft Edge storage quota and Service Worker
snapshots.

## Setup

```bash
npm install
cd engine && cargo test
```

## Offline Analysis

```bash
mkdir -p out
cp fixtures/raw.json out/raw.json
bin/swsx --skip-collect
```

## Real Collection

Close Microsoft Edge before collecting. By default, the tool scans the Edge User Data
directory at `$HOME/Library/Application Support/Microsoft Edge` and outputs to `./out`:

```bash
bin/swsx
```

To analyze a different profile:

```bash
bin/swsx --profile /path/to/other/profile
```

The MVP does not clear browser data, kill browser processes, or run destructive
Chrome DevTools Protocol commands. Cleanup output is guidance only.
