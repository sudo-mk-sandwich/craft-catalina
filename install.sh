#!/usr/bin/env bash
# Build ONE Craft app from source for macOS 10.15 Catalina (Intel).
#
#   bash install.sh              pick the app in a menu (arrow keys, Enter)
#   bash install.sh wordcraft    build that app directly
#
# For programs that drive this script (such as a graphical front end) there are also actions that
# print machine-readable lines starting with "@@" and never ask questions:
#   --list-apps            @@APP <name> <tested 0|1> <description>   (tab separated)
#   --installed            @@INSTALLED_APP <name> <version> <path> for each installed app
#   --check                @@CHECK tools|rust|target|disk|arch|macos <status> [detail]
#   --install-tools        opens Apple's installer for the developer tools
#   --install-rust         installs Rust (official installer, no sudo) and the Intel target
#   --machine --build APP  build one app; progress as @@STEP, result as @@DONE <app> or @@ERROR <text>
#   --info APP             @@APP_PATH, @@BUILT_VERSION, @@SIZE_KB, @@INSTALLED yes|no [path]
#   --copy APP             copy the built app to /Applications (replaces an older copy)
#   --clean APP            delete the sources and build output of APP (@@CLEANED <KB>)
#
# What it does: first updates itself and the patches (git pull in the folder it lives in), then
# checks Apple developer tools and Rust (installs Rust after asking), clones the app
# and craft-i18n (translations) into ~/craft-build, checks out the latest stable release tag,
# lowers the minimum macOS version to 10.15, applies patches/<app>.patch if there is one, builds,
# and opens the folder with the finished app. It stops at the first error so it can be fixed.
#
# Environment (all optional):
#   CRAFT_BUILD_DIR   where the sources and builds live (default ~/craft-build)
#   CRAFT_REF         build this tag or branch instead of the latest stable tag
#   CRAFT_GIT_BASE    where the repositories are cloned from (default https://github.com/storytold)
#   CRAFT_NO_UPDATE   set to 1 to skip the git pull of this script's own repository (offline use)
#   CRAFT_APPLICATIONS_DIR  where --copy puts the app (default /Applications)
#   CRAFT_DMG         set to 1 to also build the disk image (.dmg); by default the build stops once the app is
#                     finished (assembled and signed), which is faster
#   CRAFT_PRIORITY    set to background to run the build with a lower priority (nice and taskpolicy -b), so the Mac stays usable
#                     while it builds; the build takes longer then
#   CRAFT_SKIP_CLI    set to 1 to leave out the command-line tool of an app, where the app's script allows it
#                     (faster; works together with CRAFT_DMG=1)
#   CRAFT_INSTALL_DIR       an extra folder: installed apps are looked for here first, and an app that is
#                           not installed yet is copied here instead of /Applications
#   CRAFT_SIMULATE_FAIL  for testing the error screen of Craftalina: build, undefined, framework, patch or early
#                     make the build fail on purpose after a few seconds (nothing is built). The same word in the
#                     file ~/craft-build/simulate-fail works without a terminal; delete that file afterwards.
#
# Written for the bash 3.2 that ships with macOS 10.15: no associative arrays, no mapfile.
set -eu
set -o pipefail

GIT_BASE="${CRAFT_GIT_BASE:-https://github.com/storytold}"
WORK="${CRAFT_BUILD_DIR:-$HOME/craft-build}"
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
SELF="$SCRIPT_DIR/$(basename "${BASH_SOURCE[0]}")"

APPS=(albumcraft anicraft bridgecraft cadcraft craft-anything deckcraft designcraft drawcraft effectcraft figcraft filmcraft firecraft fontcraft glyphcraft gridcraft lightcraft loopcraft lorecraft mailcraft materialcraft notecraft pdfcraft photocraft projectcraft pubcraft scriptcraft solidcraft soundcraft stencilcraft texturecraft vectorcraft wordcraft)
DESCR=(
  "Photo and video organizer with a non-destructive editor (community app by kbarni; without the AI features)"
  "2D vector animation"
  "Photo and file browser like Adobe Bridge: ratings, labels, map, batch rename, open in your editor (community app by jasonsutter87)"
  "CAD and drafting"
  "Software exploration and creation (early alpha)"
  "Presentations"
  "Page layout and publishing"
  "Hand-drawn diagrams and whiteboard, opens Excalidraw files (community app by Achyuth-c21)"
  "Motion graphics and VFX"
  "Interface design and prototyping"
  "Video editing"
  "Raster and vector editor in the style of Adobe Fireworks, for .fw.png files (community app by aliasfoxkde)"
  "Font manager: organize, compare and activate fonts, install Google Fonts and Noto"
  "Font editor: draw glyphs, spacing and kerning, export fonts (community app by Mapa404)"
  "Spreadsheets and data analysis"
  "Photo library and RAW developer"
  "Music workstation: beats, patterns and songs (early alpha)"
  "Offline narrative editor for games and worldbuilding: story graph, dialogue, Fountain and Markdown export (community app by D-Core Labs)"
  "Mail, calendar, contacts and tasks (other authors)"
  "Procedural materials"
  "Notes: notebooks, sections and pages, OneNote import (community app by AlienTech Software)"
  "PDF tool"
  "Image editing"
  "Project planning: tasks, Gantt chart, critical path, resources; opens Microsoft Project files (early pre-alpha, community app by UCSLabs)"
  "Desktop publishing: layouts, newsletters, mail merge, PDF; opens Publisher (.pub) files (community app by AlienTech Software)"
  "Screenwriting: Final Draft (.fdx) and Fountain files, PDF export (community app by NoJuanNobody)"
  "3D CAD (other authors)"
  "Digital audio workstation"
  "Stencil, vinyl and laser cut preparation (early alpha)"
  "3D texture painting"
  "Vector illustration"
  "Word processor"
)
# Apps that have no stable release tag (v1.2.3, without a suffix) yet and are built from the main
# branch instead. They are not
# in TESTED and their description says so.
PREVIEW=" glyphcraft loopcraft projectcraft "

# Apps with basic tests on Catalina (start, open and save). Shown in the menu.
TESTED=" albumcraft anicraft bridgecraft cadcraft deckcraft designcraft drawcraft effectcraft figcraft filmcraft firecraft fontcraft glyphcraft gridcraft lightcraft loopcraft lorecraft materialcraft notecraft pdfcraft photocraft projectcraft pubcraft scriptcraft solidcraft soundcraft stencilcraft texturecraft vectorcraft wordcraft "

MACHINE=0
emit() { printf '@@%s\n' "$*"; }
say() { printf '\n==> %s\n' "$*"; if [ "$MACHINE" = 1 ]; then emit "STEP $*"; fi; }
warn() { printf 'warning: %s\n' "$*" >&2; if [ "$MACHINE" = 1 ]; then emit "WARN $*"; fi; }
die() {
  printf '\nerror: %s\n' "$*" >&2
  if [ "$MACHINE" = 1 ]; then emit "ERROR $(printf '%s' "$*" | head -n 1)"; fi
  exit 1
}
cursor_on() { if [ -t 1 ]; then printf '\033[?25h'; fi; }
trap cursor_on EXIT
trap 'cursor_on; printf "\n"; exit 130' INT

ask() { # ask "question" -> returns 0 for yes (default), 1 for no
  local ans=""
  printf '%s [Y/n] ' "$1"
  read -r ans || ans=""
  case "$ans" in n | N | no | No | NO) return 1 ;; *) return 0 ;; esac
}

# ---- menu --------------------------------------------------------------------------------------
CHOSEN=""

app_label() { # app_label index
  local i="$1" mark=""
  case "$TESTED" in *" ${APPS[$i]} "*) mark="  [basic tests done]" ;; esac
  printf '%-15s %s%s' "${APPS[$i]}" "${DESCR[$i]}" "$mark"
}

choose_app() {
  local n="${#APPS[@]}" sel=0 i key rest
  if [ ! -t 0 ] || [ ! -t 1 ]; then
    i=0
    while [ "$i" -lt "$n" ]; do
      printf '%2d) %s\n' "$((i + 1))" "$(app_label "$i")"
      i=$((i + 1))
    done
    printf 'Number of the app to build: '
    read -r key || die "no app chosen"
    case "$key" in '' | *[!0-9]*) die "not a number: $key" ;; esac
    [ "$key" -ge 1 ] && [ "$key" -le "$n" ] || die "number out of range: $key"
    CHOSEN="${APPS[$((key - 1))]}"
    return
  fi

  printf 'Which app do you want to build?  (arrow keys or j/k, Enter = build, q = quit)\n\n'
  printf '\033[?25l'
  draw_menu() {
    local j=0
    while [ "$j" -lt "$n" ]; do
      if [ "$j" -eq "$sel" ]; then
        printf '\033[2K \033[7m> %s\033[0m\n' "$(app_label "$j")"
      else
        printf '\033[2K   %s\n' "$(app_label "$j")"
      fi
      j=$((j + 1))
    done
  }
  draw_menu
  while true; do
    key=""
    IFS= read -rsn1 key || break
    case "$key" in
      $'\033')
        rest=""
        read -rsn2 -t 1 rest || true
        case "$rest" in
          '[A') sel=$(((sel + n - 1) % n)) ;;
          '[B') sel=$(((sel + 1) % n)) ;;
        esac
        ;;
      k) sel=$(((sel + n - 1) % n)) ;;
      j) sel=$(((sel + 1) % n)) ;;
      q | Q) cursor_on; printf '\n'; exit 0 ;;
      '') break ;;
    esac
    printf '\033[%dA' "$n"
    draw_menu
  done
  cursor_on
  CHOSEN="${APPS[$sel]}"
  printf '\n'
}

# ---- prerequisites -----------------------------------------------------------------------------
ensure_dev_tools() {
  if xcode-select -p >/dev/null 2>&1 && xcrun --show-sdk-version >/dev/null 2>&1; then
    say "Apple developer tools: found (SDK $(xcrun --show-sdk-version))"
    return
  fi
  if [ "$MACHINE" = 1 ]; then die "The Apple developer tools are missing."; fi
  say "Apple developer tools are missing"
  echo "A window will open; click Install and wait until it is finished."
  xcode-select --install || true
  die "Run this script again after the installation. If macOS says the software is not available for Catalina, download 'Command Line Tools for Xcode 12.4' from https://developer.apple.com/download/all/ (free Apple ID), install the .dmg and run this script again."
}

