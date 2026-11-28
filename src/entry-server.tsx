import { renderToString } from "react-dom/server";
import { MemoryRouter } from "react-router-dom";
import type { ComponentType } from "react";
import { App } from "./App";
import { attachSsrComponents, courses, getCourse, getLesson } from "./lib/content";

/** Eager bodies: only the prerender bundle imports this file. */
const lessonComponents = import.meta.glob<ComponentType>(
  "/content/courses/*/lessons/*.mdx",
  { eager: true, import: "default" },
);
const introComponents = import.meta.glob<ComponentType>("/content/courses/*/intro.mdx", {
  eager: true,
  import: "default",
});
const conclusionComponents = import.meta.glob<ComponentType>(
  "/content/courses/*/conclusion.mdx",
  { eager: true, import: "default" },
);

attachSsrComponents(lessonComponents, introComponents, conclusionComponents);

export type PageMeta = {
  title: string;
  description: string;
  image: string;
  type: "website" | "article";
};

export function render(url: string): string {
  const basename = import.meta.env.BASE_URL.replace(/\/$/, "") || "/";
  const initialPath = basename === "/" ? url : `${basename}${url}`;
  return renderToString(
    <MemoryRouter basename={basename} initialEntries={[initialPath]}>
      <App />
    </MemoryRouter>,
  );
}

export function routes(): string[] {
  const output = ["/"];
  for (const bundle of courses) {
    const base = `/courses/${bundle.course.slug}`;
    output.push(base);
    if (bundle.intro) output.push(`${base}/intro`);
    if (bundle.conclusion) output.push(`${base}/conclusion`);
    for (const lesson of bundle.lessons) {
      output.push(`${base}/lessons/${lesson.slug}`);
    }
  }
  return output;
}

const DEFAULT_DESCRIPTION =
  "Forja — learn by building. Free, project-based courses that end every lesson with working, tested code.";

function clip(value: string, max = 160): string {
  if (value.length <= max) return value;
  return `${value.slice(0, max - 1).trimEnd()}…`;
}

export function metaFor(url: string): PageMeta {
  const match = /^\/courses\/([^/]+)(?:\/(intro|conclusion))?(?:\/lessons\/([^/]+))?$/.exec(url);
  const first = courses[0];

  if (!match) {
    return {
      title: "Forja — Learn by building",
      description: DEFAULT_DESCRIPTION,
      image: first ? `/og/${first.course.slug}/course.png` : "/favicon.svg",
      type: "website",
    };
  }

  const [, courseSlug, section, lessonSlug] = match;
  const bundle = getCourse(courseSlug);
  if (!bundle) {
    return {
      title: "Page not found — Forja",
      description: DEFAULT_DESCRIPTION,
      image: first ? `/og/${first.course.slug}/course.png` : "/favicon.svg",
      type: "website",
    };
  }

  const { course } = bundle;
  const baseImage = `/og/${course.slug}`;

  if (lessonSlug) {
    const found = getLesson(course.slug, lessonSlug);
    if (found) {
      return {
        title: `${found.lesson.frontmatter.title} — ${course.title}`,
        description: clip(
          found.lesson.frontmatter.objectives.join(" · ") || course.description || course.tagline,
        ),
        image: `${baseImage}/${found.lesson.slug}.png`,
        type: "article",
      };
    }
  }

  if (section === "intro") {
    return {
      title: `Introduction — ${course.title}`,
      description: clip(course.tagline),
      image: `${baseImage}/intro.png`,
      type: "website",
    };
  }

  if (section === "conclusion") {
    return {
      title: `Conclusion & next steps — ${course.title}`,
      description: "What you learned, the interesting design decisions, and what to build next.",
      image: `${baseImage}/conclusion.png`,
      type: "website",
    };
  }

  return {
    title: `${course.title} — Forja`,
    description: clip(course.description ?? course.tagline),
    image: `${baseImage}/course.png`,
    type: "website",
  };
}
