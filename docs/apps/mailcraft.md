# MailCraft on macOS 10.15 Catalina (Intel)

Source code: [UCS-Care-Group/mailcraft](https://github.com/UCS-Care-Group/mailcraft)

MailCraft is the mail, calendar, contacts and tasks app, part of the Craft app family. Officially the Craft apps need macOS 11 or newer. This page
explains how to get MailCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the
unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with the ArtCraft team.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **MailCraft** in the list and press **Build**. The first build takes 30 minutes or more.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

The app is built from the source code of [UCS-Care-Group/mailcraft](https://github.com/UCS-Care-Group/mailcraft) (not made by the storytold account).

`patches/mailcraft.patch`: MailCraft 0.19.0 uses the file-dialog library `rfd` 0.18, which needs a part of macOS 11 (UniformTypeIdentifiers). The patch uses version 0.17.2 instead.

## Tested

The app starts and runs. No mail account was set up, so the mail functions are not tested. A source build has no Google sign-in (the project adds that registration only to its own releases); other account types are not affected. Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
