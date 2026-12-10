#!/usr/bin/env node
/**
 * The cargo validator the harness package's `scriptRunner` drives
 * (`declaration.ts`, `runner`). Invoked once per judge operation, in the tree
 * under judgment, with each requested `tests[]` line as an argument; answers
 * every line on stdout in the package's verdict-line encoding (`pass`, `fail`,
 * `red` and `loose`, as `@dtmd/flume/harness`'s scriptRunner states them).
 *
 * A line names a Rust test by its words (PROTOCOL.md, "Tests"). A test
 * function carries it when either holds:
 * - its name, letters and digits only, contains the line's letters and digits
 *   (`a layout's frontmatter reads` is carried by `a_layouts_frontmatter_reads`);
 * - the line's words appear in order among the name's words, so a name may
 *   spell out punctuation an identifier cannot hold (`` a `.`-rooted locus ``
 *   is carried by `a_dot_rooted_locus`).
 *
 * Runs nextest filtered to the tests that could carry a requested line — a
 * pre-filter the answer never depends on: a test the filter misses answers
 * `fail`, which the judge reports loud, never a false `pass`. A line no cargo
 * test carries falls to the SDK suite: the runner builds `sdk/` and runs its
 * `node --test` files, and a passing test whose title carries the line answers
 * it, with the `sdk/test/` file that declares the title. temper's tests are
 * the two suites together, so the judge proves an SDK line red on base the way
 * it proves a cargo one.
 */
import { spawnSync } from "node:child_process";
import { existsSync, readdirSync, readFileSync } from "node:fs";
import { join } from "node:path";
import { fileURLToPath } from "node:url";

/** A line or a name reduced to the letters and digits the match compares. */
export const squash = (text) => text.toLowerCase().replace(/[^a-z0-9]+/g, "");

/** A line or a name split into its lowercase words. */
export const words = (text) => text.toLowerCase().split(/[^a-z0-9]+/).filter(Boolean);

/** True when every word of `want` appears in `have`, in order, gaps allowed. */
export const inOrder = (want, have) => {
  let at = 0;
  for (const word of have) if (at < want.length && word === want[at]) at++;
  return want.length > 0 && at === want.length;
};

/** Whether a test function name carries a requested line. */
export const carries = (fnName, line) =>
  (squash(line).length > 0 && squash(fnName).includes(squash(line))) || inOrder(words(line), words(fnName));

/**
 * A nextest filter regex over-approximating `carries`: the line's words in
 * order with anything between. The verdict, never the filter, decides.
 */
export const lineRegex = (line) => words(line).join(".*");

/**
 * Split a libtest-json name (`temper::it$acceptance::a_case`) into its binary
 * id and module path. A name with no `$` is a library test of the crate root.
 */
export const parseName = (full) => {
  const dollar = full.indexOf("$");
  if (dollar < 0) return { binary: full.split("::")[0], path: full.split("::").slice(1) };
  return { binary: full.slice(0, dollar), path: full.slice(dollar + 1).split("::") };
};

/**
 * The run-relative file holding a test, from its binary and module path. The
 * crate is flat (`specs/process/architecture.md`): a lib test's first module
 * segment is `src/<seg>.rs`, the integration binary `it` is `tests/it/`, and
 * anything unresolvable falls back to the binary's root file.
 */
export const fileOf = (binary, path, exists = existsSync, root = ".") => {
  const mods = path.slice(0, -1);
  const isIt = /(^|::)it$/.test(binary);
  const base = isIt ? "tests/it" : "src";
  const rootFile = isIt ? "tests/it/main.rs" : binary.includes("bin/") ? "src/main.rs" : "src/lib.rs";
  for (let depth = mods.length; depth >= 1; depth--) {
    const rel = mods.slice(0, depth).filter((m) => m !== "tests").join("/");
    if (rel.length === 0) continue;
    for (const candidate of [`${base}/${rel}.rs`, `${base}/${rel}/mod.rs`]) {
      if (exists(join(root, candidate))) return candidate;
    }
  }
  return rootFile;
};

/** How a check failed, folded to the one line the judge quotes. */
export const oneLine = (text) => (text ?? "").replace(/\s+/g, " ").trim().slice(0, 400) || "failed";

/** A libtest failure's captured output → its panic site and message, or the output itself. */
export const panicOf = (stdout) => {
  const m = /panicked at ([^\n]*)\n([^\n]*)/.exec(stdout ?? "");
  return oneLine(m ? `panicked at ${m[1]} ${m[2]}` : stdout);
};

