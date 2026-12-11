# StencilCraft on macOS 10.15 Catalina (Intel)

Source code: [storytold/stencilcraft](https://github.com/storytold/stencilcraft)

StencilCraft is the app for stencil, vinyl and laser cut preparation (early alpha), part of the Craft app family. Officially the Craft apps need macOS 11 or newer. This page
explains how to get StencilCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the
unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with the ArtCraft team.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **StencilCraft** in the list and press **Build**. The first build takes 30 minutes or more.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

macOS 10.15 does not have the framework UniformTypeIdentifiers and the class `UTType`, which the save and open dialogs need. A placeholder framework and a small shim (`patches/stencilcraft.shim.c`, `patches/stencilcraft.cargo-config.toml`) add simple replacements.

## Tested

Basic tests. The shortcuts Cmd+N, Cmd+O, Cmd+S and Cmd+Shift+S do nothing, while the menu entries work; this is a StencilCraft bug, not related to Catalina. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Built from the main branch

There is no stable release of this app yet, so it is built from the current state of the main branch, which can be unfinished.

## Known issue: double-clicking files in Finder

The app starts, but shows "The document ... could not be opened ... cannot open files in the ... format". Opening the same file with **File > Open** inside the app works. This is probably a bug of the app itself (the apps are still in alpha), not of the Catalina build; it has not been compared with a newer macOS.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
