# ScriptCraft on macOS 10.15 Catalina (Intel)

Source code: [NoJuanNobody/scriptcraft](https://github.com/NoJuanNobody/scriptcraft)

ScriptCraft is the screenwriting app (Final Draft `.fdx` and Fountain files, PDF export), a community app in the style of the Craft apps. Officially it targets macOS 11 or newer. This page explains how to get ScriptCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with its developer.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **ScriptCraft** in the list and press **Build**. The first build takes a while.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

No change to the source code. ScriptCraft has no packaging script, so `install.sh` builds it with cargo (Intel only) and puts the program into an app bundle itself, the same way the project's release workflow does, with the minimum macOS version set to 10.15. The command line tool `scriptcraft-cli` is placed next to the app.

## Tested

The app builds, starts, saves documents and opens them with **File > Open**. Other functions are not tested. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Built from the main branch

There is no stable release of this app yet, so it is built from the current state of the main branch, which can be unfinished.

## Known issue: double-clicking files in Finder

Double-clicking a `.fountain` or `.fdx` file starts the app but shows "The document ... could not be opened. ScriptCraft cannot open files of this type." Opening the same file with **File > Open** inside the app works. The app does not declare the file types it opens, so macOS also cannot link them to it by itself: in the Finder choose Get Info > Open with > ScriptCraft once. This is probably a limit of the app itself, not of the Catalina build.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
