//! Shared fixtures for the integration suites under `tests/it/` — one home for
//! scaffolding (temp dirs, fixture paths, the SDK vendoring used by tests that
//! drive a real `node` subprocess) every suite would otherwise carry its own
//! copy of.
//!
//! The suites compile as one crate, so this module is compiled once with every
//! caller in view. Dead-code analysis is therefore exact here and carries no
//! blanket `allow`: a helper no suite calls is real dead scaffolding, and the
//! clippy gate fails on it.

use std::collections::BTreeMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::process::Command;
use std::sync::OnceLock;

use toml_edit::{ArrayOfTables, DocumentMut, Item, Table, value};

use temper::builtin_kind;
use temper::check::Diagnostic;
use temper::compose::Requirement;
use temper::compose::{self, EnforcementMode};
use temper::contract::Contract;
use temper::drift::{
    self, AreaMode, AreaRow, AssemblyFactRow, ClauseRow, CountBoundRow, Declarations,
    DegreeBoundRow, EmitOptions, KindFactRow, LayoutRegionRow, LayoutRow, MentionRow, PatternRow,
    Payload, PayloadMember, RegistrationRow, RequirementRow, SatisfiesRow,
};
use temper::extract::Features;
use temper::frontmatter::Member;
use temper::graph::Placements;
use temper::import;
use temper::json_manifest::Manifest;
use temper::kind::{CustomKind, Registration, Unit};
use temper::read::{self, CustomMember};
use temper::tap::{TapEvent, TapRecord};
use temper::telemetry::LoadConditions;

/// The fixed prefix every test binary's per-run fixture parent is named under, so
/// a sweep of all fixture debris this suite ever wrote is one `rm -rf
/// $TMPDIR/temper-fixtures-*`.
const RUN_PARENT_PREFIX: &str = "temper-fixtures-";

/// The one per-run parent directory every [`tmpdir`] nests under, created once per
/// test binary. Two things ride on the nesting: fixture debris is sweepable by the
/// one prefix above (persisted dirs otherwise accumulate at the temp root
/// monotonically), and a fixture that re-roots a walk above itself is bounded to
/// this binary's own fixtures instead of the whole temp root.
fn run_parent() -> &'static Path {
    static RUN_PARENT: OnceLock<PathBuf> = OnceLock::new();
    RUN_PARENT.get_or_init(|| {
        tempfile::Builder::new()
            .prefix(RUN_PARENT_PREFIX)
            .tempdir()
            .expect("failed to create the per-run fixture parent")
            .keep()
    })
}

/// A fresh, empty temp directory under this run's parent ([`run_parent`]), uniquely
/// named via the sanctioned `tempfile` crate. Persisted with `.keep()`: nothing here
/// auto-deletes, since callers hand the path across process boundaries (a built
/// binary, a vendored `node` subprocess) that outlive the `TempDir` guard's scope.
pub fn tmpdir(label: &str) -> PathBuf {
    tempfile::Builder::new()
        .prefix(label)
        .tempdir_in(run_parent())
        .expect("failed to create temp dir")
        .keep()
}

/// A fresh `<harness>` temp dir carrying an empty `.temper` workspace and a
/// `specs/` tree — the scaffold the prose-include and layout-import suites both
/// open a case on. One signature serves both: the empty `specs/` a
/// prose-include case never reads is inert, so folding the shape into one home
/// beats two callers re-deriving it.
pub fn scaffold(slug: &str) -> PathBuf {
    let harness = tmpdir(slug);
    fs::create_dir_all(harness.join(".temper")).unwrap();
    fs::create_dir_all(harness.join("specs")).unwrap();
    harness
}

/// A fresh `<harness>`/`<harness>/.temper` pair — `drift::emit` derives the projection
/// root from the workspace dir's parent, matching the seam's own topology: `.temper/`
/// sits beside `.claude/`. The pair-returning sibling of [`scaffold`], for the emit
/// suites that hold both paths.
pub fn workspace(label: &str) -> (PathBuf, PathBuf) {
    let harness = tmpdir(label);
    let into = harness.join(".temper");
    fs::create_dir_all(&into).unwrap();
    (harness, into)
}

/// Path to a directory under `tests/fixtures`, resolved from the manifest so
/// the test is independent of the process working directory.
pub fn fixture(rel: &str) -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("tests/fixtures")
        .join(rel)
}

/// The repo's `sdk/` directory — the SDK package this crate's worktree carries
/// beside `Cargo.toml`.
pub fn sdk_root() -> PathBuf {
    PathBuf::from(env!("CARGO_MANIFEST_DIR")).join("sdk")
}

/// Build the SDK's `dist/` once per test process — the compiled package a
/// fixture harness program's bare `@dtmd/temper` import resolves to, exactly as
/// an installed npm dependency would.
///
/// The build starts with `rm -rf dist`, and nextest runs each test as its own
/// process, so a file lock spans processes: held exclusive while building, then
/// shared for the rest of the process, so no build deletes `dist` under a
/// process still reading it.
pub fn ensure_sdk_built() {
    static DIST: OnceLock<fs::File> = OnceLock::new();
    DIST.get_or_init(|| {
        let lock = fs::File::create(Path::new(env!("CARGO_TARGET_TMPDIR")).join("sdk-dist.lock"))
            .expect("the SDK build lock file opens");
        lock.lock().expect("the SDK build lock is taken exclusive");
        let status = std::process::Command::new(temper::install::npm_program())
            .args(["run", "build"])
            .current_dir(sdk_root())
            .status()
            .expect("failed to run `npm run build` in sdk/ — is npm on PATH?");
        assert!(status.success(), "sdk build failed");
        lock.unlock().expect("the SDK build lock is released");
        lock.lock_shared()
            .expect("the SDK build lock is taken shared");
        lock
    });
}

/// Vendor the repo's built SDK into `node_modules_scope/temper` — the
/// `node_modules/@dtmd` directory of a fixture harness — standing in for a real
/// `npm install`'s local-dependency resolution. Idempotent: skips *linking* when
/// the link/junction already exists, and never skips the build — the link points
/// at `sdk/`, so its existence says nothing about whether `sdk/dist` holds the
/// bytes the caller is about to read. [`ensure_sdk_built`] therefore runs first
/// and unconditionally, which also makes a caller with a surviving link join that
/// build lock instead of racing a sibling test's `rm -rf dist && tsc`.
///
/// Unix links a real symlink, same as `npm install` would for a `file:`/workspace
/// dependency. Windows shells `cmd /C mklink /J` for a junction rather than
/// `std::os::windows::fs::symlink_dir`: a symlink needs
/// `SeCreateSymbolicLinkPrivilege` or Developer Mode, a junction needs neither,
/// matching how npm itself links local/workspace deps on Windows (npm/cli#5189;
/// nixhacker.com "Understanding and Exploiting Symbolic links in Windows";
/// hinchley.net "Junctions and Symbolic Links" — retrieved 2026-07-08). `mklink`'s
/// arg order is link-then-target, reversed from `std::os::unix::fs::symlink`'s
/// (original, link); passing each path as its own `.arg()` (never a hand-built
/// command string) lets `Command` quote them, since `CARGO_MANIFEST_DIR` may
/// contain spaces.
pub fn vendor_sdk(node_modules_scope: &Path) {
    ensure_sdk_built();
    std::fs::create_dir_all(node_modules_scope).unwrap();
    let link = node_modules_scope.join("temper");
    if link.exists() {
        return;
    }
    let target = sdk_root();

    #[cfg(unix)]
    std::os::unix::fs::symlink(&target, &link).unwrap();

    #[cfg(windows)]
    {
        let status = std::process::Command::new("cmd")
            .arg("/C")
            .arg("mklink")
            .arg("/J")
            .arg(&link)
            .arg(&target)
            .status()
            .expect("failed to run `mklink /J` — is cmd on PATH?");
        assert!(status.success(), "mklink /J failed");
    }
}

/// Wire a fixture harness under `<harness>/.temper/harness.ts` carrying `program`,
/// with a `node_modules/@dtmd/temper` resolving to the repo's own built SDK — the
/// stand-in for a real consumer's installed dependency. Returns the harness root and
/// its `.temper` directory. The seam every real-SDK test drives is the same; only the
/// authored fixture program differs, so it stays the caller's.
pub fn wire_sdk_harness(label: &str, program: &str) -> (PathBuf, PathBuf) {
    let harness = tmpdir(label);
    let into = harness.join(".temper");
    fs::create_dir_all(&into).unwrap();
    fs::write(into.join("harness.ts"), typechecked(program)).unwrap();
    declare_package_manager(&into, FIXTURE_PACKAGE_MANAGER);
    wire_fixture_typecheck(&into);
    vendor_sdk(&into.join("node_modules").join("@dtmd"));
    (harness, into)
}

/// The manager a fixture program's `package.json` declares unless its case says otherwise.
pub const FIXTURE_PACKAGE_MANAGER: &str = "npm@10.9.0";

/// Write the workspace `into`'s `package.json` as a real `.temper/` one reads: an ES module
/// whose `packageManager` field is `manager`.
pub fn declare_package_manager(into: &Path, manager: &str) {
    fs::write(
        into.join("package.json"),
        format!("{{ \"type\": \"module\", \"packageManager\": \"{manager}\" }}\n"),
    )
    .unwrap();
}

/// Ready an install fixture's `.temper/` workspace the way a real `npm install` leaves
/// it: the SDK vendored, and a stub compiler at `node_modules/.bin/tsc` — the anchored
/// bin install's scaffolded typecheck runs — exiting 0, so no case spawns `npm`.
pub fn vendor_install_workspace(temper_dir: &Path) {
    vendor_sdk(&temper_dir.join("node_modules").join("@dtmd"));
    let bin = temper_dir.join("node_modules").join(".bin");
    fs::create_dir_all(&bin).unwrap();
    write_stub_compiler(&bin.join(if cfg!(windows) { "tsc.cmd" } else { "tsc" }));
}

/// Write an executable script at `path` that exits 0 — a compiler reporting no error.
pub fn write_stub_compiler(path: &Path) {
    if cfg!(windows) {
        fs::write(path, "@exit /b 0\r\n").unwrap();
    } else {
        fs::write(path, "#!/bin/sh\nexit 0\n").unwrap();
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        fs::set_permissions(path, fs::Permissions::from_mode(0o755)).unwrap();
    }
}

/// The fixture compiler's file, harness-relative — a `{ file }` tool, so it draws no
/// `tool.unlocked` (that finding is a `{ package, bin }` tool's alone). On Windows a
/// `Command` spawns a `.cmd` script by its full name, so the name carries it.
#[cfg(not(windows))]
pub const FIXTURE_TSC: &str = ".temper/fixture-tsc";
/// The fixture compiler's file, harness-relative (see the non-Windows twin).
#[cfg(windows)]
pub const FIXTURE_TSC: &str = ".temper/fixture-tsc.cmd";

/// The address the fixture typecheck's tool composes at.
pub const FIXTURE_TSC_ADDRESS: &str = "root/tool/fixture-tsc";

/// `program` with the fixture typecheck spliced in: emit refuses a program that declares
/// none, so every fixture declares one — a [`FIXTURE_TSC`] `{ file }` tool composed beside
/// the program's own members, over the workspace's `tsconfig.json`. Each `harness(` call
/// routes through a wrapper that adds both; Node strips the types, so the untyped wrapper
/// runs as written. A program that declares its own typecheck, or composes no harness (a
/// raw seam writer), is returned untouched.
pub fn typechecked(program: &str) -> String {
    let call = regex::Regex::new(r"\bharness\(").unwrap();
    if program.contains("typecheck:") || !call.is_match(program) {
        return program.to_string();
    }
    let body = call.replace_all(program, "__typecheckedHarness(");
    format!(
        r#"import {{ harness as __fixtureHarness, input as __fixtureInput, tool as __fixtureTool }} from "@dtmd/temper";
function __typecheckedHarness(init) {{
  const tsc = __fixtureTool({{ file: "{FIXTURE_TSC}" }});
  return __fixtureHarness({{
    ...init,
    members: [...init.members, tsc],
    typecheck: {{ tool: tsc, project: __fixtureInput(import.meta.url, "./tsconfig.json") }},
  }});
}}
{body}"#
    )
}

