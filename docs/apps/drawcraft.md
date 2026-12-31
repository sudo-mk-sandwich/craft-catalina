# DrawCraft on macOS 10.15 Catalina (Intel)

Source code: [Achyuth-c21/drawcraft](https://github.com/Achyuth-c21/drawcraft)

Made by [Achyuth-c21](https://github.com/Achyuth-c21) (not the storytold account). License: MIT.

DrawCraft is a hand-drawn diagramming app (a whiteboard in the style of Excalidraw) that opens and saves `.drawcraft` and `.excalidraw` files and exports PNG and SVG, a community app in the style of the Craft apps. Officially it targets macOS 11 or newer. This page explains how to get DrawCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with its developer.

## Currently not available

Since the end of December 2026 the source code and the releases are no longer in the developer's repository. According to its README a new design is finished and the implementation has not started yet; the new version is announced under the PolyForm Noncommercial license. So DrawCraft cannot be built at the moment. An installed DrawCraft keeps working, and a build folder from an earlier build can still be used. The rest of this page describes the version that was available before.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **DrawCraft** in the list and press **Build**. The first build takes a while.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

No change to the source code. Only the minimum macOS version is lowered to 10.15. The command line tool `drawcraft-cli` is inside the app.

## Tested

The app builds, starts and exports PNG. Other functions are not tested. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Known issue: double-clicking files in Finder

macOS links `.drawcraft` files to VectorCraft by default; choose Get Info > Open with > DrawCraft once to change that. Double-clicking then starts DrawCraft but shows "The document ... could not be opened. DrawCraft cannot open files in the "DrawCraft Drawing" format." This is probably a limit of the app itself, not of the Catalina build.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
