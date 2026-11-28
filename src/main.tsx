import "@fontsource-variable/inter";
import "@fontsource-variable/jetbrains-mono";
import "@fontsource-variable/space-grotesk";
import { StrictMode } from "react";
import { createRoot, hydrateRoot } from "react-dom/client";
import { BrowserRouter } from "react-router-dom";
import { App } from "./App";
import { preloadCurrentRoute } from "./lib/content";
import "./styles/global.scss";

const basename = import.meta.env.BASE_URL.replace(/\/$/, "") || "/";
const container = document.getElementById("root")!;

async function boot() {
  await preloadCurrentRoute();

  const app = (
    <StrictMode>
      <BrowserRouter basename={basename}>
        <App />
      </BrowserRouter>
    </StrictMode>
  );

  if (container.hasChildNodes()) {
    hydrateRoot(container, app);
  } else {
    createRoot(container).render(app);
  }
}

void boot();
