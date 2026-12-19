#!/usr/bin/env bash
# usage: scripts/new-unreal-module.sh <Module> [Runtime|Editor] (starts Source/<Module> from quality/templates/unreal with an Automation Spec)
set -euo pipefail
cd "$(git rev-parse --show-toplevel)"
name=${1:-} kind=${2:-Runtime}
[[ $name =~ ^[A-Z][A-Za-z0-9]*$ ]] || { echo "usage: scripts/new-unreal-module.sh <Module> [Runtime|Editor]; the name is PascalCase"; exit 2; }
[ ! -e "Source/$name" ] || { echo "Source/$name exists"; exit 2; }
upper=$(tr '[:lower:]' '[:upper:]' <<< "$name")
templates=quality/templates/unreal/TemplateModule
while IFS= read -r -d '' source; do
  relative=${source#"$templates"/}
  target="Source/$name/${relative//TemplateModule/$name}"
  mkdir -p "$(dirname "$target")"
  sed -e "s/TemplateModule/$name/g" -e "s/TEMPLATEMODULE/$upper/g" "$source" > "$target"
done < <(find "$templates" -type f -print0)
find "Source/$name" \( -name '*.h' -o -name '*.cpp' \) -exec clang-format -i {} +
scripts/uproject.py add-module "$name" "$kind"
echo "Source/$name: add \"$name\" to ExtraModuleNames in each Target.cs that loads it; its spec runs under Project.$name"
