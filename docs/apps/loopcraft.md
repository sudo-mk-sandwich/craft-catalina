# LoopCraft on macOS 10.15 Catalina (Intel)

Source code: [storytold/loopcraft](https://github.com/storytold/loopcraft)

LoopCraft is the music workstation for beats, patterns and songs (early alpha), part of the Craft app family. Officially the Craft apps need macOS 11 or newer. This page
explains how to get LoopCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the
unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with the ArtCraft team.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **LoopCraft** in the list and press **Build**. The first build takes 30 minutes or more.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

`patches/loopcraft.patch` sets the file-dialog library `rfd` back from 0.18 to 0.17.2 (`Cargo.toml` and `Cargo.lock`). Version 0.18 needs the framework UniformTypeIdentifiers, which macOS 10.15 does not have; the build stopped at the link step. Version 0.17.2 does not need it. `patches/loopcraft.cargo-config.toml` is the same linker setting as for SoundCraft: the audio library looks up two system-audio-capture functions of macOS 14.2+ only when they are used, so the linker may leave them open. System-audio recording is not available on Catalina. The rest of the app is built unchanged.

## Tested

Builds and runs with the two patches above (basic tests). Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Built from the main branch

There is no stable release of this app yet, so it is built from the current state of the main branch, which can be unfinished.

## Known issue: double-clicking files in Finder

The app starts, but shows "The document ... could not be opened ... cannot open files in the ... format". Opening the same file with **File > Open** inside the app works. This is probably a bug of the app itself (the apps are still in alpha), not of the Catalina build; it has not been compared with a newer macOS.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
