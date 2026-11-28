import styles from "./ProgressBar.module.scss";

type ProgressBarProps = {
  value: number;
  label?: string;
};

export function ProgressBar({ value, label = "Course progress" }: ProgressBarProps) {
  const clamped = Math.max(0, Math.min(100, Math.round(value)));
  return (
    <div
      className={styles.track}
      role="progressbar"
      aria-label={label}
      aria-valuemin={0}
      aria-valuemax={100}
      aria-valuenow={clamped}
    >
      <div className={styles.fill} style={{ width: `${clamped}%` }} />
    </div>
  );
}
