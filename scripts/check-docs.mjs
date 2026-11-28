// Fails if a doc cites a path or symbol that does not exist.
//
// Checked: inline code spans in AGENTS.md, DESIGN.md, README.md and docs/**.md.
// - `some/path` (contains "/"): the path must exist.
// - `some/path.rs#name`: the file must exist and contain `name` as a word.
// Skipped: URLs, globs, placeholders (<...>), Windows paths (\ or %VAR%),
// home paths (~), CLI commands (contain spaces), and any line that names a
// future milestone, like "(from M3)" or "(M3+)".

import { existsSync, readFileSync, readdirSync, statSync } from "node:fs";
import { join, relative, dirname } from "node:path";
import { fileURLToPath } from "node:url";

const root = join(dirname(fileURLToPath(import.meta.url)), "..");

function markdownFiles() {
  const files = ["AGENTS.md", "DESIGN.md", "README.md"].filter((f) =>
    existsSync(join(root, f)),
  );
  const walk = (dir) => {
    for (const name of readdirSync(join(root, dir))) {
      const path = join(dir, name);
      if (statSync(join(root, path)).isDirectory()) walk(path);
      else if (name.endsWith(".md")) files.push(path);
    }
  };
  if (existsSync(join(root, "docs"))) walk("docs");
  return files;
}

const FUTURE = /\((?:from )?M\d+\+?\)/;
const SKIP = /^[a-z]+:\/\/|[*<>\\%~ ]|^-/;

function check(token) {
  if (SKIP.test(token)) return null;
  const [path, symbol] = token.split("#");
  if (!path.includes("/") && symbol === undefined) return null;
  const full = join(root, path.replace(/\/$/, ""));
  if (!existsSync(full)) return `missing path ${path}`;
  if (symbol !== undefined) {
    if (statSync(full).isDirectory()) return `${path} is a folder, cannot hold #${symbol}`;
    const word = new RegExp(`\\b${symbol.replace(/[.*+?^${}()|[\]\\]/g, "\\$&")}\\b`);
    if (!word.test(readFileSync(full, "utf8"))) return `${path} has no symbol ${symbol}`;
  }
  return null;
}

const problems = [];
for (const file of markdownFiles()) {
  const lines = readFileSync(join(root, file), "utf8").split("\n");
  let fenced = false;
  lines.forEach((line, i) => {
    if (line.trimStart().startsWith("```")) fenced = !fenced;
    if (fenced || FUTURE.test(line)) return;
    for (const [, token] of line.matchAll(/`([^`\n]+)`/g)) {
      const problem = check(token.trim());
      if (problem) problems.push(`${relative(root, join(root, file))}:${i + 1}: ${problem}`);
    }
  });
}

if (problems.length) {
  console.error(problems.join("\n"));
  console.error(`\n${problems.length} broken doc reference(s).`);
  process.exit(1);
}
console.log("Docs references OK.");
