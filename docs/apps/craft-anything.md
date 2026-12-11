# Craft Anything on macOS 10.15 Catalina (Intel)

Source code: [storytold/craft-anything](https://github.com/storytold/craft-anything)

Craft Anything is the tool that explores and creates software (early alpha), part of the Craft app family. Officially the Craft apps need macOS 11 or newer. This page
explains how to get Craft Anything running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the
unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with the ArtCraft team.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **Craft Anything** in the list and press **Build**. The first build takes 30 minutes or more.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

Craft Anything inspects and controls other apps and uses system functions that do not exist on macOS 10.15. To make it build, the script adds a placeholder for the missing framework `AVFAudio` and a small replacement for `CGPreflightScreenCaptureAccess` (the screen recording permission check from macOS 11; on Catalina it answers "allowed"). See `patches/craft-anything.*`.

## Tested

**Experimental.** It builds and starts. Its functions are not tested, because it needs a connected AI agent. Functions that need newer system features may be missing or fail in ways that are hard to predict. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
