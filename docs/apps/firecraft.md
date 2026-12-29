# FireCraft on macOS 10.15 Catalina (Intel)

Source code: [aliasfoxkde/FireCraft](https://github.com/aliasfoxkde/FireCraft)

Made by [aliasfoxkde](https://github.com/aliasfoxkde) (not the storytold account). License: Apache-2.0.

FireCraft is a raster and vector editor in the style of Adobe Fireworks, which works with `.fw.png` files. There is no official macOS download at the moment. This page explains how to get FireCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with its developer.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **FireCraft** in the list and press **Build**. The first build takes a long time.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

- FireCraft is written for the Ctrl key. While building, `install.sh` switches the shortcuts, menus and hints to the **Command** key (Redo is Cmd+Shift+Z or Cmd+Y). Menus stay inside the window, as upstream designed them.
- `patches/firecraft.patch` switches off the default macOS menu bar entries. Without this, Cmd+Q quits at once and unsaved work is lost; now FireCraft asks first. As a side effect Cmd+H does not hide the app, it switches View > Edges. Quitting from the Dock menu still does not ask.
- `install.sh` writes its own package script. It builds the editor from the `app/` folder (the one upstream releases for Windows and Linux) and `firecraft-cli` for Intel, takes the icon from the project's picture and sets the minimum macOS version to 10.15.

## Good to know

- To get a new version, build it again with Craftalina. The update button inside FireCraft looks for a macOS download that does not exist and then only opens the download page.
- Open files from inside FireCraft. The app does not register any file types, so double-clicking a file in Finder does not open it.

## Tested

Builds and runs, basic tests; Cmd+Q asks about unsaved changes, quitting from the Dock menu does not. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