/// `lock_text` without the rows [`typechecked`]'s splice adds — the fixture tool's
/// root-hosted member, its declaring source, its root runs edge and its file's claim, the
/// project's root input, and the typecheck row naming them — for a
/// compare against a lock the splice never touched. A family left empty goes whole.
pub fn without_fixture_typecheck_rows(lock_text: &str) -> String {
    let mut doc: DocumentMut = lock_text.parse().unwrap();
    let Some(declaration) = doc
        .get_mut("declaration")
        .and_then(|item| item.as_table_mut())
    else {
        return lock_text.to_string();
    };
    if declaration
        .get("typecheck")
        .and_then(|row| row.get("tool"))
        .and_then(|tool| tool.as_str())
        == Some(FIXTURE_TSC_ADDRESS)
    {
        declaration.remove("typecheck");
    }
    let fixture_key = FIXTURE_TSC_ADDRESS.rsplit('/').next().unwrap();
    type Spliced<'a> = &'a dyn Fn(&Table) -> bool;
    let families: [(&str, Spliced); 5] = [
        ("member_source", &|row| {
            row["member"].as_str() == Some(FIXTURE_TSC_ADDRESS)
        }),
        ("runs", &|row| {
            row["tool"].as_str() == Some(FIXTURE_TSC_ADDRESS)
        }),
        ("nested_member", &|row| {
            row["host"].as_str() == Some("root")
                && row["kind"].as_str() == Some("tool")
                && row["key"].as_str() == Some(fixture_key)
        }),
        ("input", &|row| {
            row["member"].as_str() == Some("root")
                && row["source_path"].as_str() == Some(".temper/tsconfig.json")
        }),
        ("claim", &|row| {
            row["member"].as_str() == Some(FIXTURE_TSC_ADDRESS)
        }),
    ];
    for (family, spliced) in families {
        let Some(rows) = declaration
            .get_mut(family)
            .and_then(|item| item.as_array_of_tables_mut())
        else {
            continue;
        };
        rows.retain(|row| !spliced(row));
        if rows.is_empty() {
            declaration.remove(family);
        }
    }
    doc.to_string()
}

/// Write the fixture typecheck's two files into the workspace `into`: the [`FIXTURE_TSC`]
/// stub that exits 0 — a fixture program is under test for what it emits, not for its
/// types, and a real `tsc` costs a second per emit — and the `tsconfig.json` it names.
/// An existing project file is kept: a case that wires a real compiler owns its own.
pub fn wire_fixture_typecheck(into: &Path) {
    write_stub_compiler(&into.parent().unwrap().join(FIXTURE_TSC));
    let project = into.join("tsconfig.json");
    if !project.exists() {
        fs::write(project, TYPECHECK_PROJECT).unwrap();
    }
}

/// Give a fixture workspace a real TypeScript compiler and a project for it to check:
/// `<into>/node_modules/.bin/tsc` links the repo SDK's own `typescript` devDependency —
/// the anchored `.bin` a `tool({ package: "typescript", bin: "tsc" })` runs — and
/// `<into>/tsconfig.json` checks `harness.ts` strictly against the vendored SDK's types,
/// under the `"type": "module"` manifest a real workspace carries.
/// A symlink, so unix-only, as [`vendor_sdk`]'s link is outside Windows.
#[cfg(unix)]
pub fn wire_typescript_compiler(into: &Path) {
    link_typescript_bin(into);
    fs::write(into.join("tsconfig.json"), TYPECHECK_PROJECT).unwrap();
    // NodeNext reads the module format off the nearest `package.json`, as a real
    // `.temper/` workspace's declares it; without one, `import.meta` reads as CommonJS.
    let manifest = into.join("package.json");
    if !manifest.exists() {
        fs::write(manifest, "{ \"type\": \"module\" }\n").unwrap();
    }
}

/// Link the repo SDK's own `typescript` devDependency at `<into>/node_modules/.bin/tsc`,
/// and its `@types/node` beside it — the two packages a real workspace's devDependencies
/// install for its typecheck — leaving the workspace's own project file alone.
#[cfg(unix)]
pub fn link_typescript_bin(into: &Path) {
    let modules = into.join("node_modules");
    let bin = modules.join(".bin");
    fs::create_dir_all(&bin).unwrap();
    let tsc = bin.join("tsc");
    if !tsc.exists() {
        std::os::unix::fs::symlink(sdk_root().join("node_modules/typescript/bin/tsc"), &tsc)
            .unwrap();
    }
    let types = modules.join("@types");
    fs::create_dir_all(&types).unwrap();
    let node_types = types.join("node");
    if !node_types.exists() {
        std::os::unix::fs::symlink(sdk_root().join("node_modules/@types/node"), &node_types)
            .unwrap();
    }
}

/// The project [`wire_typescript_compiler`] writes: strict, NodeNext modules, `.ts`
/// import specifiers allowed, and no ambient `@types` — a fixture program declares the
/// one Node global it touches (`process`) itself.
pub const TYPECHECK_PROJECT: &str = r#"{
  "compilerOptions": {
    "strict": true,
    "noEmit": true,
    "target": "es2022",
    "module": "nodenext",
    "moduleResolution": "nodenext",
    "allowImportingTsExtensions": true,
    "skipLibCheck": true,
    "types": []
  },
  "files": ["harness.ts"]
}
"#;

/// Write `body` at `<root>/<rel>`, creating the parent directories — the
/// create-parents-then-write primitive every locus writer below composes, and the
/// direct route for a file at no modeled locus at all (a plain repo file an
/// `@import` resolves to: the backing set is the whole repo, so a resolving target
/// need not itself be a harness member).
pub fn write_sibling(root: &Path, rel: &str, body: &str) {
    let path = root.join(rel);
    fs::create_dir_all(path.parent().unwrap()).unwrap();
    fs::write(path, body).unwrap();
}

/// Write a one-skill harness member directly at its real Claude Code locus
/// (`<root>/.claude/skills/<name>/SKILL.md`) — `check` reads built-in kind members
/// live off harness disk, no scratch import.
pub fn write_skill(root: &Path, name: &str, skill_md: &str) {
    write_sibling(root, &format!(".claude/skills/{name}/SKILL.md"), skill_md);
}

/// An agent file in the real Claude Code shape: YAML frontmatter carrying `name`
/// then `description` over a markdown system-prompt body.
fn agent_source(name: &str) -> String {
    format!(
        "---\nname: {name}\ndescription: Use when reviewing a pull request for correctness.\n---\n# Reviewer\n\nReview the diff.\n"
    )
}

/// Write an agent member named `name` at `<root>/.claude/agents/<relative>` — the real
/// Claude Code locus (`.claude/agents/**/*.md`), never a layout invented for the test.
pub fn write_agent(root: &Path, relative: &str, name: &str) -> PathBuf {
    let relative = format!(".claude/agents/{relative}");
    write_sibling(root, &relative, &agent_source(name));
    root.join(relative)
}

/// Write a plugin manifest at its real Claude Code locus
/// (`<root>/.claude-plugin/plugin.json`) — never a layout invented for the test's
/// convenience.
pub fn write_plugin_json(root: &Path, body: &str) {
    write_sibling(root, ".claude-plugin/plugin.json", body);
}

/// Write a marketplace catalog at its real Claude Code locus
/// (`<root>/.claude-plugin/marketplace.json`) — never a layout invented for the
/// test's convenience.
pub fn write_marketplace_json(root: &Path, body: &str) {
    write_sibling(root, ".claude-plugin/marketplace.json", body);
}

/// Write an MCP manifest at its real Claude Code locus (`<root>/.mcp.json`, the harness
/// root itself) — never a layout invented for the test's convenience.
pub fn write_mcp_json(root: &Path, body: &str) {
    write_sibling(root, ".mcp.json", body);
}

/// Write settings at their real Claude Code locus (`<root>/.claude/settings.json`)
/// — never a layout invented for the test's convenience.
pub fn write_settings(root: &Path, body: &str) {
    write_sibling(root, ".claude/settings.json", body);
}

/// A manifest kind's read, end to end over `harness`: discover the kind's manifest
/// files off its own `governs` locus, then infer each one's collection members at the
/// kind's declared address. One `Manifest` per discovered file, so a caller still
/// asserts how many manifests were read and what surfaced in each.
///
/// `LocalOverride::Honored` is the engine's own walk (`compose::manifest_units`), so a
/// test reads what `check` reads. A fresh `Discovery` per call is deliberate here and
/// the reason the count-pinned suites (`tests/it/check_cost.rs`) keep their own hoisted
/// walk instead of calling through.
pub fn manifest_members(harness: &Path, kind: &CustomKind) -> Vec<Manifest> {
    Manifest::read_kind(&discover(harness, kind), kind).unwrap()
}

/// A manifest kind's members projected through the shared read-time fold — the same
/// `Features` a clause and the reachability gate range over, flattened across every
/// manifest [`manifest_members`] read. Each member's unit takes its source from the
/// manifest it was read off, exactly as `compose::manifest_units` does.
///
/// Named apart from [`features`], which builds a `Features` fixture from nothing.
pub fn kind_features(harness: &Path, kind: &CustomKind) -> Vec<Features> {
    let address = kind.collection_address.clone().unwrap();
    let mut features = Vec::new();
    for manifest in manifest_members(harness, kind) {
        let source = &manifest.provenance.source_path;
        for member in &manifest.members {
            features.push(builtin_kind::features(
                kind,
                &member.to_unit(&address, source),
                &[],
            ));
        }
    }
    features
}

/// The outcome of a `check` run: whether it exited zero and its combined
/// stdout+stderr (diagnostics render to stdout, a load error to stderr).
/// `stdout` keeps that stream alone, for the case asserting *which* stream a
/// finding reaches — a distinction `output` deliberately erases.
pub struct CheckRun {
    pub ok: bool,
    pub output: String,
    pub stdout: String,
}

/// The `title=` every announcement line carries, and the one thing that tells an
/// announcement apart from a disclosure note — both ride `::notice`, since neither is
/// a problem, so the command alone cannot separate them.
const ANNOUNCE_TITLE: &str = "title=temper.announce::";

/// The `title=` the `temper` skill pointer's line carries ([`temper::reporter::SKILL_TITLE`]):
/// a `::notice` that is neither a finding nor an announcement.
fn is_skill_pointer(line: &str) -> bool {
    line.contains(&format!("title={}::", temper::reporter::SKILL_TITLE))
}

impl CheckRun {
    /// Returns the github-reporter finding lines — each one `::error`/`::warning`/
    /// `::notice …`, in output order. A `::notice` finding is a disclosure note (what
    /// the gate checked); an announced input rides `::notice` too but is not a finding,
    /// so it is excluded here ([`CheckRun::announcements`] is its reader), as is the
    /// `temper` skill pointer ([`CheckRun::skill_pointers`]).
    pub fn findings(&self) -> Vec<String> {
        self.workflow_commands(|line| {
            (line.starts_with("::error") || line.starts_with("::warning"))
                || (line.starts_with("::notice")
                    && !line.contains(ANNOUNCE_TITLE)
                    && !is_skill_pointer(line))
        })
    }

