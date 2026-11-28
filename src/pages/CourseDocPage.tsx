import { MDXProvider } from "@mdx-js/react";
import { useEffect, useState, type ComponentType, type CSSProperties } from "react";
import { Link, useParams } from "react-router-dom";
import { CONCLUSION_KEY, CourseSidebar, INTRO_KEY } from "../components/course/CourseSidebar";
import { mdxComponents } from "../components/mdx/MdxComponents";
import { getCourse, type DocEntry } from "../lib/content";
import { useProgress } from "../lib/progress";
import { NotFoundPage } from "./NotFoundPage";
import styles from "./LessonPage.module.scss";

type DocKind = "intro" | "conclusion";

export function CourseDocPage({ kind }: { kind: DocKind }) {
  const { courseSlug = "" } = useParams();
  const progress = useProgress();
  const bundle = getCourse(courseSlug);
  const doc = bundle ? (kind === "intro" ? bundle.intro : bundle.conclusion) : undefined;

  useEffect(() => {
    window.scrollTo(0, 0);
  }, [courseSlug, kind]);

  if (!bundle || !doc) return <NotFoundPage />;

  const { course, lessons } = bundle;
  const base = `/courses/${course.slug}`;
  const label = kind === "intro" ? "Introduction" : "Conclusion & next steps";
  const active = kind === "intro" ? INTRO_KEY : CONCLUSION_KEY;
  const firstLesson = lessons[0];

  return (
    <div
      className={styles.page}
      style={{ "--accent-course": course.theme.accent } as CSSProperties}
    >
      <div className={`container ${styles.layout}`}>
        <aside className={styles.aside}>
          <CourseSidebar bundle={bundle} active={active} progress={progress} />
        </aside>

        <details className={styles.mobileNav}>
          <summary>Course contents</summary>
          <CourseSidebar bundle={bundle} active={active} progress={progress} />
        </details>

        <article className={styles.article}>
          <header className={styles.head}>
            <nav className={styles.crumb} aria-label="Breadcrumb">
              <Link to={base}>{course.title}</Link>
              <span aria-hidden="true">/</span>
              <span>{label}</span>
            </nav>
            <h1>{label}</h1>
            <div className={styles.metaRow}>
              <span>
                {kind === "intro"
                  ? "What you are building and how this course works"
                  : "What you learned, and where to go next"}
              </span>
            </div>
          </header>

          <div className={styles.prose}>
            <MDXProvider components={mdxComponents}>
              <DocBody entry={doc} />
            </MDXProvider>
          </div>

          <footer className={styles.footer}>
            <nav className={styles.pager} aria-label="Course navigation">
              {kind === "intro" ? (
                <span />
              ) : (
                <Link to={base} className={styles.prev}>
                  <span aria-hidden="true">←</span>
                  <span>
                    <em>Course</em>
                    Back to the overview
                  </span>
                </Link>
              )}
              <Link
                to={`${base}/lessons/${firstLesson.slug}`}
                className={styles.next}
              >
                <span>
                  <em>{kind === "intro" ? "Begin" : "Revisit"}</em>
                  {kind === "intro" ? "Lesson 1" : "Lesson 1 — start again"}
                </span>
                <span aria-hidden="true">→</span>
              </Link>
            </nav>
          </footer>
        </article>
      </div>
    </div>
  );
}

function DocBody({ entry }: { entry: DocEntry }) {
  const [Loaded, setLoaded] = useState<ComponentType | null>(() => entry.component ?? null);
  const [loadError, setLoadError] = useState(false);

  useEffect(() => {
    if (entry.component) return;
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

  if (loadError) return <p>This section failed to load. Check the console for details.</p>;
  if (!Loaded) return <p className={styles.loading}>Loading…</p>;
  return <Loaded />;
}
