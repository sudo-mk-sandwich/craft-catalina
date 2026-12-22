# AlbumCraft on macOS 10.15 Catalina (Intel)

Source code: [kbarni/AlbumCraft](https://github.com/kbarni/AlbumCraft)

Made by [kbarni](https://github.com/kbarni) (not the storytold account). License: MIT or Apache-2.0.

AlbumCraft is a photo and video organizer with a non-destructive editor, a community app in the style of the Craft apps. The official download is for Apple silicon and macOS 13.4 or newer. This page explains how to get AlbumCraft running on **macOS 10.15 Catalina** on an Intel Mac, without the AI features. It is part of the unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with its developer.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **AlbumCraft** in the list and press **Build**. The first build takes a long time, because the video libraries (FFmpeg) are built as well.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

- The FFmpeg libraries are built locally with the minimum macOS version set to 10.15 and without assembler optimizations (the assembler tool is not available for Catalina), so video decoding is somewhat slower than in the official build.
- `patches/albumcraft.shim.c`: the audio library knows the system-audio capture of macOS 14.2 and newer. The shim answers "not supported" for its two functions.
- Linker setting (`patches/albumcraft.cargo-config.toml`): the program and the video libraries bind all system functions at start. Without this, a worker thread crashed on Catalina.
- The needed build tools (meson, ninja, pkg-config) are installed with pip into the build folder; Homebrew is not needed.

## Not included: AI features

Smart search, tag suggestions and face grouping need ONNX Runtime, which is only available for newer macOS versions and Apple silicon. They are left out. Everything else works.

## Tested

Library, editor, export, photos, videos with sound and the slideshow were tested. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Updates

AlbumCraft's own update check offers the Apple silicon download. Do not use it; update by building the new version with Craftalina or `install.sh`.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
