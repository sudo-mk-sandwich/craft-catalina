# FontCraft on macOS 10.15 Catalina (Intel)

Source code: [storytold/fontcraft](https://github.com/storytold/fontcraft)

FontCraft is the font manager of the Craft apps: it organizes fonts from your own folders, compares families, previews glyphs, and installs fonts from the Google Fonts and Noto collections. Officially it targets macOS 11 or newer. This page explains how to get FontCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with its developer.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **FontCraft** in the list and press **Build**. The first build takes a while.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

No change to the source code. Only the minimum macOS version is lowered to 10.15. Fonts are activated with CoreText, which Catalina has. Active fonts stay active until you log out; the app activates them again at start.

## Tested

The app builds and starts. Downloading a font from the collections and activating it works, and the font shows up in other apps. Other functions are not tested. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Built from the main branch

There is no stable release of this app yet, so it is built from the current state of the main branch, which can be unfinished.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
