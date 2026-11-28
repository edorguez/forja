import type { CSSProperties } from "react";
import { Link, useParams } from "react-router-dom";
import { Badge } from "../components/ui/Badge";
import { ProgressBar } from "../components/ui/ProgressBar";
import { getCourse, groupLessons } from "../lib/content";
import { formatMinutes, assetUrl, percent } from "../lib/format";
import { countCompleted, isLessonComplete, useProgress } from "../lib/progress";
import { NotFoundPage } from "./NotFoundPage";
import styles from "./CoursePage.module.scss";

export function CoursePage() {
  const { courseSlug = "" } = useParams();
  const progress = useProgress();
  const bundle = getCourse(courseSlug);

  if (!bundle) return <NotFoundPage />;

  const { course, lessons, totalMinutes, isDraft } = bundle;
  const groups = groupLessons(bundle);
  const completed = countCompleted(
    progress,
    course.slug,
    lessons.map((lesson) => lesson.slug),
  );
  const value = percent(completed, lessons.length);
  const lastVisited =
    progress.last?.courseSlug === course.slug
      ? lessons.find((lesson) => lesson.slug === progress.last?.lessonSlug)
      : undefined;
  const resume = lastVisited ?? lessons[0];

  return (
    <div
      className={styles.page}
      style={{ "--accent-course": course.theme.accent } as CSSProperties}
    >
      <div className="container">
        <nav className={styles.breadcrumb} aria-label="Breadcrumb">
          <Link to="/">Courses</Link>
          <span aria-hidden="true">/</span>
          <span aria-current="page">{course.title}</span>
        </nav>

        <header className={styles.header}>
          <div className={styles.headerMain}>
            <div className={styles.metaRow}>
              <span className={styles.language}>
                <img src={assetUrl(course.language.icon)} alt="" width={20} height={20} />
                {course.language.label}
              </span>
              <Badge tone="course">{course.level}</Badge>
              {isDraft ? <Badge tone="accent">Preview</Badge> : null}
            </div>
            <h1>{course.title}</h1>
            <p className={styles.tagline}>{course.tagline}</p>
            {course.description ? <p className={styles.description}>{course.description}</p> : null}
          </div>

          <div className={styles.progressCard}>
            <span className={styles.progressLabel}>
              {completed} of {lessons.length} lessons complete
            </span>
            <ProgressBar value={value} />
            <Link className={styles.cta} to={`/courses/${course.slug}/lessons/${resume.slug}`}>
              {completed > 0 ? "Continue" : "Start the course"} <span aria-hidden="true">→</span>
            </Link>
            <span className={styles.progressMeta}>
              {lessons.length} lessons · {formatMinutes(totalMinutes)} · {value}% done
            </span>
          </div>
        </header>

        {course.hero ? (
          <figure className={styles.hero}>
            <img
              src={assetUrl(course.hero)}
              alt={`${course.title} course artwork`}
              width={1600}
              height={900}
            />
          </figure>
        ) : null}

        <div className={styles.layout}>
          <section className={styles.modules} aria-label="Course modules">
            {bundle.intro ? (
              <Link to={`/courses/${course.slug}/intro`} className={styles.docCard}>
                <span className={styles.docEyebrow}>Start here</span>
                <strong>Introduction</strong>
                <span>What you are building, why it matters, and how this course works.</span>
              </Link>
            ) : null}

            {groups.map((group, index) => (
              <article key={group.module.slug} className={styles.module}>
                <header className={styles.moduleHead}>
                  <span className={styles.moduleNumber}>
                    {String(index + 1).padStart(2, "0")}
                  </span>
                  <div>
                    <h2>{group.module.title}</h2>
                    {group.module.summary ? <p>{group.module.summary}</p> : null}
                  </div>
                  <span className={styles.moduleCount}>
                    {group.lessons.length} {group.lessons.length === 1 ? "lesson" : "lessons"}
                  </span>
                </header>

                {group.lessons.length > 0 ? (
                  <ol className={styles.lessons}>
                    {group.lessons.map((lesson) => {
                      const done = isLessonComplete(progress, course.slug, lesson.slug);
                      return (
                        <li key={lesson.slug} className={done ? styles.done : undefined}>
                          <Link to={`/courses/${course.slug}/lessons/${lesson.slug}`}>
                            <span className={styles.status} aria-hidden="true">
                              {done ? "✓" : String(lesson.frontmatter.order).padStart(2, "0")}
                            </span>
                            <span className={styles.lessonTitle}>
                              {lesson.frontmatter.title}
                              {lesson.frontmatter.draft ? <em>preview</em> : null}
                            </span>
                            <span className={styles.lessonMeta}>
                              {lesson.frontmatter.estMinutes} min
                            </span>
                          </Link>
                        </li>
                      );
                    })}
                  </ol>
                ) : (
                  <p className={styles.soon}>Lessons are being forged for this module.</p>
                )}
              </article>
            ))}

            {bundle.conclusion ? (
              <Link to={`/courses/${course.slug}/conclusion`} className={styles.docCard}>
                <span className={styles.docEyebrow}>Finish</span>
                <strong>Conclusion & next steps</strong>
                <span>What you learned, the interesting design choices, and what to build next.</span>
              </Link>
            ) : null}
          </section>

          <aside className={styles.aside}>
            <section>
              <h2>You&apos;ll be able to</h2>
              <ul className={styles.checkList}>
                {course.outcomes.map((outcome) => (
                  <li key={outcome}>{outcome}</li>
                ))}
              </ul>
            </section>

            <section>
              <h2>Before you start</h2>
              <ul className={styles.plainList}>
                {course.prerequisites.map((prerequisite) => (
                  <li key={prerequisite}>{prerequisite}</li>
                ))}
              </ul>
            </section>

            <section className={styles.project}>
              <h2>The project</h2>
              <p>
                A complete, tested codebase with a checkpoint per chapter — the same code the
                lessons explain.
              </p>
              {course.project.testCommand ? (
                <code>{course.project.testCommand}</code>
              ) : null}
            </section>
          </aside>
        </div>
      </div>
    </div>
  );
}
