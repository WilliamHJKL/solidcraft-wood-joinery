Woodworking joints for SolidCraft, as a command plugin. This version makes the joints work in a design set to inches. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.68.0 and 0.69.1. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.23.1.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs (`examples-joints.zip`) and the guides (`joint-sheets-wood-joinery.pdf`, `fiches-assemblages-bois.pdf`) are those of 0.23.1.

## Fixed

- **Designs in inches** ([#9](https://github.com/WilliamHJKL/solidcraft-wood-joinery/issues/9)). The plugin gave SolidCraft its sizes as bare numbers, and SolidCraft reads a bare number in the design's unit. In an inch design every box, hole and shift came out 25.4 times too big: most joints were refused, and some were cut in the wrong place. Every length now goes with its unit, so a joint is the same in a design in millimetres or in inches. The fields of the windows were already shown in the design's unit, and they still are.

## Tested

The unit tests pass. The end-to-end checks (`tests/check.py`, 270 checks, all 13 joints) pass on SolidCraft 0.68.0 and 0.69.1, in a design in millimetres and, with the new `--inch` option, in a design in inches.
