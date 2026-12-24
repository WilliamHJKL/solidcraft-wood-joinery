Woodworking joints for SolidCraft, as a command plugin. This version repeats a joint on many pairs of boards in one run, and places dowels, screws and biscuits by their distances from the edges, the 32 mm system included. Both come from [@ihartred-cpu](https://github.com/ihartred-cpu) (#11), the first contribution to the plugin from outside: thank you. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.55.0 and 0.71.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.24.1.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

This is the first release whose packages are built by GitHub Actions from the tag, with a build attestation. Check a downloaded package with `gh attestation verify wood-joinery-fr.zip --repo WilliamHJKL/solidcraft-wood-joinery`.

## New

- **Repeat joint** (ribbon, and **Repeat…** under the Joints panel). Make a joint once with its own form, then pick the first boards (a bottom, a top, fixed shelves) and the second ones (the two sides): each first board gets the same joint with each second board it touches.
  - One folder, one panel row and one record per pair, so Edit, Replace, Delete and Update joints work on each. One undo removes the whole run.
  - A pair that already has this kind of joint is left alone: after adding a shelf, run the same repeat again.
  - Screws picked the other way round (a shelf, then its side) are swapped, so they go through the side into the shelf's edge, and the log names the pair.
  - If the joint does not fit one pair, the message names it and nothing is changed.
  - It is a long job, as Update joints: a very large run makes what fits and says how many are left.
  - Every joint between two boards can be repeated; a groove, cut in one board, cannot.
- **Distances from the edges** for dowels, screws and biscuits: the first one from the front edge, the last one from the back edge, and either a max pitch or a **fixed step**. A step of 96 with 37 from the front gives the 32 mm system: 37, 133, 229… on a 597 mm side, the rest left at the back. The grid is that of the board bored in its face, so a shelf set back in a side stays on the side's grid. The front edge is the end at the smallest X, Y or Z; tick *Front edge on the far side* for the other end.
  - Left empty, nothing changes: the count spreads them as before, in your designs and scripts.
  - A step or a max pitch over 800 mm is refused: in an inch design a bare 96 is 96 inches. Type `96 mm`.

## Fixed

- **The Joints panel on a design with many parameters.** With some 300 user parameters, as in a kitchen, the panel could run out of fuel and show an error. It now reads them about twice as cheaply, and past about 300 KB of parameters it asks you to press Refresh instead. In a large design last changed with 0.24.1, it says so until the next run that changes the joints.
- **Screws picked the wrong way round:** the message now says to swap the two boards, or that swapping would not help.
- French: « Cliquez **sur** Actualiser ».