    /// Returns the github-reporter announcement lines — each one `::notice …`, naming
    /// one input that judged the run beyond the committed harness.
    pub fn announcements(&self) -> Vec<String> {
        self.workflow_commands(|line| line.starts_with("::notice") && line.contains(ANNOUNCE_TITLE))
    }

    /// Returns the github-reporter `temper` skill pointer lines — at most one, pointing the
    /// run's findings at the map the harness declares.
    pub fn skill_pointers(&self) -> Vec<String> {
        self.workflow_commands(|line| line.starts_with("::notice") && is_skill_pointer(line))
    }

    /// The output's workflow-command lines the predicate selects, in output order.
    fn workflow_commands(&self, keep: impl Fn(&str) -> bool) -> Vec<String> {
        self.output
            .lines()
            .filter(|line| keep(line))
            .map(str::to_string)
            .collect()
    }
}

/// Run `temper check <args…>` from `root`, optionally selecting `reporter`
/// (e.g. `"github"`), capturing the result. Every `check` run reaches the binary
/// here — whatever its reporter, arg shape, or working directory — never a
/// re-spelled `Command`, and every reader of a github run's finding lines
/// reaches [`CheckRun::findings`] rather than re-spelling the filter; the
/// one-shot `--harness <root>` arg shape composes it through
/// [`check_harness_in`], and the GitHub-reporter projection of that shape one
/// step further still through [`check_harness`]. The one run this cannot express
/// is a caller driving a command string that carries the verb itself, since
/// `check` is prepended here.
pub fn check_in(root: &Path, args: &[&str], reporter: Option<&str>) -> CheckRun {
    check_in_on_path(root, args, reporter, None)
}

/// [`check_in`] with the child's `PATH` replaced by `path` when one is given — the
/// one variable a run proving what `check` does *not* need from its environment
/// varies (an empty `PATH` dir, so no `node` resolves).
pub fn check_in_on_path(
    root: &Path,
    args: &[&str],
    reporter: Option<&str>,
    path: Option<&Path>,
) -> CheckRun {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_temper"));
    cmd.current_dir(root).arg("check").args(args);
    if let Some(reporter) = reporter {
        cmd.arg("--reporter").arg(reporter);
    }
    if let Some(path) = path {
        cmd.env("PATH", path);
    }
    let out = cmd.output().unwrap();
    let stdout = String::from_utf8_lossy(&out.stdout).into_owned();
    let mut output = stdout.clone();
    output.push_str(&String::from_utf8_lossy(&out.stderr));
    CheckRun {
        ok: out.status.success(),
        output,
        stdout,
    }
}

/// Run `temper check --harness <harness>` from `harness` itself — the one-shot
/// wedge, no on-ramp step and no workspace — under `reporter`.
///
/// This is the only home for that arg shape. It stays fixed to exactly this
/// shape rather than growing a parameter per permutation: a run adding a flag,
/// passing a workspace positional, or working from some other directory is a
/// different run and reaches [`check_in`] directly.
pub fn check_harness_in(harness: &Path, reporter: Option<&str>) -> CheckRun {
    check_in(harness, &["--harness", harness.to_str().unwrap()], reporter)
}

/// Run the one-shot harness gate under the github reporter, returning `(finding
/// lines, exit success)`. Each finding is one `::error`/`::warning …` line.
pub fn check_harness(harness: &Path) -> (Vec<String>, bool) {
    let run = check_harness_in(harness, Some("github"));
    (run.findings(), run.ok)
}

/// Run `temper explain <target>` from `root`, returning stdout and stderr
/// concatenated. The combined stream is the contract, not a convenience: `explain`
/// narrates to stdout but refuses to stderr, so a stdout-only reader watching for a
/// string's *absence* reads a refusal as agreement. Every `explain` run over the real
/// binary reaches the verb here.
pub fn explain_in(root: &Path, target: &str) -> String {
    explain_in_on_path(root, target, None)
}

/// [`explain_in`] with the child's `PATH` replaced by `path` when one is given — the
/// `explain` twin of [`check_in_on_path`].
pub fn explain_in_on_path(root: &Path, target: &str, path: Option<&Path>) -> String {
    explain_run_in(root, target, path).1
}

/// [`explain_in_on_path`] returning the exit status beside the narration as
/// `(exit success, narration)` — the one run that reads whether `explain` gates
/// rather than what it says.
pub fn explain_run_in(root: &Path, target: &str, path: Option<&Path>) -> (bool, String) {
    let mut cmd = Command::new(env!("CARGO_BIN_EXE_temper"));
    cmd.current_dir(root).arg("explain").arg(target);
    if let Some(path) = path {
        cmd.env("PATH", path);
    }
    let out = cmd.output().unwrap();
    let mut narration = String::from_utf8_lossy(&out.stdout).into_owned();
    narration.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.success(), narration)
}

/// Run `temper guard <root>` from inside `root` with `payload` on stdin, returning the
/// exit code and the guard's combined output — the one home for guard driver
/// scaffolding, as the `check_*` family is for check. Its `.`-argument twin is [`run_guard_from_root`]: the
/// two differ in exactly one variable, how the root is spelled.
pub fn run_guard(root: &Path, payload: &str) -> (Option<i32>, String) {
    run_guard_spawned_in(root, root.as_os_str(), payload)
}

/// Run `temper guard .` from inside `root` — the invocation shape `install` writes into
/// every settings.json guard hook command, where the argument is a bare `.` and the
/// harness root is the process's working directory.
pub fn run_guard_from_root(root: &Path, payload: &str) -> (Option<i32>, String) {
    run_guard_spawned_in(root, std::ffi::OsStr::new("."), payload)
}

/// A `PreToolUse` payload announcing a bare `Write` to `file_path` — the input half of the
/// two runners above, and the one home for the payload's key names.
///
/// The keys are a provider fact: `tool_name` and `tool_input` on the event envelope
/// (`code.claude.com/docs/en/hooks`, "PreToolUse input", retrieved 2026-09-25), and
/// `file_path` inside it (`code.claude.com/docs/en/tools-reference`, retrieved
/// 2026-09-07). Its two siblings carry the same envelope over the wider `tool_input` the
/// same reference documents: [`guard_write_payload_with_content`] and
/// [`guard_edit_payload`].
pub fn guard_write_payload(file_path: &str) -> String {
    serde_json::json!({
        "tool_name": "Write",
        "tool_input": { "file_path": file_path },
    })
    .to_string()
}

/// A `PreToolUse` `Write` payload landing whole-file `content` at `file_path` — the shape
/// the manifest guard reads a pending manifest's members off, a partial `Edit` carrying no
/// full manifest.
pub fn guard_write_payload_with_content(file_path: &str, content: &str) -> String {
    serde_json::json!({
        "tool_name": "Write",
        "tool_input": { "file_path": file_path, "content": content },
    })
    .to_string()
}

/// A `PreToolUse` `Edit` payload — the partial shape carrying replacement strings rather
/// than the whole file, which the guard reconstructs against the on-disk manifest.
pub fn guard_edit_payload(file_path: &str, old_string: &str, new_string: &str) -> String {
    serde_json::json!({
        "tool_name": "Edit",
        "tool_input": {
            "file_path": file_path,
            "old_string": old_string,
            "new_string": new_string,
        },
    })
    .to_string()
}

/// One provenance row of a guard fixture's lock — the four columns `emit`'s own roll-up
/// writes (`name`, `source_path`, `source_hash`, `emit_hash`), plus the kind whose
/// `[[<kind>]]` array the row lands in. No public type carries this shape: the engine's
/// `RollupEntry` is `pub(crate)`, and its hashes are exactly what a fixture needs to lie
/// about — a row at a fingerprint no file's bytes can produce is drifted by construction.
struct GuardLockMember {
    kind: String,
    name: String,
    source_path: String,
    source_hash: String,
    emit_hash: String,
}

/// A hand-authored lock at `<root>/.temper/lock.toml` — the third half of every guard
/// case, beside [`run_guard`] and the payload builders above, and the one home for the
/// lock vocabulary every guard fixture declares its rows in.
///
/// Hand-rendered on purpose. [`write_lock`] is not the home for this: it runs
/// `drift::emit`, which writes real projections at real fingerprints — the opposite of a
/// guard fixture, whose whole point is a declared row whose file is absent or drifted
/// (a seam gate reads what the real writer wrote: a hand fixture is the tool for the
/// input a real writer cannot produce).
///
/// What keeps the hand spelling honest is [`GuardLock::write`]'s read-back: the rendered
/// bytes go straight through the engine's own reader and must lift to exactly the typed
/// rows declared here, and the mode must resolve to the one asked for. A column this home
/// spells differently from `src/` therefore fails every guard fixture at once, rather than
/// writing a lock that declares nothing while the warn arms stay green on the default.
pub struct GuardLock {
    mode: String,
    members: Vec<GuardLockMember>,
    declarations: Declarations,
}

impl GuardLock {
    /// A lock declaring `mode` as the assembly family's enforcement fact and nothing
    /// else. `mode` is a string, never a typed [`EnforcementMode`]: the vocabulary
    /// refusal `compose::mode_from_declarations` raises is a guard case of its own, and a
    /// typed mode could not express the value it refuses.
    pub fn declaring(mode: &str) -> Self {
        Self {
            mode: mode.to_string(),
            members: Vec::new(),
            declarations: Declarations {
                assembly: vec![AssemblyFactRow {
                    fact: "mode".to_string(),
                    value: Some(mode.to_string()),
                    from: None,
                    field: None,
                    to: None,
                    provided: None,
                    member: None,
                }],
                ..Declarations::default()
            },
        }
    }

    /// Declare one emit-owned member of `kind` — its name, the projection path it owns,
    /// and the two fingerprints, in the roll-up's own column order.
    #[must_use]
    pub fn member(
        mut self,
        kind: &str,
        name: &str,
        source_path: &str,
        source_hash: &str,
        emit_hash: &str,
    ) -> Self {
        self.members.push(GuardLockMember {
            kind: kind.to_string(),
            name: name.to_string(),
            source_path: source_path.to_string(),
            source_hash: source_hash.to_string(),
            emit_hash: emit_hash.to_string(),
        });
        self
    }

    /// Declare `mode` as the enforcement mode of the member at `address` alone.
    #[must_use]
    pub fn member_mode(self, address: &str, mode: &str) -> Self {
        self.mode_override(None, Some(address), mode)
    }

    /// Declare `mode` as the enforcement mode of every member of `kind`.
    #[must_use]
    pub fn kind_mode(self, kind: &str, mode: &str) -> Self {
        self.mode_override(Some(kind), None, mode)
    }

    fn mode_override(mut self, kind: Option<&str>, member: Option<&str>, mode: &str) -> Self {
        self.declarations.assembly.push(AssemblyFactRow {
            fact: "mode".to_string(),
            value: Some(mode.to_string()),
            from: kind.map(str::to_string),
            field: None,
            to: None,
            provided: None,
            member: member.map(str::to_string),
        });
        self
    }

    /// Declare one kind fact row — the container case's `[[declaration.kind]]`.
    #[must_use]
    pub fn kind_row(mut self, row: KindFactRow) -> Self {
        self.declarations.kinds.push(row);
        self
    }

    /// Declare one contract clause row. A guard fixture spells the `label` itself: the
    /// lock-shaped row is what `compose::root_contract`'s rows-or-default rule reads.
    #[must_use]
    pub fn clause_row(mut self, row: ClauseRow) -> Self {
        self.declarations.clauses.push(row);
        self
    }

