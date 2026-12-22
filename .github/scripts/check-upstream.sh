#!/usr/bin/env bash
# Checks the upstream repositories of the apps that install.sh treats specially and opens an issue in
# this repository when something changed that needs a look:
#
#   1. An app that has its own package script written by install.sh (the line with PKGDIR="" in
#      install.sh) gets its own macOS packaging upstream (new Info.plist, packaging/macos, ...).
#      Then our script may be obsolete or miss things (file types, permission texts).
#   2. An app that is built from the main branch (the PREVIEW list in install.sh) gets a stable
#      release tag (v1.2.3, without a suffix). Then it can leave the PREVIEW list.
#
# The apps, their repositories and the lists are read from install.sh, so nothing needs to be kept
# in sync here. Known macOS packaging files are listed in .github/upstream-baseline.txt; only new
# ones are reported.
#
# Usage:  check-upstream.sh               check and open issues (needs GH_TOKEN and GITHUB_REPOSITORY)
#         DRY_RUN=1 check-upstream.sh     only print what would be reported
#         check-upstream.sh --baseline    print the current baseline (to refresh the file)
set -uo pipefail

cd "$(dirname "$0")/../.."
INSTALL=install.sh
BASELINE=.github/upstream-baseline.txt
GIT_BASE_DEFAULT="https://github.com/storytold"
PATTERN='(^|/)Info\.plist(\.in)?$|(^|/)packaging/(macos|osx)(/|$)|\.icns$|\.command$'

# owner/repo of an app: the CRAFT_<APP>_URL default in install.sh, else storytold/<app>
repo_of() {
  local app="$1" up url
  up="$(printf '%s' "$app" | tr '[:lower:]' '[:upper:]' | tr -d '-')"
  url="$(grep -o "CRAFT_${up}_URL:-https://github.com/[^}\"]*" "$INSTALL" | head -n 1 | sed 's|.*https://github.com/||; s|\.git$||')"
  if [ -n "$url" ]; then printf '%s' "$url"; else printf 'storytold/%s' "$app"; fi
}

own_package_apps() { grep 'PKGDIR=""' "$INSTALL" | head -n 1 | grep -o '"\$APP" = [a-z-]*' | sed 's/.* = //'; }
preview_apps() { sed -n 's/^PREVIEW="\(.*\)"/\1/p' "$INSTALL" | tr ' ' '\n' | grep .; }

macos_files() { # macos_files <owner/repo>: paths in the default branch that look like macOS packaging
  local r="$1" d
  d="$(mktemp -d)"
  if git clone -q --depth 1 --filter=blob:none --no-checkout "https://github.com/$r.git" "$d" 2>/dev/null; then
    git -C "$d" ls-tree -r --name-only HEAD | grep -E "$PATTERN" | sort
  else
    echo "!!clone-failed"
  fi
  rm -rf "$d"
}

if [ "${1:-}" = "--baseline" ]; then
  for app in $(own_package_apps); do
    macos_files "$(repo_of "$app")" | sed "s|^|$app |"
  done
  exit 0
fi

PROBLEMS=0
report() { # report <title> <body>
  local title="$1" body="$2"
  echo "FOUND: $title"
  if [ "${DRY_RUN:-0}" = 1 ]; then printf '%s\n\n' "$body"; return; fi
  # one issue per finding, also when an earlier one was closed (state all)
  if gh issue list --state all --limit 200 --json title -q '.[].title' | grep -Fxq "$title"; then
    echo "  (an issue with this title exists already)"
    return
  fi
  gh issue create --title "$title" --body "$body" || PROBLEMS=1
}

for app in $(own_package_apps); do
  r="$(repo_of "$app")"
  now="$(macos_files "$r")"
  if [ "$now" = "!!clone-failed" ]; then echo "warning: could not read $r"; continue; fi
  new="$(printf '%s\n' "$now" | grep . | while read -r f; do grep -Fxq "$app $f" "$BASELINE" 2>/dev/null || echo "$f"; done)"
  if [ -n "$new" ]; then
    report "Upstream: $app has new macOS packaging files" \
"install.sh builds **$app** with its own package script ([$r](https://github.com/$r)), because upstream had no macOS packaging when it was added.

New files that look like macOS packaging in the upstream repository:

$(printf '%s\n' "$new" | sed 's/^/- `/; s/$/`/')

Please look at them: does the upstream packaging make our script obsolete, or does it contain things ours misses (file types, permission texts, minimum macOS version)? Then update install.sh, patches/ and docs/apps/$app.md, and add the files to .github/upstream-baseline.txt (or run \`.github/scripts/check-upstream.sh --baseline\`).

(Opened by the weekly upstream check.)"
  fi
done

for app in $(preview_apps); do
  r="$(repo_of "$app")"
  stable="$(git ls-remote --tags --refs "https://github.com/$r.git" 'v[0-9]*' 2>/dev/null | sed 's|.*refs/tags/||' | grep -v -- '-' | sort -V | tail -n 1)"
  if [ -n "$stable" ]; then
    report "Upstream: $app has a stable release now ($stable)" \
"**$app** ([$r](https://github.com/$r)) is on the PREVIEW list in install.sh, so it is built from the main branch. Upstream now has the stable release tag \`$stable\`, and install.sh builds the newest stable tag as soon as there is one.

To do: remove \`$app\` from the PREVIEW list in install.sh, take the sentence about the main branch out of docs/apps/$app.md and the README table, and add an entry to docs/changes-install-and-patches.md. If the app is a Craft app, check that the build still works with the release.

(Opened by the weekly upstream check.)"
  fi
done

exit "$PROBLEMS"
