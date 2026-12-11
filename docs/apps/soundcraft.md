# SoundCraft on macOS 10.15 Catalina (Intel)

Source code: [storytold/soundcraft](https://github.com/storytold/soundcraft)

SoundCraft is the digital audio workstation, part of the Craft app family. Officially the Craft apps need macOS 11 or newer. This page
explains how to get SoundCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the
unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with the ArtCraft team.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **SoundCraft** in the list and press **Build**. The first build takes 30 minutes or more.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

System-audio capture needs macOS 14.2 or newer. A linker setting (`patches/soundcraft.cargo-config.toml`, the same as for AniCraft) makes the app look that function up only when it is used. Nothing else is changed.

## Tested

Basic tests; recording works. System-audio recording is not available on Catalina. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Known issue: double-clicking files in Finder

The app starts, but shows "The document ... could not be opened ... cannot open files in the ... format". Opening the same file with **File > Open** inside the app works. This is probably a bug of the app itself (the apps are still in alpha), not of the Catalina build; it has not been compared with a newer macOS.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
