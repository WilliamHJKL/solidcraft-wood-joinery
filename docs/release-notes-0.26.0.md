Woodworking joints for SolidCraft, as a command plugin. This version puts Festool Dominos across a miter, square to the cut, and stops Loose tenon from placing Dominos beside a miter. Both come from [@ihartred-cpu](https://github.com/ihartred-cpu)'s report (#12): thank you. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.55.0 and 0.71.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.25.0.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The packages are built by GitHub Actions from the tag, with a build attestation. Check a downloaded package with `gh attestation verify wood-joinery-fr.zip --repo WilliamHJKL/solidcraft-wood-joinery`.

## New

- **Dominos across a miter.** Miter has a *Festool Dominos across the cut* field, in place of a spline. Each Domino stands square to the cut, half its length in each board, as the DF 500 or DF 700 cuts it into a mitered face. Each mortise keeps 2 mm of wood towards the faces.
  - In a frame lying flat, the row runs along the cut, the Dominos at mid-thickness, clear of both tips. Festool's stool top, 60 x 20 rails, takes two 5 x 30 Dominos, 15 mm deep in each rail.
  - In a mitered box, the row runs up the corner, the Dominos across the middle of the cut. A 22 mm miter takes 4 x 20 Dominos; a longer one is refused, with the longest that fits.
  - *Number of Dominos*: empty, as many as fit along a frame's cut, or one every 120 mm or so up a box's corner. At most 8.
  - *Second mortise width*: tight by default, as Festool cuts a frame; medium or wide widen the second board's mortises along the row.
  - The Dominos are bodies too, unless you untick it. A Domino with a spline is refused.

## Fixed

- **Loose tenon after a miter.** It placed its tenons by the boards' boxes, which overlap at a mitered corner: along the inner edge of one rail, with closed pockets in the other. It now refuses two boards that a miter made by the plugin already joins, and says to give the miter Dominos, a spline or keys.
