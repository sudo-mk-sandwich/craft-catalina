# LoreCraft on macOS 10.15 Catalina (Intel)

Source code: [dcore-labs/LoreCraft](https://github.com/dcore-labs/LoreCraft)

Made by [D-Core Labs](https://github.com/dcore-labs) (not the storytold account). License: MIT or Apache-2.0.

LoreCraft is an offline narrative editor for games and worldbuilding: a story graph with a story spine and side branches, scene and dialogue editing, a distraction-free focus mode, drawings and attached images or audio, and exports to Fountain, Markdown, plain text and JSON. Projects are saved as readable `.lorecraft` files. It is a community app in the style of the Craft apps. It has releases for Windows and Linux; there is no official macOS build. This page explains how to get LoreCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with its developer.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **LoreCraft** in the list and press **Build**. The first build takes a while.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

No change to the source code. The project has no macOS packaging, so `install.sh` writes a small script that builds the program for Intel (`lorecraft-ui` only), makes the icon from the project's picture, writes an `Info.plist` with the minimum macOS version 10.15 and the file type `.lorecraft`, and signs the app ad hoc. `patches/lorecraft.cargo-config.toml` is the same linker setting as for SoundCraft: the audio library looks up two system-audio-capture functions of macOS 14.2+ only when they are used, so the linker may leave them open. The app draws with OpenGL, which Catalina has.

## Tested

Builds, starts, basic tests. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Known issue: double-clicking files in Finder

Double-clicking a `.lorecraft` file starts the app but shows "The document ... could not be opened. LoreCraft cannot open files in the "LoreCraft Project" format." Opening the same file inside the app works. This is probably a limit of the app itself, not of the Catalina build.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
