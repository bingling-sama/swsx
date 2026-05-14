import { chromium } from 'playwright-core';
import { existsSync } from 'node:fs';
import { mkdir, writeFile } from 'node:fs/promises';
import path from 'node:path';

const args = parseArgs(process.argv.slice(2));

if (args.help) {
  printHelp();
  process.exit(0);
}

if (!args.profile) {
  console.error('Missing required --profile <path>');
  process.exit(2);
}

const outDir = args.out ?? 'out';
const outputPath = path.join(outDir, 'raw.json');
const executablePath = args.edgePath ?? process.env.EDGE_PATH ?? findEdgeExecutable();

if (!existsSync(args.profile)) {
  console.error(`Profile path does not exist: ${args.profile}`);
  process.exit(2);
}

if (!executablePath || !existsSync(executablePath)) {
  console.error('Could not find Microsoft Edge executable. Set EDGE_PATH or pass --edge-path.');
  process.exit(2);
}

if (args.dryRun) {
  console.log(`Dry run OK: profile=${args.profile}`);
  console.log(`Dry run OK: edge=${executablePath}`);
  console.log(`Dry run OK: out=${outputPath}`);
  process.exit(0);
}

await mkdir(outDir, { recursive: true });

const context = await chromium.launchPersistentContext(args.profile, {
  executablePath,
  headless: false,
  ignoreDefaultArgs: ['--disable-extensions'],
});

try {
  const pages = {
    quotaInternals: await capturePage(context, 'edge://quota-internals'),
    serviceWorkerInternals: await capturePage(context, 'edge://serviceworker-internals'),
    extensions: await capturePage(context, 'edge://extensions'),
  };

  const payload = {
    capturedAt: new Date().toISOString(),
    browser: 'edge',
    pages,
  };

  await writeFile(outputPath, `${JSON.stringify(payload, null, 2)}\n`, 'utf8');
  console.log(`Wrote ${outputPath}`);
} finally {
  await context.close();
}

async function capturePage(context, url) {
  const page = await context.newPage();
  await page.goto(url, { waitUntil: 'domcontentloaded', timeout: 30_000 });
  await page
    .waitForFunction(
      () => document.body && document.body.innerText.trim().length > 0,
      null,
      { timeout: 10_000 },
    )
    .catch(() => undefined);

  const structured = await page
    .evaluate(async (currentUrl) => {
      const keys = Object.keys(window).filter((key) => /quota|service|extension/i.test(key));
      const extensions = currentUrl.includes('extensions') ? await readExtensions() : [];
      return { windowKeys: keys, extensions };

      async function readExtensions() {
        const chromeApi = globalThis.chrome;
        if (!chromeApi) return [];

        for (const read of [readFromManagement, readFromDeveloperPrivate]) {
          try {
            const records = await read(chromeApi);
            if (Array.isArray(records) && records.length > 0) {
              return records
                .map((record) => ({
                  id: record.id,
                  name: record.name ?? record.manifest?.name ?? record.shortName,
                }))
                .filter((record) => record.id);
            }
          } catch {
            // Internal browser pages expose different APIs across Edge versions.
          }
        }

        return [];
      }

      function readFromManagement(chromeApi) {
        if (!chromeApi.management?.getAll) return Promise.resolve([]);
        return new Promise((resolve) => chromeApi.management.getAll(resolve));
      }

      function readFromDeveloperPrivate(chromeApi) {
        if (!chromeApi.developerPrivate?.getExtensionsInfo) return Promise.resolve([]);
        return new Promise((resolve) => chromeApi.developerPrivate.getExtensionsInfo(resolve));
      }
    })
    .catch((error) => ({ error: String(error) }));

  const html = await page.content();
  await page.close();
  return { url, html, structured };
}

function parseArgs(values) {
  const result = {};
  for (let index = 0; index < values.length; index += 1) {
    const value = values[index];
    if (value === '--help') result.help = true;
    else if (value === '--profile') result.profile = values[++index];
    else if (value === '--out') result.out = values[++index];
    else if (value === '--edge-path') result.edgePath = values[++index];
    else if (value === '--dry-run') result.dryRun = true;
    else {
      console.error(`Unknown argument: ${value}`);
      process.exit(2);
    }
  }
  return result;
}

function findEdgeExecutable() {
  const candidates = [
    '/Applications/Microsoft Edge.app/Contents/MacOS/Microsoft Edge',
    '/Applications/Microsoft Edge Beta.app/Contents/MacOS/Microsoft Edge Beta',
    '/Applications/Microsoft Edge Dev.app/Contents/MacOS/Microsoft Edge Dev',
    'C:\\Program Files (x86)\\Microsoft\\Edge\\Application\\msedge.exe',
    'C:\\Program Files\\Microsoft\\Edge\\Application\\msedge.exe',
  ];
  return candidates.find((candidate) => existsSync(candidate));
}

function printHelp() {
  console.log('Usage: node collector/collect.mjs --profile <path> [--out out] [--edge-path path] [--dry-run]');
}
