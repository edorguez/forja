import type { ComponentType } from "react";
import { lessonMeta } from "virtual:lesson-meta";
import {
  courseSchema,
  lessonFrontmatterSchema,
  type Course,
  type CourseModule,
  type LessonFrontmatter,
} from "./schema";

export type LessonEntry = {
  slug: string;
  frontmatter: LessonFrontmatter;
  /** Present only during static prerendering, where the body is eager. */
  component?: ComponentType;
  load: () => Promise<ComponentType>;
};

export type DocEntry = {
  /** Present only during static prerendering, where the body is eager. */
  component?: ComponentType;
  load: () => Promise<ComponentType>;
};

export type CourseBundle = {
  course: Course;
  lessons: LessonEntry[];
  intro?: DocEntry;
  conclusion?: DocEntry;
  isDraft: boolean;
  totalMinutes: number;
};

const COURSE_PATH = /^\/content\/courses\/([^/]+)\/course\.json$/;
const LESSON_PATH = /^\/content\/courses\/([^/]+)\/lessons\/([^/]+)\.mdx$/;
const INTRO_PATH = /^\/content\/courses\/([^/]+)\/intro\.mdx$/;
const CONCLUSION_PATH = /^\/content\/courses\/([^/]+)\/conclusion\.mdx$/;

const courseFiles = import.meta.glob<unknown>("/content/courses/*/course.json", {
  eager: true,
  import: "default",
});

const lessonComponentFiles = import.meta.glob<ComponentType>(
  "/content/courses/*/lessons/*.mdx",
  { import: "default" },
);

const introComponentFiles = import.meta.glob<ComponentType>("/content/courses/*/intro.mdx", {
  import: "default",
});

const conclusionComponentFiles = import.meta.glob<ComponentType>(
  "/content/courses/*/conclusion.mdx",
  { import: "default" },
);

function describeIssues(error: { issues: ReadonlyArray<{ path: PropertyKey[]; message: string }> }) {
  return error.issues
    .map((issue) => `${issue.path.map(String).join(".") || "(root)"}: ${issue.message}`)
    .join("\n");
}

function docLoaders(
  files: Record<string, () => Promise<ComponentType>>,
): Map<string, () => Promise<ComponentType>> {
  const loaders = new Map<string, () => Promise<ComponentType>>();
  for (const [path, load] of Object.entries(files)) {
    const match = INTRO_PATH.exec(path) ?? CONCLUSION_PATH.exec(path);
    if (match) loaders.set(match[1], load);
  }
  return loaders;
}

function buildBundles(): CourseBundle[] {
  const pending = new Map<string, { course: Course; lessons: LessonEntry[] }>();
  const intros = docLoaders(introComponentFiles);
  const conclusions = docLoaders(conclusionComponentFiles);

  for (const [path, raw] of Object.entries(courseFiles)) {
    const match = COURSE_PATH.exec(path);
    if (!match) continue;
    const folderSlug = match[1];
    const parsed = courseSchema.safeParse(raw);
    if (!parsed.success) {
      throw new Error(`Invalid course.json at ${path}\n${describeIssues(parsed.error)}`);
    }
    if (parsed.data.slug !== folderSlug) {
      throw new Error(
        `Course slug mismatch at ${path}: folder "${folderSlug}" vs course.json "${parsed.data.slug}"`,
      );
    }
    pending.set(folderSlug, { course: parsed.data, lessons: [] });
  }

  for (const [path, rawFrontmatter] of Object.entries(lessonMeta)) {
    const match = LESSON_PATH.exec(path);
    if (!match) continue;
    const [, courseSlug, fileName] = match;
    const bundle = pending.get(courseSlug);
    if (!bundle) {
      throw new Error(`Lesson ${path} belongs to unknown course "${courseSlug}"`);
    }
    const parsed = lessonFrontmatterSchema.safeParse(rawFrontmatter);
    if (!parsed.success) {
      throw new Error(`Invalid lesson frontmatter at ${path}\n${describeIssues(parsed.error)}`);
    }
    if (!bundle.course.modules.some((module) => module.slug === parsed.data.module)) {
      throw new Error(
        `Lesson ${path} declares module "${parsed.data.module}", which is not in ${courseSlug}/course.json`,
      );
    }
    const load = lessonComponentFiles[path];
    if (!load) {
      throw new Error(`Lesson body not found for ${path}`);
    }
    bundle.lessons.push({
      slug: fileName.replace(/^\d+-/, ""),
      frontmatter: parsed.data,
      load: async () => load(),
    });
  }

  return [...pending.values()]
    .map(({ course, lessons }) => {
      if (lessons.length === 0) {
        throw new Error(`Course "${course.slug}" has no lessons`);
      }
      lessons.sort((a, b) => a.frontmatter.order - b.frontmatter.order);
      lessons.forEach((lesson, index) => {
        if (lesson.frontmatter.order !== index + 1) {
          throw new Error(
            `Course "${course.slug}" lesson order must be contiguous from 1; got ${lesson.frontmatter.order} at position ${index + 1} (${lesson.slug})`,
          );
        }
      });
      return {
        course,
        lessons,
        intro: intros.has(course.slug) ? { load: intros.get(course.slug)! } : undefined,
        conclusion: conclusions.has(course.slug)
          ? { load: conclusions.get(course.slug)! }
          : undefined,
        isDraft: lessons.some((lesson) => lesson.frontmatter.draft === true),
        totalMinutes: lessons.reduce((sum, lesson) => sum + lesson.frontmatter.estMinutes, 0),
      };
    })
    .sort((a, b) => a.course.title.localeCompare(b.course.title));
}

