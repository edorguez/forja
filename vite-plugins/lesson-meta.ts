import { readdirSync, readFileSync, type Dirent } from "node:fs";
import { join } from "node:path";
import matter from "gray-matter";
import type { Plugin } from "vite";

const VIRTUAL_ID = "virtual:lesson-meta";
const RESOLVED_ID = `\0${VIRTUAL_ID}`;

/**
 * Exposes every lesson's frontmatter as a tiny virtual module, so the site can
 * build navigation without statically importing (and bundling) the lesson
 * bodies. Bodies stay dynamically imported, one chunk per lesson.
 *
 * New lesson files are picked up on dev-server restart.
 */
export function lessonMetaPlugin(): Plugin {
  return {
    name: "forja-lesson-meta",
    resolveId(id) {
      if (id === VIRTUAL_ID) return RESOLVED_ID;
      return undefined;
    },
    load(id) {
      if (id !== RESOLVED_ID) return undefined;

      const coursesDir = join(process.cwd(), "content/courses");
      const lessonMeta: Record<string, unknown> = {};

      let courses: Dirent[] = [];
      try {
        courses = readdirSync(coursesDir, { withFileTypes: true });
      } catch {
        return `export const lessonMeta = {};`;
      }

      for (const course of courses) {
        if (!course.isDirectory()) continue;
        const lessonsDir = join(coursesDir, course.name, "lessons");
        let files: string[] = [];
        try {
          files = readdirSync(lessonsDir).filter((file) => file.endsWith(".mdx"));
        } catch {
          continue;
        }
        for (const file of files) {
          const raw = readFileSync(join(lessonsDir, file), "utf8");
          const { data } = matter(raw);
          lessonMeta[`/content/courses/${course.name}/lessons/${file}`] = data;
        }
      }

      return `export const lessonMeta = ${JSON.stringify(lessonMeta)};`;
    },
  };
}
