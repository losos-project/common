#!/usr/bin/env bun
// start: turns a copy of losos-project/common, as GitHub's "Use this
// template" makes one, into a small repository of its own.
//
//   bun tools/start/start.ts NAME
//
// It removes the shared crates and modules, which a repository takes from
// common as a flake input, and puts the files of template/ in their place:
// the flake with the checks, CI, an example crate and the rules. The licence
// texts stay. Nothing is committed.
import { dirname, join, resolve } from "node:path";
import { rm } from "node:fs/promises";

class Start {
  constructor(
    private readonly root: string,
    private readonly name: string,
  ) {}

  private async git(...args: string[]): Promise<string> {
    return (await Bun.$`git -C ${this.root} ${args}`.quiet().nothrow().text()).trim();
  }

  /** Why this must not run here, or null. */
  async refusal(): Promise<string | null> {
    if (!/^[a-z][a-z0-9-]*$/.test(this.name)) return "usage: bun tools/start/start.ts NAME (a-z, 0-9 and -)";
    if (/losos-project\/common(\.git)?$/.test(await this.git("remote", "get-url", "origin"))) {
      return "this is losos-project/common itself; run it in the repository made from it";
    }
    if (await this.git("status", "--porcelain")) return "commit or stash your changes first";
    return null;
  }

  async run(): Promise<void> {
    const paths = (await this.git("ls-files", "-z")).split("\0").filter((path) => path !== "");
    const fresh = new Map<string, Blob>();
    for (const path of paths.filter((path) => path.startsWith("template/"))) {
      const file = Bun.file(join(this.root, path));
      fresh.set(path.slice("template/".length), new Blob([await file.arrayBuffer()]));
    }
    if (fresh.size === 0) throw new Error("template/ is not here; was this repository started already?");
    for (const top of new Set(paths.map((path) => path.split("/")[0]))) {
      if (top !== "LICENSES") await rm(join(this.root, top), { recursive: true });
    }
    for (const [path, content] of fresh) await Bun.write(join(this.root, path), content);
    await this.rename("flake.nix", `description = "hello"`, `description = "${this.name}"`);
    await this.rename("README.md", "# hello", `# ${this.name}`);
  }

  private async rename(path: string, before: string, after: string): Promise<void> {
    const file = join(this.root, path);
    await Bun.write(file, (await Bun.file(file).text()).replace(before, after));
  }
}

const root = resolve(dirname(import.meta.path), "../..");
const start = new Start(root, Bun.argv[2] ?? "");
const refusal = await start.refusal();
if (refusal !== null) {
  console.error(refusal);
  process.exit(1);
}
await start.run();
console.log(`Ready. Next:
  git add -A && nix flake lock && nix flake check
  git add -A && git commit -m "chore: start the repository" && git push`);