ensure_rust() {
  if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
  if command -v cargo >/dev/null 2>&1 && command -v rustup >/dev/null 2>&1; then
    say "Rust: found ($(cargo --version))"
  else
    if [ "$MACHINE" = 1 ]; then die "Rust is missing."; fi
    say "Rust is not installed"
    echo "Rust is needed to build the apps. It will be installed with the official installer from"
    echo "https://sh.rustup.rs (into ~/.cargo and ~/.rustup, default settings, no sudo)."
    ask "Install Rust now?" || die "Rust is required. Install it from https://rustup.rs and run this script again."
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y || die "The Rust installation failed."
    if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
    command -v cargo >/dev/null 2>&1 || die "cargo was not found after the installation. Open a new Terminal window and run this script again."
  fi
  say "Updating Rust and adding the Intel target"
  # Without a connection the build goes on with the Rust that is installed.
  if ! rustup update stable; then
    rustup run stable rustc --version >/dev/null 2>&1 || die "rustup update failed"
    say "Could not update Rust: using the installed version"
  fi
  rustup target add x86_64-apple-darwin ||
    rustup target list --toolchain stable --installed 2>/dev/null | grep -q '^x86_64-apple-darwin$' ||
    die "adding the Intel target failed"
}

# ---- NoteCraft's build tools -------------------------------------------------------------------
# NoteCraft's packaging script needs jq and cmake. Homebrew does not run on Catalina any more, so
# this script brings both itself, into its own folder (nothing is installed on the system):
#  - cmake: the official macOS download from kitware (its Intel part runs on macOS 10.13 and newer),
#    checked against a fixed checksum;
#  - jq: only one call is used (reading the version from "cargo metadata"), which a small Perl
#    script can answer. It refuses everything else.
CMAKE_VERSION=3.31.9
CMAKE_SHA256=eb9d0b2b6a5b900e2f5811326a86ea393a146e4cb2384d15512c226e9c98f8bf

ensure_notecraft_tools() {
  local tools="$WORK/tools" cm dir
  mkdir -p "$tools/bin"
  if ! command -v cmake >/dev/null 2>&1; then
    dir="$tools/cmake-$CMAKE_VERSION-macos-universal"
    if [ ! -x "$dir/CMake.app/Contents/bin/cmake" ]; then
      say "Downloading cmake $CMAKE_VERSION (needed by NoteCraft)"
      cm="$tools/cmake-$CMAKE_VERSION.tar.gz"
      curl -fL --proto '=https' --tlsv1.2 -o "$cm" "https://github.com/Kitware/CMake/releases/download/v$CMAKE_VERSION/cmake-$CMAKE_VERSION-macos-universal.tar.gz" || die "Downloading cmake failed."
      [ "$(shasum -a 256 "$cm" | awk '{print $1}')" = "$CMAKE_SHA256" ] || { rm -f "$cm"; die "The downloaded cmake does not match its checksum."; }
      tar -xzf "$cm" -C "$tools" || die "Unpacking cmake failed."
      rm -f "$cm"
    fi
    PATH="$dir/CMake.app/Contents/bin:$PATH"
  fi
  if ! command -v jq >/dev/null 2>&1; then
    cat > "$tools/bin/jq" <<'EOF_JQ'
#!/usr/bin/perl
# Stand-in for the one jq call in NoteCraft's packaging script (reads the version from the output of
# "cargo metadata"). Made by install.sh for the build of NoteCraft; it knows nothing else.
use strict;
use warnings;
use JSON::PP;
my $filter = join(' ', @ARGV);
if ($filter !~ /notecraft-cli/ || $filter !~ /\.version/ || $filter !~ /unique/) {
  print STDERR "jq stand-in: this call is not supported. Install the real jq.\n";
  exit 2;
}
local $/;
my $data = decode_json(<STDIN>);
my @versions = map { $_->{version} } grep { $_->{name} eq 'notecraft' || $_->{name} eq 'notecraft-cli' } @{ $data->{packages} };
my %unique = map { $_ => 1 } @versions;
if (@versions == 2 && keys(%unique) == 1) {
  print "$versions[0]\n";
  exit 0;
}
print STDERR "jq: error: GUI and CLI versions differ or are missing\n";
exit 5;
EOF_JQ
    chmod +x "$tools/bin/jq"
    PATH="$tools/bin:$PATH"
  fi
  export PATH
  command -v cmake >/dev/null 2>&1 || die "cmake is not available."
}

# ---- sources -----------------------------------------------------------------------------------
repo_url() { # repo_url <name>: three apps of the suite live outside the storytold account
  case "$1" in
    mailcraft) printf '%s' "${CRAFT_MAILCRAFT_URL:-https://github.com/UCS-Care-Group/mailcraft.git}" ;;
    notecraft) printf '%s' "${CRAFT_NOTECRAFT_URL:-https://github.com/AlienTechSoftware/notecraft.git}" ;;
    firecraft) printf '%s' "${CRAFT_FIRECRAFT_URL:-https://github.com/aliasfoxkde/FireCraft.git}" ;;
    bridgecraft) printf '%s' "${CRAFT_BRIDGECRAFT_URL:-https://github.com/jasonsutter87/bridgecraft.git}" ;;
    lorecraft) printf '%s' "${CRAFT_LORECRAFT_URL:-https://github.com/dcore-labs/LoreCraft.git}" ;;
    glyphcraft) printf '%s' "${CRAFT_GLYPHCRAFT_URL:-https://github.com/Mapa404/glyphcraft.git}" ;;
    drawcraft) printf '%s' "${CRAFT_DRAWCRAFT_URL:-https://github.com/Achyuth-c21/drawcraft-old.git}" ;;
    projectcraft) printf '%s' "${CRAFT_PROJECTCRAFT_URL:-https://github.com/UCSLabs/projectcraft.git}" ;;
    pubcraft) printf '%s' "${CRAFT_PUBCRAFT_URL:-https://github.com/AlienTechSoftware/pubcraft.git}" ;;
    albumcraft) printf '%s' "${CRAFT_ALBUMCRAFT_URL:-https://github.com/kbarni/AlbumCraft.git}" ;;
    scriptcraft) printf '%s' "${CRAFT_SCRIPTCRAFT_URL:-https://github.com/NoJuanNobody/scriptcraft.git}" ;;
    solidcraft) printf '%s' "${CRAFT_SOLIDCRAFT_URL:-https://github.com/tangency-labs/solidcraft.git}" ;;
    *) printf '%s/%s.git' "$GIT_BASE" "$1" ;;
  esac
}

sync_repo() { # sync_repo <name>  (clone or update, no checkout of a tag)
  local name="$1" url
  url="$(repo_url "$name")"
  if [ ! -d "$WORK/$name/.git" ]; then
    say "Cloning $name"
    if [ "$MACHINE" = 1 ] && command -v perl >/dev/null 2>&1; then
      # git shows its progress only on a terminal; --progress asks for it, the filter turns it into markers.
      set +e
      git clone --progress "$url" "$WORK/$name" 2>&1 | progress_filter
      local rc="${PIPESTATUS[0]}"
      set -e
      [ "$rc" -eq 0 ] || die "cloning $url failed. Is the repository name right, and is the network up?"
    else
      git clone "$url" "$WORK/$name" || die "cloning $url failed. Is the repository name right, and is the network up?"
    fi
  elif [ "$name" = drawcraft ]; then
    # DrawCraft moved to drawcraft-old; a folder from an earlier build still points to the old address.
    case "$(git -C "$WORK/$name" remote get-url origin 2>/dev/null || true)" in
      */Achyuth-c21/drawcraft | */Achyuth-c21/drawcraft.git) git -C "$WORK/$name" remote set-url origin "$url" ;;
    esac
  fi
}

pick_ref() { # prints the ref to build: CRAFT_REF, else latest stable v* tag, else latest v* tag
  local ref="${CRAFT_REF:-}" tags
  if [ -z "$ref" ]; then
    tags="$(git tag --list 'v[0-9]*' --sort=-v:refname)"
    ref="$(printf '%s\n' "$tags" | grep -v -- '-' | head -n 1 || true)"
    if [ -z "$ref" ]; then
      case "$PREVIEW" in
        *" ${APP:-} "*)
          # An app that has no stable release yet (see PREVIEW; nightly tags do not count) is built
          # from the main branch. With its first stable tag the lines above pick that tag instead.
          ref="$(git symbolic-ref --short refs/remotes/origin/HEAD 2>/dev/null | sed 's|^origin/||' || true)"
          if [ -z "$ref" ]; then ref="main"; fi
          ;;
        *) ref="$(printf '%s\n' "$tags" | head -n 1 || true)" ;;
      esac
    fi
  fi
  printf '%s' "$ref"
}

die_build() {
  if [ "$MACHINE" = 1 ]; then
    emit "LOG $LOG"
    if grep -q 'Undefined symbols' "$LOG" 2>/dev/null; then emit "KIND undefined-symbols"
    elif grep -q 'framework not found' "$LOG" 2>/dev/null; then emit "KIND framework-not-found"
    elif grep -q 'does not apply' "$LOG" 2>/dev/null; then emit "KIND patch"
    else emit "KIND build-failed"; fi
    die "The build stopped."
  fi
  die "The build stopped (see the lines above, usually the first one starting with 'error').
  The sources stay in $APPDIR; run this script again to continue after a fix.
  'Undefined symbols' means the app calls a system function Catalina does not have. That needs a
  patch for this app: please open an issue with the last 30 lines of the output."
}