    /// Declare one registration member — the identity and collection address a lock row
    /// carries. `fields` stays empty: they live in the projected manifest, never a second
    /// copy the engine reads back.
    #[must_use]
    pub fn registration(mut self, kind: &str, key: &str, manifest: &str, key_path: &str) -> Self {
        self.declarations.registrations.push(RegistrationRow {
            kind: kind.to_string(),
            key: key.to_string(),
            manifest: manifest.to_string(),
            key_path: key_path.to_string(),
            fields: Vec::new(),
            emit_hash: None,
        });
        self
    }

    /// Declare one playbook area a guard attachment binds — its rule's address, its globs
    /// and its mode.
    #[must_use]
    pub fn area(mut self, rule: &str, paths: &[&str], mode: AreaMode) -> Self {
        self.declarations.areas.push(AreaRow {
            rule: rule.to_string(),
            paths: paths.iter().map(ToString::to_string).collect(),
            mode: Some(mode),
            precondition: None,
        });
        self
    }

    /// Declare one playbook area carrying only a precondition — its rule's address, its
    /// globs, and the address of the skill its file tools require in context.
    #[must_use]
    pub fn precondition_area(mut self, rule: &str, paths: &[&str], skill: &str) -> Self {
        self.declarations.areas.push(AreaRow {
            rule: rule.to_string(),
            paths: paths.iter().map(ToString::to_string).collect(),
            mode: None,
            precondition: Some(skill.to_string()),
        });
        self
    }

    /// Render the lock at `<root>/.temper/lock.toml`, then read the bytes back through
    /// the engine's own reader and assert they lift to exactly what was declared.
    pub fn write(self, root: &Path) {
        let workspace = root.join(temper::WORKSPACE_DIR);
        fs::create_dir_all(&workspace).unwrap();
        let path = workspace.join(temper::LOCK_FILENAME);
        let text = self.render();
        fs::write(&path, &text).unwrap();

        // Parsed off the rendered text rather than re-read from disk: `read_declarations`
        // increments the hoisting counters `check_cost` pins deltas on.
        let lifted = drift::parse_declarations(&path, &text)
            .unwrap_or_else(|err| panic!("the guard fixture lock must lift: {err}\n{text}"));
        assert_eq!(
            lifted, self.declarations,
            "the rendered lock must lift back to the rows it declares — a column this \
             writer spells differently from `src/` declares nothing:\n{text}"
        );

        // The mode is a declared fact, not a default: an absent or unreadable `mode` fact
        // resolves to `EnforcementMode::default()`, which is exactly the silence this
        // read-back exists to break. The match is exhaustive, so a fourth mode refuses to
        // compile until this home answers it.
        let resolved = match compose::mode_from_declarations(&lifted) {
            Ok(EnforcementMode::Note) => "note",
            Ok(EnforcementMode::Warn) => "warn",
            Ok(EnforcementMode::Block) => "block",
            Err(refusal) => {
                // Only a fixture declaring a mode outside the closed vocabulary reaches
                // here, and its whole point is that the refusal names the value.
                assert!(
                    format!("{refusal}").contains(&self.mode),
                    "the vocabulary refusal must name the declared mode `{}`, got: {refusal}",
                    self.mode
                );
                return;
            }
        };
        assert_eq!(
            resolved, self.mode,
            "the lock must declare its enforcement mode, not inherit the default:\n{text}"
        );
    }

    /// The lock's bytes: the per-kind provenance arrays first, then the declaration
    /// families under an implicit `[declaration]` table — the layout `emit`'s own
    /// roll-up writes.
    fn render(&self) -> String {
        let mut doc = DocumentMut::new();

        let mut by_kind: BTreeMap<&str, ArrayOfTables> = BTreeMap::new();
        for row in &self.members {
            let mut table = Table::new();
            table["name"] = value(row.name.clone());
            table["source_path"] = value(row.source_path.clone());
            table["source_hash"] = value(row.source_hash.clone());
            table["emit_hash"] = value(row.emit_hash.clone());
            by_kind.entry(row.kind.as_str()).or_default().push(table);
        }
        for (kind, tables) in by_kind {
            doc[kind] = Item::ArrayOfTables(tables);
        }

        let mut declaration = Table::new();
        // Implicit: only the `[[declaration.<family>]]` sub-headers render.
        declaration.set_implicit(true);
        insert_declaration_family(
            &mut declaration,
            "kind",
            self.declarations.kinds.iter().map(kind_fact_table),
        );
        insert_declaration_family(
            &mut declaration,
            "clause",
            self.declarations.clauses.iter().map(clause_table),
        );
        insert_declaration_family(
            &mut declaration,
            "assembly",
            self.declarations.assembly.iter().map(assembly_fact_table),
        );
        insert_declaration_family(
            &mut declaration,
            "registration",
            self.declarations
                .registrations
                .iter()
                .map(registration_table),
        );
        insert_declaration_family(
            &mut declaration,
            "area",
            self.declarations.areas.iter().map(area_table),
        );
        doc["declaration"] = Item::Table(declaration);

        doc.to_string()
    }
}

/// Attach one declaration family's rows under `[[declaration.<family>]]`, writing
/// nothing when the family is empty (an empty array vanishes on the toml round-trip).
fn insert_declaration_family(table: &mut Table, family: &str, rows: impl Iterator<Item = Table>) {
    let tables: ArrayOfTables = rows.collect();
    if !tables.is_empty() {
        table[family] = Item::ArrayOfTables(tables);
    }
}

/// The `rule`/`paths`/`mode` columns of one playbook area.
fn area_table(row: &AreaRow) -> Table {
    let mut table = Table::new();
    table["rule"] = value(row.rule.clone());
    let mut paths = toml_edit::Array::new();
    for path in &row.paths {
        paths.push(path.clone());
    }
    table["paths"] = value(paths);
    if let Some(mode) = row.mode {
        table["mode"] = value(match mode {
            AreaMode::Point => "point",
            AreaMode::Refuse => "refuse",
        });
    }
    if let Some(skill) = &row.precondition {
        table["precondition"] = value(skill.clone());
    }
    table
}

/// The `fact`/`value` columns of one assembly fact — the enforcement mode's whole
/// spelling, and the one the guard's every arm rests on.
fn assembly_fact_table(row: &AssemblyFactRow) -> Table {
    let mut table = Table::new();
    table["fact"] = value(row.fact.clone());
    for (column, cell) in [
        ("value", &row.value),
        ("from", &row.from),
        ("member", &row.member),
    ] {
        if let Some(cell) = cell {
            table[column] = value(cell.clone());
        }
    }
    table
}

/// The kind-fact columns a guard fixture declares. The rest of [`KindFactRow`] is not
/// rendered: a caller setting one fails [`GuardLock::write`]'s read-back loudly, which is
/// the signal to widen this home rather than hand-spell a lock beside it.
fn kind_fact_table(row: &KindFactRow) -> Table {
    let mut table = Table::new();
    table["name"] = value(row.name.clone());
    for (column, cell) in [
        ("locus_root", &row.locus_root),
        ("format", &row.format),
        ("unit_shape", &row.unit_shape),
    ] {
        if let Some(cell) = cell {
            table[column] = value(cell.clone());
        }
    }
    if !row.locus_glob.is_empty() {
        let mut globs = toml_edit::Array::new();
        for glob in &row.locus_glob {
            globs.push(glob.as_str());
        }
        table["locus_glob"] = value(globs);
    }
    if !row.exclude.is_empty() {
        table["exclude"] = value(row.exclude.iter().collect::<toml_edit::Array>());
    }
    table
}

/// The clause columns a guard fixture declares — the same partial rendering (and the
/// same read-back backstop) [`kind_fact_table`] takes.
fn clause_table(row: &ClauseRow) -> Table {
    let mut table = Table::new();
    for (column, cell) in [("id", &row.id), ("kind", &row.kind)] {
        if let Some(cell) = cell {
            table[column] = value(cell.clone());
        }
    }
    table["predicate"] = value(row.predicate.clone());
    if let Some(field) = &row.field {
        table["field"] = value(field.clone());
    }
    table["severity"] = value(row.severity.clone());
    table
}

/// A registration row's four identity-and-address columns.
fn registration_table(row: &RegistrationRow) -> Table {
    let mut table = Table::new();
    table["kind"] = value(row.kind.clone());
    table["key"] = value(row.key.clone());
    table["manifest"] = value(row.manifest.clone());
    table["key_path"] = value(row.key_path.clone());
    table
}

/// The finding a `warn`-mode run surfaced in-band, read out of the `hookSpecificOutput`
/// envelope on stdout — the one channel a hook exiting zero reaches the model's context
/// through, stderr on exit 0 landing in the debug log alone.
///
/// `event` is the `hookEventName` the envelope must stamp: `PreToolUse` for the guard,
/// `PostToolUse` for the post-edit warn. Panics unless `output` is exactly that
/// envelope, so every warn arm asserts the placement and not merely the text: a finding
/// on the wrong stream, or under the wrong event name, is a finding the session never
/// sees — an envelope naming any other event is rejected whole.
pub fn guard_in_band(output: &str, event: &str) -> String {
    let payload: serde_json::Value = serde_json::from_str(output.trim()).unwrap_or_else(|err| {
        panic!("warn must emit the hook envelope on stdout: {err}, got: {output}")
    });
    let hook = &payload["hookSpecificOutput"];
    assert_eq!(
        hook["hookEventName"], event,
        "the envelope must stamp the firing event, got: {output}"
    );
    hook["additionalContext"]
        .as_str()
        .unwrap_or_else(|| panic!("the finding must ride additionalContext, got: {output}"))
        .to_string()
}

/// Run `temper guard <root_arg>` with the working directory set to `cwd`, returning the
/// exit code and stdout-then-stderr concatenated — the same combined-stream contract
/// [`check_in`] sets, for the same reason: the guard splits its channels by mode (`warn`
/// injects in-band on stdout, `block` writes stderr), so a single-stream reader watching
/// for a finding's *absence* reads the other mode's silence as agreement.
fn run_guard_spawned_in(
    cwd: &Path,
    root_arg: &std::ffi::OsStr,
    payload: &str,
) -> (Option<i32>, String) {
    use std::io::Write;
    // The told set's store lands under the run's sweepable parent, not the temp root.
    let mut child = Command::new(env!("CARGO_BIN_EXE_temper"))
        .arg("guard")
        .arg(root_arg)
        .current_dir(cwd)
        .env("TMPDIR", run_parent())
        .env("TMP", run_parent())
        .env("TEMP", run_parent())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::piped())
        .stderr(std::process::Stdio::piped())
        .spawn()
        .unwrap();
    // Tolerate a closed pipe if the child has already exited (e.g., on corrupt locks).
    let _ = child.stdin.take().unwrap().write_all(payload.as_bytes());
    let out = child.wait_with_output().unwrap();
    let mut output = String::from_utf8_lossy(&out.stdout).into_owned();
    output.push_str(&String::from_utf8_lossy(&out.stderr));
    (out.status.code(), output)
}

/// Read `root`'s current lock declarations (empty if none), apply `patch`, and
/// re-emit the whole lock — the additive primitive every `write_*`/`author_*` setup
/// helper composes through below, so a test's setup calls compose regardless of
/// order (`write_lock` itself is the one exception: a caller building the whole
/// [`Declarations`] wants it exactly as given, not merged with stale prior state).
fn merge_lock(root: &Path, patch: impl FnOnce(&mut Declarations)) {
    let mut declarations = drift::read_declarations(&root.join(".temper")).unwrap();
    patch(&mut declarations);
    write_lock(root, declarations, Vec::new());
}