/**
 * The first compile error in a build's output, as a `loose` verdict line naming its file:
 * rustc's `error…` with its `--> file:line`, or tsc's `file(line,col): error TS…` under
 * `root`. A suite that does not build runs no test, so this is the only account the judge
 * gets of why; it rides the refusal to build. Undefined when the output holds no error.
 */
export const compileError = (output, root = "", fallback = "") => {
  const ts = /^(\S+?)\(\d+,\d+\): (error TS\d+: .*)$/m.exec(output);
  if (ts) return `flume\tloose\t${root ? `${root}/${ts[1]}` : ts[1]}\t${oneLine(`does not build: ${ts[1]}: ${ts[2]}`)}`;
  const rust = /^(error(?:\[E\d+\])?: .*)$(?:[\s\S]*?--> ([^:\s]+):(\d+))?/m.exec(output);
  if (!rust) return undefined;
  const file = rust[2] ?? fallback;
  if (!file) return undefined;
  return `flume\tloose\t${file}\t${oneLine(`does not build: ${rust[2] ? `${rust[2]}:${rust[3]}: ` : ""}${rust[1]}`)}`;
};

/** One test event stream (libtest-json lines) → passing, failed and ignored tests. */
export const readEvents = (stdout) => {
  const passed = [];
  const failed = [];
  const ignored = [];
  for (const line of stdout.split("\n")) {
    if (!line.startsWith("{")) continue;
    let event;
    try {
      event = JSON.parse(line);
    } catch {
      continue;
    }
    if (event.type !== "test") continue;
    if (event.event === "ok") passed.push(event.name);
    if (event.event === "failed") failed.push({ name: event.name, message: panicOf(event.stdout) });
    if (event.event === "ignored") ignored.push(event.name);
  }
  return { passed, failed, ignored };
};

