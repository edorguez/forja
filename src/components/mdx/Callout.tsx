import type { ReactNode } from "react";
import styles from "./Callout.module.scss";

export type CalloutType = "hint" | "gotcha" | "definition" | "worth-knowing";

const LABELS: Record<CalloutType, string> = {
  hint: "Hint",
  gotcha: "Gotcha",
  definition: "Definition",
  "worth-knowing": "Worth knowing",
};

const ICONS: Record<CalloutType, ReactNode> = {
  hint: (
    <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true">
      <circle cx="8" cy="8" r="3" />
      <path d="M8 1v2M8 13v2M1 8h2M13 8h2M3.2 3.2l1.4 1.4M11.4 11.4l1.4 1.4M12.8 3.2l-1.4 1.4M4.6 11.4l-1.4 1.4" />
    </svg>
  ),
  gotcha: (
    <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true">
      <path d="M8 2 1.5 13.5h13L8 2Z" strokeLinejoin="round" />
      <path d="M8 6v3.5" strokeLinecap="round" />
      <circle cx="8" cy="11.6" r="0.5" fill="currentColor" stroke="none" />
    </svg>
  ),
  definition: (
    <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true">
      <path d="M2.5 3h4A1.5 1.5 0 0 1 8 4.5V14a1.2 1.2 0 0 0-1.2-1.2H2.5V3Z" strokeLinejoin="round" />
      <path d="M13.5 3h-4A1.5 1.5 0 0 0 8 4.5V14a1.2 1.2 0 0 1 1.2-1.2h4.3V3Z" strokeLinejoin="round" />
      <path d="M4 6h2M4 8.5h2M10 6h2M10 8.5h2" strokeLinecap="round" />
    </svg>
  ),
  "worth-knowing": (
    <svg viewBox="0 0 16 16" fill="none" stroke="currentColor" strokeWidth="1.6" aria-hidden="true">
      <path d="m8 1.8 1.8 3.9 4.2.5-3.1 2.9.8 4.2L8 11.2l-3.7 2.1.8-4.2L2 6.2l4.2-.5L8 1.8Z" strokeLinejoin="round" />
    </svg>
  ),
};

type CalloutProps = {
  type?: CalloutType;
  title?: string;
  children: ReactNode;
};

export function Callout({ type = "hint", title, children }: CalloutProps) {
  const label = title ?? LABELS[type];
  return (
    <aside className={`${styles.callout} ${styles[type]}`} aria-label={label}>
      <div className={styles.header}>
        <span className={styles.icon}>{ICONS[type]}</span>
        <span className={styles.label}>{label}</span>
      </div>
      <div className={styles.body}>{children}</div>
    </aside>
  );
}