export const courses = buildBundles();

export function getCourses(): CourseBundle[] {
  return courses;
}

export function getCourse(slug: string): CourseBundle | undefined {
  return courses.find((bundle) => bundle.course.slug === slug);
}

/**
 * Called only by the prerender entry. Eager components are attached to the
 * bundles so `renderToString` can render lesson bodies synchronously.
 */
export function attachSsrComponents(
  lessonComponents: Record<string, ComponentType>,
  introComponents: Record<string, ComponentType>,
  conclusionComponents: Record<string, ComponentType>,
): void {
  for (const [path, component] of Object.entries(lessonComponents)) {
    const match = LESSON_PATH.exec(path);
    if (!match) continue;
    const bundle = getCourse(match[1]);
    if (!bundle) continue;
    const slug = match[2].replace(/^\d+-/, "");
    const lesson = bundle.lessons.find((entry) => entry.slug === slug);
    if (lesson) lesson.component = component;
  }

  for (const [path, component] of Object.entries(introComponents)) {
    const match = INTRO_PATH.exec(path);
    if (!match) continue;
    const bundle = getCourse(match[1]);
    if (bundle?.intro) bundle.intro.component = component;
  }

  for (const [path, component] of Object.entries(conclusionComponents)) {
    const match = CONCLUSION_PATH.exec(path);
    if (!match) continue;
    const bundle = getCourse(match[1]);
    if (bundle?.conclusion) bundle.conclusion.component = component;
  }
}

export function getLesson(courseSlug: string, lessonSlug: string) {
  const bundle = getCourse(courseSlug);
  if (!bundle) return undefined;
  const index = bundle.lessons.findIndex((lesson) => lesson.slug === lessonSlug);
  if (index === -1) return undefined;
  return {
    bundle,
    lesson: bundle.lessons[index],
    previous: index > 0 ? bundle.lessons[index - 1] : undefined,
    next: index < bundle.lessons.length - 1 ? bundle.lessons[index + 1] : undefined,
  };
}

/**
 * Loads the component for the current URL before hydration. This keeps the
 * prerendered lesson body in place instead of replacing it with a loading state.
 */
export async function preloadCurrentRoute(): Promise<void> {
  if (typeof window === "undefined") return;
  const path = window.location.pathname;

  const lessonMatch = /\/courses\/([^/]+)\/lessons\/([^/]+)\/?$/.exec(path);
  if (lessonMatch) {
    const found = getLesson(lessonMatch[1], lessonMatch[2]);
    if (found && !found.lesson.component) {
      found.lesson.component = await found.lesson.load();
    }
    return;
  }

  const docMatch = /\/courses\/([^/]+)\/(intro|conclusion)\/?$/.exec(path);
  if (docMatch) {
    const bundle = getCourse(docMatch[1]);
    const entry = docMatch[2] === "intro" ? bundle?.intro : bundle?.conclusion;
    if (entry && !entry.component) {
      entry.component = await entry.load();
    }
  }
}

export type LessonGroup = { module: CourseModule; lessons: LessonEntry[] };

export function groupLessons(bundle: CourseBundle): LessonGroup[] {
  return bundle.course.modules.map((module) => ({
    module,
    lessons: bundle.lessons.filter((lesson) => lesson.frontmatter.module === module.slug),
  }));
}
