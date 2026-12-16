# DrawCraft on macOS 10.15 Catalina (Intel)

Source code: [Achyuth-c21/drawcraft](https://github.com/Achyuth-c21/drawcraft)

DrawCraft is a hand-drawn diagramming app (a whiteboard in the style of Excalidraw) that opens and saves `.drawcraft` and `.excalidraw` files and exports PNG and SVG, a community app in the style of the Craft apps. Officially it targets macOS 11 or newer. This page explains how to get DrawCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with its developer.

**Status: in preparation.** It is not tested on Catalina yet.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **DrawCraft** in the list and press **Build**. The first build takes a while.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

No change to the source code. Only the minimum macOS version is lowered to 10.15. The command line tool `drawcraft-cli` is inside the app.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
