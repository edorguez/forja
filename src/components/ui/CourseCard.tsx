import type { CSSProperties } from "react";
import { Link } from "react-router-dom";
import type { CourseBundle } from "../../lib/content";
import { assetUrl, formatMinutes } from "../../lib/format";
import { Badge } from "./Badge";
import { ProgressBar } from "./ProgressBar";
import styles from "./CourseCard.module.scss";

type CourseCardProps = {
  bundle: CourseBundle;
  completed: number;
};

export function CourseCard({ bundle, completed }: CourseCardProps) {
  const { course, lessons, totalMinutes, isDraft } = bundle;
  const done = Math.round((completed / lessons.length) * 100);

  return (
    <Link
      to={`/courses/${course.slug}`}
      className={styles.card}
      style={{ "--accent-course": course.theme.accent } as CSSProperties}
    >
      <div className={styles.top}>
        <span className={styles.language}>
          <img src={assetUrl(course.language.icon)} alt="" width={22} height={22} />
          {course.language.label}
        </span>
        <span className={styles.badges}>
          {isDraft ? <Badge tone="accent">Preview</Badge> : null}
          <Badge tone="course">{course.level}</Badge>
        </span>
      </div>

      <h3 className={styles.title}>{course.title}</h3>
      <p className={styles.tagline}>{course.tagline}</p>

      <ul className={styles.topics} aria-label="Topics">
        {course.topics.slice(0, 4).map((topic) => (
          <li key={topic}>{topic}</li>
        ))}
      </ul>

      <div className={styles.meta}>
        <span>{lessons.length} lessons</span>
        <span aria-hidden="true">·</span>
        <span>{formatMinutes(totalMinutes)}</span>
        {completed > 0 ? (
          <span className={styles.progress}>
            <ProgressBar value={done} label={`${course.title} progress`} />
            <span>{done}%</span>
          </span>
        ) : null}
      </div>
    </Link>
  );
}
