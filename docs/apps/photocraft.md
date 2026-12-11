# PhotoCraft on macOS 10.15 Catalina (Intel)

Source code: [storytold/photocraft](https://github.com/storytold/photocraft)

PhotoCraft is the image editing app, part of the Craft app family. Officially the Craft apps need macOS 11 or newer. This page
explains how to get PhotoCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the
unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with the ArtCraft team.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **PhotoCraft** in the list and press **Build**. The first build takes 30 minutes or more.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

The screen color picker calls two system functions that exist only from macOS 11, and the app crashed on 10.15 when you used it. A small replacement (`patches/photocraft.shim.c`) and a linker setting answer for them on Catalina. Nothing else is changed.

## Tested

Basic tests (the app starts, documents can be opened and saved) and the screen color picker. Other functions are not tested. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