# ---- self update -------------------------------------------------------------------------------
# Pull the repository this script lives in, so new patches and script fixes are used without any
# extra step. If the pull changed this very file, start the new version (once) instead of running
# on with the old one.
self_update() {
  local before after out
  if [ "${CRAFT_NO_UPDATE:-}" = "1" ] || [ "${CRAFT_SELF_UPDATED:-}" = "1" ]; then return 0; fi
  if ! git -C "$SCRIPT_DIR" rev-parse --is-inside-work-tree >/dev/null 2>&1; then
    echo "(This folder is not a git clone, so the script and patches are not updated automatically.)"
    return 0
  fi
  say "Checking for updates of this script and the patches (git pull)"
  before="$(cksum < "$SELF")"
  if out="$(LC_ALL=C git -C "$SCRIPT_DIR" pull --ff-only 2>&1)"; then
    printf '%s\n' "$out"
    after="$(cksum < "$SELF")"
    if [ "$before" != "$after" ]; then
      say "install.sh was updated; restarting it"
      CRAFT_SELF_UPDATED=1 exec bash "$SELF" "$@"
    fi
  else
    printf '%s\n' "$out" >&2
    warn "git pull failed; continuing with the local version of the script and patches."
    case "$out" in
      *untracked*) warn "You created a file in patches/ by hand that now exists on GitHub: delete your copy (rm patches/<file>) and run this script again." ;;
      *"local changes"*) warn "You changed a file in this folder by hand. Undo it with: git checkout -- <file> (or git stash), then run this script again." ;;
    esac
  fi
}

# ---- actions for programs that drive this script ---------------------------------------------
valid_app() { # valid_app <name>
  local a
  for a in "${APPS[@]}"; do if [ "$a" = "$1" ]; then return 0; fi; done
  return 1
}

bundle_of() { # bundle_of <app>: the finished .app of that app, if any
  # DrawCraft's folder is named per architecture (macos-package-x86_64).
  ls -d "$WORK/$1/target/macos-package/"*.app "$WORK/$1/target/macos-package-x86_64/"*.app 2>/dev/null | head -n 1 || true
}

# System frameworks that the programs in a finished app require and this macOS does not have. With an SDK
# newer than 10.15 (Xcode 12) the build succeeds with such a framework, and the app then crashes at launch.
missing_frameworks() { # missing_frameworks <bundle>
  local f lib dir
  for f in "$1"/Contents/MacOS/*; do
    [ -f "$f" ] || continue
    # LC_LOAD_DYLIB is a required library; weakly linked ones (LC_LOAD_WEAK_DYLIB) may be absent.
    otool -l "$f" 2>/dev/null | awk '$1 == "cmd" {c = $2} $1 == "name" && c == "LC_LOAD_DYLIB" && $2 ~ /^\/System\/Library\/Frameworks\// {print $2}' || true
  done | sort -u | while IFS= read -r lib; do
    dir="${lib%%.framework/*}.framework"
    [ -d "$dir" ] || printf '%s ' "${dir##*/}"
  done
}

plist_version() { # plist_version <bundle>
  /usr/libexec/PlistBuddy -c 'Print :CFBundleShortVersionString' "$1/Contents/Info.plist" 2>/dev/null || true
}

action_list_apps() {
  local i=0 t
  while [ "$i" -lt "${#APPS[@]}" ]; do
    t=0
    case "$TESTED" in *" ${APPS[$i]} "*) t=1 ;; esac
    printf '@@APP\t%s\t%s\t%s\n' "${APPS[$i]}" "$t" "${DESCR[$i]}" || return 0
    i=$((i + 1))
  done
}

action_check() {
  local dir kb gb
  if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
  if xcode-select -p >/dev/null 2>&1 && xcrun --show-sdk-version >/dev/null 2>&1; then
    emit "CHECK tools ok $(xcrun --show-sdk-version)"
  else
    emit "CHECK tools missing"
  fi
  if command -v cargo >/dev/null 2>&1 && command -v rustup >/dev/null 2>&1; then
    emit "CHECK rust ok $(cargo --version | awk '{print $2}')"
    if rustup target list --installed 2>/dev/null | grep -q '^x86_64-apple-darwin$'; then
      emit "CHECK target ok"
    else
      emit "CHECK target missing"
    fi
  else
    emit "CHECK rust missing"
    emit "CHECK target missing"
  fi
  dir="$WORK"
  while [ ! -d "$dir" ] && [ "$dir" != "/" ]; do dir="$(dirname "$dir")"; done
  kb="$(df -k "$dir" | awk 'NR==2 {print $4}')"
  case "$kb" in
    '' | *[!0-9]*) emit "CHECK disk unknown" ;;
    *)
      gb=$((kb / 1048576))
      if [ "$kb" -lt 10485760 ]; then emit "CHECK disk low $gb"; else emit "CHECK disk ok $gb"; fi
      ;;
  esac
  if [ "$(uname -m)" = "x86_64" ]; then emit "CHECK arch intel"; else emit "CHECK arch other"; fi
  emit "CHECK macos $(sw_vers -productVersion 2>/dev/null || echo unknown)"
}

action_install_tools() {
  if xcode-select -p >/dev/null 2>&1 && xcrun --show-sdk-version >/dev/null 2>&1; then
    emit "INFO The developer tools are already installed."
    return 0
  fi
  xcode-select --install || true
  emit "INFO Apple's installer window was opened. Click Install and wait until it is finished."
}

action_install_rust() {
  if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
  if ! { command -v cargo >/dev/null 2>&1 && command -v rustup >/dev/null 2>&1; }; then
    say "Installing Rust (official installer from https://sh.rustup.rs, no sudo)"
    curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh -s -- -y || die "The Rust installation failed."
    if [ -f "$HOME/.cargo/env" ]; then . "$HOME/.cargo/env"; fi
    command -v cargo >/dev/null 2>&1 || die "cargo was not found after the installation."
  fi
  say "Adding the Intel target"
  rustup target add x86_64-apple-darwin || die "adding the Intel target failed"
  emit "DONE rust"
}

action_info() { # action_info <app>
  local b kb dest
  b="$(bundle_of "$1")"
  kb="$(du -sk "$WORK/$1" 2>/dev/null | awk '{print $1}')"
  emit "SIZE_KB ${kb:-0}"
  if [ -n "$b" ]; then
    emit "APP_PATH $b"
    emit "BUILT_VERSION $(plist_version "$b")"
    dest="$(find_installed "$1")"
    if [ -n "$dest" ] && [ -d "$dest" ]; then
      emit "INSTALLED yes $dest"
      emit "INSTALLED_VERSION $(plist_version "$dest")"
    else
      emit "INSTALLED no"
    fi
  fi
}

