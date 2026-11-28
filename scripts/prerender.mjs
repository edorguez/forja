import { mkdir, readFile, readdir, writeFile } from "node:fs/promises";
import { dirname, join } from "node:path";
import { pathToFileURL } from "node:url";

const ROOT = process.cwd();
const DIST = join(ROOT, "dist");
const SSR_DIR = join(ROOT, "dist-ssr");
const SITE = (process.env.SITE_URL ?? "https://edorguez.github.io/forja").replace(/\/$/, "");

const escape = (value) =>
  String(value)
    .replaceAll("&", "&amp;")
    .replaceAll("<", "&lt;")
    .replaceAll(">", "&gt;")
    .replaceAll('"', "&quot;");

const ssrFiles = await readdir(SSR_DIR);
const entry = ssrFiles.find((file) => file.startsWith("entry-server."));
if (!entry) {
  throw new Error(`No entry-server bundle found in ${SSR_DIR}`);
}

const server = await import(pathToFileURL(join(SSR_DIR, entry)).href);
const template = await readFile(join(DIST, "index.html"), "utf8");

function inject(html, meta, route) {
  const canonical = `${SITE}${route === "/" ? "/" : route}`;
  const image = `${SITE}${meta.image.startsWith("/") ? "" : "/"}${meta.image}`;
  const tags = [
    `<meta name="robots" content="index,follow" />`,
    `<link rel="canonical" href="${escape(canonical)}" />`,
    `<meta property="og:site_name" content="Forja" />`,
    `<meta property="og:type" content="${meta.type}" />`,
    `<meta property="og:title" content="${escape(meta.title)}" />`,
    `<meta property="og:description" content="${escape(meta.description)}" />`,
    `<meta property="og:url" content="${escape(canonical)}" />`,
    `<meta property="og:image" content="${escape(image)}" />`,
    `<meta property="og:image:width" content="1200" />`,
    `<meta property="og:image:height" content="630" />`,
    `<meta name="twitter:card" content="summary_large_image" />`,
    `<meta name="twitter:title" content="${escape(meta.title)}" />`,
    `<meta name="twitter:description" content="${escape(meta.description)}" />`,
    `<meta name="twitter:image" content="${escape(image)}" />`,
  ].join("\n    ");

  let output = html
    .replace(/<title>[\s\S]*?<\/title>/, `<title>${escape(meta.title)}</title>`)
    .replace(
      /<meta\s+name="description"[\s\S]*?\/>/,
      `<meta name="description" content="${escape(meta.description)}" />`,
    )
    .replace("<!-- forja:seo -->", tags)
    .replace('<div id="root"></div>', `<div id="root">${server.render(route)}</div>`);

  return output;
}

const routes = server.routes();
for (const route of routes) {
  const file =
    route === "/"
      ? join(DIST, "index.html")
      : join(DIST, route.replace(/^\//, ""), "index.html");
  await mkdir(dirname(file), { recursive: true });
  const meta = server.metaFor(route);
  await writeFile(file, inject(template, meta, route));
  console.log(`prerendered ${route}`);
}

const notFound = inject(
  template,
  {
    title: "Page not found — Forja",
    description: "The page you were looking for does not exist.",
    image: "/favicon.svg",
    type: "website",
  },
  "/404",
);
await writeFile(join(DIST, "404.html"), notFound);
console.log("prerendered 404.html");

const sitemap = `<?xml version="1.0" encoding="UTF-8"?>
<urlset xmlns="http://www.sitemaps.org/schemas/sitemap/0.9">
${routes
  .map((route) => `  <url><loc>${SITE}${route === "/" ? "/" : route}</loc></url>`)
  .join("\n")}
</urlset>
`;
await writeFile(join(DIST, "sitemap.xml"), sitemap);

const robots = `User-agent: *
Allow: /

Sitemap: ${SITE}/sitemap.xml
`;
await writeFile(join(DIST, "robots.txt"), robots);
console.log("wrote sitemap.xml and robots.txt");
