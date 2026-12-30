#!/usr/bin/env bun
// check-rules: the code rules Bun cannot check on its own, for TypeScript.
// Rust has its own gate, cargo losos-rules (crates/cargo-losos-rules).
//
//   bun tools/check-rules/check-rules.ts [--config PATH] [ROOT | FILE...]
//   bun tools/check-rules/check-rules.ts --config PATH --update
//
// Two rules, so a person can read and keep this code without an AI: a doc
// comment is at most five lines, and there are no constants, only enums
// (SCREAMING_CASE top-level consts). scan.ts counts each.
//
// The files that already broke a rule when it came in are listed in a
// config JSON with their counts (exclude and baseline). A count may fall
// and may stay, but never rise, and a file not listed must break none.
// --update lowers the counts and drops the files that now keep every rule;
// it never raises one and never adds a file. Without a config file the
// tree must break no rule. One positional directory is the root; other
// positionals are files to check (the pre-commit hook).
import { existsSync, statSync } from "node:fs";
import { readdir } from "node:fs/promises";
import { isAbsolute, join, relative, resolve } from "node:path";
import { type Counts, Rule, ScriptScanner } from "./scan.ts";

type Config = { exclude: string[]; baseline: Record<string, Counts> };

enum SkippedDirectory {
  Git = ".git",
  NodeModules = "node_modules",
  Target = "target",
  Result = "result",
  Dist = "dist",
  Build = "build",
  Direnv = ".direnv",
}

async function loadConfig(path: string): Promise<Config> {
  const file = Bun.file(path);
  if (!(await file.exists())) return { exclude: [], baseline: {} };
  return (await file.json()) as Config;
}

class RulesGate {
  readonly root: string;
  readonly script = new ScriptScanner();
  readonly found = new Map<string, Counts>();
  readonly broken: string[] = [];
  readonly grew: string[] = [];
  readonly fell: string[] = [];

  constructor(
    root: string,
    readonly configPath: string,
    readonly config: Config,
  ) {
    this.root = resolve(root);
  }

  async allFiles(): Promise<string[]> {
    const skipped = new Set<string>(Object.values(SkippedDirectory));
    const paths: string[] = [];
    const visit = async (directory: string): Promise<void> => {
      for (const entry of await readdir(directory, { withFileTypes: true })) {
        const path = join(directory, entry.name);
        if (entry.isDirectory()) {
          if (!skipped.has(entry.name)) await visit(path);
        } else if (entry.isFile()) {
          paths.push(relative(this.root, path));
        }
      }
    };
    await visit(this.root);
    return paths;
  }

  normalize(path: string): string {
    const absolute = isAbsolute(path) ? path : resolve(process.cwd(), path);
    return relative(this.root, absolute);
  }

  isChecked(path: string): boolean {
    if (!/\.(ts|tsx)$/.test(path) || path.endsWith(".d.ts")) return false;
    return !this.config.exclude.some((pattern) => new RegExp(pattern).test(path));
  }

  async scanFile(path: string): Promise<Counts | null> {
    const file = Bun.file(join(this.root, path));
    if (!(await file.exists())) return null;
    return this.script.scan(await file.text());
  }

  compare(path: string, counts: Counts): void {
    const recorded = this.config.baseline[path] ?? {};
    for (const rule of Object.values(Rule)) {
      const now = counts[rule] ?? 0;
      const was = recorded[rule] ?? 0;
      if (this.config.baseline[path] === undefined && now > 0) {
        this.broken.push(`  ${path}: ${now} × ${rule}`);
      } else if (now > was) this.grew.push(`  ${path}: ${now} × ${rule}, was ${was}`);
      else if (now < was) this.fell.push(`  ${path}: ${now} × ${rule}, recorded ${was}`);
    }
  }

  async checkAll(paths: string[]): Promise<void> {
    for (const path of paths.filter((p) => this.isChecked(p))) {
      const counts = await this.scanFile(path);
      if (counts === null) continue;
      this.found.set(path, counts);
      this.compare(path, counts);
    }
  }

  async lowerBaseline(): Promise<void> {
    const next: Record<string, Counts> = {};
    for (const [path, recorded] of Object.entries(this.config.baseline)) {
      const counts = this.found.get(path) ?? {};
      const kept: Counts = {};
      for (const rule of Object.values(Rule)) {
        const lowest = Math.min(counts[rule] ?? 0, recorded[rule] ?? 0);
        if (lowest > 0) kept[rule] = lowest;
      }
      if (Object.keys(kept).length > 0) next[path] = kept;
    }
    const dropped = Object.keys(this.config.baseline).length - Object.keys(next).length;
    this.config.baseline = next;
    await Bun.write(this.configPath, `${JSON.stringify(this.config, null, 2)}\n`);
    console.log(`check-rules: baseline lowered, ${dropped} file(s) dropped, ${Object.keys(next).length} left`);
  }

  report(): boolean {
    if (this.broken.length > 0) {
      console.error("check-rules: these files break a code rule (CLAUDE.md, Rules):");
      console.error(this.broken.join("\n"));
    }
    if (this.grew.length > 0) {
      console.error("check-rules: these files already broke a rule and now break it more:");
      console.error(this.grew.join("\n"));
    }
    if (this.fell.length > 0) {
      console.log("check-rules: these counts fell; run check-rules.ts --update:");
      console.log(this.fell.join("\n"));
    }
    if (this.broken.length > 0 || this.grew.length > 0) return false;
    const left = Object.keys(this.config.baseline).length;
    console.log(`check-rules: ${this.found.size} files checked, ${left} baselined and not getting worse`);
    return true;
  }

  async run(named: string[], update: boolean): Promise<void> {
    if (update && named.length > 0) {
      throw new Error("check-rules: --update reads the whole tree; give it no files");
    }
    await this.checkAll(named.length > 0 ? named.map((p) => this.normalize(p)) : await this.allFiles());
    if (update) return this.lowerBaseline();
    if (!this.report()) throw new Error("check-rules: code rules broken; see above");
  }
}

const args = Bun.argv.slice(2);
const update = args.includes("--update");
const positional: string[] = [];
let configArg = "";
for (let index = 0; index < args.length; index++) {
  if (args[index] === "--config") configArg = args[++index] ?? "";
  else if (!args[index].startsWith("--")) positional.push(args[index]);
}
const rootArg = positional[0] !== undefined && existsSync(positional[0]) && statSync(positional[0]).isDirectory()
  ? positional.shift()!
  : ".";
const root = resolve(rootArg);
const configPath = configArg === ""
  ? join(import.meta.dir, "code-rules.json")
  : isAbsolute(configArg) ? configArg : resolve(root, configArg);
await new RulesGate(root, configPath, await loadConfig(configPath)).run(positional, update);
