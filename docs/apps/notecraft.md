# NoteCraft on macOS 10.15 Catalina (Intel)

Source code: [AlienTechSoftware/notecraft](https://github.com/AlienTechSoftware/notecraft)

Made by [AlienTech Software](https://github.com/AlienTechSoftware) (not the storytold account). License: MIT or Apache-2.0.

NoteCraft is the notes app (notebooks, sections and pages, OneNote import), a community app by [AlienTech Software](https://github.com/AlienTechSoftware/notecraft), part of the Craft app family. Officially the Craft apps need macOS 11 or newer. This page
explains how to get NoteCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the
unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with the ArtCraft team.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **NoteCraft** in the list and press **Build**. The first build takes 30 minutes or more.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

No change to the source code. Its macOS packaging differs from the other apps', so the script handles it separately. It needs the tools `jq` and `cmake`; Homebrew does not run on Catalina, so the script fetches them itself into its build folder if they are missing (official cmake download, checked against a fixed checksum; for jq a small stand-in that reads the one value the packaging needs). Nothing is installed on your system. It then installs the Rust version the project pins, builds the Intel disk image and takes `NoteCraft.app` out of it.

## Tested

The app builds, the basic test works, and audio transcription with `whisper-cli` works. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
