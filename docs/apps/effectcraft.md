# EffectCraft on macOS 10.15 Catalina (Intel)

Source code: [storytold/effectcraft](https://github.com/storytold/effectcraft)

EffectCraft is the motion graphics and VFX app, part of the Craft app family. Officially the Craft apps need macOS 11 or newer. This page
explains how to get EffectCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the
unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with the ArtCraft team.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **EffectCraft** in the list and press **Build**. The first build takes 30 minutes or more.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

`patches/effectcraft.cargo-config.toml` adds a linker setting. Newer versions of EffectCraft use an audio library (cpal 0.18) that refers to CoreAudio functions for capturing system audio, which exist only from macOS 14.2. Without the setting the build stops with `Undefined symbols`.

`patches/effectcraft.patch` sets the file-dialog library `rfd`, which upstream uses in version 0.18 on macOS, back to 0.17.2 (`Cargo.lock`, `apps/effectcraft/Cargo.toml` and one line in `file_dialogs.rs`). Version 0.18 needs the framework UniformTypeIdentifiers, which macOS 10.15 does not have.

## Tested

Basic tests (the app starts, documents can be opened and saved). Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
