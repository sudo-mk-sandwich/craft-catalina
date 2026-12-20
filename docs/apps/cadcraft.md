# CADCraft on macOS 10.15 Catalina (Intel)

Source code: [storytold/cadcraft](https://github.com/storytold/cadcraft)

CADCraft is the CAD and drafting app, part of the Craft app family. Officially the Craft apps need macOS 11 or newer. This page
explains how to get CADCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the
unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with the ArtCraft team.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **CADCraft** in the list and press **Build**. The first build takes 30 minutes or more.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

`patches/cadcraft.patch` sets the file-dialog library `rfd` back from 0.18 to 0.17.2 (`Cargo.toml` and `Cargo.lock`). Version 0.18 needs the framework UniformTypeIdentifiers, which macOS 10.15 does not have; the build stopped at the link step with "framework not found UniformTypeIdentifiers". Version 0.17.2 does not need it. The rest of the app is built unchanged.

## Tested

Builds, starts, basic tests. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Double-clicking files in Finder

In the current version, opening a file by double-click works. Older versions showed "The document ... could not be opened"; that was fixed upstream.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
