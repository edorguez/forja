import { execFileSync } from "node:child_process";
import { createRequire } from "node:module";
import { readFileSync } from "node:fs";

/**
 * npm has a long-standing bug where optional platform bindings are sometimes
 * omitted. Install the two native bindings this project needs for the current
 * platform, but only if they are missing.
 */
const require = createRequire(import.meta.url);

const suffix = (() => {
  const { platform, arch } = process;
  if (platform === "darwin" && arch === "arm64") return "darwin-arm64";
  if (platform === "darwin" && arch === "x64") return "darwin-x64";
  if (platform === "linux" && arch === "x64") return "linux-x64-gnu";
  if (platform === "linux" && arch === "arm64") return "linux-arm64-gnu";
  if (platform === "win32" && arch === "x64") return "win32-x64-msvc";
  return null;
})();

if (!suffix) {
  console.log(`[native] no binding mapping for ${process.platform}/${process.arch}; skipping`);
  process.exit(0);
}

const version = (packageName) =>
  JSON.parse(readFileSync(`node_modules/${packageName}/package.json`, "utf8")).version;

const packages = [
  { name: `@oxlint/binding-${suffix}`, version: version("oxlint") },
  { name: `@rolldown/binding-${suffix}`, version: version("rolldown") },
];

const missing = packages.filter(({ name }) => {
  try {
    require.resolve(name);
    return false;
  } catch {
    return true;
  }
});

if (missing.length === 0) {
  console.log("[native] bindings present");
  process.exit(0);
}

const npm = process.platform === "win32" ? "npm.cmd" : "npm";
const specs = missing.map(({ name, version: pinned }) => `${name}@${pinned}`);
console.log(`[native] installing ${specs.join(", ")}`);
execFileSync(npm, ["install", "--no-save", "--ignore-scripts", ...specs], {
  stdio: "inherit",
});
