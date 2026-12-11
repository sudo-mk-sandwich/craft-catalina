# AniCraft on macOS 10.15 Catalina (Intel)

Source code: [storytold/anicraft](https://github.com/storytold/anicraft)

AniCraft is the 2D vector animation app, part of the Craft app family. Officially the Craft apps need macOS 11 or newer. This page
explains how to get AniCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the
unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with the ArtCraft team.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **AniCraft** in the list and press **Build**. The first build takes 30 minutes or more.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

System-audio capture needs macOS 14.2 or newer. A linker setting (`patches/anicraft.cargo-config.toml`) makes the app look that function up only when it is used, so the app starts on 10.15. Nothing else is changed.

## Tested

Basic tests (the app starts, documents can be opened and saved). The in-app menu bar is only visible in full-screen mode; this may also happen upstream. System-audio capture is not available on Catalina. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
