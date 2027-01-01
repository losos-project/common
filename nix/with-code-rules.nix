# A repository's source with the files of the code rules that it lacks:
# nix/check-code.ts and what it runs, and empty lists of old findings. A
# repository started from template/ has only the lists it needs, so it gets
# newer rules with its `common` input.
{ pkgs, src }:
if builtins.pathExists "${src}/nix/check-code.ts" then
  src
else
  pkgs.runCommand "source-with-code-rules" { nativeBuildInputs = [ pkgs.jq ]; } ''
    cp -r ${src} $out && chmod -R u+w $out && cd $out
    mkdir -p nix/rule-debt .github tools
    cp ${./.}/check-*.ts nix/
    cp -r ${./code-rules} nix/code-rules
    cp -r ${../.github/scripts} .github/scripts
    cp ${../tools/losos-rules} tools/losos-rules
    cp -n ${./rule-debt/rules.json} nix/rule-debt/rules.json
    for list in line-limit code-rules tree-rules; do
      [ -e nix/$list.json ] ||
        jq '.baseline = {} | if has("why") then .why = {} else . end' ${./.}/$list.json > nix/$list.json
    done
  ''
