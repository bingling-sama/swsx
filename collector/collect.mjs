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

	// Page-specific wait strategies
	if (url.includes('quota-internals')) {
		// For quota internals, try multiple strategies
		let found = false;

		// Strategy 1: Wait for tbody to have rows (most reliable)
		try {
			await page.waitForFunction(
				() => {
					const tbody = document.getElementById('usage-and-quota-tbody');
					return tbody && tbody.children && tbody.children.length > 0;
				},
				{ timeout: 8_000 },
			);
			found = true;
		} catch {
			// Continue to next strategy
		}

		// Strategy 2: Wait for any quota data indicator
		if (!found) {
			try {
				await page.waitForFunction(
					() => {
						const text = document.body?.innerText || '';
						return text.includes('Storage Key') || text.includes('B)') || text.includes('MiB') || text.includes('GiB');
					},
					{ timeout: 5_000 },
				);
				found = true;
			} catch {
				// Continue
			}
		}

		// Final fallback: wait for body content
		if (!found) {
			await page.waitForFunction(
				() => document.body && document.body.innerText.trim().length > 100,
				{ timeout: 5_000 },
			).catch(() => undefined);
		}

		// Add small delay to ensure rendering is complete
		await page.waitForTimeout(1_000);
	} else if (url.includes('serviceworker-internals')) {
		// Wait for service worker list to appear
		try {
			await page.waitForFunction(
				() => document.querySelectorAll('.serviceworker-registration').length > 0,
				{ timeout: 8_000 },
			);
		} catch {
			// Fallback
			await page
				.waitForFunction(
					() => document.body && document.body.innerText.trim().length > 50,
					{ timeout: 5_000 },
				)
				.catch(() => undefined);
		}
	} else if (url.includes('extensions')) {
		// Extensions page: minimize wait time since we primarily need the page structure
		// Don't block on extensions loading, as it can be slow
		try {
			await page
				.waitForFunction(
					() => document.body && document.body.innerText.trim().length > 0,
					{ timeout: 2_000 },
				)
				.catch(() => undefined);
		} catch {
			// Ignore timeout for extensions page
		}
	} else {
		// Generic fallback
		await page
			.waitForFunction(
				() => document.body && document.body.innerText.trim().length > 0,
				{ timeout: 5_000 },
			)
			.catch(() => undefined);
	}

	const structured = await page
		.evaluate((currentUrl) => {
			const isExtensionsPage = currentUrl.includes('extensions');
			const extensions = isExtensionsPage ? readExtensions() : [];
			return { extensions };

			function readExtensions() {
				const chromeApi = globalThis.chrome;
				if (!chromeApi) return [];

				const results = [];

				// Try reading from management API
				if (chromeApi.management?.getAll) {
					try {
						chromeApi.management.getAll((records) => {
							if (Array.isArray(records)) {
								results.push(...records
									.map((record) => ({
										id: record.id,
										name: record.name ?? record.manifest?.name ?? record.shortName,
									}))
									.filter((record) => record.id));
							}
						});
					} catch {
						// API not available
					}
				}

				return results;
			}
		}, url)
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
