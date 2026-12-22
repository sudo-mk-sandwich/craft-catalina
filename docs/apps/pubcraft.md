# PubCraft on macOS 10.15 Catalina (Intel)

Source code: [AlienTechSoftware/pubcraft](https://github.com/AlienTechSoftware/pubcraft)

Made by [AlienTech Software](https://github.com/AlienTechSoftware) (not the storytold account). License: MIT or Apache-2.0.

PubCraft is a desktop publishing app (pages, text boxes, shapes, pictures, mail merge, PDF export) that opens Publisher `.pub` files, a community app by AlienTech Software in the style of the Craft apps. Officially it targets macOS 11 or newer. This page explains how to get PubCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with its developer.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **PubCraft** in the list and press **Build**. The first build takes a long time.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

No change to the source code. Only the minimum macOS version is lowered to 10.15. PubCraft pins its Rust version, which the build installs. The app is packaged as a disk image only; `install.sh` takes the app out of it.

## Tested

The app builds, starts, saves publications and exports PDF. Files open with **File > Open**. Other functions are not tested. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Known issue: double-clicking files in Finder

Double-clicking a `.pubx` file starts the app but shows "The document ... could not be opened. Pubcraft cannot open files of this type." Opening the same file with **File > Open** inside the app works. macOS does not link `.pubx` files to the app by itself: in the Finder choose Get Info > Open with > Pubcraft once. This is probably a limit of the app itself, not of the Catalina build.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
