# SW-Quota-Analyzer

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
bin/sw-quota-analyzer --skip-collect --out out
```

## Real Collection

Close Microsoft Edge before collecting, then pass the Edge User Data directory:

```bash
bin/sw-quota-analyzer --profile "$HOME/Library/Application Support/Microsoft Edge" --out out
```

The MVP does not clear browser data, kill browser processes, or run destructive
Chrome DevTools Protocol commands. Cleanup output is guidance only.