/// Author a member's `satisfies` links directly on the harness's lock
/// (`declarations.satisfies`) — the real SDK-emit shape a converted harness
/// carries; the member's real source file itself carries no temper annotation.
/// `kind_dir` names the member's real Claude Code locus (`skills` or `rules`),
/// whose source is `SKILL.md` / `<name>.md` respectively — required to exist
/// there, mirroring the real harness this stands in for. The lock row addresses
/// the filler by its `kind:name` label, the qualified shape the SDK emits.
pub fn author_satisfies(root: &Path, kind_dir: &str, name: &str, requirements: &[&str]) {
    let (source, kind) = match kind_dir {
        "skills" => (
            root.join(".claude")
                .join("skills")
                .join(name)
                .join("SKILL.md"),
            "skill",
        ),
        "rules" => (
            root.join(".claude")
                .join("rules")
                .join(format!("{name}.md")),
            "rule",
        ),
        other => panic!("unknown kind_dir {other}"),
    };
    assert!(
        source.is_file(),
        "author_satisfies: no real harness source at {}",
        source.display()
    );
    let address = format!("{kind}:{name}");
    merge_lock(root, |declarations| {
        declarations
            .satisfies
            .extend(requirements.iter().map(|r| SatisfiesRow {
                member: address.clone(),
                requirement: (*r).to_string(),
            }));
    });
}

/// A floor-clean skill named `name` (matching its directory, a lowercase slug, a
/// present description). Clean against the floor, so the only finding a case can
/// produce is the one under test.
pub fn clean_skill(name: &str) -> String {
    format!(
        "---\n\
         name: {name}\n\
         description: Use when {name} is the task at hand; not for anything else.\n\
         ---\n\
         # {name}\n\
         \n\
         Body.\n"
    )
}

/// Write a floor-clean rule directly at its real Claude Code locus
/// (`<root>/.claude/rules/<name>.md`) — a second modeled kind, so a requirement or
/// edge typed to `rule` has a real satisfier/endpoint to be.
pub fn write_rule(root: &Path, name: &str) {
    write_sibling(
        root,
        &format!(".claude/rules/{name}.md"),
        &format!("# {name}\n\nBody.\n"),
    );
}

/// A floor-clean rule document, optionally scoped by `paths` and optionally carrying a
/// `routes_to` reference field — the one home for all three spellings the suites build:
/// the scoped rule (a mention's source), the routing rule (a declared field edge the
/// graph reads), and both at once (a reference riding a field, under a scope).
///
/// `paths` `None` is the unscoped rule, which the harness loads always. `routes_to` is
/// not a floor-forbidden rule key, so the document stays floor-clean either way and the
/// only finding a routing case can produce is the graph one.
pub fn scoped_routing_rule(paths: Option<&str>, routes_to: Option<&str>) -> String {
    let scope = paths.map_or_else(String::new, |glob| format!("paths: [\"{glob}\"]\n"));
    let route = routes_to.map_or_else(String::new, |target| format!("routes_to: {target}\n"));
    format!(
        "---\n\
         {scope}{route}---\n\
         # Style\n\
         \n\
         Prefer the standards skill.\n"
    )
}

/// The unrouted spelling of [`scoped_routing_rule`] — a floor-clean rule carrying a
/// scope and no field edge, the form callers that name only a scope spell.
pub fn scoped_rule(paths: Option<&str>) -> String {
    scoped_routing_rule(paths, None)
}

/// A floor-clean skill, optionally gated by `paths` — a mention's target. `None` is
/// the ungated skill, invocable with no file read first.
pub fn gated_skill(name: &str, paths: Option<&str>) -> String {
    let gate = paths.map_or_else(String::new, |glob| format!("paths: [\"{glob}\"]\n"));
    format!(
        "---\n\
         name: {name}\n\
         description: Use when {name} is the task at hand; not for anything else.\n\
         {gate}---\n\
         # {name}\n\
         \n\
         Body.\n"
    )
}

/// Write a harness of one rule and one skill straight at their real Claude Code locus
/// — the rule under `.claude/rules/<rule>.md`, the skill under
/// `.claude/skills/<skill>/SKILL.md` — no scratch import. `check` reads built-in kind
/// members live off harness disk.
pub fn write_rule_skill_harness(
    root: &Path,
    rule_name: &str,
    rule_md: &str,
    skill_name: &str,
    skill_md: &str,
) {
    write_sibling(root, &format!(".claude/rules/{rule_name}.md"), rule_md);
    write_skill(root, skill_name, skill_md);
}

/// The `contract` assembly fact declaring `kind`'s contract, or the root's as `None` — the
/// marker an authored `contract: []` writes and no clause row can carry.
pub fn contract_marker(kind: Option<&str>) -> AssemblyFactRow {
    AssemblyFactRow {
        fact: "contract".to_string(),
        value: None,
        from: kind.map(str::to_string),
        field: None,
        to: None,
        provided: None,
        member: None,
    }
}

/// An `edge` assembly fact declaring one target kind — the lock row a
/// `[[kind.<from>.relationships]]` table projects. A custom kind carries its declared
/// edges only here, never on its kind-fact row, so this is the one place the gate and
/// emit learn a field is a relationship.
pub fn edge(from: &str, field: &str, to: &str) -> AssemblyFactRow {
    edge_to_set(from, field, &[to])
}

/// An `edge` assembly fact over a declared target *set* — the general row [`edge`] is
/// the one-element case of, and the column carrying the non-empty set of kinds a field
/// may resolve into.
pub fn edge_to_set(from: &str, field: &str, to: &[&str]) -> AssemblyFactRow {
    AssemblyFactRow {
        fact: "edge".to_string(),
        value: None,
        from: Some(from.to_string()),
        field: Some(field.to_string()),
        to: Some(to.iter().map(|kind| (*kind).to_string()).collect()),
        provided: None,
        member: None,
    }
}

/// A `mention` declaration row — the lock family a deferred discovery-locus mention
/// rides. `emit` writes it whether or not the target is a composed value; `check` folds
/// it into the resolved-edge set and resolves it against the discovered corpus.
pub fn mention(member: &str, target: &str) -> MentionRow {
    MentionRow {
        member: member.to_string(),
        target: target.to_string(),
    }
}

/// The retired manifest's filename, spelled by concatenation so the retired token
/// itself never appears as a literal in this source.
pub fn retired_manifest_name() -> String {
    format!("temper{}toml", '.')
}

/// Write the retired manifest verbatim at the project root — the filename is inert
/// (never read by any verb), so every case using this proves exactly that: the file
/// changes nothing, whatever it carries.
pub fn write_retired_manifest(root: &Path, contents: &str) {
    fs::write(root.join(retired_manifest_name()), contents).unwrap();
}

/// Compile a golden lock at `<root>/.temper/lock.toml` declaring `requirements` —
/// the SDK-emitted fixture standing in for `import::run`'s scratch projection of the
/// retired manifest's `[requirement.*]` table: the gate sources requirements from
/// the lock, never a re-imported assembly. Merges onto whatever the lock already
/// declares (`merge_lock`), so it composes with `author_satisfies` in either order.
pub fn write_requirements(root: &Path, requirements: Vec<RequirementRow>) {
    merge_lock(root, |declarations| {
        declarations.requirements = requirements
    });
}

/// Compile a golden lock at `<root>/.temper/lock.toml` carrying `declarations` and
/// projecting `members` — the SDK-emitted fixture standing in for a real `emit`: the
/// gate sources edges, requirements and member rows from the lock, never a re-imported
/// assembly. The one spelling of a lock a test sets up rather than tests; a case whose
/// subject is `drift::emit` itself (its report, its refusal) drives it directly.
pub fn write_lock(root: &Path, declarations: Declarations, members: Vec<PayloadMember>) {
    let payload = Payload {
        version: drift::SEAM_VERSION,
        declarations,
        members,
    };
    drift::emit(&payload, &root.join(".temper"), EmitOptions::default()).unwrap();
}

/// A raw `Unit` built straight from its parts, no disk round-trip — the shape
/// every caller driving a composed extractor over an arbitrary id/frontmatter/
/// body/source_path converges on, whichever of the four varies.
pub fn raw_unit(
    id: &str,
    frontmatter: BTreeMap<String, serde_json::Value>,
    body: &str,
    source_path: &str,
) -> Unit {
    Unit {
        forgiven: false,
        id: id.to_string(),
        frontmatter,
        body: body.to_string(),
        source_path: PathBuf::from(source_path),
        satisfies: Vec::new(),
        satisfies_clauses: Vec::new(),
    }
}

/// An inert [`Features`] carrying nothing but `id` — the base every integration fixture
/// starts from, so a test spells only the columns it varies via struct update:
/// `Features { body_lines: 1, ..common::features(id) }`. The crate-side twin
/// (`test_support::features`) is the same base for in-`src` fixtures; the two spell one
/// shape, and a new column lands in two places rather than one per fixture.
///
/// The rendered extents are `Some(0)`, not `None`: an `extent` clause reads the `Some`,
/// and a fixture that wants the undecidable case says so by overriding.
pub fn features(id: &str) -> Features {
    Features {
        id: id.to_string(),
        fields: BTreeMap::new(),
        body_lines: 0,
        rendered_lines: Some(0),
        rendered_chars: Some(0),
        headings: Vec::new(),
        sections: Vec::new(),
        source_dir: None,
        directives: Vec::new(),
        fenced_blocks: Vec::new(),
        nested_members: Vec::new(),
        satisfies: Vec::new(),
        edge_placements: None,
    }
}

/// A manifest-shaped member over [`features`]: `fields` is the retained parse, exactly
/// as the `json-document` read face hands it over. Panics unless the fixture is a JSON
/// object, the only shape a manifest member's retained parse ever takes.
pub fn parsed_features(fields: serde_json::Value) -> Features {
    let serde_json::Value::Object(fields) = fields else {
        unreachable!("the fixture is a JSON object")
    };
    Features {
        fields: fields.into_iter().collect(),
        ..features("acme-tools")
    }
}

/// A tap record naming `identity` under `event`, written at `version` — a `version` below
/// `TAP_RECORD_VERSION` exercises the reader's older-version toleration. The base every
/// tap fixture starts from, so a test spells only the columns it varies via struct update:
/// `TapRecord { session: "a".to_string(), ..common::tap_record(..) }`.
///
/// `ts` is empty: `tap::append` stamps it unconditionally, so only a record serialized
/// without going through the writer ever reads the value this base gives it.
pub fn tap_record(version: u32, event: TapEvent, identity: &str) -> TapRecord {
    TapRecord {
        version,
        session: "sess".to_string(),
        population: None,
        agent: None,
        event,
        identity: identity.to_string(),
        ts: String::new(),
        reason: None,
        raw_path: None,
        trigger_path: None,
        parent_path: None,
    }
}

/// A current-version `InstructionsLoaded` record of `identity` in `session`, loaded for
/// `reason` and, for a lazy load, matched by `trigger_path` — the load columns the field
/// strand's conformance judgment reads, over the [`tap_record`] base.
pub fn load_record(
    session: &str,
    identity: &str,
    reason: &str,
    trigger_path: Option<&str>,
) -> TapRecord {
    TapRecord {
        session: session.to_string(),
        reason: Some(reason.to_string()),
        trigger_path: trigger_path.map(str::to_string),
        ..tap_record(
            temper::tap::TAP_RECORD_VERSION,
            TapEvent::InstructionsLoaded,
            identity,
        )
    }
}

/// Snapshot every file under `dir` as a sorted map of relative path -> bytes,
/// via the sanctioned `walkdir` crate.
pub fn tree_bytes(dir: &Path) -> BTreeMap<PathBuf, Vec<u8>> {
    walkdir::WalkDir::new(dir)
        .into_iter()
        .map(|entry| entry.unwrap())
        .filter(|entry| entry.file_type().is_file())
        .map(|entry| {
            let rel = entry.path().strip_prefix(dir).unwrap().to_path_buf();
            (rel, fs::read(entry.path()).unwrap())
        })
        .collect()
}