# Which app of the suite is this bundle? The answer does not depend on the file name, so a renamed
# app (Acrobat.app = PdfCraft) is still recognized: a part of its bundle identifier names the app.
# The last part comes first (ai.storyteller.pdfcraft), then the earlier ones, for identifiers like
# app.glyphcraft.editor or com.scriptcraft.app. A bundle whose identifier names no app is matched by
# its file name, written in lower case without spaces or hyphens (WordCraft.app = wordcraft,
# "Craft Anything.app" = craft-anything).
# This runs for every part of the identifier of every app in the Applications folder, so it must not
# start any other program (no $(...), no tr): with one per comparison it took half a minute.
suite_app() { # suite_app <text>   prints the app of that name, or fails
  local key="${1//[ _-]/}" a found=""
  shopt -s nocasematch
  for a in "${APPS[@]}"; do
    if [[ "$key" == ${a//-/} ]]; then found="$a"; break; fi
  done
  shopt -u nocasematch
  [ -n "$found" ] || return 1
  printf '%s' "$found"
}

app_of_bundle() { # app_of_bundle <bundle>   prints the app name, or nothing
  local d="$1" id name
  id="$(/usr/libexec/PlistBuddy -c 'Print :CFBundleIdentifier' "$d/Contents/Info.plist" 2>/dev/null || true)"
  while [ -n "$id" ]; do
    if suite_app "${id##*.}"; then return 0; fi
    case "$id" in *.*) id="${id%.*}" ;; *) id="" ;; esac
  done
  name="${d##*/}"
  suite_app "${name%.app}" || true
}

# The places where installed apps are looked for.
# The chosen folder (CRAFT_INSTALL_DIR, if it exists) comes first, so an app found there wins.
app_dirs() {
  local d custom="${CRAFT_INSTALL_DIR:-}" std="${CRAFT_APPLICATIONS_DIR:-/Applications}"
  custom="${custom%/}"
  if [ -n "$custom" ] && [ -d "$custom" ]; then printf '%s\n' "$custom"; fi
  for d in "$std" "$HOME/Applications"; do
    if [ "$d" != "$custom" ]; then printf '%s\n' "$d"; fi
  done
}

# Path of the installed bundle of an app (the first one found), or nothing.
find_installed() { # find_installed <app>
  local dir d
  while IFS= read -r dir; do
    [ -d "$dir" ] || continue
    for d in "$dir"/*.app; do
      [ -d "$d" ] || continue
      if [ "$(app_of_bundle "$d")" = "$1" ]; then printf '%s' "$d"; return 0; fi
    done
  done <<EOF_DIRS
$(app_dirs)
EOF_DIRS
  return 0
}

# Lists the installed apps of the suite: one "@@INSTALLED_APP <name> <version> <path>" line each.
action_installed() {
  local dir d a ver
  while IFS= read -r dir; do
    [ -d "$dir" ] || continue
    for d in "$dir"/*.app; do
      [ -d "$d" ] || continue
      a="$(app_of_bundle "$d")"
      if [ -n "$a" ]; then
        ver="$(plist_version "$d")"
        emit "INSTALLED_APP $a ${ver:-?} $d"
      fi
    done
  done <<EOF_DIRS
$(app_dirs)
EOF_DIRS
  return 0
}

action_copy() { # action_copy <app>
  local b name destdir dest tmp
  b="$(bundle_of "$1")"
  [ -n "$b" ] || die "There is no finished app for $1. Build it first."
  name="$(basename "$b")"
  case "$name" in *.app) ;; *) die "unexpected app name: $name" ;; esac
  dest="$(find_installed "$1")"
  if [ -n "$dest" ]; then
    destdir="$(dirname "$dest")"   # an app the user renamed is updated under its own name
    name="$(basename "$dest")"
  else
    destdir="${CRAFT_INSTALL_DIR:-}"
    destdir="${destdir%/}"
    if [ -z "$destdir" ] || [ ! -d "$destdir" ]; then
      if [ -n "$destdir" ]; then warn "The folder $destdir does not exist; using the Applications folder."; fi
      destdir="${CRAFT_APPLICATIONS_DIR:-/Applications}"
    fi
    dest="$destdir/$name"
  fi
  if pgrep -f "$dest/Contents/MacOS/" >/dev/null 2>&1; then die "$name is running. Quit it and try again."; fi
  tmp="$dest.new.$$"
  rm -rf "$tmp"
  ditto "$b" "$tmp" || { rm -rf "$tmp"; die "Copying to $destdir failed. Do you have permission to write there?"; }
  if [ -d "$dest" ]; then rm -rf "$dest" || die "Could not remove the old $name."; fi
  mv "$tmp" "$dest" || die "Could not move the new $name into place."
  emit "COPIED $dest"
}

action_clean() { # action_clean <app>
  local kb
  [ -n "$WORK" ] && [ "$WORK" != "/" ] && [ "$WORK" != "$HOME" ] || die "refusing to clean in $WORK"
  kb="$(du -sk "$WORK/$1" 2>/dev/null | awk '{print $1}')"
  rm -rf "${WORK:?}/$1" "${WORK:?}/stubs/$1" "${WORK:?}/last-build-$1.log"
  emit "CLEANED ${kb:-0}"
}

# ---- build ---------------------------------------------------------------------------------------
# Makes the build shorter, with two independent options. By default the build script stops once the
# .app is assembled and signed: no disk image (some apps need a newer Python for it). CRAFT_DMG=1
# builds the disk image. CRAFT_SKIP_CLI=1 leaves out the command-line tool, a second program the same
# script compiles (some apps also copy it into the .app: only its AI assistant connection, MCP, uses
# it there). Every change is made only when the script looks as expected and is still valid shell
# afterwards; otherwise it stays as it is.
TRIM_MARK='exit 0 # craftalina-trim'
trim_package_script() { # trim_package_script <package.sh>
  local f="$1" tmp="$1.craft-trim" marker what
  if [ "${CRAFT_DMG:-0}" != 1 ]; then
    marker='^# ---- DMG ---'; what="the disk image (CRAFT_DMG=1 builds it)"
  elif [ "${CRAFT_SKIP_CLI:-0}" = 1 ]; then
    marker='^# ---- CLI ---'; what="the command-line tool step"
  else
    return 0
  fi
  if ! grep -q "$marker" "$f"; then
    if [ "${CRAFT_DMG:-0}" != 1 ]; then warn "package.sh has no separate disk image step; building everything it builds."
    else warn "package.sh has no separate command-line tool step; it is built too."; fi
    return 0
  fi
  awk -v m="$marker" -v w="$what" -v x="$TRIM_MARK" '$0 ~ m && !done { print "echo \"==> skipping " w "\""; print "echo \"==> done\""; print x; done=1 } { print }' "$f" > "$tmp" && cat "$tmp" > "$f" && rm -f "$tmp"
  if [ "${CRAFT_DMG:-0}" != 1 ]; then say "Skipping the disk image (CRAFT_DMG=1 builds it)"; fi
  if [ "${CRAFT_SKIP_CLI:-0}" != 1 ]; then return 0; fi
  # The command-line tool: out of the cargo build, out of the list of programs to join, and out of the
  # lines that copy, strip, sign or test it. All of it only in the part of the script that still runs.
  local name='[A-Za-z0-9_-]+-cli'
  if grep -Eq " -p $name" "$f"; then
    sed -E \
      -e "1,/^$TRIM_MARK\$/{" \
      -e "s/ -p $name//" \
      -e "s/ --features $name\\/[A-Za-z0-9_-]+//g" \
      -e "s/,$name\\/[A-Za-z0-9_-]+//g" \
      -e "s/$name\\/[A-Za-z0-9_-]+,//g" \
      -e "/^[[:space:]]*for bin in .*; do/ s/ $name([ ;])/\\1/g" \
      -e "/^[[:space:]]*(cp|sign|sign_code|strip|codesign|test)[[:space:]].*$name/d" \
      -e "/^[[:space:]]*\"[^\"]*\\/$name\" --version/d" \
      -e "}" "$f" > "$tmp"
    # Accept it only when the result is valid shell and the running part no longer mentions the tool
    # (comments and the name of the zip file do not count).
    if bash -n "$tmp" 2>/dev/null \
       && ! awk -v x="$TRIM_MARK" '$0 == x { exit } { print }' "$tmp" | grep -Ev '^[[:space:]]*#|CLI_ZIP=' | grep -Eq "$name"; then
      cat "$tmp" > "$f"
      say "Leaving out the command-line tool"
    else
      warn "The command-line tool cannot be left out of this app's build; it is built too."
    fi
    rm -f "$tmp"
  else
    warn "The command-line tool cannot be left out of this app's build; it is built too."
  fi
}

# Reads the output of git and cargo line by line. Their progress lines (they end with a carriage
# return, not a line break) are dropped from the output and turned into markers for Craftalina, on
# stderr and only when the value changes:
#   "@@PROGRESS n total"  compiling: finished parts and all parts
#   "@@FETCH percent"     downloading (git clone, cargo fetching git repositories)
# Everything else passes through unchanged and at once (no buffering, so the window follows the build
# live).
progress_filter() {
  perl -e '
    $| = 1;
    my ($last, $lastf) = ("", "");
    my $fetch = sub { my $v = int(shift); if ($v ne $lastf) { $lastf = $v; print STDERR "\@\@FETCH $v\n"; } };
    while (defined(my $line = <STDIN>)) {
      chomp $line;
      my @parts = split /\r/, $line, -1;
      for my $part (@parts) {
        (my $plain = $part) =~ s/\e\[[0-9;]*[A-Za-z]//g;
        if ($plain =~ m{^ *Building \[[^\]]*\] *(\d+)/(\d+)}) {
          if ($1 ne $last) { $last = $1; print STDERR "\@\@PROGRESS $1 $2\n"; }
        } elsif ($plain =~ m{^ *(?:Fetch|Checkout) \[[^\]]*\] +([0-9.]+)%}) {
          $fetch->($1);
        } elsif ($plain =~ m{^(?:remote: )?(Receiving objects|Resolving deltas|Updating files): +(\d+)%}) {
          my ($k, $p) = ($1, $2);
          $fetch->($k eq "Receiving objects" ? $p * 0.7 : $k eq "Resolving deltas" ? 70 + $p * 0.2 : 90 + $p * 0.1);
        } elsif ($plain =~ m{^(?:remote: )?[A-Za-z ]+: +\d+%} || $plain =~ m{^ *Fetch \d+ complete; \d+ pending} || $plain =~ m{^ *Downloading \d+ crates?\b}) {
          next;
        } elsif (@parts == 1 || $plain =~ /\S/) {
          print "$part\n";
        }
      }
    }
  '
}

# Runs a program with bash; with CRAFT_PRIORITY=background at a lower priority (everything it starts
# inherits it: cargo, the compilers, the linker). Only the build uses it, not the downloads before.
run_build() {
  if [ "${CRAFT_PRIORITY:-}" = background ]; then
    if [ -x /usr/sbin/taskpolicy ]; then nice -n 15 /usr/sbin/taskpolicy -b bash "$@"; else nice -n 15 bash "$@"; fi
  else bash "$@"; fi
}

# "24 min 10 s" for the time a build took.
fmt_secs() { # fmt_secs <seconds>
  local t="$1"
  if [ "$t" -ge 3600 ]; then printf '%d h %02d min %02d s' $((t / 3600)) $((t % 3600 / 60)) $((t % 60))
  elif [ "$t" -ge 60 ]; then printf '%d min %02d s' $((t / 60)) $((t % 60))
  else printf '%d s' "$t"; fi
}

# ---- ScriptCraft's packaging ------------------------------------------------------------------
# ScriptCraft has no packaging script; its release workflow builds the program with cargo and puts
# it into an app bundle by hand. This writes the same steps for Catalina (Intel only, minimum macOS
# 10.15) into a small script, which is then run like the packaging scripts of the other apps.
write_scriptcraft_package_script() {
  BUILD_SCRIPT="$WORK/tools/scriptcraft-package.sh"
  mkdir -p "$WORK/tools"
  cat > "$BUILD_SCRIPT" <<'EOF_SCPKG'
set -euo pipefail
export MACOSX_DEPLOYMENT_TARGET=10.15
echo "==> building ScriptCraft (x86_64)"
cargo build --release --target x86_64-apple-darwin -p scriptcraft -p scriptcraft-cli
VERSION=$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)
OUT=target/macos-package
APP="$OUT/ScriptCraft.app"
echo "==> assembling $APP"
rm -rf "$APP"
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources"
cp target/x86_64-apple-darwin/release/scriptcraft "$APP/Contents/MacOS/scriptcraft"
chmod +x "$APP/Contents/MacOS/scriptcraft"
cp target/x86_64-apple-darwin/release/scriptcraft-cli "$OUT/scriptcraft-cli"
chmod +x "$OUT/scriptcraft-cli"
cat > "$APP/Contents/Info.plist" <<PLIST_EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
  <key>CFBundleName</key>
  <string>ScriptCraft</string>
  <key>CFBundleDisplayName</key>
  <string>ScriptCraft</string>
  <key>CFBundleIdentifier</key>
  <string>com.scriptcraft.app</string>
  <key>CFBundleVersion</key>
  <string>${VERSION}</string>
  <key>CFBundleShortVersionString</key>
  <string>${VERSION}</string>
  <key>CFBundlePackageType</key>
  <string>APPL</string>
  <key>CFBundleExecutable</key>
  <string>scriptcraft</string>
  <key>LSMinimumSystemVersion</key>
  <string>10.15</string>
  <key>NSHighResolutionCapable</key>
  <true/>
</dict>
</plist>
PLIST_EOF
echo "==> signing (ad hoc)"
codesign --force --deep --sign - "$APP"
codesign --force --sign - "$OUT/scriptcraft-cli"
echo "==> done: $APP"
EOF_SCPKG
}

# GlyphCraft has no packaging/macos script, only crear-app.command (Spanish comments) that builds the
# app in dist/ for macOS 11. This script does the same steps for Catalina and puts the app where the
# others are found (target/macos-package).
write_glyphcraft_package_script() {
  BUILD_SCRIPT="$WORK/tools/glyphcraft-package.sh"
  mkdir -p "$WORK/tools"
  cat > "$BUILD_SCRIPT" <<'EOF_GCPKG'
set -euo pipefail
export MACOSX_DEPLOYMENT_TARGET=10.15
echo "==> building GlyphCraft (x86_64)"
cargo build --release --target x86_64-apple-darwin
VERSION=$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)
OUT=target/macos-package
APP="$OUT/GlyphCraft.app"
echo "==> assembling $APP"
rm -rf "$APP" target/GlyphCraft.iconset
ICONS=target/GlyphCraft.iconset
mkdir -p "$ICONS" "$APP/Contents/MacOS" "$APP/Contents/Resources"
for t in 16 32 128 256 512; do
  sips -z "$t" "$t" assets/icon.png --out "$ICONS/icon_${t}x${t}.png" >/dev/null
  d=$((t * 2))
  sips -z "$d" "$d" assets/icon.png --out "$ICONS/icon_${t}x${t}@2x.png" >/dev/null
done
iconutil -c icns "$ICONS" -o "$APP/Contents/Resources/GlyphCraft.icns"
cp target/x86_64-apple-darwin/release/glyphcraft "$APP/Contents/MacOS/GlyphCraft"
chmod +x "$APP/Contents/MacOS/GlyphCraft"
cat > "$APP/Contents/Info.plist" <<PLIST_EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>GlyphCraft</string>
    <key>CFBundleDisplayName</key><string>GlyphCraft</string>
    <key>CFBundleIdentifier</key><string>app.glyphcraft.editor</string>
    <key>CFBundleExecutable</key><string>GlyphCraft</string>
    <key>CFBundleIconFile</key><string>GlyphCraft</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>${VERSION}</string>
    <key>CFBundleVersion</key><string>${VERSION}</string>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>CFBundleLocalizations</key><array><string>en</string><string>es</string></array>
    <key>LSApplicationCategoryType</key><string>public.app-category.graphics-design</string>
    <key>LSMinimumSystemVersion</key><string>10.15</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSDesktopFolderUsageDescription</key><string>To export your fonts to the Desktop and open projects saved there.</string>
    <key>NSDocumentsFolderUsageDescription</key><string>To open and save your projects.</string>
    <key>NSDownloadsFolderUsageDescription</key><string>To open downloaded fonts and projects.</string>
</dict>
</plist>
PLIST_EOF
# the permission texts in each language come from the app itself
for l in es en; do
  mkdir -p "$APP/Contents/Resources/$l.lproj"
  "$APP/Contents/MacOS/GlyphCraft" --infoplist-strings "$l" > "$APP/Contents/Resources/$l.lproj/InfoPlist.strings" || echo "warning: no permission texts for $l"
done
echo "==> signing (ad hoc)"
xattr -cr "$APP"
codesign --force --deep --sign - "$APP"
echo "==> done: $APP"
EOF_GCPKG
}

# LoreCraft (D-Core Labs) has no macOS packaging at all (its releases are for Windows and Linux). The
# app is a plain cargo workspace; the program is the binary "lorecraft" of the crate lorecraft-ui.
# This script builds only that (not lorecraft-cli and lorecraft-mcp) and assembles the app bundle.
write_lorecraft_package_script() {
  BUILD_SCRIPT="$WORK/tools/lorecraft-package.sh"
  mkdir -p "$WORK/tools"
  cat > "$BUILD_SCRIPT" <<'EOF_LCPKG'
set -euo pipefail
export MACOSX_DEPLOYMENT_TARGET=10.15
echo "==> building LoreCraft (x86_64)"
cargo build --release --locked --target x86_64-apple-darwin -p lorecraft-ui
VERSION=$(awk -F'"' '/^version = /{print $2; exit}' crates/lorecraft-ui/Cargo.toml)
OUT=target/macos-package
APP="$OUT/LoreCraft.app"
echo "==> assembling $APP"
rm -rf "$APP" target/LoreCraft.iconset
ICONS=target/LoreCraft.iconset
mkdir -p "$ICONS" "$APP/Contents/MacOS" "$APP/Contents/Resources"
for t in 16 32 128 256 512; do
  sips -z "$t" "$t" assets/icons/mascot.png --out "$ICONS/icon_${t}x${t}.png" >/dev/null
  d=$((t * 2))
  sips -z "$d" "$d" assets/icons/mascot.png --out "$ICONS/icon_${t}x${t}@2x.png" >/dev/null
done
iconutil -c icns "$ICONS" -o "$APP/Contents/Resources/LoreCraft.icns"
cp target/x86_64-apple-darwin/release/lorecraft "$APP/Contents/MacOS/LoreCraft"
chmod +x "$APP/Contents/MacOS/LoreCraft"
cat > "$APP/Contents/Info.plist" <<PLIST_EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>LoreCraft</string>
    <key>CFBundleDisplayName</key><string>LoreCraft</string>
    <key>CFBundleIdentifier</key><string>app.lorecraft.editor</string>
    <key>CFBundleExecutable</key><string>LoreCraft</string>
    <key>CFBundleIconFile</key><string>LoreCraft</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>${VERSION}</string>
    <key>CFBundleVersion</key><string>${VERSION}</string>
    <key>CFBundleDevelopmentRegion</key><string>en</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.productivity</string>
    <key>LSMinimumSystemVersion</key><string>10.15</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>CFBundleDocumentTypes</key>
    <array>
        <dict>
            <key>CFBundleTypeName</key><string>LoreCraft Project</string>
            <key>CFBundleTypeRole</key><string>Editor</string>
            <key>CFBundleTypeExtensions</key><array><string>lorecraft</string></array>
        </dict>
    </array>
    <key>NSDesktopFolderUsageDescription</key><string>To open and save your projects.</string>
    <key>NSDocumentsFolderUsageDescription</key><string>To open and save your projects.</string>
    <key>NSDownloadsFolderUsageDescription</key><string>To open projects and materials you downloaded.</string>
</dict>
</plist>
PLIST_EOF
echo "==> signing (ad hoc)"
xattr -cr "$APP"
codesign --force --deep --sign - "$APP"
echo "==> done: $APP"
EOF_LCPKG
}

# FireCraft (aliasfoxkde) has two editor programs in its repository; the one upstream releases is the
# stand-alone tree in app/. Upstream's macOS recipe builds the other one and sets no icon, so this
# builds app/ for Intel and assembles the .app itself.
write_firecraft_package_script() {
  BUILD_SCRIPT="$WORK/tools/firecraft-package.sh"
  mkdir -p "$WORK/tools"
  cat > "$BUILD_SCRIPT" <<'EOF_FRPKG'
set -euo pipefail
export MACOSX_DEPLOYMENT_TARGET=10.15
export CARGO_TARGET_DIR="$PWD/target"
# FireCraft pins its Rust version (rust-toolchain.toml); make sure that version is installed.
if [ -f rust-toolchain.toml ]; then
  echo "==> installing the Rust version that FireCraft pins (rust-toolchain.toml)"
  rustup toolchain install || rustc --version # without a connection: it may be installed already
  rustup target add x86_64-apple-darwin
fi
# FireCraft is written for the Ctrl key. Use the Command key and name it in menus and hints. (install.sh
# resets the source tree before every build, so this always starts from the original files.)
echo "==> switching the shortcuts from Ctrl to Command"
find app/src -name '*.rs' -exec perl -pi -e 's/\bmodifiers\.ctrl\b/modifiers.command/g; s/\bModifiers::CTRL\b/Modifiers::COMMAND/g; s/\bCtrl([+-])/Cmd$1/g' {} +
grep -q 'modifiers\.command' app/src/layout/shortcuts.rs || echo "warning: the shortcuts stay on Ctrl; upstream changed the code"
echo "==> building FireCraft (x86_64)"
cargo build --release --locked --manifest-path app/Cargo.toml --target x86_64-apple-darwin --bins
VERSION=$(awk -F'"' '/^version = /{print $2; exit}' app/Cargo.toml)
OUT=target/macos-package
APP="$OUT/FireCraft.app"
echo "==> assembling $APP"
rm -rf "$APP" target/FireCraft.iconset
ICONS=target/FireCraft.iconset
mkdir -p "$ICONS" "$APP/Contents/MacOS" "$APP/Contents/Resources/licenses"
for t in 16 32 128 256 512; do
  sips -z "$t" "$t" app/assets/logo.png --out "$ICONS/icon_${t}x${t}.png" >/dev/null
  d=$((t * 2))
  sips -z "$d" "$d" app/assets/logo.png --out "$ICONS/icon_${t}x${t}@2x.png" >/dev/null
done
iconutil -c icns "$ICONS" -o "$APP/Contents/Resources/FireCraft.icns"
cp target/x86_64-apple-darwin/release/firecraft "$APP/Contents/MacOS/firecraft"
cp target/x86_64-apple-darwin/release/firecraft-cli "$APP/Contents/MacOS/firecraft-cli"
chmod +x "$APP/Contents/MacOS/"*
# NOTICE has to travel with the app (Apache-2.0).
cp LICENSE NOTICE "$APP/Contents/Resources/licenses/"
cat > "$APP/Contents/Info.plist" <<PLIST_EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>FireCraft</string>
    <key>CFBundleDisplayName</key><string>FireCraft</string>
    <key>CFBundleIdentifier</key><string>dev.firecraft.firecraft</string>
    <key>CFBundleExecutable</key><string>firecraft</string>
    <key>CFBundleIconFile</key><string>FireCraft</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>${VERSION}</string>
    <key>CFBundleVersion</key><string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key><string>10.15</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.graphics-design</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSDesktopFolderUsageDescription</key><string>FireCraft opens and saves your files in the folders you choose.</string>
    <key>NSDocumentsFolderUsageDescription</key><string>FireCraft opens and saves your files in the folders you choose.</string>
    <key>NSDownloadsFolderUsageDescription</key><string>FireCraft opens and saves your files in the folders you choose.</string>
    <key>NSRemovableVolumesUsageDescription</key><string>FireCraft opens and saves your files on the drives you choose.</string>
</dict>
</plist>
PLIST_EOF
echo "==> signing (ad hoc)"
xattr -cr "$APP"
codesign --force --sign - "$APP/Contents/MacOS/firecraft-cli"
codesign --force --sign - "$APP"
echo "==> done: $APP"
EOF_FRPKG
}

# BridgeCraft (jasonsutter87) has a packaging script of its own, but it needs rsvg-convert (Homebrew)
# for the icon and writes macOS 11 into the Info.plist. This one builds the same two programs (the app
# and bridgecraft-mcp, which an AI assistant connects to) and takes the icon from the finished PNG.
write_bridgecraft_package_script() {
  BUILD_SCRIPT="$WORK/tools/bridgecraft-package.sh"
  mkdir -p "$WORK/tools"
  cat > "$BUILD_SCRIPT" <<'EOF_BCPKG'
set -euo pipefail
export MACOSX_DEPLOYMENT_TARGET=10.15
echo "==> building BridgeCraft (x86_64)"
cargo build --release --locked --target x86_64-apple-darwin -p bridgecraft -p bridgecraft-mcp
VERSION=$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)
OUT=target/macos-package
APP="$OUT/BridgeCraft.app"
echo "==> assembling $APP"
rm -rf "$APP" target/BridgeCraft.iconset
ICONS=target/BridgeCraft.iconset
mkdir -p "$ICONS" "$APP/Contents/MacOS" "$APP/Contents/Resources"
for t in 16 32 128 256 512; do
  sips -z "$t" "$t" brand/logo/png/mark-1024.png --out "$ICONS/icon_${t}x${t}.png" >/dev/null
  d=$((t * 2))
  sips -z "$d" "$d" brand/logo/png/mark-1024.png --out "$ICONS/icon_${t}x${t}@2x.png" >/dev/null
done
iconutil -c icns "$ICONS" -o "$APP/Contents/Resources/BridgeCraft.icns"
cp target/x86_64-apple-darwin/release/bridgecraft "$APP/Contents/MacOS/BridgeCraft"
cp target/x86_64-apple-darwin/release/bridgecraft-mcp "$APP/Contents/MacOS/bridgecraft-mcp"
chmod +x "$APP/Contents/MacOS/"*
cp app/assets/OFL.txt LICENSE "$APP/Contents/Resources/"
cat > "$APP/Contents/Info.plist" <<PLIST_EOF
<?xml version="1.0" encoding="UTF-8"?>
<!DOCTYPE plist PUBLIC "-//Apple//DTD PLIST 1.0//EN" "http://www.apple.com/DTDs/PropertyList-1.0.dtd">
<plist version="1.0">
<dict>
    <key>CFBundleName</key><string>BridgeCraft</string>
    <key>CFBundleIdentifier</key><string>io.github.jasonsutter87.bridgecraft</string>
    <key>CFBundleExecutable</key><string>BridgeCraft</string>
    <key>CFBundleIconFile</key><string>BridgeCraft</string>
    <key>CFBundlePackageType</key><string>APPL</string>
    <key>CFBundleShortVersionString</key><string>${VERSION}</string>
    <key>CFBundleVersion</key><string>${VERSION}</string>
    <key>LSMinimumSystemVersion</key><string>10.15</string>
    <key>LSApplicationCategoryType</key><string>public.app-category.photography</string>
    <key>NSHighResolutionCapable</key><true/>
    <key>NSDesktopFolderUsageDescription</key><string>BridgeCraft shows the files in the folders you open.</string>
    <key>NSDocumentsFolderUsageDescription</key><string>BridgeCraft shows the files in the folders you open.</string>
    <key>NSDownloadsFolderUsageDescription</key><string>BridgeCraft shows the files in the folders you open.</string>
    <key>NSRemovableVolumesUsageDescription</key><string>BridgeCraft shows the files on the drives you open.</string>
</dict>
</plist>
PLIST_EOF
echo "==> signing (ad hoc)"
xattr -cr "$APP"
codesign --force --sign - "$APP/Contents/MacOS/bridgecraft-mcp"
codesign --force --sign - "$APP"
echo "==> done: $APP"
EOF_BCPKG
}

# ---- AlbumCraft's build tools and packaging -----------------------------------------------------
# AlbumCraft plays videos through FFmpeg libraries that its own script (packaging/ffmpeg/build.sh)
# builds: for Apple silicon and macOS 13.4, with Homebrew tools (Homebrew does not run on Catalina).
# Here the tools meson, ninja and pkgconf come from pip into the build folder (nothing is installed
# on the system), and the script is adapted by the packaging script below. The AI features (ONNX
# Runtime, prebuilt only for macOS 13.4 and newer) are left out.
ensure_albumcraft_tools() {
  local venv="$WORK/tools/venv"
  command -v python3 >/dev/null 2>&1 || die "python3 is needed (it comes with the Xcode command-line tools)."
  if [ ! -x "$venv/bin/meson" ] || [ ! -x "$venv/bin/ninja" ] || [ ! -x "$venv/bin/pkgconf" ]; then
    say "Installing the build tools meson, ninja and pkgconf (pip, into $venv)"
    mkdir -p "$WORK/tools"
    python3 -m venv "$venv" || die "python3 -m venv failed."
    "$venv/bin/python" -m pip install --quiet "meson==1.4.2" ninja "pkgconf==2.2.0.post0" || die "Installing the build tools with pip failed (see above)."
  fi
  if [ ! -x "$venv/bin/pkg-config" ]; then
    printf '#!/bin/sh\nexec "%s/bin/pkgconf" "$@"\n' "$venv" > "$venv/bin/pkg-config"
    chmod +x "$venv/bin/pkg-config"
  fi
  PATH="$venv/bin:$PATH"
  export PATH
  pkg-config --version >/dev/null 2>&1 || die "pkgconf does not run on this Mac."
}

write_albumcraft_package_script() {
  BUILD_SCRIPT="$WORK/tools/albumcraft-package.sh"
  mkdir -p "$WORK/tools"
  cat > "$BUILD_SCRIPT" <<'EOF_ACPKG'
set -euo pipefail
export MACOSX_DEPLOYMENT_TARGET=10.15
FF=.tools/ffmpeg/macos-x86_64
F=packaging/ffmpeg/build.sh
[ -f "$F" ] || { echo "error: $F not found" >&2; exit 1; }

# 1. The FFmpeg libraries (kept between builds as long as build.sh stays the same)
STAMP="$(shasum -a 256 "$F" | cut -d' ' -f1)-bal1"
if [ -f "$FF/lib/libavformat.dylib" ] && [ "$(cat "$FF/stamp" 2>/dev/null)" = "$STAMP" ]; then
  echo "==> FFmpeg libraries: already built"
else
  echo "==> adapting $F for Catalina (minimum macOS 10.15, without nasm)"
  check() { grep -q -- "$1" "$F" || { echo "error: build.sh has changed upstream: '$1' not found. Please open an issue." >&2; exit 1; }; }
  check '^MACOS_MIN=13.4'
  check 'tools+=(nasm)'
  check 'Denable_docs=false'
  check '--disable-everything'
  check HAVE_X86ASM
  check "RPATH_FLAGS='-Wl,-rpath,@loader_path'"
  perl -pi -e 's/^MACOS_MIN=13\.4/MACOS_MIN=10.15/' "$F"
  # bind every system function when a library is loaded, not at its first call (lazy binding crashes on Catalina, see patches/albumcraft.cargo-config.toml)
  perl -pi -e "s/RPATH_FLAGS='-Wl,-rpath,\\@loader_path'/RPATH_FLAGS='-Wl,-rpath,\\@loader_path -Wl,-bind_at_load'/" "$F"
  export LDFLAGS="-Wl,-bind_at_load"
  perl -ni -e 'print unless /tools\+=\(nasm\)/ || /HAVE_X86ASM/' "$F"
  perl -pi -e 's/-Denable_docs=false/-Denable_docs=false -Denable_asm=false/; s/--disable-everything \\/--disable-everything --disable-x86asm \\/' "$F"
  grep -q 'MACOS_MIN=10.15' "$F" && grep -q -- '-Wl,-bind_at_load' "$F" && grep -q -- '--disable-x86asm' "$F" && grep -q 'enable_asm=false' "$F" || { echo "error: the changes to build.sh did not work" >&2; exit 1; }
  echo "==> building the FFmpeg libraries (5 to 15 minutes)"
  bash "$F" --jobs "$(sysctl -n hw.ncpu 2>/dev/null || echo 4)"
  printf '%s' "$STAMP" > "$FF/stamp"
fi

# 2. The program, without the AI features (features: videos, HEIC, AVIF)
echo "==> building AlbumCraft (x86_64)"
export PKG_CONFIG_PATH_x86_64_apple_darwin="$PWD/$FF/lib/pkgconfig"
cargo build --release --locked --target x86_64-apple-darwin -p albumcraft --no-default-features --features video,heif,avif

# 3. The app bundle (the steps of the project's release workflow, without the disk image)
VERSION=$(awk -F'"' '/^version = /{print $2; exit}' Cargo.toml)
OUT=target/macos-package
APP="$OUT/AlbumCraft.app"
echo "==> assembling $APP"
rm -r -f "$APP" albumcraft.iconset
mkdir -p "$APP/Contents/MacOS" "$APP/Contents/Resources" "$APP/Contents/Frameworks"
cp target/x86_64-apple-darwin/release/albumcraft "$APP/Contents/MacOS/"
sed "s/@VERSION@/${VERSION}/g" packaging/macos/Info.plist > "$APP/Contents/Info.plist"
perl -0pi -e 's|(LSMinimumSystemVersion</key><string>)13\.4|${1}10.15|' "$APP/Contents/Info.plist"
grep -q '<key>LSMinimumSystemVersion</key><string>10.15</string>' "$APP/Contents/Info.plist" || { echo "error: LSMinimumSystemVersion is not 10.15 after the change; upstream may have changed Info.plist" >&2; exit 1; }
mkdir albumcraft.iconset
for s in 16 32 128 256 512; do
  sips -z $s $s assets/app-icon/albumcraft-1024.png --out "albumcraft.iconset/icon_${s}x${s}.png" > /dev/null
  d=$((s * 2))
  sips -z $d $d assets/app-icon/albumcraft-1024.png --out "albumcraft.iconset/icon_${s}x${s}@2x.png" > /dev/null
done
iconutil -c icns albumcraft.iconset -o "$APP/Contents/Resources/albumcraft.icns"
rm -r -f albumcraft.iconset
cp README.md LICENSE-MIT LICENSE-APACHE NOTICE "$APP/Contents/Resources/"
bin="$APP/Contents/MacOS/albumcraft"
for f in "$FF"/lib/*.dylib; do
  [ -L "$f" ] && continue
  name=$(otool -D "$f" | tail -1)
  cp "$f" "$APP/Contents/Frameworks/${name#@rpath/}"
done
cp "$FF"/share/licenses/* "$APP/Contents/Resources/"
for lib in $(otool -L "$bin" | awk '$1 ~ /^@rpath\// {print $1}'); do
  [ -f "$APP/Contents/Frameworks/${lib#@rpath/}" ] || { echo "error: the program needs $lib, which is not in the app" >&2; exit 1; }
done
# leave out the build folder's rpath (only for cargo run / cargo test)
for p in $(otool -l "$bin" | awk '$1 == "cmd" && $2 == "LC_RPATH" {getline; getline; print $2}'); do
  case "$p" in @*) ;; *) install_name_tool -delete_rpath "$p" "$bin" ;; esac
done
echo "==> binding of system functions (information only)"
for f in "$bin" "$APP"/Contents/Frameworks/*.dylib; do
  if otool -l "$f" | grep -q "sectname __la_symbol_ptr"; then echo "lazy:  $(basename "$f")"; else echo "eager: $(basename "$f")"; fi
done
echo "==> signing (ad hoc)"
codesign --force --deep --sign - "$APP"
"$bin" --version
echo "==> done: $APP"
EOF_ACPKG
}

do_build() {
  local started=$SECONDS
  if [ "$(uname -m)" != "x86_64" ]; then
    warn "This Mac is not an Intel Mac. The apps already run on Apple silicon with macOS 11 or newer."
    if [ "$MACHINE" != 1 ]; then ask "Build an Intel version anyway?" || exit 0; fi
  fi

  self_update "$@"

  if [ -n "$ARG_APP" ]; then
    APP="$(printf '%s' "$ARG_APP" | tr 'A-Z' 'a-z')"
    valid_app "$APP" || die "unknown app: $ARG_APP (valid: ${APPS[*]})"
  elif [ "$MACHINE" = 1 ]; then
    die "No app given."
  else
    choose_app
    APP="$CHOSEN"
  fi
  say "App: $APP"

  ensure_dev_tools
  ensure_rust

  mkdir -p "$WORK"
  avail_kb="$(df -k "$WORK" | awk 'NR==2 {print $4}')"
  case "$avail_kb" in '' | *[!0-9]*) ;; *) if [ "$avail_kb" -lt 10485760 ]; then warn "less than 10 GB free in $WORK; a build needs several GB"; fi ;; esac

  sync_repo craft-i18n
  git -C "$WORK/craft-i18n" pull --ff-only || warn "could not update craft-i18n; using the version already there"

  sync_repo "$APP"
  APPDIR="$WORK/$APP"
  cd "$APPDIR"
  # Without a connection an earlier download of the source code is built again.
  git fetch --tags --force origin || say "Could not fetch the newest source code: building what is already there"
  # The build folder belongs to this script: discard changes from an earlier run (build output in
  # target/ is kept so later builds stay fast).
  git reset --hard -q
  git clean -fdq -e /target

  REF="$(pick_ref)"
  [ -n "$REF" ] || die "$APP has no release tag (v*) yet. Name a branch or tag yourself, for example: CRAFT_REF=main bash install.sh $APP"
  if git rev-parse -q --verify "refs/tags/$REF" >/dev/null; then
    git checkout -q --detach "refs/tags/$REF" || die "checkout of $REF failed"
  elif git rev-parse -q --verify "refs/remotes/origin/$REF" >/dev/null; then
    git checkout -q --detach "refs/remotes/origin/$REF" || die "checkout of $REF failed"
  else
    die "ref not found: $REF"
  fi
  say "Building $APP at $REF ($(git log -1 --format=%h))"
  # For Craftalina's headline: the version of a release tag, else the name of the branch.
  if [ "$MACHINE" = 1 ]; then emit "VERSION ${REF#v}"; fi
  case "$PREVIEW" in
    *" $APP "*)
      if ! git tag --list 'v[0-9]*' | grep -v -- '-' | grep -q .; then
        warn "$APP has no release yet; this is the current state of the $REF branch and can be unfinished."
      fi
      ;;
  esac

  # ScriptCraft and AlbumCraft (from other makers) have no packaging script: it is built with cargo and the app
  # bundle is assembled by a small script that this script writes (write_scriptcraft_package_script).
  # NoteCraft (from another maker) keeps its packaging in packaging/OSX; the others in packaging/macos.
  PKGDIR=packaging/macos
  if [ "$APP" = notecraft ]; then PKGDIR=packaging/OSX; fi
  if [ "$APP" = scriptcraft ] || [ "$APP" = albumcraft ] || [ "$APP" = glyphcraft ] || [ "$APP" = lorecraft ] || [ "$APP" = bridgecraft ] || [ "$APP" = firecraft ]; then PKGDIR=""; fi
  if [ "${CRAFT_PRIORITY:-}" = background ]; then say "Build priority: Background"; else say "Build priority: Standard"; fi
  BUILD_SCRIPT=""
  if [ -n "$PKGDIR" ]; then
    [ -f "$PKGDIR/package.sh" ] || die "$PKGDIR/package.sh not found in $APP; this app is built differently and needs its own handling."
    # Where the Info.plist template lives depends on the app.
    PLIST=""
    for p in "$PKGDIR/Info.plist.in" assets/platforms/macos/Info.plist.in; do
      if [ -z "$PLIST" ] && [ -f "$p" ]; then PLIST="$p"; fi
    done
    [ -n "$PLIST" ] || die "No Info.plist.in found in $APP; this app is built differently and needs its own handling."

    say "Lowering the minimum macOS version to 10.15"
    perl -pi -e 's/MACOSX_DEPLOYMENT_TARGET=11\.0/MACOSX_DEPLOYMENT_TARGET=10.15/' "$PKGDIR/package.sh"
    perl -0pi -e 's|(LSMinimumSystemVersion</key>\s*<string>)11\.0|${1}10.15|' "$PLIST"
    # NoteCraft also builds a small setup app with its own template.
    if [ -f "$PKGDIR/Setup-Info.plist.in" ]; then
      perl -0pi -e 's|(LSMinimumSystemVersion</key>\s*<string>)11\.0|${1}10.15|' "$PKGDIR/Setup-Info.plist.in"
    fi
    grep -q 'MACOSX_DEPLOYMENT_TARGET=10.15' "$PKGDIR/package.sh" || die "MACOSX_DEPLOYMENT_TARGET is not 10.15 in package.sh after the change. Upstream may have changed that line; look at it with: grep -n MACOSX_DEPLOYMENT_TARGET $APPDIR/$PKGDIR/package.sh"
    grep -A1 'LSMinimumSystemVersion' "$PLIST" | grep -q '<string>10.15</string>' || die "LSMinimumSystemVersion is not 10.15 in Info.plist.in after the change. Upstream may have changed that line."
    BUILD_SCRIPT="./$PKGDIR/package.sh"
  else
    say "Lowering the minimum macOS version to 10.15"
    case "$APP" in
      albumcraft) write_albumcraft_package_script ;;
      glyphcraft) write_glyphcraft_package_script ;;
      lorecraft) write_lorecraft_package_script ;;
      bridgecraft) write_bridgecraft_package_script ;;
      firecraft) write_firecraft_package_script ;;
      *) write_scriptcraft_package_script ;;
    esac
  fi

  PATCH="$SCRIPT_DIR/patches/$APP.patch"
  if [ -f "$PATCH" ]; then
    say "Applying patches/$APP.patch"
    git apply "$PATCH" || die "patches/$APP.patch does not apply to $REF. The app changed the code the patch touches; the patch needs an update. Please open an issue."
  else
    echo "No source patch for $APP; building with the version change only."
  fi

  CFG="$SCRIPT_DIR/patches/$APP.cargo-config.toml"
  if [ -f "$CFG" ]; then
    say "Adding linker settings from patches/$APP.cargo-config.toml"
    STUBS="$WORK/stubs/$APP"
    mkdir -p "$STUBS"
    # Optional helpers some apps need (see the comments in the cargo-config file):
    # a small C file with replacements for system functions Catalina does not have ...
    SHIMC="$SCRIPT_DIR/patches/$APP.shim.c"
    if [ -f "$SHIMC" ]; then
      clang -c -arch x86_64 -mmacosx-version-min=10.15 -o "$STUBS/shim.o" "$SHIMC" || die "Compiling patches/$APP.shim.c failed."
    fi
    # ... and empty placeholders for frameworks that only the link step wants to see.
    FWLIST="$SCRIPT_DIR/patches/$APP.stub-frameworks"
    if [ -f "$FWLIST" ]; then
      while IFS= read -r fw || [ -n "$fw" ]; do
        case "$fw" in ""|*[!A-Za-z0-9]*) continue ;; esac
        mkdir -p "$STUBS/$fw.framework"
        printf 'void %s_stub(void) {}\n' "$fw" > "$STUBS/$fw.c"
        clang -dynamiclib -arch x86_64 -mmacosx-version-min=10.15 \
          -install_name "/System/Library/Frameworks/$fw.framework/Versions/A/$fw" \
          -o "$STUBS/$fw.framework/$fw" "$STUBS/$fw.c" || die "Creating the placeholder for the framework $fw failed."
      done < "$FWLIST"
    fi
    sed -e "s|@STUBS_DIR@|$STUBS|g" -e "s|@SHIM_OBJ@|$STUBS/shim.o|g" "$CFG" > "$STUBS/cargo-config.toml"
    CFG="$STUBS/cargo-config.toml"
    mkdir -p .cargo
    # A config file that is not part of the app (ignored by git, left by an earlier run of this script) is ours: replace it.
    if [ -f .cargo/config.toml ] && ! git ls-files --error-unmatch .cargo/config.toml >/dev/null 2>&1; then rm -f .cargo/config.toml; fi
    if [ -f .cargo/config.toml ]; then
      # The app has its own cargo config (for example an alias): add ours after it.
      if grep -q 'target.x86_64-apple-darwin' .cargo/config.toml; then
        die "$APP already sets x86_64-apple-darwin options in .cargo/config.toml; merge $CFG into it by hand."
      fi
      { cat .cargo/config.toml; echo; cat "$CFG"; } > .cargo/config.toml.new
      mv .cargo/config.toml.new .cargo/config.toml
    else
      cp "$CFG" .cargo/config.toml
    fi
  fi

  # Some apps draw the background of the disk image with resvg (a small tool, installed with cargo).
  if [ -n "$PKGDIR" ] && grep -q resvg "$PKGDIR/package.sh" && ! command -v resvg >/dev/null 2>&1; then
    RV="$(sed -n 's/^RESVG_VERSION=\([0-9][0-9.]*\).*/\1/p' "$PKGDIR/package.sh" | head -n 1)"
    say "Installing resvg ${RV:-(latest)} (needed for the disk image; takes a few minutes)"
    if [ -n "$RV" ]; then
      cargo install resvg --locked --version "$RV" || die "Installing resvg failed (see above)."
    else
      cargo install resvg --locked || die "Installing resvg failed (see above)."
    fi
  fi

  if [ "$APP" = notecraft ]; then
    # NoteCraft's packaging has no switches for the disk image or the CLI, and it needs two tools
    # that Catalina does not bring along (Homebrew does not run here either).
    ensure_notecraft_tools
    # The app pins its Rust version (rust-toolchain.toml); make sure that version is installed.
    if [ -f rust-toolchain.toml ]; then
      say "Installing the Rust version that NoteCraft pins (rust-toolchain.toml)"
      rustup toolchain install || rustc --version || die "Installing the pinned Rust version failed."
    fi
  elif [ "$APP" = pubcraft ]; then
    # PubCraft pins its Rust version (rust-toolchain.toml); make sure that version is installed.
    if [ -f rust-toolchain.toml ]; then
      say "Installing the Rust version that PubCraft pins (rust-toolchain.toml)"
      rustup toolchain install || rustc --version || die "Installing the pinned Rust version failed."
    fi
    trim_package_script "$PKGDIR/package.sh"
  elif [ -n "$PKGDIR" ]; then
    trim_package_script "$PKGDIR/package.sh"
  fi

  if [ "$APP" = albumcraft ]; then ensure_albumcraft_tools; fi

  # Test switch (see CRAFT_SIMULATE_FAIL at the top): fail on purpose, without building anything.
  SIM="${CRAFT_SIMULATE_FAIL:-}"
  if [ -z "$SIM" ] && [ -f "$WORK/simulate-fail" ]; then SIM="$(head -n 1 "$WORK/simulate-fail" | tr -d ' \r')"; fi
  if [ -n "$SIM" ]; then
    warn "Test mode: this failure is simulated (CRAFT_SIMULATE_FAIL=$SIM or $WORK/simulate-fail)"
    if [ "$SIM" = early ]; then die "Simulated failure before the build log exists."; fi
    LOG="$WORK/last-build-$APP.log"
    say "Building (simulated; nothing is built)"
    if [ "$MACHINE" = 1 ]; then emit "PHASE build"; fi
    : > "$LOG"
    for n in 1 2 3 4 5; do echo "   Compiling simulated-crate-$n v0.$n.0" | tee -a "$LOG"; sleep 1; done
    case "$SIM" in
      undefined) echo 'Undefined symbols for architecture x86_64:' | tee -a "$LOG"; echo '  "_SimulatedNewSystemFunction", referenced from: simulated.o' | tee -a "$LOG" ;;
      framework) echo "ld: framework not found SimulatedKit" | tee -a "$LOG" ;;
      patch)     echo "error: patch does not apply (simulated)" | tee -a "$LOG" ;;
      *)         echo "error: could not compile \`simulated-crate\` (simulated)" | tee -a "$LOG" ;;
    esac
    die_build
  fi

  say "Building (the first build of an app takes a long time; warnings are normal)"
  # "bash" in front: some apps (MailCraft) have the script without the executable flag in git.
  # The output is also kept in a log file to tell a failed disk image from a failed build.
  LOG="$WORK/last-build-$APP.log"
  if [ "$MACHINE" = 1 ]; then emit "PHASE build"; fi
  set +e
  if [ "$MACHINE" = 1 ] && command -v perl >/dev/null 2>&1; then
    # Cargo can print its progress bars ("Building [===>   ] 241/463: name", "Fetch [==>  ] 12%") even
    # into a pipe. The filter turns them into markers for Craftalina and keeps them out of the log.
    CARGO_TERM_PROGRESS_WHEN=always CARGO_TERM_PROGRESS_WIDTH=100 CRAFT_I18N_DIR="$WORK/craft-i18n" \
      run_build "$BUILD_SCRIPT" --arch x86_64 2>&1 | progress_filter | tee "$LOG"
  else
    CRAFT_I18N_DIR="$WORK/craft-i18n" run_build "$BUILD_SCRIPT" --arch x86_64 2>&1 | tee "$LOG"
  fi
  BUILD_RC="${PIPESTATUS[0]}"
  set -e
  if [ "$BUILD_RC" -ne 0 ]; then
    # The disk image (.dmg) is the very last step, after the app is built, assembled and signed. Some
    # apps need a newer Python for it than Catalina has. The app itself is then finished and usable.
    if grep -q '^==> building .*\.dmg' "$LOG" && ls -d "$APPDIR"/target/macos-package/*.app >/dev/null 2>&1; then
      warn "The app is finished, but the last step (creating the disk image .dmg) failed. The disk image is not needed: use the app from the folder that opens next."
    else
      die_build
    fi
  fi

  if [ "$APP" = notecraft ] || [ "$APP" = pubcraft ]; then
    # NoteCraft and PubCraft leave only a disk image (dist/macos). Take the app out of it, into the
    # folder where the other apps are found (target/macos-package).
    if [ "$APP" = notecraft ]; then NC_NAME=NoteCraft; else NC_NAME=Pubcraft; fi
    NC_DMG="$(ls -t "$APPDIR"/dist/macos/"$NC_NAME"-*-macos-x86_64.dmg "$APPDIR"/dist/macos/"$(echo "$NC_NAME" | tr 'A-Z' 'a-z')"-*-macos-x86_64.dmg 2>/dev/null | head -n 1 || true)"
    [ -n "$NC_DMG" ] || die "The $NC_NAME disk image was not found in $APPDIR/dist/macos."
    NC_MNT="$(mktemp -d "${TMPDIR:-/tmp}/craft-dmg.XXXXXX")"
    hdiutil attach -nobrowse -readonly -mountpoint "$NC_MNT" "$NC_DMG" >/dev/null || die "Opening the $NC_NAME disk image failed."
    mkdir -p "$APPDIR/target/macos-package"
    rm -rf "$APPDIR/target/macos-package/$NC_NAME.app"
    if ! ditto "$NC_MNT/$NC_NAME.app" "$APPDIR/target/macos-package/$NC_NAME.app"; then
      hdiutil detach "$NC_MNT" -quiet || true
      die "Copying $NC_NAME.app out of the disk image failed."
    fi
    hdiutil detach "$NC_MNT" -quiet || true
    rmdir "$NC_MNT" 2>/dev/null || true
  fi

  OUT="$(find "$APPDIR/target" -maxdepth 3 -type d -name macos-package 2>/dev/null | head -n 1 || true)"
  # DrawCraft names its folder per architecture (macos-package-x86_64).
  if [ -z "$OUT" ] && [ -d "$APPDIR/target/macos-package-x86_64" ]; then OUT="$APPDIR/target/macos-package-x86_64"; fi
  if [ -z "$OUT" ]; then OUT="$APPDIR"; fi
  DMG="$(find "$APPDIR" -maxdepth 4 -name '*-macos-x86_64.dmg' 2>/dev/null | head -n 1 || true)"
  BUNDLE="$(ls -d "$OUT"/*.app 2>/dev/null | head -n 1 || true)"
  if [ -n "$BUNDLE" ]; then
    MISSING="$(missing_frameworks "$BUNDLE")"
    # The result goes into the log file too, so that it is there when someone sends the log.
    if [ -z "$MISSING" ]; then
      echo "Framework check: ok" | tee -a "$LOG"
    else
      echo "Framework check: missing ${MISSING% }" | tee -a "$LOG"
    fi
    [ -z "$MISSING" ] || die "The finished app needs ${MISSING% }, which this macOS does not have, so it would not start. Please open an issue."
  fi
  say "Done"
  echo "Build time: $(fmt_secs $((SECONDS - started)))"
  echo "App folder: $OUT"
  if [ -n "$DMG" ]; then echo "Disk image: $DMG"; fi
  if [ "$MACHINE" = 1 ]; then
    emit "DONE ${BUNDLE:-$OUT}"
  else
    echo "Because the app is not signed by Apple, open it the first time with right-click > Open."
    echo "Note: the app's own update function breaks the Catalina patch. To update, run this script again (or use Craftalina)."
    open "$OUT" || true
  fi
}

# ---- main --------------------------------------------------------------------------------------
[ "$(uname -s)" = "Darwin" ] || die "This script is for macOS."

ACTION="build"
ARG_APP=""
for arg in "$@"; do
  case "$arg" in
    --machine) MACHINE=1 ;;
    --build) ACTION="build" ;;
    --list-apps) ACTION="list-apps" ;;
    --installed) ACTION="installed" ;;
    --check) ACTION="check" ;;
    --install-tools) ACTION="install-tools" ;;
    --install-rust) ACTION="install-rust" ;;
    --info) ACTION="info" ;;
    --copy) ACTION="copy" ;;
    --clean) ACTION="clean" ;;
    -h | --help) sed -n '2,/^# Written for/p' "$SELF" | sed 's/^# \{0,1\}//' | grep -v '^Written for'; exit 0 ;;
    -*) die "unknown option: $arg" ;;
    *) ARG_APP="$arg" ;;
  esac
done

case "$ACTION" in
  list-apps) action_list_apps ;;
  installed) action_installed ;;
  check) action_check ;;
  install-tools) action_install_tools ;;
  install-rust) MACHINE=1; action_install_rust ;;
  info | copy | clean)
    ARG_APP="$(printf '%s' "$ARG_APP" | tr 'A-Z' 'a-z')"
    valid_app "$ARG_APP" || die "unknown app: $ARG_APP"
    "action_${ACTION//-/_}" "$ARG_APP"
    ;;
  build) do_build "$@" ;;
esac
