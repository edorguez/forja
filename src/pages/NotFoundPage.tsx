import { Link } from "react-router-dom";
import styles from "./NotFoundPage.module.scss";

export function NotFoundPage() {
  return (
    <div className={`container ${styles.wrap}`}>
      <span className={styles.code}>404</span>
      <h1>This page hasn&apos;t been forged.</h1>
      <p>The lesson or course you&apos;re looking for doesn&apos;t exist — yet.</p>
      <Link to="/" className={styles.link}>
        Back to the catalog <span aria-hidden="true">→</span>
      </Link>
    </div>
  );
}