/// Copy every file under `from` into `to`, preserving relative layout — the walk
/// that lets a test drive a committed in-tree harness without writing into the
/// checkout. Same `walkdir` shape as [`tree_bytes`], under the same `is_file()`
/// filter, and here that filter is load-bearing: `walkdir` does not follow links
/// and a link's file type is not `file`, so a vendored
/// `node_modules/@dtmd/temper` is neither copied nor descended. A `node_modules`
/// directory is pruned whole: an install a human ran in the checkout is that
/// checkout's, and the copy vendors its own ([`vendor_program_workspace`]).
pub fn copy_tree(from: &Path, to: &Path) {
    let walk = walkdir::WalkDir::new(from)
        .into_iter()
        .filter_entry(|entry| entry.file_name() != "node_modules");
    for entry in walk {
        let entry = entry.unwrap();
        if !entry.file_type().is_file() {
            continue;
        }
        let dest = to.join(entry.path().strip_prefix(from).unwrap());
        fs::create_dir_all(dest.parent().unwrap()).unwrap();
        fs::copy(entry.path(), &dest).unwrap();
    }
}

/// Ready a copied in-tree program's `.temper/` workspace `temper_dir` the way a real
/// `npm install` leaves it: the SDK vendored, and the `typescript` devDependency its
/// typecheck runs linked beside it. The scope every run over an in-tree program (the
/// shipped example, this repo's dogfood) drives, so none depends on an install the
/// checkout may lack and none writes into the checkout's.
pub fn vendor_program_workspace(temper_dir: &Path) {
    vendor_sdk(&temper_dir.join("node_modules").join("@dtmd"));
    #[cfg(unix)]
    link_typescript_bin(temper_dir);
}

/// Lift an imported [`Member`] straight into the raw [`Unit`] the composed
/// extractor reads — the same fields a built-in kind's member carries into
/// `check`, with no disk round trip.
pub fn surface_unit(member: &Member) -> Unit {
    Unit {
        forgiven: false,
        id: member.id.clone(),
        frontmatter: member.fields.iter().cloned().collect(),
        body: member.body.clone(),
        source_path: member.provenance.source_path.clone(),
        satisfies: member
            .satisfies
            .iter()
            .map(|s| s.requirement.clone())
            .collect(),
        satisfies_clauses: member.satisfies.clone(),
    }
}

/// Lift an imported skill [`Member`] straight into the raw [`Unit`] the composed
/// extractor reads — the skill-flavored alias of [`surface_unit`].
pub fn skill_surface_unit(skill: &Member) -> Unit {
    surface_unit(skill)
}

/// A hand-built `skill` `PayloadMember` carrying `name`/`description` fields.
pub fn skill_member(name: &str, description: &str, body: &str) -> PayloadMember {
    PayloadMember {
        kind: "skill".to_string(),
        name: name.to_string(),
        host: None,
        location: None,
        fields: vec![
            ("name".to_string(), serde_json::json!(name)),
            ("description".to_string(), serde_json::json!(description)),
        ],
        body: body.to_string(),
        source_path: None,
    }
}

/// A hand-built `rule` `PayloadMember`, optionally carrying a `paths` field —
/// `None` omits the field entirely, matching a `rule` with no declared `paths`.
pub fn rule_member(name: &str, paths: Option<&[&str]>, body: &str) -> PayloadMember {
    let mut fields = Vec::new();
    if let Some(paths) = paths {
        fields.push(("paths".to_string(), serde_json::json!(paths)));
    }
    PayloadMember {
        kind: "rule".to_string(),
        name: name.to_string(),
        host: None,
        location: None,
        fields,
        body: body.to_string(),
        source_path: None,
    }
}

/// A hand-built `PayloadMember` of any kind — body only, no fields — optionally beneath
/// `host`, which carries the host member's own whole address. The general home beside the
/// per-kind [`rule_member`]/[`skill_member`] builders, for the suites whose fixture needs
/// a kind those two do not cover or a member nested under a host.
///
/// The bare-shape struct literal lives here and nowhere else: a suite wanting the fieldless
/// member calls this, and a suite wanting it plus a field or two builds off this call and
/// pushes onto `fields` rather than re-spelling the literal.
pub fn payload_member(kind: &str, name: &str, host: Option<&str>, body: &str) -> PayloadMember {
    PayloadMember {
        kind: kind.to_string(),
        name: name.to_string(),
        host: host.map(str::to_string),
        location: None,
        fields: Vec::new(),
        body: body.to_string(),
        source_path: None,
    }
}

/// A built-in kind's declaration row exactly as the embedded lock ships it — the one home
/// the per-kind helpers read the harness's facts from, so a test never re-spells a locus
/// or format the lock already carries.
pub fn builtin_kind_row(name: &str) -> KindFactRow {
    temper::builtin_lock::declarations()
        .kinds
        .iter()
        .find(|row| row.name == name)
        .unwrap_or_else(|| panic!("`{name}` ships in the embedded lock"))
        .clone()
}

/// The `skill` built-in kind's declaration row as the embedded lock ships it,
/// parameterized by the `provider`/`registration` values callers diverge on.
pub fn skill_kind_facts(provider: Option<&str>, registration: &[&str]) -> KindFactRow {
    KindFactRow {
        provider: provider.map(str::to_string),
        registration: registration.iter().map(|r| r.to_string()).collect(),
        ..builtin_kind_row("skill")
    }
}

/// The `rule` built-in kind's declaration row as the embedded lock ships it,
/// parameterized by the `provider`/`registration` values callers diverge on.
pub fn rule_kind_facts(provider: Option<&str>, registration: &[&str]) -> KindFactRow {
    KindFactRow {
        provider: provider.map(str::to_string),
        registration: registration.iter().map(|r| r.to_string()).collect(),
        ..builtin_kind_row("rule")
    }
}

/// A [`KindFactRow`] naming `name` over its `locus_root`/`locus_glob` locus,
/// every optional fact at its default (no provider/format/unit_shape, empty
/// registration/templates) — the general default-filling home beside the per-kind
/// [`skill_kind_facts`]/[`rule_kind_facts`]. Call sites override the facts a kind
/// declares via struct-update.
pub fn kind_facts(name: &str, locus_root: &str, locus_glob: &str) -> KindFactRow {
    KindFactRow {
        name: name.to_string(),
        provider: None,
        base: None,
        locus_root: Some(locus_root.to_string()),
        locus_glob: vec![locus_glob.to_string()],
        commitment: None,
        exclude: Vec::new(),
        absence_gate: Vec::new(),
        leniency: Vec::new(),
        format: None,
        unit_shape: None,
        registration: Vec::new(),
        templates: Vec::new(),
        content: None,
        shape: None,
        leaves: Vec::new(),
        collection_address: None,
        guidance: None,
        cite: None,
        field_guidance: BTreeMap::new(),
        ceded: Vec::new(),
    }
}

/// The `rule` built-in kind's locus row with **every** optional fact left at its
/// default — no format, no unit shape, no registration. Deliberately not
/// [`rule_kind_facts`], which declares the real kind's `yaml-frontmatter`/`file` facts:
/// a plain markdown, field-less projection is what these callers pin, so the emitted
/// artifact is the authored body verbatim and any extra byte would show.
pub fn bare_rule_kind_facts() -> KindFactRow {
    kind_facts("rule", ".claude/rules", "*.md")
}

/// The `hook` registration kind's declaration row as the embedded lock ships it.
pub fn hook_kind_facts() -> KindFactRow {
    builtin_kind_row("hook")
}

/// A layout kind governing a single lone `.md` document under `specs/`, carrying the
/// given ordered region rows — the layout host the layout suites build a member of. Its
/// kind facts ride [`kind_facts`], overriding only `content`.
pub fn layout_kind_facts(name: &str, regions: Vec<LayoutRegionRow>) -> KindFactRow {
    KindFactRow {
        content: Some(LayoutRow { regions }),
        ..kind_facts(name, "specs", &format!("{name}.md"))
    }
}

/// A `field` region row filling `slot` — an edge slot when `slot` is one of the kind's
/// edge fields, an ordinary field section otherwise.
pub fn field_region(slot: &str) -> LayoutRegionRow {
    LayoutRegionRow {
        region: "field".to_string(),
        import: None,
        slot: Some(slot.to_string()),
        member_kind: None,
        key: None,
    }
}

/// A `knob` document: a lead prose region, a `mode` field section, an `overrides` member
/// collection, and a `satisfies` edge section — every primitive a local member's read has
/// to carry through, in one document.
pub const KNOB_DOC: &str = "The machine's own knob, uncommitted.\n\
\n\
# Mode\n\
advisory\n\
\n\
# Satisfies\n\
- knob-is-governed\n\
\n\
# Overrides\n\
\n\
## Skip The Slow Gate\n\
the local override's body.\n\
\n\
## Widen The Line Bound\n\
the second override's body.\n";

/// The `knob` layout in wire form — the regions the kind's `content` column declares.
///
/// The `knob` is the local-locus fixture kind: a lock-declared layout kind of the suite's
/// own rather than the shipped `dial`, so a case over it falsifies the *class*. It lives
/// here because two suites read it — `local_locus.rs` for the class's four faces, and
/// `check_cost.rs` for the class's document-read count-pin.
pub fn knob_layout_row() -> LayoutRow {
    LayoutRow {
        regions: vec![
            LayoutRegionRow {
                region: "prose".to_string(),
                import: None,
                slot: None,
                member_kind: None,
                key: None,
            },
            field_region("mode"),
            field_region("satisfies"),
            LayoutRegionRow {
                region: "collection".to_string(),
                import: None,
                slot: None,
                member_kind: Some("override".to_string()),
                key: None,
            },
        ],
    }
}

/// The `knob` kind's fact row: a **local**-locus layout kind governing
/// `.claude/local/*.md`, templating an embedded `override` layer.
pub fn knob_kind_facts() -> KindFactRow {
    KindFactRow {
        commitment: Some("local".to_string()),
        content: Some(knob_layout_row()),
        templates: vec![drift::TemplateRow {
            kind: "override".to_string(),
            path: None,
        }],
        ..kind_facts("knob", ".claude/local", "*.md")
    }
}

/// The `intent` layout's regions in wire form — a leading verbatim prose region, an
/// `intent` field section, and an `invariant` member collection. The `_row` suffix is
/// load-bearing: a suite's own `intent_layout` builds the engine
/// [`Layout`](temper::layout::Layout) this is the wire form of, and the bare name would
/// read as its twin.
pub fn intent_layout_row() -> LayoutRow {
    LayoutRow {
        regions: vec![
            LayoutRegionRow {
                region: "prose".to_string(),
                import: None,
                slot: None,
                member_kind: None,
                key: None,
            },
            field_region("intent"),
            LayoutRegionRow {
                region: "collection".to_string(),
                import: None,
                slot: None,
                member_kind: Some("invariant".to_string()),
                key: None,
            },
        ],
    }
}

/// A layout member of `kind`, its document already on disk (a source, never projected).
pub fn layout_member(kind: &str) -> PayloadMember {
    payload_member(kind, kind, None, "")
}

/// The findings whose rule (the `title=<rule>` property) equals `rule` — the
/// GitHub reporter's per-finding lines this suite's cases scrape for a count.
pub fn findings_for<'a>(findings: &'a [String], rule: &str) -> Vec<&'a String> {
    let needle = format!("title={rule}::");
    findings
        .iter()
        .filter(|line| line.contains(&needle))
        .collect()
}

