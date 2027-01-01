# History of `install.sh` and the patches

What changed in `install.sh` and in `patches/`, newest first. The dates are the days the change reached the
repository. For the apps themselves (status, known problems) see the table in the [README](../README.md) and the
pages in [`docs/apps/`](apps/). Craftalina has its own release notes under
[Releases](https://github.com/sudo-mk-sandwich/craft-catalina/releases).

## Patch files at a glance

| File | Used by | What it does |
|---|---|---|
| `patches/<app>.patch` | BridgeCraft, CADCraft, EffectCraft, FireCraft, LightCraft, LoopCraft, MailCraft, ProjectCraft (PhotoCraft: removed) | Source patch, applied with `git apply` after the version change |
| `patches/<app>.cargo-config.toml` | AlbumCraft, AniCraft, Craft Anything, DeckCraft, EffectCraft, FigCraft, LoopCraft, LoreCraft, PhotoCraft, SoundCraft, StencilCraft, VectorCraft | Linker settings copied to `.cargo/config.toml` of the app for the build |
| `patches/<app>.shim.c` | AlbumCraft, Craft Anything, PhotoCraft, StencilCraft, VectorCraft | Small C file with replacements for system functions that Catalina does not have |
| `patches/<app>.stub-frameworks` | Craft Anything, StencilCraft | Empty placeholders for frameworks that only the linker wants to see |

## 2027-01-01

- **ProjectCraft** has a stable release now (v0.1.0) and is built from it instead of the main branch. The patch
  stays and applies to the release.

## 2026-12-31

- Without a connection an app that was built before can be built again: if updating Rust or fetching the source
  code fails, the script goes on with what is installed and already downloaded.
- The script tells Craftalina which version it builds, for the headline of the build window.
- New check after the build: if the finished app requires a system framework that this macOS does not have, the
  script stops with a message. Such an app would crash at launch; this happens with an SDK newer than 10.15.
  The result of the check is written to the log file (`last-build-<app>.log`).
- **DrawCraft** is built from [Achyuth-c21/drawcraft-old](https://github.com/Achyuth-c21/drawcraft-old): the developer
  moved the app there. A build folder from before is pointed to the new address.
- **LightCraft**: new patch `patches/lightcraft.patch`. LightCraft 0.24.0 uses the file-dialog library `rfd` 0.18,
  which needs the framework UniformTypeIdentifiers from macOS 11; the patch uses 0.17.2
  ([#9](https://github.com/sudo-mk-sandwich/craft-catalina/issues/9)).
- **MailCraft**: new patch `patches/mailcraft.patch`, the same change. MailCraft 0.19.0 uses `rfd` 0.18 too.

## 2026-12-29

- New app: **FireCraft** ([aliasfoxkde/FireCraft](https://github.com/aliasfoxkde/FireCraft)). No source patch at first (see below);
  `install.sh` writes a package script that builds the editor in `app/` and assembles the app.
- **FireCraft**: shortcuts, menus and hints use the Command key instead of Ctrl (done by the package script
  while building).
- **FireCraft**: new patch `patches/firecraft.patch`. Cmd+Q closed the app without asking about unsaved changes,
  because the default macOS menu handled it; the patch switches that menu off.
- **FireCraft** is marked as tested in `install.sh`.

## 2026-12-27

- Faster: finding installed apps no longer starts several programs for every name it compares. With many apps in the
  Applications folder, copying a finished app and the check for installed apps could take half a minute.
- **EffectCraft**: new source patch `patches/effectcraft.patch`. EffectCraft 0.27.0 uses the file-dialog library `rfd` 0.18
  on macOS, which needs the framework UniformTypeIdentifiers (`framework not found`); the patch uses 0.17.2.
- **DeckCraft**, **EffectCraft** and **FigCraft**: new linker settings (`patches/<app>.cargo-config.toml`, the same
  as for SoundCraft). Their newest versions use the audio library cpal 0.18, which refers to system-audio capture
  functions from macOS 14.2; DeckCraft 0.21.0 stopped with `Undefined symbols`
  ([#7](https://github.com/sudo-mk-sandwich/craft-catalina/issues/7)).

## 2026-12-26 (later)

- **BridgeCraft** and **ProjectCraft** are marked as tested in `install.sh`.
- **StencilCraft** has a stable release now (v0.1.1) and is removed from the PREVIEW list.

## 2026-12-26

- **BridgeCraft** added (`install.sh`, `patches/bridgecraft.patch`; not tested yet): own package script (the
  original one needs `rsvg-convert`); the patch switches the self-update off, which would install the official
  build for macOS 11.

## 2026-12-25

- **ProjectCraft** added (`install.sh`, `patches/projectcraft.patch`; not tested yet): built from the main branch with
  the app's own package script. The patch sets the file-dialog library `rfd` back from 0.18 to 0.17.2, as for CADCraft
  and LoopCraft.

## 2026-12-22

- Fixed: ScriptCraft, GlyphCraft, LoreCraft and DrawCraft were not recognized as installed (Craftalina showed no
  status for them), because the last part of their bundle identifier is not the app name. `install.sh` now also
  looks at the other parts of the identifier and at the file name.
- **LoreCraft** is marked as tested in `install.sh`. The weekly upstream check runs on Thursdays at 17:07 (German time).
- README: the notes on single apps moved to their pages in `docs/apps/` (maker and license added there); the table links them.
- **Weekly upstream check** (`.github/workflows/check-upstream.yml`, `.github/scripts/check-upstream.sh`): opens an
  issue here when an app that is built with our own package script gets its own macOS packaging upstream (known files
  are listed in `.github/upstream-baseline.txt`), or when an app on the PREVIEW list gets a stable release tag.
- **FontCraft** and **ScriptCraft** now have stable release tags (v0.1.0, v0.5.1), so they are removed from the
  PREVIEW list; `install.sh` builds the newest stable tag, as it does for every app that has one.
- **LoreCraft** added (`install.sh`, `patches/lorecraft.cargo-config.toml`; tested: builds and runs): the project has no macOS
  packaging, so `install.sh` writes its own package script (build of `lorecraft-ui` for x86_64, icon set from
  `assets/icons/mascot.png`, `Info.plist` with minimum version 10.15 and the file type `.lorecraft`, ad-hoc signature).
  The linker setting is the same as for SoundCraft and LoopCraft (`AudioHardwareCreateProcessTap` and
  `AudioHardwareDestroyProcessTap`, macOS 14.2+, are referenced by the audio library cpal 0.18).

## 2026-12-20

- **CADCraft** and **LoopCraft**: `patches/cadcraft.patch` and `patches/loopcraft.patch` set the file-dialog library
  `rfd` back from 0.18 to 0.17.2 (`Cargo.toml` and `Cargo.lock`). `rfd` 0.18 needs the framework
  UniformTypeIdentifiers (macOS 11+), and the linker stopped with "framework not found UniformTypeIdentifiers".
  Version 0.17.2 does not need it and is already used by SoundCraft, TextureCraft and MaterialCraft. CADCraft is
  tested (builds, starts; opening files by double-click now works in the current upstream version). LoopCraft
  is tested with both of its patches (see the next entry).
- **LoopCraft**: `patches/loopcraft.cargo-config.toml` (the same linker setting as for SoundCraft): the audio library (cpal)
  references `AudioHardwareCreateProcessTap` and `AudioHardwareDestroyProcessTap` (macOS 14.2+), and the link stopped
  with "Undefined symbols". Builds and runs with both LoopCraft patches.
- **StencilCraft**: the current upstream version builds without any patch change; its existing shim and placeholder
  stay as they are.

## 2026-12-16 to 2026-12-19

- **GlyphCraft** added (`install.sh`): the app has no packaging script for macOS 10.15 (only a script for macOS 11),
  so `install.sh` writes its own one (build for x86_64, icon set from the app icon, `Info.plist` with minimum
  version 10.15, ad-hoc signature). Built from the main branch (no release yet).
- **DrawCraft** added: `install.sh` finds the finished app in `target/macos-package-x86_64` as well (build folder
  and "copy to the ArtCraft suite" of Craftalina).
- **PubCraft** added: like NoteCraft (pinned Rust version installed with `rustup`, app taken out of the `.dmg`).
- **FontCraft** added (no patch; built from the main branch).
- **Test switch for failures:** `CRAFT_SIMULATE_FAIL=build|undefined|framework|patch|early` (or a file
  `~/craft-build/simulate-fail`) makes `install.sh` fail on purpose, to test the error screen of Craftalina.
- The step "Lowering the minimum macOS version to 10.15" is now a visible line in the output.

## 2026-12-15

- **AlbumCraft** added (`patches/albumcraft.shim.c`, `patches/albumcraft.cargo-config.toml`): two system-audio
  functions of macOS 14.2+ are replaced by stand-ins that answer "not supported", and `-bind_at_load` stops a
  crash of a worker thread on Catalina. Built without the AI features (the ONNX runtime has no build for Intel and
  Catalina). The app is built with its own `cargo build`, not with a packaging script.
- ScriptCraft is built the same way (own build and package steps in `install.sh`).

## 2026-12-09

- **StencilCraft**: `patches/stencilcraft.shim.c` adds simple replacements for the class `UTType`, which the
  save and open dialogs need (macOS 11+); the framework itself is a placeholder
  (`patches/stencilcraft.stub-frameworks`).

## 2026-12-08

- **StencilCraft** first version of the placeholder framework and linker settings.

## 2026-12-06

- **PhotoCraft**: the source patch `patches/photocraft.patch` is replaced by `patches/photocraft.shim.c` and a linker
  setting (the screen color picker calls two system functions from macOS 11; the shim answers for them).

## 2026-12-04

- **VectorCraft**: `patches/vectorcraft.shim.c` and linker setting (replacement for `CGPreflightScreenCaptureAccess`
  and `CGRequestScreenCaptureAccess`; on Catalina they answer "allowed").
- The progress filter of `install.sh` (for the progress bar of Craftalina) is now a small Perl script.

## 2026-11-15

- **Craft Anything**: placeholder for the framework AVFAudio and a replacement for
  `CGPreflightScreenCaptureAccess` (`patches/craft-anything.*`).
- **SoundCraft**: linker setting (system-audio capture needs macOS 14.2+; looked up only when used).

## 2026-11-13 to 2026-11-14

- First version of `install.sh`: lowers the minimum macOS version from 11.0 to 10.15, applies
  `patches/<app>.patch` if there is one, builds the app locally.
- **AniCraft** and **PhotoCraft**: first linker settings.

## Notes

- Entries before 2026-12-16 were put together from the file history of the repository, so small steps are missing.
- A patch can stop working when an app changes the code it touches; the script then says
  "patches/<app>.patch does not apply". Please open an issue in that case.
