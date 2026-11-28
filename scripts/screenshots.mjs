import { chromium } from "playwright";
import { readdirSync } from "node:fs";
import { mkdir } from "node:fs/promises";

/**
 * Visual QA helper. Start the dev server first:
 *   npm run dev
 * then run:
 *   npm run screenshots
 * Output lands in .screenshots/ (gitignored).
 *
 * Targets the first course and its first lesson by default;
 * override with FORJA_COURSE / FORJA_LESSON.
 */

const BASE = process.env.FORJA_URL ?? "http://localhost:5173";
const OUT = ".screenshots";

async function resolveTargets() {
  const courses = (await readdirSync("content/courses", { withFileTypes: true }))
    .filter((entry) => entry.isDirectory())
    .map((entry) => entry.name);

  if (courses.length === 0) return [];

  const courseSlug = process.env.FORJA_COURSE ?? courses[0];
  let lessonSlug = process.env.FORJA_LESSON;
  if (!lessonSlug) {
    const lessons = (await readdirSync(`content/courses/${courseSlug}/lessons`))
      .filter((file) => file.endsWith(".mdx"))
      .sort();
    lessonSlug = lessons[0]?.replace(/^\d+-/, "").replace(/\.mdx$/, "");
  }

  const pages = [
    { name: "home", path: "/" },
    { name: "course", path: `/courses/${courseSlug}` },
  ];
  if (lessonSlug) {
    pages.push({ name: "lesson", path: `/courses/${courseSlug}/lessons/${lessonSlug}` });
  }
  return pages;
}

const pages = await resolveTargets();
if (pages.length === 0) {
  console.error("No courses found under content/courses.");
  process.exit(1);
}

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
