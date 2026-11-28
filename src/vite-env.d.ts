/// <reference types="vite/client" />

declare module "*.mdx" {
  import type { ComponentType } from "react";
  export const frontmatter: Record<string, unknown>;
  const MDXComponent: ComponentType<Record<string, unknown>>;
  export default MDXComponent;
}

declare module "virtual:lesson-meta" {
  import type { LessonFrontmatter } from "./lib/schema";
  export const lessonMeta: Record<string, LessonFrontmatter>;
}
