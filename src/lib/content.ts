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
  load: () => Promise<ComponentType>;
};

export type CourseBundle = {
  course: Course;
  lessons: LessonEntry[];
  isDraft: boolean;
  totalMinutes: number;
};

const COURSE_PATH = /^\/content\/courses\/([^/]+)\/course\.json$/;
const LESSON_PATH = /^\/content\/courses\/([^/]+)\/lessons\/([^/]+)\.mdx$/;

const courseFiles = import.meta.glob<unknown>("/content/courses/*/course.json", {
  eager: true,
  import: "default",
});

const lessonComponentFiles = import.meta.glob<ComponentType>(
  "/content/courses/*/lessons/*.mdx",
  { import: "default" },
);

function describeIssues(error: { issues: ReadonlyArray<{ path: PropertyKey[]; message: string }> }) {
  return error.issues
    .map((issue) => `${issue.path.map(String).join(".") || "(root)"}: ${issue.message}`)
    .join("\n");
}

function buildBundles(): CourseBundle[] {
  const pending = new Map<string, { course: Course; lessons: LessonEntry[] }>();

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

export type LessonGroup = { module: CourseModule; lessons: LessonEntry[] };

export function groupLessons(bundle: CourseBundle): LessonGroup[] {
  return bundle.course.modules.map((module) => ({
    module,
    lessons: bundle.lessons.filter((lesson) => lesson.frontmatter.module === module.slug),
  }));
}
