# The `code-rules` flake check: short doc comments and no top-level constants
# in TypeScript.
{ pkgs, self }:
pkgs.runCommand "code-rules" { nativeBuildInputs = [ pkgs.bun ]; } ''
  export HOME=$TMPDIR
  bun ${./.}/check-rules.ts ${self}
  touch $out
''
