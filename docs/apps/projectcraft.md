# ProjectCraft on macOS 10.15 Catalina (Intel)

Source code: [UCSLabs/projectcraft](https://github.com/UCSLabs/projectcraft)

Made by [UCSLabs](https://github.com/UCSLabs) (not the storytold account). License: MIT or Apache-2.0.

ProjectCraft is a project planner: a task sheet with a Gantt chart, links between tasks, working calendars, the critical path, resources, baselines and reports. It saves its own `.projectcraft` files and Microsoft Project XML, imports `.mpp` and `.mpt` files (2007 and later), Excel and CSV, and exports to Excel, CSV and PDF. It is at an early stage (pre-alpha, no release yet). Its official macOS build needs macOS 11. This page explains how to get ProjectCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with its developer.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **ProjectCraft** in the list and press **Build**. The first build takes a while.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

`install.sh` lowers the minimum macOS version from 11.0 to 10.15. `patches/projectcraft.patch` sets the file-dialog library `rfd` back from 0.18 to 0.17.2 (`Cargo.toml` and `Cargo.lock`): version 0.18 needs the framework UniformTypeIdentifiers, which macOS 10.15 does not have. The app is built from the current state of the main branch and can be unfinished.

## Tested

Builds and runs, basic tests. Resizing the window is very slow. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Double-clicking files in Finder

The app declares no file types yet, so macOS does not link `.projectcraft` files to it. Opening one with ProjectCraft by hand shows "The document ... could not be opened. ProjectCraft cannot open files of this type." Open the file from inside the app.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
