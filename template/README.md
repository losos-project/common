# hello

What this is, in two sentences.

## Working on it

```sh
nix develop       # cargo, clippy and cargo losos-rules
nix flake check   # every check CI runs
nix fmt           # format the Nix files
```

The rules are in [CLAUDE.md](CLAUDE.md). They, the Clippy lints and the
checks come from [losos-project/common](https://github.com/losos-project/common);
`nix flake update common` brings newer ones.