/// Author a rule's `satisfies` links on the harness's lock — the `rule`-kind alias
/// of [`author_satisfies`].
pub fn author_rule_satisfies(root: &Path, name: &str, requirements: &[&str]) {
    author_satisfies(root, "rules", name, requirements);
}

/// The shipped `requirement` kind's contract clauses — the fill and dangling clauses
/// [`temper::coverage::check`] judges under, as the gate hands them over absent a lock
/// that re-declares the kind's contract.
pub fn shipped_requirement_clauses() -> Vec<temper::contract::Clause> {
    temper::builtin::contract(compose::REQUIREMENT_KIND)
        .expect("the requirement kind ships a default contract")
        .clauses
}

/// A bare `RequirementRow` naming `name`, otherwise the union of the shapes
/// callers need: `required` and an optional `kind` narrowing.
pub fn requirement(name: &str, required: bool, kind: Option<&str>) -> RequirementRow {
    RequirementRow {
        name: name.to_string(),
        kind: kind.map(str::to_string),
        required,
        clauses: Vec::new(),
        verifier: None,
        prose: None,
    }
}

/// A [`ClauseRow`] naming `predicate` at `severity`, every other column at its
/// default (`kind: None`, no field, no predicate argument) — the one default-filling
/// home for the family. Call sites override the columns they diverge on via
/// struct-update: a kind-carrying floor clause sets `kind`, a predicate with an
/// argument sets its own column (`count`/`bound`/`charset`/…).
///
/// Payload-shaped: `label` is `None`, the state emit's own stamp overwrites. A test
/// that wants a *lock*-shaped row spells the label it is asserting about.
pub fn clause(predicate: &str, severity: &str) -> ClauseRow {
    ClauseRow {
        unit: None,
        id: None,
        kind: None,
        predicate: predicate.to_string(),
        field: None,
        severity: severity.to_string(),
        guidance: None,
        cite: None,
        count: None,
        target: None,
        degree: None,
        fields: None,
        gate: None,
        value_type: None,
        shape: None,
        bound: None,
        charset: None,
        keys: None,
        values: None,
        range: None,
        section: None,
        sections: None,
        guard_predicate: None,
        body: None,
    }
}

/// A `required`-severity [`ClauseRow`] wrapping one set-/edge-scope predicate — the
/// shape a [`RequirementRow`]'s own `clauses` nest. `kind` is `None`: a nested
/// requirement clause names no kind of its own.
pub fn required_clause_row(
    predicate: &str,
    field: Option<&str>,
    count: Option<CountBoundRow>,
    target: Option<&str>,
    degree: Option<DegreeBoundRow>,
) -> ClauseRow {
    ClauseRow {
        unit: None,
        field: field.map(str::to_string),
        count,
        target: target.map(str::to_string),
        degree,
        ..clause(predicate, "required")
    }
}

/// An engine [`temper::contract::Clause`] on `predicate` at `severity`, owned by `kind`
/// and addressed exactly as the shipped stamper addresses a lifted row: the predicate's
/// own key and target fill the label's trailing segments, so a finding's `rule` is the
/// address a real lock stamps. Engine-typed, unlike the row-shaped [`clause`]: a
/// [`ClauseRow`] is the wire form and cannot be handed to the engine.
///
/// `guidance` and `source` are `None` — a proof asserting over either builds its own
/// clause.
pub fn labelled_clause(
    kind: &str,
    severity: temper::contract::Severity,
    predicate: temper::contract::Predicate,
) -> temper::contract::Clause {
    temper::contract::Clause {
        label: temper::contract::clause_label(Some(kind), predicate.key(), predicate.target()),
        severity,
        predicate,
        guidance: None,
        source: None,
    }
}

/// An engine [`temper::contract::Contract`] over `kind` binding `clauses` — the host a
/// proof that judges predicates in isolation hangs [`labelled_clause`] results off.
pub fn clause_contract(
    kind: &str,
    clauses: Vec<temper::contract::Clause>,
) -> temper::contract::Contract {
    temper::contract::Contract {
        name: kind.to_string(),
        guidance: None,
        clauses,
    }
}

/// An engine [`temper::contract::Contract`] over `kind` binding exactly one `required`
/// clause on `predicate` — the shape a proof that judges one predicate in isolation
/// builds.
pub fn one_clause_contract(
    kind: &str,
    predicate: temper::contract::Predicate,
) -> temper::contract::Contract {
    clause_contract(
        kind,
        vec![labelled_clause(
            kind,
            temper::contract::Severity::Required,
            predicate,
        )],
    )
}

/// The findings a one-clause contract over `predicate` fires against `features` — the
/// judge every proof that isolates one predicate runs, composed once here rather than
/// per suite.
pub fn one_clause_findings(
    kind: &str,
    predicate: temper::contract::Predicate,
    features: &Features,
) -> Vec<Diagnostic> {
    temper::engine::validate(
        &one_clause_contract(kind, predicate),
        std::slice::from_ref(features),
    )
}

/// The admissibility verdict on a one-clause contract over `predicate`, at the document
/// locus — the locus every caller judges under, so it is fixed here rather than threaded.
/// A proof needing another locus calls [`temper::engine::admissibility`] directly.
pub fn one_clause_admissibility(
    kind: &str,
    predicate: temper::contract::Predicate,
) -> Vec<Diagnostic> {
    temper::engine::admissibility(
        &one_clause_contract(kind, predicate),
        &temper::engine::Locus::Document,
    )
}

/// The shipped root default's own `fresh` clause — the value `gate` threads into the
/// staleness judges, read off the embedded lock rather than hand-built so an assertion
/// measures the label and severity a real `check` reports under.
pub fn fresh_clause() -> temper::contract::Clause {
    temper::builtin::root_contract()
        .clauses
        .into_iter()
        .find(|clause| clause.predicate == temper::contract::Predicate::Fresh)
        .expect("the shipped root default binds `fresh`")
}

/// A built-in kind's shipped floor `Contract`, resolved off the embedded built-in lock
/// exactly as the shipped `check` resolves it — so an assertion measures the clauses the
/// tool ships, never a hand-built mirror of them. Panics by kind name: every kind a test
/// names here is embedded, so a missing floor is the test's own typo.
pub fn builtin_floor(kind: &str) -> temper::contract::Contract {
    temper::builtin::contract(kind)
        .unwrap_or_else(|| panic!("built-in kind `{kind}` ships an embedded floor"))
}

/// Each finding's message.
pub fn messages(diagnostics: &[Diagnostic]) -> Vec<&str> {
    diagnostics.iter().map(|d| d.message.as_str()).collect()
}

/// An engine [`temper::engine::Selection`] over `selector` binding exactly one clause
/// on `predicate` at `severity`, optionally teaching through `guidance`, resolved to
/// `members` — the host every proof that drives a *set* judge over one declared clause
/// builds. The clause is labelled through [`labelled_clause`], with the owner segment
/// derived from the selector rather than hand-spelled: [`temper::engine::Selector::Root`]
/// owns [`temper::contract::ROOT_OWNER`], `Kind(k)` owns `k`.
///
/// # Panics
///
/// On [`temper::engine::Selector::OptIn`]: a requirement's clause owner is
/// [`temper::contract::requirement_owner`], a different join, and no proof here binds a
/// clause to an opt-in selection. A proof needing that owner builds its own selection,
/// the same fence [`one_clause_admissibility`] states for its locus.
pub fn one_clause_selection<'a>(
    selector: temper::engine::Selector,
    severity: temper::contract::Severity,
    predicate: temper::contract::Predicate,
    guidance: Option<&str>,
    members: Vec<(&'a str, &'a Features)>,
) -> temper::engine::Selection<'a> {
    let owner = match &selector {
        temper::engine::Selector::Kind(kind) => kind.clone(),
        temper::engine::Selector::Root => temper::contract::ROOT_OWNER.to_string(),
        temper::engine::Selector::OptIn(requirement) => {
            panic!("a clause on requirement `{requirement}` owns a different label join")
        }
    };
    temper::engine::Selection {
        selector,
        clauses: vec![temper::contract::Clause {
            guidance: guidance.map(str::to_string),
            ..labelled_clause(&owner, severity, predicate)
        }],
        members,
    }
}

/// The root selection binding one `reachable` clause at `required` — the opt-in the
/// judge locates before it walks anything, and the declaration its findings report
/// under. `members` stays empty: the predicate ranges over `by_kind`.
pub fn root_reachable_binding() -> Vec<temper::engine::Selection<'static>> {
    vec![one_clause_selection(
        temper::engine::Selector::Root,
        temper::contract::Severity::Required,
        temper::contract::Predicate::Reachable,
        None,
        Vec::new(),
    )]
}

/// The reason a `block`-mode post-edge run framed its findings as an error with — the top-level
/// `decision`/`reason` pair this event decides through, not the envelope a `warn` rides.
pub fn post_edge_refusal(output: &str) -> String {
    let payload: serde_json::Value = serde_json::from_str(output.trim())
        .unwrap_or_else(|err| panic!("block must emit the refusal: {err}, got: {output}"));
    assert_eq!(
        payload["decision"], "block",
        "block speaks through the top-level decision, got: {output}"
    );
    payload["reason"]
        .as_str()
        .unwrap_or_else(|| panic!("the refusal must carry a reason, got: {output}"))
        .to_string()
}

/// A stamp no build of this crate carries — the engine a skewed lock names.
pub const ANOTHER_ENGINE: &str = "0.0.0-elsewhere";

/// Rewrite the engine stamp on `root`'s emitted lock to `stamp`, the way a lock another
/// engine wrote reads: the rows the pipeline produced, under someone else's stamp.
pub fn restamp_lock(root: &Path, stamp: &str) {
    rewrite_lock_stamp(root, &format!("engine = \"{stamp}\"\n"));
}

/// Drop the engine stamp from `root`'s emitted lock entirely — the lock written before
/// the stamp existed: the rows the pipeline produced, under no stamp at all.
pub fn drop_lock_stamp(root: &Path) {
    rewrite_lock_stamp(root, "");
}

/// Replace the emitted lock's opening `engine = ` line with `head`.
fn rewrite_lock_stamp(root: &Path, head: &str) {
    let path = root.join(temper::WORKSPACE_DIR).join(temper::LOCK_FILENAME);
    let text = fs::read_to_string(&path).unwrap();
    let (first, rest) = text.split_once('\n').unwrap();
    assert!(
        first.starts_with("engine = "),
        "the stamp is the first line: {first}"
    );
    fs::write(&path, format!("{head}{rest}")).unwrap();
}

/// Restamp `root`'s emitted lock with the bare unreleased mark on this release line —
/// the stamp an unreleased build of this release writes over built-in facts other than
/// the ones this build embeds — and return that stamp.
pub fn restamp_lock_bare_unreleased(root: &Path) -> String {
    let stamp = format!(
        "{}{}",
        temper::VERSION,
        temper::engine_stamp::UNRELEASED_MARK
    );
    restamp_lock(root, &stamp);
    stamp
}

/// Lowercase hex SHA-256 of `bytes` — the fingerprint spelling the lock carries for an
/// emitted file, a rollup, or a registration group.
pub fn sha256_hex(bytes: &[u8]) -> String {
    use sha2::{Digest, Sha256};
    format!("{:x}", Sha256::digest(bytes))
}

