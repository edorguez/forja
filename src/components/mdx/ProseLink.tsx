import type { AnchorHTMLAttributes } from "react";

export function ProseLink({ href, children, ...rest }: AnchorHTMLAttributes<HTMLAnchorElement>) {
  const external = href?.startsWith("http");
  return (
    <a
      href={href}
      className="prose-link"
      {...(external ? { target: "_blank", rel: "noreferrer noopener" } : {})}
      {...rest}
    >
      {children}
    </a>
  );
}
