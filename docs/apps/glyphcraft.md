# GlyphCraft on macOS 10.15 Catalina (Intel)

Source code: [Mapa404/glyphcraft](https://github.com/Mapa404/glyphcraft)

Made by [Mapa404](https://github.com/Mapa404) (not the storytold account). License: MIT.

GlyphCraft is a font editor: you draw each glyph with Bézier curves, set spacing and kerning, work with masters and interpolation, and export OTF, TTF, WOFF and variable fonts. It is a community app in the style of the Craft apps. Officially it targets macOS 11 or newer. This page explains how to get GlyphCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with its developer.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **GlyphCraft** in the list and press **Build**. The project is small, so the build is quick.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

No change to the source code. The project assembles its app with its own script for macOS 11; `install.sh` writes a small script that does the same steps (build for Intel, icon, `Info.plist`, signing) with the minimum macOS version lowered to 10.15. The app draws with OpenGL, which Catalina has.

## Tested

The app builds and starts. Saving a project and exporting a font work, and projects open with **File > Open**. Other functions are not tested. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Known issue: double-clicking files in Finder

GlyphCraft's project files (`.tipo`) are not linked to the app by macOS: in the Finder choose Get Info > Open with > GlyphCraft once. A double-click then starts the app but shows "The document ... could not be opened. GlyphCraft cannot open files of this type." Opening the same file with **File > Open** works. This is probably a limit of the app itself, not of the Catalina build.

## Built from the main branch

There is no release yet, so GlyphCraft is built from the current state of the main branch, which can be unfinished. The author says the app is in development (0.1.0) and recommends checking exported fonts in another program before final use.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
