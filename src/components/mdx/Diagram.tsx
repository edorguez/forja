import { useEffect, useId, useState } from "react";
import { assetUrl } from "../../lib/format";
import styles from "./Diagram.module.scss";

type MermaidProps = {
  type?: "mermaid";
  code: string;
  caption?: string;
};

type SvgProps = {
  type: "svg";
  src: string;
  alt: string;
  caption?: string;
};

type DiagramProps = MermaidProps | SvgProps;

export function Diagram(props: DiagramProps) {
  if (props.type === "svg") {
    return (
      <figure className={styles.figure}>
        <img src={assetUrl(props.src)} alt={props.alt} className={styles.image} />
        {props.caption ? <figcaption>{props.caption}</figcaption> : null}
      </figure>
    );
  }
  return <MermaidDiagram code={props.code} caption={props.caption} />;
}

function MermaidDiagram({ code, caption }: MermaidProps) {
  const rawId = useId();
  const stableId = rawId.replace(/[^a-zA-Z0-9]/g, "");
  const [svg, setSvg] = useState("");
  const [failed, setFailed] = useState(false);

  useEffect(() => {
    let cancelled = false;

    async function render() {
      try {
        const mermaid = (await import("mermaid")).default;
        mermaid.initialize({
          startOnLoad: false,
          theme: "base",
          securityLevel: "strict",
          fontFamily: "Inter Variable, Inter, sans-serif",
          fontSize: 14,
          themeVariables: {
            background: "#f7f7f0",
            primaryColor: "#c8f04b",
            primaryTextColor: "#101014",
            primaryBorderColor: "#101014",
            lineColor: "#101014",
            secondaryColor: "#ffffff",
            tertiaryColor: "#efefe4",
          },
        });
        const result = await mermaid.render(`mermaid${stableId}`, code);
        if (!cancelled) setSvg(result.svg);
      } catch {
        if (!cancelled) setFailed(true);
      }
    }

    void render();
    return () => {
      cancelled = true;
    };
  }, [code, stableId]);

  return (
    <figure className={styles.figure}>
      <div className={styles.canvas} aria-busy={!svg && !failed}>
        {failed ? (
          <pre className={styles.fallback}>{code}</pre>
        ) : svg ? (
          <div className={styles.svg} dangerouslySetInnerHTML={{ __html: svg }} />
        ) : (
          <span className={styles.loading}>Rendering diagram…</span>
        )}
      </div>
      {caption ? <figcaption>{caption}</figcaption> : null}
    </figure>
  );
}
