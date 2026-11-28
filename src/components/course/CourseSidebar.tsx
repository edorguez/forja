import { Link } from "react-router-dom";
import { groupLessons, type CourseBundle } from "../../lib/content";
import { isLessonComplete, type ProgressState } from "../../lib/progress";
import styles from "./CourseSidebar.module.scss";

export const INTRO_KEY = "__intro";
export const CONCLUSION_KEY = "__conclusion";

type CourseSidebarProps = {
  bundle: CourseBundle;
  active?: string;
  progress: ProgressState;
};

export function CourseSidebar({ bundle, active, progress }: CourseSidebarProps) {
  const groups = groupLessons(bundle);
  const base = `/courses/${bundle.course.slug}`;

  return (
    <div className={styles.sidebar}>
      <Link to={base} className={styles.sidebarCourse}>
        <span className={styles.sidebarEyebrow}>Course</span>
        {bundle.course.title}
      </Link>

      {bundle.intro ? (
        <Link
          to={`${base}/intro`}
          className={`${styles.docLink} ${active === INTRO_KEY ? styles.sidebarActive : ""}`}
        >
          Introduction
        </Link>
      ) : null}

      <nav aria-label="Lessons">
        {groups.map((group) => (
          <div key={group.module.slug} className={styles.sidebarGroup}>
            <span className={styles.sidebarGroupTitle}>{group.module.title}</span>
            <ol>
              {group.lessons.map((lesson) => {
                const current = lesson.slug === active;
                const done = isLessonComplete(progress, bundle.course.slug, lesson.slug);
                return (
                  <li key={lesson.slug}>
                    <Link
                      to={`${base}/lessons/${lesson.slug}`}
                      className={[current ? styles.sidebarActive : "", done ? styles.sidebarDone : ""]
                        .filter(Boolean)
                        .join(" ")}
                      aria-current={current ? "page" : undefined}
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

      {bundle.conclusion ? (
        <Link
          to={`${base}/conclusion`}
          className={`${styles.docLink} ${styles.docLinkEnd} ${
            active === CONCLUSION_KEY ? styles.sidebarActive : ""
          }`}
        >
          Conclusion & next steps
        </Link>
      ) : null}
    </div>
  );
}
