# Craft apps for macOS 10.15 Catalina (unofficial)

Unofficial community project that builds the Craft apps from
[storytold](https://github.com/storytold) for **macOS 10.15 Catalina on Intel Macs**. It is not
affiliated with or endorsed by the original authors. The apps are made by the ArtCraft team and
their contributors and are licensed under MIT OR Apache-2.0.

Apps covered, with their status on Catalina (see the table below): AlbumCraft, AniCraft, CADCraft, Craft Anything,
DeckCraft, DesignCraft, DrawCraft, EffectCraft, FigCraft, FilmCraft, FontCraft, GlyphCraft, GridCraft, LightCraft, LoopCraft, LoreCraft, MailCraft,
MaterialCraft, NoteCraft, PdfCraft, PhotoCraft, PubCraft, ScriptCraft, SolidCraft, SoundCraft, StencilCraft, TextureCraft,
VectorCraft and WordCraft.

This repository contains **no source code of the apps and no logos**, only `install.sh` (builds one
app on your Mac), `app/` (the source of **Craftalina**, a small window around `install.sh`), a
GitHub workflow (builds one app on GitHub), small patches in `patches/`, and this README. Builds are **Intel (x86_64) only**, **ad-hoc signed and not notarized**. Apple silicon Macs
do not need this project.

## Install

You need macOS 10.15 on an Intel Mac, an internet connection and several GB of free disk space.
The first build of an app takes a long time (30 minutes or more); one app is built at a time.

### Option 1: Craftalina (recommended, no Terminal)

Craftalina is an unofficial small window around `install.sh`. It contains **only the window, no Craft
app**.

![Craftalina: checks what is needed and lists the apps, with installed versions marked](docs/craftalina.png)

1. Download the newest `Craftalina-<version>-macos10.15-x86_64.zip` from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and drag
   **Craftalina** into your Applications folder.
2. Open it the first time with **right-click > Open**. If macOS still blocks it: System Preferences >
   Security & Privacy > General > Open Anyway (the app is not notarized by Apple).
3. The window checks what is needed (developer tools, Rust) and installs missing parts on a click.
   Pick an app, press **Build**, wait. At the end it offers to copy the app to your Applications
   folder (replacing an older version) and to keep or delete the sources.

**Install location:** by default apps go to the Applications folder. In the window you can choose
another one instead: the folder Craftalina itself sits in, or any folder you pick. Apps are then
looked for there first (versions and updates are shown for them), and an app that is not installed yet
is copied there. An app that is already installed is always updated where it is.

At every start Craftalina downloads the newest `install.sh` and patches from this repository
(internet needed; without it the copy from the last start is used), so you do not need a new
Craftalina when a patch changes. English and German.

### Option 2: Terminal (manual)

Type this into the **Terminal** app (Applications > Utilities > Terminal):

```
git clone https://github.com/sudo-mk-sandwich/craft-catalina.git
cd craft-catalina
bash install.sh
```

If macOS offers to install the developer tools when you type `git`, accept, wait until it is
finished, and type the commands again.

Choose the app in the menu (**arrow keys**, **Enter** to start, `q` to quit). The script installs
missing tools (it asks before installing Rust), builds the latest stable release with the
Catalina changes, stops at the first error, and finally opens the folder with the finished app.
Drag the app into your Applications folder and open it the first time with **right-click > Open**.

Variants:

```
bash install.sh wordcraft                        # skip the menu
CRAFT_REF=v0.5.0 bash install.sh wordcraft       # a specific tag or branch
CRAFT_BUILD_DIR=/Volumes/Big/craft bash install.sh   # build somewhere else
CRAFT_NO_UPDATE=1 bash install.sh                # skip the git pull (offline)
CRAFT_DMG=1 bash install.sh                      # also build the disk image
CRAFT_SKIP_CLI=1 bash install.sh                 # faster: leave out the command-line tool, where possible
CRAFT_INSTALL_DIR=~/ArtCraft bash install.sh       # look for and put apps in this folder (Craftalina's choice)
```

## Update

The apps' own automatic in-app updates do **not** work with these builds. Update with this project
instead:

- **Craftalina:** apps in your Applications folder are marked with their version. Craftalina compares
  it with the newest stable version on GitHub and shows **Update: 0.18.1 -> 0.19.0** when there is a
  newer one (the button then says Update). The check needs internet and is skipped quietly without it.
  You may rename an app (for example PdfCraft to Acrobat): it is recognized by its identifier, not by its
  file name, and an update replaces it under the name you chose.
- **Terminal:** the three commands above are needed only once; afterwards
  `cd craft-catalina` and `bash install.sh` is enough (`cd` is relative to the folder where you ran
  `git clone`, usually your home folder). The script first pulls new patches and script fixes
  (`git pull`), then builds the latest release of the app you choose.

Developers can also start Craftalina from the source (needs Rust, see "Build by hand" below):
`cd app && cargo run --release`.

## What is changed

1. **Minimum macOS version lowered from 11.0 to 10.15** in `packaging/macos/package.sh` and
   `packaging/macos/Info.plist.in`.
2. **App-specific patches** in `patches/` where an app needs more (see the table). They apply to
   every new version; if an upstream change breaks one, the build stops with a clear message.
   The [history of `install.sh` and the patches](docs/changes-install-and-patches.md) lists what changed and when.
3. **A shorter build:** the build stops once the app is finished. The disk image (`.dmg`) is not
   built by default, because you do not need it to use the app (`CRAFT_DMG=1` builds it). Optionally,
   the command-line tool can be left out too (`CRAFT_SKIP_CLI=1`), which saves a lot of time. The two
   options are independent of each other. Some apps (AniCraft, DesignCraft, PhotoCraft, SolidCraft)
   also ship the command-line tool inside the app; there it is only used to connect AI assistants
   (MCP), so the app works without it. Where an app's build script does not allow leaving it out
   (for example Craft Anything, whose coding agents use it), it is built as usual. In Craftalina these
   are the two checkboxes below the app list ("Also build the disk image" is off, "Faster build: leave
   out the command-line tool, if possible" is on). After a build, the time it took is shown.

## Status

Initially tested in November 2026 with the then-current releases (for example PhotoCraft 0.23.1).
Newer versions are built the same way, but only the first tested version is known to work.
"Basic tests" means: the app starts, and documents can be opened and saved. Other functions are
**not** tested, and a function from a newer macOS can still crash an app when it is used. Please
report test results as an issue.

Feature requests are welcome too: just open an issue.

| App | Patch | Tested on Catalina |
|---|---|---|
| [AlbumCraft](docs/apps/albumcraft.md)<br>([Source](https://github.com/kbarni/AlbumCraft)) | `patches/albumcraft.shim.c` and linker setting: the audio library knows the system-audio capture of macOS 14.2+ (the shim answers "not supported" for its two functions), and the libraries bind all system functions at start (a worker thread crashed on Catalina otherwise). Built without the AI features; see note below | ✅ builds, basic tests (library, editor, export, videos with sound, slideshow); no AI features |
| [AniCraft](docs/apps/anicraft.md)<br>([Source](https://github.com/storytold/anicraft)) | linker setting `patches/anicraft.cargo-config.toml` (system-audio capture needs macOS 14.2+; looked up only when used) | ✅ basic tests; the in-app menu bar is only visible in full-screen mode (may also happen upstream) |
| [CADCraft](docs/apps/cadcraft.md)<br>([Source](https://github.com/storytold/cadcraft)) | `patches/cadcraft.patch`: the file-dialog library `rfd` is set back from 0.18 to 0.17.2 (0.18 needs the framework UniformTypeIdentifiers from macOS 11 and the build stopped at the link step) | ✅ basic tests; opening files by double-click works in the current version |
| [Craft Anything](docs/apps/craft-anything.md)<br>([Source](https://github.com/storytold/craft-anything)) | `patches/craft-anything.*`: placeholder for the missing framework AVFAudio and a replacement for `CGPreflightScreenCaptureAccess` (see below) | builds and starts; **experimental**. Functions not tested (it needs a connected AI agent) |
| [DeckCraft](docs/apps/deckcraft.md)<br>([Source](https://github.com/storytold/deckcraft)) | none | ✅ basic tests |
| [DesignCraft](docs/apps/designcraft.md)<br>([Source](https://github.com/storytold/designcraft)) | none | ✅ basic tests |
| [DrawCraft](docs/apps/drawcraft.md)<br>([Source](https://github.com/Achyuth-c21/drawcraft)) | none (built from Achyuth-c21/drawcraft; see note below) | ✅ builds, basic tests (PNG export); double-click issue (see below) |
| [EffectCraft](docs/apps/effectcraft.md)<br>([Source](https://github.com/storytold/effectcraft)) | none | ✅ basic tests |
| [FigCraft](docs/apps/figcraft.md)<br>([Source](https://github.com/storytold/figcraft)) | none | ✅ basic tests |
| [FilmCraft](docs/apps/filmcraft.md)<br>([Source](https://github.com/storytold/filmcraft)) | none | ✅ basic tests |
| [FontCraft](docs/apps/fontcraft.md)<br>([Source](https://github.com/storytold/fontcraft)) | none | ✅ builds, basic tests (download and activation of fonts). There is no release yet, so it is built from the current state of the main branch, which can be unfinished |
| [GlyphCraft](docs/apps/glyphcraft.md)<br>([Source](https://github.com/Mapa404/glyphcraft)) | none (built from Mapa404/glyphcraft; see note below) | ✅ builds, basic tests (save, font export, File > Open); double-click issue (see below). There is no release yet, so it is built from the current state of the main branch, which can be unfinished |
| [GridCraft](docs/apps/gridcraft.md)<br>([Source](https://github.com/storytold/gridcraft)) | none | ✅ basic tests |
| [LightCraft](docs/apps/lightcraft.md)<br>([Source](https://github.com/storytold/lightcraft)) | none | ✅ basic tests; the first start hung once and worked after quitting the app and starting it again |
| [LoopCraft](docs/apps/loopcraft.md)<br>([Source](https://github.com/storytold/loopcraft)) | `patches/loopcraft.patch`: the file-dialog library `rfd` is set back from 0.18 to 0.17.2 (0.18 needs the framework UniformTypeIdentifiers from macOS 11 and the build stopped at the link step); and the linker setting `patches/loopcraft.cargo-config.toml` (same as SoundCraft: system-audio capture needs macOS 14.2+) | ✅ basic tests; double-click issue (see below). There is no release yet, so it is built from the current state of the main branch, which can be unfinished |
| [LoreCraft](docs/apps/lorecraft.md)<br>([Source](https://github.com/dcore-labs/LoreCraft)) | none to the source code; `patches/lorecraft.cargo-config.toml` (same linker setting as SoundCraft: system-audio capture needs macOS 14.2+); built from dcore-labs/LoreCraft with a package script written by `install.sh` (see note below) | prepared, **not tested yet** |
| [MailCraft](docs/apps/mailcraft.md)<br>([Source](https://github.com/UCS-Care-Group/mailcraft)) | none (built from UCS-Care-Group/mailcraft; see note below) | ✅ starts and runs; no mail account set up, mail functions not tested |
| [MaterialCraft](docs/apps/materialcraft.md)<br>([Source](https://github.com/storytold/materialcraft)) | none | ✅ basic tests; double-click issue (see below) |
| [NoteCraft](docs/apps/notecraft.md)<br>([Source](https://github.com/AlienTechSoftware/notecraft)) | none (built from AlienTechSoftware/notecraft; see note below) | ✅ builds, basic test OK, audio transcription with `whisper-cli` works |
| [PdfCraft](docs/apps/pdfcraft.md)<br>([Source](https://github.com/storytold/pdfcraft)) | none | ✅ basic tests |
| [PhotoCraft](docs/apps/photocraft.md)<br>([Source](https://github.com/storytold/photocraft)) | `patches/photocraft.shim.c` and linker setting: the screen color picker calls two system functions from macOS 11 and crashed on 10.15; the shim answers for them there | ✅ basic tests, screen color picker |
| [PubCraft](docs/apps/pubcraft.md)<br>([Source](https://github.com/AlienTechSoftware/pubcraft)) | none (built from AlienTechSoftware/pubcraft; see note below) | ✅ builds, basic tests (save, PDF export, File > Open); double-click issue (see below) |
| [ScriptCraft](docs/apps/scriptcraft.md)<br>([Source](https://github.com/NoJuanNobody/scriptcraft)) | none (built from NoJuanNobody/scriptcraft; see note below) | ✅ builds, basic tests (save, and open with **File > Open**); double-click issue (see below). There is no release yet, so it is built from the current state of the main branch, which can be unfinished |
| [SolidCraft](docs/apps/solidcraft.md)<br>([Source](https://github.com/tangency-labs/solidcraft)) | none (built from tangency-labs/solidcraft; see note below) | ✅ basic tests |
| [SoundCraft](docs/apps/soundcraft.md)<br>([Source](https://github.com/storytold/soundcraft)) | linker setting `patches/soundcraft.cargo-config.toml` (same as AniCraft: system-audio capture needs macOS 14.2+) | ✅ basic tests, recording works; system-audio recording is not available; double-click issue (see below) |
| [StencilCraft](docs/apps/stencilcraft.md)<br>([Source](https://github.com/storytold/stencilcraft)) | `patches/stencilcraft.shim.c` and linker setting: macOS 10.15 does not have the framework UniformTypeIdentifiers (placeholder) and the class UTType that the save and open dialogs need (the shim adds simple replacements) | ✅ basic tests; double-click issue (see below); Cmd+N, Cmd+O, Cmd+S and Cmd+Shift+S do nothing, the menu entries work (a StencilCraft bug, not related to Catalina). There is no stable release yet (only nightly builds), so it is built from the current state of the main branch, which can be unfinished |
| [TextureCraft](docs/apps/texturecraft.md)<br>([Source](https://github.com/storytold/texturecraft)) | none | ✅ basic tests; double-click issue (see below) |
| [VectorCraft](docs/apps/vectorcraft.md)<br>([Source](https://github.com/storytold/vectorcraft)) | `patches/vectorcraft.*`: a replacement for two screen-capture functions that exist only from macOS 11 (`CGPreflightScreenCaptureAccess`, `CGRequestScreenCaptureAccess`); on Catalina they answer "allowed" | ✅ builds; the screen color picker is not tested yet |
| [WordCraft](docs/apps/wordcraft.md)<br>([Source](https://github.com/storytold/wordcraft)) | none | ✅ basic tests |

**Double-clicking files in Finder:** in SoundCraft, TextureCraft, MaterialCraft, LoopCraft, StencilCraft, ScriptCraft, PubCraft, DrawCraft and GlyphCraft the app
starts but shows "The document ... could not be opened. ... cannot open files in the ... format".
Opening the same file with **File > Open** inside the app works. This is probably a bug of the
apps themselves (the apps are still in alpha), not of the Catalina build; it has not been compared
with a newer macOS. CADCraft no longer has this problem in its current version; the other apps may follow with their next upstream update.

**Craft Anything is experimental on Catalina.** It is a tool that inspects and controls other
apps and uses system functions that do not exist on macOS 10.15. To make it build, the script adds a
placeholder for the missing framework `AVFAudio` and a small replacement for
`CGPreflightScreenCaptureAccess` (screen recording permission check, macOS 11+; on Catalina it
answers "allowed"). Functions that need newer system features may be missing or may fail in ways
that are hard to predict.

**MailCraft and SolidCraft** belong to the Craft family but are not made by the storytold account:
MailCraft comes from [UCS-Care-Group/mailcraft](https://github.com/UCS-Care-Group/mailcraft),
SolidCraft from [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft). The script
builds them the same way. A source build of MailCraft has no Google sign-in (the project injects that
registration only into its own releases); other account types are not affected by this.
SolidCraft's brand, look and name are licensed separately (`LICENSE-BRAND`): building it for
yourself is allowed, but distributing a build under the SolidCraft name needs the maintainers'
written permission. So please build SolidCraft **on your own Mac or in your own fork** and do not
pass the result on.

**NoteCraft** is a community app by [AlienTech Software](https://github.com/AlienTechSoftware/notecraft)
(MIT or Apache-2.0). Its macOS packaging is different from the other apps' (`packaging/OSX`, it
has no switches for the disk image or the CLI), so the script handles it separately: it needs the
tools `jq` and `cmake`. Homebrew does not run on Catalina, so the script fetches them itself into its
build folder, if they are missing (the official cmake download, about 78 MB, checked against a
fixed checksum; for jq a small stand-in that can read the one value the packaging needs). Nothing is
installed on your system. It then installs the Rust version the project pins, builds the Intel disk image and takes `NoteCraft.app` out of it.

**PubCraft** is a desktop publishing app (it opens Publisher files) by the same maker, [AlienTech Software](https://github.com/AlienTechSoftware/pubcraft)
(MIT or Apache-2.0). It is packaged like NoteCraft, so the script handles it the same way (pinned Rust version, Intel disk image, the app is taken out of it), but it needs neither `jq` nor `cmake`. PubCraft does not declare the file types it opens, so macOS cannot link `.pubx` files to it by itself (in the Finder: Get Info > Open with > Pubcraft); a double-click then still shows an error, use **File > Open**.

**GlyphCraft** is a font editor (glyph drawing, spacing and kerning, masters, export of OTF/TTF/WOFF) by [Mapa404](https://github.com/Mapa404/glyphcraft) (MIT), written in Rust with OpenGL (no Metal needed). Its project files (`.tipo`) are not linked to the app by macOS: in the Finder choose Get Info > Open with > GlyphCraft once; a double-click then still shows an error, use **File > Open**. The project builds its app with its own script (`crear-app.command`) for macOS 11, so `install.sh` writes a small script that does the same steps for Catalina: build for Intel, icon, `Info.plist` with the minimum version 10.15, signing. There is no release yet, so it is built from the main branch.

**LoreCraft** is an offline narrative editor for games and worldbuilding (story graph, dialogue and scene editing, export to Fountain, Markdown and engine JSON) by [D-Core Labs](https://github.com/dcore-labs/LoreCraft) (MIT or Apache-2.0), written in Rust with OpenGL (no Metal needed). The project has releases for Windows and Linux only and no macOS packaging, so `install.sh` writes a small script that builds the program (`lorecraft-ui` only, not the command-line tool and the MCP server) for Intel and assembles the app: icon, `Info.plist` with the minimum version 10.15 and the file type `.lorecraft`, signing.

**DrawCraft** is a hand-drawn diagram and whiteboard app (it opens Excalidraw files) by [Achyuth-c21](https://github.com/Achyuth-c21/drawcraft) (MIT), written in Rust like the Craft apps. It is packaged in the Craft way, so it needs no changes: only the minimum macOS version is lowered. macOS links `.drawcraft` files to VectorCraft by default (Finder: Get Info > Open with > DrawCraft); a double-click still shows an error.

**ScriptCraft** is a screenwriting app (Final Draft `.fdx` and Fountain files, PDF export) by
[NoJuanNobody](https://github.com/NoJuanNobody/scriptcraft) (MIT or Apache-2.0), written in Rust like the Craft apps. It has no
packaging script, so the script builds it with cargo (Intel only) and puts the program into an app
bundle itself, the same way the project's release workflow does, with the minimum macOS version set to
10.15. The command line tool `scriptcraft-cli` is placed next to the app. ScriptCraft does not declare
the file types it opens, so macOS cannot link `.fountain` and `.fdx` files to it by itself (in the
Finder: Get Info > Open with > ScriptCraft).

**AlbumCraft** is a photo and video organizer with a non-destructive editor by
[kbarni](https://github.com/kbarni/AlbumCraft) (MIT or Apache-2.0). The project releases it for
Apple silicon and macOS 13.4 only, so the script does more here than for the other apps: it builds
the FFmpeg libraries for videos itself (the project's own script, adapted: minimum macOS 10.15, and
without the x86 assembly code, which makes decoding slower), gets the needed build tools meson,
ninja and pkgconf from pip into its build folder (Homebrew does not run on Catalina; nothing is
installed on your system), builds the program with cargo and puts it into an app bundle. **The AI
features (smart search, tag suggestions, finding faces) are not included:** they need ONNX Runtime,
which is only available for macOS 13.4 and newer. Everything else, including videos, is built and tested. AlbumCraft's own update check offers the Apple
silicon download; update with this script (or Craftalina) instead.

## Build on GitHub (no Mac needed)

1. Fork this repository.
2. In the **Actions** tab, enable workflows, choose **Catalina builds (manual)** and **Run
   workflow**.
3. Pick the app. Leave "ref" empty for the latest stable release.
4. The `.dmg` is attached to the run as an artifact (kept for 3 days).

The GitHub runner has a newer macOS SDK than a Catalina Mac. The build shows that an app compiles,
not that it runs on Catalina; test the result on a real Catalina Mac.

## Troubleshooting


**The app builds but does not start in a virtual machine** with "No suitable graphics adapter found": the Craft apps draw with Metal, and most virtual machines (VirtualBox, VMware, Parallels on old macOS guests) offer no Metal graphics. Run them on a real Mac.

- **The pull fails:** you created or changed a file in this folder by hand that now exists in this
  repository. Delete your copy (`rm patches/<file>`) or undo the change
  (`git checkout -- <file>`) and run the script again.
- **`Undefined symbols ...` while linking:** the app calls a system function Catalina does not
  have. That needs a patch for this app; please open an issue with the last 30 lines of the output.
- **The app is built, but "creating the disk image" fails** (only with `CRAFT_DMG=1`; for example
  SolidCraft: `Could not find a version that satisfies the requirement dmgbuild`): the disk image
  needs a newer Python than Catalina has. The script treats this as success: the app is in the folder
  that opens, the disk image is not needed. By default the disk image is not built at all.
- **`ld: framework not found ...`:** the app links a framework that Catalina does not have. Please
  open an issue (Craft Anything solves this with a placeholder, see `patches/`).
- **`patches/<app>.patch does not apply`:** the app changed the code the patch touches. Please open
  an issue; build an older release meanwhile with `CRAFT_REF=<tag>`.
- **`MACOSX_DEPLOYMENT_TARGET is not 10.15 ... after the change`:** upstream changed the lines the
  script edits. Please open an issue.
- **An app has no release yet:** name a branch, for example `CRAFT_REF=main bash install.sh <app>`.
- **The app crashes when a certain function is used:** start it from the Terminal to see the
  message, for example `/Applications/WordCraft.app/Contents/MacOS/WordCraft`, and open an issue
  with the output.

## Build by hand (alternative to the script)

For people who want to see every step. Replace `wordcraft` with the app you want.

```
xcode-select --install
curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs | sh
```

Press Enter for the default installation, **open a new Terminal window**, then:

```
rustup target add x86_64-apple-darwin
mkdir -p ~/craft-build && cd ~/craft-build
git clone https://github.com/storytold/craft-i18n.git
git clone https://github.com/storytold/wordcraft.git
git clone https://github.com/sudo-mk-sandwich/craft-catalina.git
cd wordcraft
git checkout "$(git tag --list 'v[0-9]*' --sort=-v:refname | grep -v -- '-' | head -n 1)"
perl -pi -e 's/MACOSX_DEPLOYMENT_TARGET=11\.0/MACOSX_DEPLOYMENT_TARGET=10.15/' packaging/macos/package.sh
perl -0pi -e 's|(LSMinimumSystemVersion</key>\s*<string>)11\.0|${1}10.15|' packaging/macos/Info.plist.in
git apply ../craft-catalina/patches/wordcraft.patch
CRAFT_I18N_DIR="$PWD/../craft-i18n" bash ./packaging/macos/package.sh --arch x86_64
open target/macos-package
```

Leave out the `git apply` line if there is no patch for the app. If `patches/<app>.cargo-config.toml`
exists, copy it to `.cargo/config.toml` first (`mkdir -p .cargo`). Some apps need `resvg` for the
disk image: if the build asks for it, run the `cargo install resvg ...` command it prints.

## License

The code that gets built is under MIT OR Apache-2.0; see the original repositories for
`LICENSE-MIT`, `LICENSE-APACHE` and `NOTICE`. Those files are also bundled in the apps. This
repository's own files (script, workflow, patches, README) are provided as is, without warranty.