/** One `node --test` TAP stream → the titles of passing, failed and skipped tests. */
export const readTap = (stdout) => {
  const passed = [];
  const failed = [];
  const skipped = [];
  let open;
  const rows = stdout.split("\n");
  for (let i = 0; i < rows.length; i++) {
    const m = /^\s*(not )?ok \d+ - (.*)$/.exec(rows[i]);
    if (!m) {
      const error = open && /^\s*error:\s*(.*)$/.exec(rows[i]);
      if (error) {
        const block = /^[|>]-?$/.test(error[1]);
        open.message = oneLine((block ? rows[i + 1] : error[1]).replace(/^'|'$/g, ""));
        open = undefined;
      }
      continue;
    }
    open = undefined;
    const directive = / # (SKIP|TODO)\b.*$/i.exec(m[2]);
    const title = m[2].replace(/ # (SKIP|TODO)\b.*$/i, "").replace(/\\#/g, "#");
    if (directive) skipped.push(title);
    else if (m[1]) failed.push((open = { name: title, message: "not ok" }));
    else passed.push(title);
  }
  return { passed, failed, skipped };
};

/** The `sdk/test/` source file whose text declares a test title, or the suite's dir when none does. */
export const sdkFileOf = (title, root = ".", list = (d) => readdirSync(d), read = (f) => readFileSync(f, "utf8")) => {
  const dir = join(root, "sdk/test");
  for (const name of list(dir).filter((f) => f.endsWith(".ts")).sort()) {
    if (read(join(dir, name)).includes(title)) return `sdk/test/${name}`;
  }
  return "sdk/test";
};

/**
 * Answer each line from a suite's results: `pass` from a passing test that carries it, `red`
 * from a failing one, `fail` when none does. The judge proves a line on the base only by a
 * `red` under its name. A failure carrying no line is `loose`, so a red run never reads green.
 * `nameOf` gives the name a result is matched by; `fileOfName` the file that declares it.
 */
export const answerLines = (lines, { passed, failed }, nameOf, fileOfName) => {
  const answers = lines.map((line) => {
    const pass = passed.find((name) => carries(nameOf(name), line));
    if (pass) return `flume\tpass\t${fileOfName(pass)}\t${line}`;
    const red = failed.find((f) => carries(nameOf(f.name), line));
    if (red) return `flume\tred\t${fileOfName(red.name)}\t${red.message}\t${line}`;
    return `flume\tfail\t\t${line}`;
  });
  const loose = failed
    .filter((f) => !lines.some((line) => carries(nameOf(f.name), line)))
    .map((f) => `flume\tloose\t${fileOfName(f.name)}\t${f.message}`);
  return { answers, loose };
};

/** Answer each line from the SDK suite's results, matched by title. */
export const sdkVerdicts = (lines, results, fileOfTitle) => answerLines(lines, results, (title) => title, fileOfTitle);

/**
 * node's `--test-name-pattern` for `lines`: case-insensitive, since `lineRegex` lowercases
 * a line's words and a title may capitalize one (`UNVERIFIED`). node reads a value written
 * as a regex literal with its flags (probed on node v22.23.5, 2026-12-02); `carries`
 * still decides the verdict.
 */
export const namePattern = (lines) => `/${lines.map(lineRegex).join("|")}/i`;

const runSdk = (lines) => {
  if (!existsSync("sdk/package.json")) return { passed: [], failed: [] };
  const build = spawnSync("npm", ["--prefix", "sdk", "run", "build", "--silent"], { encoding: "utf8", maxBuffer: 64 * 1024 * 1024, stdio: ["ignore", "pipe", "pipe"] });
  if (build.status !== 0) {
    const output = `${build.stdout ?? ""}${build.stderr ?? ""}`;
    process.stderr.write(`${output}runner: the SDK build failed, so no SDK line passes\n`);
    return { passed: [], failed: [], broke: compileError(output, "sdk", "sdk/package.json") };
  }
  const run = spawnSync("node", ["--test", "--test-reporter=tap", `--test-name-pattern=${namePattern(lines)}`, "dist/test/**/*.test.js"], {
    cwd: "sdk",
    encoding: "utf8",
    maxBuffer: 256 * 1024 * 1024,
    stdio: ["ignore", "pipe", "inherit"],
  });
  return readTap(run.stdout ?? "");
};

/** Answer each requested line from the cargo suite's results, matched by test function name. */
export const verdicts = (lines, results, exists = existsSync) =>
  answerLines(
    lines,
    results,
    (full) => parseName(full).path.at(-1) ?? "",
    (full) => {
      const { binary, path } = parseName(full);
      return fileOf(binary, path, exists);
    },
  );

const main = (lines) => {
  if (lines.length === 0) return 0;
  // A tree that does not build answers every line `fail`, which is true: the judge's base
  // run lays new tests over the base, where they need not compile. An absent nextest is no
  // verdict at all, so it states nothing and scriptRunner refuses the run loudly.
  if (spawnSync("cargo", ["nextest", "--version"], { stdio: "ignore" }).status !== 0) {
    process.stderr.write("runner: `cargo nextest` is not installed on this host, so no line is answered\n");
    return 1;
  }
  const filter = lines.map((l) => `test(/${lineRegex(l)}/)`).join(" | ");
  const run = spawnSync(
    "cargo",
    ["nextest", "run", "--no-fail-fast", "--no-tests=warn", "--test-threads", "4", "--message-format", "libtest-json-plus", "-E", filter],
    {
      encoding: "utf8",
      maxBuffer: 256 * 1024 * 1024,
      stdio: ["ignore", "pipe", "pipe"],
      env: { CARGO_BUILD_JOBS: "4", ...process.env, NEXTEST_EXPERIMENTAL_LIBTEST_JSON: "1" },
    },
  );
  if (run.error) {
    process.stderr.write(`runner: cargo nextest did not start: ${run.error.message}\n`);
    return 1;
  }
  process.stderr.write(run.stderr ?? "");
  const events = readEvents(run.stdout ?? "");
  const ranNone = events.passed.length + events.failed.length + events.ignored.length === 0;
  const cargoBroke = run.status !== 0 && ranNone ? compileError(run.stderr ?? "", "", "Cargo.toml") : undefined;
  const cargo = verdicts(lines, events);
  const missed = lines.filter((_, i) => cargo.answers[i].startsWith("flume\tfail"));
  const sdkRun = missed.length === 0 ? undefined : runSdk(missed);
  const sdk = sdkRun ? sdkVerdicts(missed, sdkRun, (title) => sdkFileOf(title)) : { answers: [], loose: [] };
  const answer = lines.map((line, i) => (cargo.answers[i].startsWith("flume\tfail") ? sdk.answers[missed.indexOf(line)] : cargo.answers[i]));
  const broke = [cargoBroke, sdkRun?.broke].filter(Boolean);
  process.stdout.write(`${[...answer, ...cargo.loose, ...sdk.loose, ...broke].join("\n")}\n`);
  return 0;
};

if (process.argv[1] && fileURLToPath(import.meta.url) === process.argv[1]) {
  process.exitCode = main(process.argv.slice(2));
}
