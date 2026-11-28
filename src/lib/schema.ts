import { z } from "zod";

/** Contract v1 — mirrors schema/course.schema.json and schema/lesson.schema.json. */

export const slugSchema = z
  .string()
  .min(2)
  .max(64)
  .regex(/^[a-z0-9]+(-[a-z0-9]+)*$/, "must be lowercase kebab-case");

export const hexColorSchema = z.string().regex(/^#[0-9a-fA-F]{6}$/, "must be a 6-digit hex color");

export const languageSchema = z.strictObject({
  id: slugSchema,
  label: z.string().min(1).max(40),
  icon: z.string().regex(/^\/icons\/[a-z0-9-]+\.svg$/),
  accent: hexColorSchema.optional(),
});

export const projectSchema = z.strictObject({
  repo: z.string().regex(/^projects\/[a-z0-9-]+$/),
  checkpointPrefix: z.string().regex(/^[a-z0-9-]+-$/).default("ch-"),
  testCommand: z.string().min(1).max(120).optional(),
});

export const moduleSchema = z.strictObject({
  slug: slugSchema,
  title: z.string().min(2).max(80),
  summary: z.string().max(300).optional(),
});

export const courseSchema = z
  .strictObject({
    schemaVersion: z.literal(1),
    slug: slugSchema,
    title: z.string().min(3).max(120),
    tagline: z.string().min(3).max(200),
    description: z.string().max(1000).optional(),
    hero: z
      .string()
      .regex(/^\/courses\/[a-z0-9-]+\/[a-z0-9-]+\.(png|jpe?g|webp|svg)$/)
      .optional(),
    language: languageSchema,
    level: z.enum(["beginner", "intermediate", "advanced"]),
    prerequisites: z.array(z.string().min(2).max(120)).min(1),
    outcomes: z.array(z.string().min(5).max(200)).min(1),
    topics: z.array(z.string().min(2).max(40)).min(1),
    project: projectSchema,
    theme: z.strictObject({ accent: hexColorSchema }),
    modules: z.array(moduleSchema).min(1),
  })
  .superRefine((course, ctx) => {
    const seen = new Set<string>();
    for (const [index, module] of course.modules.entries()) {
      if (seen.has(module.slug)) {
        ctx.addIssue({
          code: "custom",
          message: `duplicate module slug: ${module.slug}`,
          path: ["modules", index, "slug"],
        });
      }
      seen.add(module.slug);
    }
  });

export const lessonFrontmatterSchema = z.strictObject({
  title: z.string().min(3).max(120),
  module: slugSchema,
  order: z.number().int().min(1).max(999),
  estMinutes: z.number().int().min(3).max(240),
  checkpoint: slugSchema,
  objectives: z.array(z.string().min(5).max(200)).min(1).max(6),
  draft: z.boolean().optional(),
});

export type Course = z.infer<typeof courseSchema>;
export type CourseLanguage = z.infer<typeof languageSchema>;
export type CourseModule = z.infer<typeof moduleSchema>;
export type LessonFrontmatter = z.infer<typeof lessonFrontmatterSchema>;
