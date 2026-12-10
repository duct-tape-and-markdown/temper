/**
 * Dependencies run one way: the patterns build on the kernel, and no kernel module imports
 * a pattern. A fact the kernel must act on for a pattern rides the member as a kernel-owned
 * mark instead. The scan reads `sdk/src`'s own import specifiers — static, re-export and
 * dynamic — through TypeScript's pre-processor, so a type-only import counts too.
 */
import assert from "node:assert/strict";
import { readdirSync, readFileSync } from "node:fs";
import { dirname, join, relative, resolve } from "node:path";
import { test } from "node:test";
import { fileURLToPath } from "node:url";
import ts from "typescript";

const SRC = resolve(dirname(fileURLToPath(import.meta.url)), "../../src");

/** The pattern modules, by their path under `sdk/src` without extension. */
const PATTERNS = new Set(["patterns", "playbook", "reference"]);

/** Every `.ts` module under `dir`, as its path under `sdk/src` without extension. */
function modules(dir: string): string[] {
  return readdirSync(dir, { withFileTypes: true }).flatMap((entry) => {
    const path = join(dir, entry.name);
    if (entry.isDirectory()) return modules(path);
    return entry.name.endsWith(".ts") ? [relative(SRC, path).replace(/\.ts$/, "").split("\\").join("/")] : [];
  });
}

/** The module a relative specifier in `from` names, as its path under `sdk/src` without extension. */
function target(from: string, specifier: string): string | undefined {
  if (!specifier.startsWith(".")) return undefined;
  const absolute = resolve(SRC, dirname(from), specifier);
  return relative(SRC, absolute).replace(/\.(js|ts)$/, "").split("\\").join("/");
}

test("no kernel module under sdk/src imports a pattern module", () => {
  const kernel = modules(SRC).filter((module) => !PATTERNS.has(module));
  assert.ok(kernel.length > 0, "the scan should find kernel modules under sdk/src");
  for (const pattern of PATTERNS) {
    assert.ok(modules(SRC).includes(pattern), `pattern module \`${pattern}\` should exist under sdk/src`);
  }
  let specifiers = 0;
  const breaks: string[] = [];
  for (const module of kernel) {
    const source = readFileSync(join(SRC, `${module}.ts`), "utf8");
    for (const { fileName } of ts.preProcessFile(source, true, true).importedFiles) {
      specifiers += 1;
      const named = target(module, fileName);
      if (named !== undefined && PATTERNS.has(named)) breaks.push(`${module}.ts imports ${fileName}`);
    }
  }
  assert.ok(specifiers > 0, "the scan should read import specifiers from the kernel modules");
  assert.deepEqual(breaks, [], "a kernel module imports a pattern module");
});
