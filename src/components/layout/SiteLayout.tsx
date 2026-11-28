import { Link, NavLink, Outlet } from "react-router-dom";
import { ThemeToggle } from "../ui/ThemeToggle";
import styles from "./SiteLayout.module.scss";

export function SiteLayout() {
  return (
    <div className={styles.shell}>
      <header className={styles.header}>
        <div className={`container ${styles.nav}`}>
          <Link to="/" className={styles.brand} aria-label="Forja home">
            <span className={styles.mark} aria-hidden="true">F</span>
            <span className={styles.wordmark}>forja</span>
          </Link>

          <nav className={styles.links} aria-label="Main">
            <NavLink
              to="/"
              end
              className={({ isActive }) => (isActive ? styles.active : undefined)}
            >
              Courses
            </NavLink>
            <a href="https://edoutput.dev" target="_blank" rel="noreferrer noopener">
              Portfolio <span aria-hidden="true">↗</span>
            </a>
            <ThemeToggle />
          </nav>
        </div>
      </header>

      <main id="main" className={styles.main}>
        <Outlet />
      </main>

      <footer className={styles.footer}>
        <div className={`container ${styles.footerInner}`}>
          <p>
            <strong>forja</strong> — learn by building. Free, project-based courses that end every
            lesson with working, tested code.
          </p>
          <p className={styles.footerMeta}>
            Courses forged with{" "}
            <a href="https://github.com/" target="_blank" rel="noreferrer noopener">
              build-x
            </a>
            <span aria-hidden="true"> · </span>
            by{" "}
            <a href="https://edoutput.dev" target="_blank" rel="noreferrer noopener">
              edoutput.dev
            </a>
          </p>
        </div>
      </footer>
    </div>
  );
}
