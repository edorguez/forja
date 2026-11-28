import type { ReactNode } from "react";
import styles from "./Notes.module.scss";

export function Why({ children }: { children: ReactNode }) {
  return (
    <section className={styles.why} aria-label="Why this approach">
      <span className={styles.eyebrow}>Why this approach</span>
      <div className={styles.body}>{children}</div>
    </section>
  );
}

export function Challenge({ children }: { children: ReactNode }) {
  return (
    <section className={styles.challenge} aria-label="Mini-challenge">
      <span className={styles.eyebrow}>Mini-challenge</span>
      <div className={styles.body}>{children}</div>
    </section>
  );
}

export function Summary({ children }: { children: ReactNode }) {
  return (
    <section className={styles.summary} aria-label="What you learned">
      <span className={styles.eyebrow}>What you learned</span>
      <div className={styles.body}>{children}</div>
    </section>
  );
}

export function Checkpoint({ tag }: { tag?: string }) {
  return (
    <span className={styles.checkpoint}>
      <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="2" aria-hidden="true">
        <path d="m3 8.5 3.2 3L13 4.5" strokeLinecap="round" strokeLinejoin="round" />
      </svg>
      <span>Checkpoint</span>
      {tag ? <code>{tag}</code> : null}
    </span>
  );
}
