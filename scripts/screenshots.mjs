import { chromium } from "playwright";
import { mkdir } from "node:fs/promises";

/**
 * Visual QA helper. Start the dev server first:
 *   npm run dev
 * then run:
 *   npm run screenshots
 * Output lands in .screenshots/ (gitignored).
 */

const BASE = process.env.FORJA_URL ?? "http://localhost:5173";
const OUT = ".screenshots";

const pages = [
  { name: "home", path: "/" },
  { name: "course", path: "/courses/interpreter-in-rust" },
  { name: "lesson", path: "/courses/interpreter-in-rust/lessons/the-token-stream" },
];

const viewports = [
  { name: "desktop", width: 1440, height: 1000, colorScheme: "light" },
  { name: "mobile-dark", width: 390, height: 844, colorScheme: "dark" },
];

const browser = await chromium.launch();
await mkdir(OUT, { recursive: true });

for (const viewport of viewports) {
  const context = await browser.newContext({
    viewport: { width: viewport.width, height: viewport.height },
    colorScheme: viewport.colorScheme,
  });
  const page = await context.newPage();
  for (const target of pages) {
    await page.goto(`${BASE}${target.path}`, { waitUntil: "networkidle" });
    await page.waitForTimeout(1200);
    const file = `${OUT}/${target.name}-${viewport.name}.png`;
    await page.screenshot({ path: file, fullPage: true });
    console.log(`captured ${file}`);
  }
  await context.close();
}

await browser.close();
