import { Link } from "react-router-dom";
import { CourseCard } from "../components/ui/CourseCard";
import { getCourses } from "../lib/content";
import { formatMinutes } from "../lib/format";
import { countCompleted, useProgress } from "../lib/progress";
import styles from "./CatalogPage.module.scss";

const STEPS = [
  {
    number: "01",
    title: "Read the lesson",
    body: "Short explanations, diagrams, and annotated code. Every block is explained, and every design choice gets a why.",
  },
  {
    number: "02",
    title: "Build at the checkpoint",
    body: "Each lesson ends with a checkpoint that compiles and passes its tests. You always leave with something that runs.",
  },
  {
    number: "03",
    title: "Own the project",
    body: "The complete finished codebase lives beside the course. Read it, extend it, and use it as a reference for your own.",
  },
];

export function CatalogPage() {
  const progress = useProgress();
  const bundles = getCourses();
  const lessonTotal = bundles.reduce((sum, bundle) => sum + bundle.lessons.length, 0);
  const minutesTotal = bundles.reduce((sum, bundle) => sum + bundle.totalMinutes, 0);
  const featured = bundles[0];

  return (
    <>
      <section className={styles.hero}>
        <div className={`container ${styles.heroInner}`}>
          <div className={styles.heroCopy}>
            <h1>
              Build the thing.
              <br />
              <span className={styles.highlight}>Skip the tutorial.</span>
            </h1>
            <p className={styles.lead}>
              Free, project-based courses for developers who are done copy-pasting. Every lesson
              ends with code that compiles, runs, and passes its tests.
            </p>
            <div className={styles.ctas}>
              {featured ? (
                <Link className={styles.primary} to={`/courses/${featured.course.slug}`}>
                  Start building <span aria-hidden="true">→</span>
                </Link>
              ) : null}
              <a className={styles.secondary} href="#courses">
                Browse courses
              </a>
            </div>
            <p className={styles.note}>
              No accounts. No paywalls. Your progress stays in your browser.
            </p>
          </div>

          <div className={styles.heroArt} aria-hidden="true">
            <div className={styles.artStack}>
              <div className={styles.window}>
              <div className={styles.windowBar}>
                <span />
                <span />
                <span />
                <em>src/scanner.rs</em>
              </div>
              <pre>
                <code>
                  <span className={styles.kw}>enum</span> Token {"{"}
                  {"\n"}    Fn,{"\n"}    Ident(<span className={styles.ty}>String</span>),{"\n"}    Number(
                  <span className={styles.ty}>f64</span>),{"\n"}
                  {"}"}
                  {"\n\n"}
                  <span className={styles.kw}>fn</span> <span className={styles.fn}>scan</span>(
                  source: <span className={styles.ty}>&amp;str</span>) -&gt;{" "}
                  <span className={styles.ty}>Vec</span>&lt;Token&gt; {"{"}
                  {"\n"}    <span className={styles.com}>// one token at a time</span>
                  {"\n"}
                  {"}"}
                </code>
              </pre>
              <div className={styles.testStrip}>
                <span className={styles.check}>✓</span> cargo test — 12 passed
              </div>
            </div>
            <div className={styles.sticker}>every lesson ships working code</div>
            </div>
          </div>
        </div>
      </section>

      <section className={styles.stats} aria-label="Catalog at a glance">
        <div className="container">
          <dl className={styles.statsRow}>
            <div>
              <dt>Courses</dt>
              <dd>{bundles.length}</dd>
            </div>
            <div>
              <dt>Lessons</dt>
              <dd>{lessonTotal}</dd>
            </div>
            <div>
              <dt>Guided build time</dt>
              <dd>{formatMinutes(minutesTotal)}</dd>
            </div>
            <div>
              <dt>Broken tutorials</dt>
              <dd>0</dd>
            </div>
          </dl>
        </div>
      </section>

      <section id="courses" className={styles.catalog}>
        <div className="container">
          <div className={styles.sectionHead}>
            <h2>The catalog</h2>
            <p>Pick a project. Build it for real.</p>
          </div>

          {bundles.length > 0 ? (
            <div className={styles.grid}>
              {bundles.map((bundle) => (
                <CourseCard
                  key={bundle.course.slug}
                  bundle={bundle}
                  completed={countCompleted(
                    progress,
                    bundle.course.slug,
                    bundle.lessons.map((lesson) => lesson.slug),
                  )}
                />
              ))}
            </div>
          ) : (
            <p className={styles.empty}>The first course is being forged. Check back soon.</p>
          )}
        </div>
      </section>

      <section className={styles.how} aria-labelledby="how-heading">
        <div className="container">
          <div className={styles.sectionHead}>
            <h2 id="how-heading">How Forja works</h2>
            <p>Read, build, keep. No video marathons.</p>
          </div>
          <ol className={styles.steps}>
            {STEPS.map((step) => (
              <li key={step.number} className={styles.step}>
                <span className={styles.stepNumber}>{step.number}</span>
                <h3>{step.title}</h3>
                <p>{step.body}</p>
              </li>
            ))}
          </ol>
        </div>
      </section>
    </>
  );
}
