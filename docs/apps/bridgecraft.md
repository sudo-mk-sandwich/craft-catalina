# BridgeCraft on macOS 10.15 Catalina (Intel)

Source code: [jasonsutter87/bridgecraft](https://github.com/jasonsutter87/bridgecraft)

Made by [jasonsutter87](https://github.com/jasonsutter87) (not the storytold account). License: MIT.

BridgeCraft is a browser for photos and creative files, an alternative to Adobe Bridge: look through the folders you already have, give stars, colour labels and keywords, see photos on an offline map, rename many files at once and open them in the app you edit in. Its official macOS download needs macOS 11. This page explains how to get BridgeCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with its developer.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **BridgeCraft** in the list and press **Build**. The first build takes a while.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

- `install.sh` writes its own package script, because the original one needs `rsvg-convert` from Homebrew for the icon. It builds the app and `bridgecraft-mcp` for Intel, takes the icon from the project's picture and sets the minimum macOS version to 10.15.
- `patches/bridgecraft.patch` switches the self-update off. BridgeCraft would otherwise offer "Restart to update" and install the official build, which needs macOS 11. To get a new version, build it again with Craftalina.

## Tested

Builds and runs, basic tests; the self-update is off ("This copy of BridgeCraft wasn't built to update itself"). Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
