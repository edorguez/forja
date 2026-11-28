import { describe, expect, it } from "vitest";
import { getCourses, groupLessons } from "./content";

describe("content bundles", () => {
  it("loads at least one course", () => {
    expect(getCourses().length).toBeGreaterThan(0);
  });

  it("groups every lesson into a declared module", () => {
    for (const bundle of getCourses()) {
      const grouped = groupLessons(bundle).flatMap((group) => group.lessons);
      expect(grouped).toHaveLength(bundle.lessons.length);
    }
  });

  it("orders lessons contiguously from 1", () => {
    for (const bundle of getCourses()) {
      expect(bundle.lessons.map((lesson) => lesson.frontmatter.order)).toEqual(
        bundle.lessons.map((_, index) => index + 1),
      );
    }
  });

  it("loads a lesson body through the MDX pipeline", async () => {
    const bundle = getCourses()[0];
    const lesson = bundle.lessons[0];
    const component = await lesson.load();
    expect(component).toBeTypeOf("function");
  });

  it("points every language icon at a vendored asset", () => {
    for (const bundle of getCourses()) {
      expect(bundle.course.language.icon).toMatch(/^\/icons\/[a-z0-9-]+\.svg$/);
    }
  });

  it("ships course bookends for the flagship", () => {
    const bundle = getCourses().find((entry) => entry.course.slug === "interpreter-in-rust");
    expect(bundle?.intro).toBeDefined();
    expect(bundle?.conclusion).toBeDefined();
  });
});
