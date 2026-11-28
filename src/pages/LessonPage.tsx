import { MDXProvider } from "@mdx-js/react";
import { useEffect, useState, type ComponentType, type CSSProperties } from "react";
import { Link, useParams } from "react-router-dom";
import { mdxComponents } from "../components/mdx/MdxComponents";
import { Checkpoint } from "../components/mdx/Notes";
import { Badge } from "../components/ui/Badge";
import {
  getLesson,
  groupLessons,
  type CourseBundle,
  type LessonEntry,
} from "../lib/content";
import {
  isLessonComplete,
  setLastVisited,
  toggleLessonComplete,
  useProgress,
  type ProgressState,
} from "../lib/progress";
import { NotFoundPage } from "./NotFoundPage";
import styles from "./LessonPage.module.scss";

export function LessonPage() {
  const { courseSlug = "", lessonSlug = "" } = useParams();
  const progress = useProgress();
  const found = getLesson(courseSlug, lessonSlug);

  useEffect(() => {
    setLastVisited(courseSlug, lessonSlug);
    window.scrollTo(0, 0);
  }, [courseSlug, lessonSlug]);

  if (!found) return <NotFoundPage />;

  const { bundle, lesson, previous, next } = found;
  const { course } = bundle;
  const done = isLessonComplete(progress, course.slug, lesson.slug);
  const moduleTitle =
    course.modules.find((module) => module.slug === lesson.frontmatter.module)?.title ?? "";

  return (
    <div
      className={styles.page}
      style={{ "--accent-course": course.theme.accent } as CSSProperties}
    >
      <div className={`container ${styles.layout}`}>
        <aside className={styles.aside}>
          <Sidebar bundle={bundle} currentSlug={lesson.slug} progress={progress} />
        </aside>

        <details className={styles.mobileNav}>
          <summary>Course contents</summary>
          <Sidebar bundle={bundle} currentSlug={lesson.slug} progress={progress} />
        </details>

        <article className={styles.article}>
          <header className={styles.head}>
            <nav className={styles.crumb} aria-label="Breadcrumb">
              <Link to={`/courses/${course.slug}`}>{course.title}</Link>
              <span aria-hidden="true">/</span>
              <span>{moduleTitle}</span>
            </nav>
            <h1>{lesson.frontmatter.title}</h1>
            <div className={styles.metaRow}>
              <span>{lesson.frontmatter.estMinutes} min read</span>
              <span aria-hidden="true">·</span>
              <Checkpoint tag={lesson.frontmatter.checkpoint} />
              {lesson.frontmatter.draft ? <Badge tone="accent">Preview</Badge> : null}
            </div>

            <section className={styles.objectives} aria-label="Lesson objectives">
              <h2>By the end of this lesson</h2>
              <ul>
                {lesson.frontmatter.objectives.map((objective) => (
                  <li key={objective}>{objective}</li>
                ))}
              </ul>
            </section>
          </header>

          <div className={styles.prose}>
            <MDXProvider components={mdxComponents}>
              <LessonBody key={lesson.slug} entry={lesson} />
            </MDXProvider>
          </div>

          <footer className={styles.footer}>
            <button
              type="button"
              className={done ? styles.complete : styles.mark}
              aria-pressed={done}
              onClick={() => toggleLessonComplete(course.slug, lesson.slug)}
            >
              {done ? "✓ Completed — click to undo" : "Mark as complete"}
            </button>

            <nav className={styles.pager} aria-label="Lesson navigation">
              {previous ? (
                <Link
                  to={`/courses/${course.slug}/lessons/${previous.slug}`}
                  className={styles.prev}
                >
                  <span aria-hidden="true">←</span>
                  <span>
                    <em>Previous</em>
                    {previous.frontmatter.title}
                  </span>
                </Link>
              ) : (
                <span />
              )}
              {next ? (
                <Link
                  to={`/courses/${course.slug}/lessons/${next.slug}`}
                  className={styles.next}
                >
                  <span>
                    <em>Next</em>
                    {next.frontmatter.title}
                  </span>
                  <span aria-hidden="true">→</span>
                </Link>
              ) : (
                <span />
              )}
            </nav>
          </footer>
        </article>
      </div>
    </div>
  );
}

function LessonBody({ entry }: { entry: LessonEntry }) {
  const [Loaded, setLoaded] = useState<ComponentType | null>(null);
  const [loadError, setLoadError] = useState(false);

  useEffect(() => {
    let cancelled = false;
    entry
      .load()
      .then((component) => {
        if (!cancelled) setLoaded(() => component);
      })
      .catch(() => {
        if (!cancelled) setLoadError(true);
      });
    return () => {
      cancelled = true;
    };
  }, [entry]);

  if (loadError) {
    return <p>This lesson failed to load. Check the console for details.</p>;
  }

  if (!Loaded) {
    return <p className={styles.loading}>Loading lesson…</p>;
  }

  return <Loaded />;
}

function Sidebar({
  bundle,
  currentSlug,
  progress,
}: {
  bundle: CourseBundle;
  currentSlug: string;
  progress: ProgressState;
}) {
  const groups = groupLessons(bundle);

  return (
    <div className={styles.sidebar}>
      <Link to={`/courses/${bundle.course.slug}`} className={styles.sidebarCourse}>
        <span className={styles.sidebarEyebrow}>Course</span>
        {bundle.course.title}
      </Link>

      <nav aria-label="Lessons">
        {groups.map((group) => (
          <div key={group.module.slug} className={styles.sidebarGroup}>
            <span className={styles.sidebarGroupTitle}>{group.module.title}</span>
            <ol>
              {group.lessons.map((lesson) => {
                const active = lesson.slug === currentSlug;
                const done = isLessonComplete(progress, bundle.course.slug, lesson.slug);
                return (
                  <li key={lesson.slug}>
                    <Link
                      to={`/courses/${bundle.course.slug}/lessons/${lesson.slug}`}
                      className={[active ? styles.sidebarActive : "", done ? styles.sidebarDone : ""]
                        .filter(Boolean)
                        .join(" ")}
                      aria-current={active ? "page" : undefined}
                    >
                      <span className={styles.sidebarStatus} aria-hidden="true">
                        {done ? "✓" : String(lesson.frontmatter.order).padStart(2, "0")}
                      </span>
                      <span>{lesson.frontmatter.title}</span>
                    </Link>
                  </li>
                );
              })}
            </ol>
          </div>
        ))}
      </nav>
    </div>
  );
}
