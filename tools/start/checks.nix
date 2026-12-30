# A repository started from this one passes every check it begins with, and
# start.ts leaves exactly the files of template/ and the licence texts.
{ pkgs, self }:
pkgs.lib.mapAttrs' (name: check: pkgs.lib.nameValuePair "template-${name}" check) (
  self.lib.codeChecks {
    inherit pkgs;
    src = "${self}/template";
  }
)
// {
  template-start =
    pkgs.runCommand "template-start"
      {
        nativeBuildInputs = [
          pkgs.bun
          pkgs.git
        ];
      }
      ''
        export HOME=$TMPDIR
        git config --global user.name start
        git config --global user.email start@localhost
        cp -r ${self} copy && chmod -R u+w copy && cd copy
        git init -q && git add -A && git commit -qm copy

        git remote add origin https://github.com/losos-project/common
        ! bun tools/start/start.ts mine
        git remote set-url origin https://github.com/someone/mine
        ! bun tools/start/start.ts 'Not a name'
        bun tools/start/start.ts mine

        cp -r ${self}/template ../expected && chmod -R u+w ../expected
        cp -r ${self}/LICENSES ../expected/
        sed -i 's/description = "hello"/description = "mine"/' ../expected/flake.nix
        sed -i 's/^# hello/# mine/' ../expected/README.md
        diff -r --exclude=.git ../expected .
        touch $out
      '';
}
