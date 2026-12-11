# SolidCraft on macOS 10.15 Catalina (Intel)

Source code: [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft)

SolidCraft is the 3D CAD app, part of the Craft app family. Officially the Craft apps need macOS 11 or newer. This page
explains how to get SolidCraft running on **macOS 10.15 Catalina** on an Intel Mac. It is part of the
unofficial [Craft apps for Catalina](../../README.md) project and is not affiliated with the ArtCraft team.

## Install

1. Download the newest Craftalina release from the
   [Releases page](https://github.com/sudo-mk-sandwich/craft-catalina/releases), unzip it and open it
   with right-click > Open (it is not notarized).
2. Choose **SolidCraft** in the list and press **Build**. The first build takes 30 minutes or more.
3. Craftalina offers to copy the finished app to your Applications folder.

Without Craftalina you can also use `install.sh` from Terminal; see the main README.

## What is changed for Catalina

No change. The app is built unchanged from the source code of [tangency-labs/solidcraft](https://github.com/tangency-labs/solidcraft) (not made by the storytold account).

## Tested

Basic tests (the app starts, documents can be opened and saved). Please report problems as an [issue](https://github.com/sudo-mk-sandwich/craft-catalina/issues).

## Please do not pass the build on

SolidCraft's brand, look and name are licensed separately (`LICENSE-BRAND`). Building it for yourself is allowed; distributing a build under the SolidCraft name needs the maintainers' written permission. So build it on your own Mac or in your own fork.

## Other Craft apps on Catalina

See the [full list](../../README.md#status) of apps and their status.
