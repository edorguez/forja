import { mkdir, readFile, readdir } from "node:fs/promises";
import { join } from "node:path";
import matter from "gray-matter";
import { chromium } from "playwright";

const ROOT = process.cwd();
const COURSE = process.env.FORJA_COURSE ?? "interpreter-in-rust";
const COURSE_DIR = join(ROOT, "content", "courses", COURSE);
const OUT_DIR = join(ROOT, "public", "og", COURSE);

const course = JSON.parse(await readFile(join(COURSE_DIR, "course.json"), "utf8"));
const files = (await readdir(join(COURSE_DIR, "lessons")))
  .filter((file) => file.endsWith(".mdx"))
  .sort();

const lessons = [];
for (const file of files) {
  const raw = await readFile(join(COURSE_DIR, "lessons", file), "utf8");
  const { data } = matter(raw);
  lessons.push({
    slug: file.replace(/^\d+-/, "").replace(/\.mdx$/, ""),
    title: data.title,
    order: Number(data.order),
    module: data.module,
    checkpoint: data.checkpoint,
    estMinutes: Number(data.estMinutes),
  });
}

const escape = (value) =>
  String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");

function card({ eyebrow, title, footerLeft, footerRight, accent }) {
  const titleSize = title.length > 44 ? 60 : title.length > 32 ? 68 : title.length > 24 ? 76 : 84;
  return `<!doctype html>
<html>
<head><meta charset="utf-8" />
<style>
  * { box-sizing: border-box; }
  html, body { margin: 0; width: 1200px; height: 630px; overflow: hidden; }
  body {
    background: #101014;
    color: #f5f5ef;
    font-family: -apple-system, BlinkMacSystemFont, "Segoe UI", Helvetica, Arial, sans-serif;
  }
  .dots {
    position: absolute; inset: 0;
    background-image: radial-gradient(#2c2c35 2px, transparent 2px);
    background-size: 34px 34px;
    opacity: .55;
  }
  .card { position: relative; width: 1200px; height: 630px; padding: 52px 62px 42px; display: flex; flex-direction: column; }
  .top { display: flex; align-items: center; justify-content: space-between; position: relative; }
  .brand { display: flex; align-items: center; gap: 14px; font-size: 30px; font-weight: 800; letter-spacing: -0.03em; }
  .mark {
    width: 44px; height: 44px; display: grid; place-items: center;
    background: #C8F04B; color: #101014; border: 4px solid #f5f5ef;
    box-shadow: 5px 5px 0 #f5f5ef; font-size: 26px; font-weight: 900;
  }
  .course { max-width: 520px; text-align: right; font-family: ui-monospace, Menlo, monospace; font-size: 14px; letter-spacing: .08em; text-transform: uppercase; color: #a5a5b0; }
  .middle { position: relative; margin-block: auto; max-width: 960px; }
  .eyebrow {
    display: inline-block; background: #C8F04B; color: #101014;
    padding: 6px 14px; border: 3px solid #f5f5ef; box-shadow: 4px 4px 0 #f5f5ef;
    font-family: ui-monospace, Menlo, monospace; font-size: 18px; font-weight: 800;
    letter-spacing: .08em; text-transform: uppercase;
  }
  h1 { margin: 26px 0 0; font-size: ${titleSize}px; line-height: 1.02; letter-spacing: -0.035em; font-weight: 800; }
  .bottom {
    position: relative; z-index: 2; display: flex; align-items: flex-end; justify-content: space-between; gap: 24px;
    border-top: 3px solid #2c2c35; padding-top: 20px; background: #101014;
    font-family: ui-monospace, Menlo, monospace; font-size: 15px; color: #a5a5b0;
  }
  .accent { color: ${accent}; font-weight: 700; }
  .gear { position: absolute; right: -300px; bottom: -330px; width: 600px; height: 600px; border-radius: 50%; border: 44px solid ${accent}; opacity: .9; }
  .gear::after { content: ""; position: absolute; inset: 86px; border-radius: 50%; background: #C8F04B; border: 30px solid #101014; }
</style>
</head>
<body>
  <div class="dots"></div>
  <div class="gear"></div>
  <div class="card">
    <div class="top">
      <div class="brand"><span class="mark">F</span> forja</div>
      <div class="course">${escape(course.title)}</div>
    </div>
    <div class="middle">
      <span class="eyebrow">${escape(eyebrow)}</span>
      <h1>${escape(title)}</h1>
    </div>
    <div class="bottom">
      <span>${escape(footerLeft)}</span>
      <span class="accent">${escape(footerRight)}</span>
    </div>
  </div>
</body>
</html>`;
}

await mkdir(OUT_DIR, { recursive: true });
const browser = await chromium.launch();
const page = await browser.newPage({ viewport: { width: 1200, height: 630 } });

async function shoot(name, data) {
  await page.setContent(card({ accent: course.theme?.accent ?? "#DE6E2E", ...data }));
  await page.screenshot({ path: join(OUT_DIR, `${name}.png`) });
  console.log(`rendered og/${COURSE}/${name}.png`);
}

await shoot("course", {
  eyebrow: "Course",
  title: course.title,
  footerLeft: `${lessons.length} lessons · ${Math.round(lessons.reduce((sum, lesson) => sum + lesson.estMinutes, 0) / 60)}h`,
  footerRight: "Forja · Learn by building",
});
await shoot("intro", {
  eyebrow: "Start here",
  title: "Introduction",
  footerLeft: course.title,
  footerRight: "What you are building",
});
await shoot("conclusion", {
  eyebrow: "Finish",
  title: "Conclusion & next steps",
  footerLeft: course.title,
  footerRight: "What to build next",
});

const moduleTitle = new Map(course.modules.map((module) => [module.slug, module.title]));
for (const lesson of lessons) {
  await shoot(lesson.slug, {
    eyebrow: `Lesson ${lesson.order}`,
    title: lesson.title,
    footerLeft: moduleTitle.get(lesson.module) ?? lesson.module,
    footerRight: lesson.checkpoint,
  });
}

await browser.close();
console.log(`done: ${lessons.length + 3} cards`);
