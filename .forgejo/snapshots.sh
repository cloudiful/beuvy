set -euo pipefail

remote() {
  local auth
  auth=$(printf 'x-access-token:%s' "$TOKEN" | base64 | tr -d '\n')
  GIT_CONFIG_COUNT=1 GIT_CONFIG_KEY_0=http.extraHeader GIT_CONFIG_VALUE_0="Authorization: Basic $auth" \
    GIT_TERMINAL_PROMPT=0 git "$@"
}

ref=refs/heads/snapshots
base=refs/visual/baseline
case "$1" in
  baseline)
    git update-ref -d "$base"
    existing=$(remote ls-remote --heads origin "$ref")
    if [[ -z "$existing" ]]; then
      echo 'No snapshots yet; collecting the first baseline.'
      exit 0
    fi
    remote fetch --no-tags --depth=1 origin "$ref:$base"
    for syntax in vue tsx; do
      dir=target/visual-smoke/previous/$syntax
      mkdir -p "$dir"
      for scenario in initial date-open date-select time-open disabled; do
        if git cat-file -e "$base:$syntax/$scenario.png" 2>/dev/null; then
          git show "$base:$syntax/$scenario.png" > "$dir/$scenario.png"
        fi
      done
    done
    ;;
  publish)
    sha=$(git rev-parse HEAD)
    main=$(remote ls-remote --heads origin refs/heads/main)
    if [[ ${main%%[[:space:]]*} != "$sha" ]]; then
      echo 'Skipping outdated main run.'
      exit 0
    fi
    parents=()
    if git show-ref --verify --quiet "$base"; then
      parents=(-p "$base")
    fi
    gallery=target/visual-smoke/gallery
    index=$(mktemp -d)
    trap 'rm -f "$index/index" "$index/index.lock"; rmdir "$index"' EXIT
    export GIT_INDEX_FILE="$index/index"
    git read-tree --empty
    git add -f -- "$gallery/manifest.json" "$gallery/native_hud.png" \
      "$gallery"/{vue,tsx}/{initial,date-open,date-select,time-open,disabled,focus_overlay,component_gallery}.png
    tree=$(git write-tree --prefix="$gallery/")
    commit=$(git -c user.name='Beuvy CI' -c user.email='beuvy-ci@users.noreply.local' commit-tree "$tree" "${parents[@]}" -m "Visual snapshots for $sha")
    remote push origin "$commit:$ref"
    ;;
  *) exit 2 ;;
esac
