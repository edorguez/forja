import { describe, expect, it } from "vitest";
import courseExample from "../../schema/examples/course.example.json";
import { courseSchema, lessonFrontmatterSchema } from "./schema";

const validLesson = {
  title: "The Token Stream",
  module: "scanning",
  order: 1,
  estMinutes: 25,
  checkpoint: "ch-01-scanner",
  objectives: ["Define the token types a Lox scanner must emit"],
};

describe("courseSchema", () => {
  it("accepts the example course", () => {
    const result = courseSchema.safeParse(courseExample);
    if (!result.success) console.error(result.error.issues);
    expect(result.success).toBe(true);
  });

  it("rejects unknown top-level keys", () => {
    expect(courseSchema.safeParse({ ...courseExample, bogus: true }).success).toBe(false);
  });

  it("rejects an invalid level", () => {
    expect(courseSchema.safeParse({ ...courseExample, level: "expert" }).success).toBe(false);
  });

  it("rejects duplicate module slugs", () => {
    const modules = [courseExample.modules[0], courseExample.modules[0]];
    expect(courseSchema.safeParse({ ...courseExample, modules }).success).toBe(false);
  });

  it("rejects a malformed theme accent", () => {
    expect(
      courseSchema.safeParse({ ...courseExample, theme: { accent: "orange" } }).success,
    ).toBe(false);
  });

  it("rejects a project repo outside projects/", () => {
    const project = { ...courseExample.project, repo: "src/interpreter" };
    expect(courseSchema.safeParse({ ...courseExample, project }).success).toBe(false);
  });
});

describe("lessonFrontmatterSchema", () => {
  it("accepts a valid lesson", () => {
    expect(lessonFrontmatterSchema.safeParse(validLesson).success).toBe(true);
  });

  it("rejects an order below 1", () => {
    expect(lessonFrontmatterSchema.safeParse({ ...validLesson, order: 0 }).success).toBe(false);
  });

  it("rejects more than six objectives", () => {
    const objectives = Array.from({ length: 7 }, (_, i) => `Objective number ${i + 1}`);
    expect(lessonFrontmatterSchema.safeParse({ ...validLesson, objectives }).success).toBe(false);
  });

  it("rejects unknown frontmatter keys", () => {
    expect(lessonFrontmatterSchema.safeParse({ ...validLesson, extra: 1 }).success).toBe(false);
  });
});
