import type { ReactNode } from "react";
import styles from "./Badge.module.scss";

type BadgeProps = {
  children: ReactNode;
  tone?: "default" | "accent" | "course" | "inverse";
};

export function Badge({ children, tone = "default" }: BadgeProps) {
  return <span className={`${styles.badge} ${styles[tone]}`}>{children}</span>;
}
