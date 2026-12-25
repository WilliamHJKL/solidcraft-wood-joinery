Woodworking joints for SolidCraft, as a command plugin. This version sets the Dominos of a flat frame's miter nearer the heel, so narrower frames take them, and is checked up to SolidCraft 0.72.0. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.55.0 and 0.72.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.26.1.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The packages are built by GitHub Actions from the tag, with a build attestation. Check a downloaded package with `gh attestation verify wood-joinery-fr.zip --repo WilliamHJKL/solidcraft-wood-joinery`.

## Changed

- **Dominos across a flat frame's miter.** A mortise runs from the cut towards the outer edges of the rails. Towards the outer tip it keeps its depth and 2 mm of wood, square to the edges, as before; towards the heel, the inner corner, it goes away from the inner edges, so it now keeps only 2 mm from them, where it kept its depth and 2 mm.
  - The row gains some 14 mm towards the heel. A frame of 30 mm rails, refused until now, takes a 5 x 30.
  - By default, half a Domino's width of wood is kept between two. Festool's stool top, 60 x 20 rails, keeps its two 5 x 30, 3.7 mm nearer the heel; three fit when you ask for them.
  - Rails of two widths: the narrower one sets the walls.
  - A miter already made keeps its Dominos until it is made again, by Edit a joint or by an update after its boards change. Mitered boxes are unchanged.

## Fixed

- **A record too large for one design** is now refused before anything is written, with a clear message, instead of an error from SolidCraft. It would take a few thousand joints in one design.
