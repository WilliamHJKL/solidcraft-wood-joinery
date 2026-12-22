Woodworking joints for SolidCraft, as a command plugin. This version works in inches in a design set to inches: the sizes it picks itself go to inch steps, and its messages give inches. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.55.0, 0.64.0, 0.68.0 and 0.69.1. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.23.2.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs (`examples-joints.zip`) and the guides (`joint-sheets-wood-joinery.pdf`, `fiches-assemblages-bois.pdf`) are those of 0.23.1: they are in millimetres, and this version makes the same joints in millimetres.

## New

- **Sizes in inch steps.** In a design set to inches (or feet), a size you leave empty goes to the steps a workshop uses:
  - a tenon or a tongue a third of the board, cut down to the sixteenth of an inch: a 1/4 in tenon in a 3/4 in rail, for a 1/4 in chisel;
  - a blind tenon three quarters of the stile, to the quarter inch: 1 1/4 in in a 1 3/4 in leg;
  - dowels of 1/2, 3/8, 5/16 or 1/4 in, five diameters long to the quarter inch: 3/8 x 2 in in 3/4 in stock;
  - a groove 1/4 in wide at most and 5/16 in deep, a housing a third of the side to the sixteenth, a tongue 3/8 in deep at most;
  - screws to the quarter inch, pilot holes to the 1/64 in, pegs of 5/16 or 1/4 in, wedges of 1/8 in.

  A size you type is never rounded. Dominos and biscuits keep their metric sizes, which are the same everywhere, and so do the glue reliefs.
- **Messages in inches.** In such a design, the plugin's errors and warnings give their lengths in inches: "thickness (1 in) must be less than the rail thickness (0.75 in)".
- In a design in millimetres nothing changes: the same sizes, the same messages.

## Tested

The unit tests pass. The end-to-end checks (`tests/check.py`, 285 checks) pass on SolidCraft 0.55.0, 0.64.0, 0.68.0 and 0.69.1. A new part of them runs in designs set to inches: the joints whose sizes stay metric come out the same as in millimetres, the others take the inch sizes above, and the messages give inches. It replaces the `--inch` option of 0.23.2.