/// The payload Claude Code delivers to a `PostToolUse` hook after a Bash call: the event
/// name, the tool, and a `tool_response` that names no path the guard could have bound
/// before the fact (code.claude.com/docs/en/hooks, "PostToolUse input", retrieved
/// 2026-09-25). The shell edge's whole input: its subject is the tree the call left.
///
/// Its session is `root`'s own, since the guard tells a session a finding once and tests
/// run in parallel: a session shared across harnesses would carry one's told set into
/// another's.
pub fn post_tool_use_bash_payload(root: &Path) -> String {
    serde_json::json!({
        "session_id": root.to_string_lossy(),
        "hook_event_name": "PostToolUse",
        "tool_name": "Bash",
        "tool_input": {"command": "true"},
        "tool_response": {"stdout": "", "stderr": "", "interrupted": false},
    })
    .to_string()
}

/// The `PostCompact` payload for [`post_tool_use_bash_payload`]'s session over `root`.
pub fn post_compact_payload(root: &Path) -> String {
    serde_json::json!({
        "session_id": root.to_string_lossy(),
        "hook_event_name": "PostCompact",
        "trigger": "auto",
        "compact_summary": "",
    })
    .to_string()
}

/// Run `temper deliver <root>` with `payload` on stdin under the temp directory the guard
/// runners use, so it reaches the store the guard's told set is kept in.
pub fn run_deliver(root: &Path, payload: &str) -> Option<i32> {
    use std::io::Write;
    let mut child = Command::new(env!("CARGO_BIN_EXE_temper"))
        .arg("deliver")
        .arg(root)
        .env("TMPDIR", run_parent())
        .env("TMP", run_parent())
        .env("TEMP", run_parent())
        .stdin(std::process::Stdio::piped())
        .stdout(std::process::Stdio::null())
        .stderr(std::process::Stdio::null())
        .spawn()
        .unwrap();
    let _ = child.stdin.take().unwrap().write_all(payload.as_bytes());
    child.wait().unwrap().code()
}

/// The lock's rollup rows for `kind` under `into` — the `[[<kind>]]` array of tables, as
/// `(name, source_path, emit_hash)` triples. Empty when the family is absent.
pub fn rollup_rows(into: &Path, kind: &str) -> Vec<(String, String, String)> {
    let doc = fs::read_to_string(into.join("lock.toml"))
        .unwrap()
        .parse::<DocumentMut>()
        .unwrap();
    let Some(rows) = doc.get(kind).and_then(|item| item.as_array_of_tables()) else {
        return Vec::new();
    };
    rows.iter()
        .map(|row| {
            let column = |key: &str| {
                row.get(key)
                    .and_then(|v| v.as_str())
                    .unwrap_or_default()
                    .to_string()
            };
            (column("name"), column("source_path"), column("emit_hash"))
        })
        .collect()
}

/// The github-reporter severity of `rule`'s first finding — `error` or `warning` — or
/// `None` when it did not fire.
pub fn reported_severity(findings: &[String], rule: &str) -> Option<String> {
    line_severity(findings_for(findings, rule).first().copied()?)
}

/// The github-reporter severity of `rule`'s finding over the member named `name`.
pub fn reported_severity_of(findings: &[String], rule: &str, name: &str) -> Option<String> {
    line_severity(
        findings_for(findings, rule)
            .into_iter()
            .find(|line| line.contains(name))?,
    )
}

fn line_severity(line: &str) -> Option<String> {
    Some(line.trim_start_matches("::").split(' ').next()?.to_string())
}

/// `check` under the github reporter over `root`, its lock declaring exactly `kinds`.
pub fn check_with(root: &Path, kinds: Vec<KindFactRow>) -> CheckRun {
    check_with_clauses(root, kinds, Vec::new())
}

/// [`check_with`], the lock also declaring `clauses`.
pub fn check_with_clauses(
    root: &Path,
    kinds: Vec<KindFactRow>,
    clauses: Vec<ClauseRow>,
) -> CheckRun {
    write_lock(
        root,
        Declarations {
            kinds,
            clauses,
            ..Declarations::default()
        },
        Vec::new(),
    );
    check_in(root, &[], Some("github"))
}

/// A skill at its real Claude Code locus carrying one `home.md` companion — the shipped
/// `skill` kind templates `supporting-doc` at its unit's `*.md`, so the companion is that
/// skill's nested file child by the shipped facts alone.
pub fn write_host_with_home(harness: &Path, name: &str) {
    write_skill(
        harness,
        name,
        &format!("---\nname: {name}\ndescription: A host skill.\n---\n# {name}\n"),
    );
    write_sibling(
        harness,
        &format!(".claude/skills/{name}/home.md"),
        "# Home\n",
    );
}

/// The files `kind` discovers under `harness`, walking its own file locus the way the
/// engine does (`LocalOverride::Honored`).
pub fn discover(harness: &Path, kind: &CustomKind) -> Vec<PathBuf> {
    import::discover_kind_files(
        &import::Discovery::new(harness),
        kind,
        kind.governs.as_ref().expect("a file locus"),
        import::LocalOverride::Honored,
    )
}

/// A custom directory-unit host at `domains/*/DOMAIN.md`, templating a `supporting-doc`
/// file child, beside the built-in `memory` row, whose `**/CLAUDE.md` reaches into the
/// host's unit.
pub fn domain_host_and_memory_kinds() -> Vec<KindFactRow> {
    let memory = temper::builtin_lock::declarations()
        .kinds
        .iter()
        .find(|row| row.name == "memory")
        .expect("the built-in lock declares memory")
        .clone();
    vec![
        KindFactRow {
            unit_shape: Some("directory".to_string()),
            templates: vec![drift::TemplateRow {
                kind: "supporting-doc".to_string(),
                path: Some("*.md".to_string()),
            }],
            ..kind_facts("domain", "domains", "*/DOMAIN.md")
        },
        KindFactRow {
            ceded: Vec::new(),
            ..memory
        },
    ]
}

/// `lock_text` with every `[[declaration.module]]` row `drop` selects removed — the family
/// key too once nothing is left. The one home for the suites whose committed or snapshotted
/// lock text cannot carry a row: the SDK [`vendor_sdk`] links in by symlink is
/// fingerprinted by its real path, a `../`-spelled row naming this checkout and hashing
/// whatever `sdk/dist` the last build left, where an adopter's installed SDK sits under
/// `node_modules` and gets no row at all.
pub fn without_module_rows(lock_text: &str, drop: impl Fn(&str) -> bool) -> String {
    let mut doc: DocumentMut = lock_text.parse().unwrap();
    let Some(declaration) = doc
        .get_mut("declaration")
        .and_then(|item| item.as_table_mut())
    else {
        return lock_text.to_string();
    };
    let Some(rows) = declaration
        .get_mut("module")
        .and_then(|item| item.as_array_of_tables_mut())
    else {
        return lock_text.to_string();
    };
    rows.retain(|row| !drop(row["source_path"].as_str().unwrap()));
    if rows.is_empty() {
        declaration.remove("module");
    }
    doc.to_string()
}

/// Whether a module row names the vendored SDK — a path out of the harness root.
pub fn is_vendored_sdk(source_path: &str) -> bool {
    source_path.starts_with("../")
}

/// A primary checkout and a linked worktree of it, made by a real `git worktree add` so
/// the pointer file and `commondir` are git's own layout. Returns `(primary, worktree)`.
pub fn linked_worktree(label: &str) -> (PathBuf, PathBuf) {
    let tmp = tmpdir(label);
    let primary = tmp.join("primary");
    fs::create_dir_all(&primary).unwrap();
    let git = |args: &[&str]| {
        let output = Command::new("git")
            .args(args)
            .current_dir(&primary)
            .env_remove("GIT_DIR")
            .env_remove("GIT_WORK_TREE")
            .env_remove("GIT_INDEX_FILE")
            .output()
            .expect("git runs");
        assert!(output.status.success(), "git {args:?}: {output:?}");
    };
    git(&["init", "--quiet", "--initial-branch=main"]);
    let worktree = tmp.join("linked");
    git(&["worktree", "add", "--quiet", worktree.to_str().unwrap()]);
    assert!(
        worktree.join(".git").is_file(),
        "a linked worktree's .git is a file"
    );
    (primary, worktree)
}

static NO_ROSTER: BTreeMap<String, Requirement> = BTreeMap::new();
static NO_CONTRACTS: BTreeMap<String, Contract> = BTreeMap::new();
static NO_MEMBERS: BTreeMap<&str, &[Features]> = BTreeMap::new();
static NO_REGISTRATIONS: BTreeMap<&str, Vec<Registration>> = BTreeMap::new();
static NO_PLACEMENTS: Placements = Placements {
    gated: BTreeMap::new(),
    homes: BTreeMap::new(),
};
static NO_PATHS: BTreeMap<String, String> = BTreeMap::new();
static NO_LOAD_CONDITIONS: LoadConditions = BTreeMap::new();

/// `read::explain`'s inputs, each empty by default — the one builder every suite
/// driving the verb in-process spells, so a case names only the inputs it varies via
/// struct update (`common::Explain { by_kind: &by_kind, ..Default::default() }`) and
/// [`Explain::run`]s it for a target. A new `read::explain` input lands here once.
pub struct Explain<'a> {
    pub custom: &'a [CustomMember],
    pub roster: &'a BTreeMap<String, Requirement>,
    pub contracts: &'a BTreeMap<String, Contract>,
    pub kind_facts: &'a [KindFactRow],
    pub by_kind: &'a BTreeMap<&'a str, &'a [Features]>,
    pub registrations: &'a BTreeMap<&'a str, Vec<Registration>>,
    pub placements: &'a Placements,
    pub tap_records: &'a [TapRecord],
    pub tap_older_version: usize,
    pub patterns: &'a [PatternRow],
    pub path_to_id: &'a BTreeMap<String, String>,
    pub load_conditions: &'a LoadConditions,
}

impl Default for Explain<'_> {
    fn default() -> Self {
        Explain {
            custom: &[],
            roster: &NO_ROSTER,
            contracts: &NO_CONTRACTS,
            kind_facts: &[],
            by_kind: &NO_MEMBERS,
            registrations: &NO_REGISTRATIONS,
            placements: &NO_PLACEMENTS,
            tap_records: &[],
            tap_older_version: 0,
            patterns: &[],
            path_to_id: &NO_PATHS,
            load_conditions: &NO_LOAD_CONDITIONS,
        }
    }
}

impl Explain<'_> {
    /// Narrate `target` over these inputs. The edge, mention, directive, citation and
    /// repo-file inputs no in-process case varies are passed empty.
    pub fn run(&self, target: &str) -> String {
        read::explain(
            self.custom,
            self.roster,
            self.contracts,
            self.kind_facts,
            self.by_kind,
            &[],
            &[],
            self.registrations,
            &[],
            self.placements,
            &[],
            &[],
            self.tap_records,
            self.tap_older_version,
            self.patterns,
            target,
            self.path_to_id,
            self.load_conditions,
        )
    }
}

/// What a rendered gate command runs once its probe finds `word`: `word args`, then, only
/// on a non-zero exit, the stale-engine check comparing the engine's `-V` release with the
/// lock's engine row. Spelled out byte for byte so a test pins the rendering, not the
/// renderer.
pub fn gate_run(word: &str, args: &str) -> String {
    format!(
        "{{ {word} {args} && exit 0; s=$?; v=$({word} -V 2>/dev/null); v=${{v##* }}; l=$(sed -n '/^engine = \"/{{s/^engine = \"\\([^\"+]*\\).*/\\1/p;q;}}' .temper/lock.toml 2>/dev/null); [ -n \"$v\" ] && [ -n \"$l\" ] && [ \"$v\" != \"$l\" ] && {{ echo \"temper: this engine is $v, but the lock records engine $l; level them with npm -C .temper install, after the SDK's own install where .temper links it\" >&2; exit 2; }}; exit $s; }}"
    )
}
