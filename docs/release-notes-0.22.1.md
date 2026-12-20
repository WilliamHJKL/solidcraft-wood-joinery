Woodworking joints for SolidCraft, as a command plugin. This version keeps a tenon under 75 mm wide in one piece, as reported in [#8](https://github.com/WilliamHJKL/solidcraft-wood-joinery/issues/8). It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.64.0 and 0.68.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.22.0.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs (`examples-joints.zip`) and the guides (`joint-sheets-wood-joinery.pdf`, `fiches-assemblages-bois.pdf`) are the ones of 0.20.0.

## Fixed

- **Twin tenons in a narrow rail** ([#8](https://github.com/WilliamHJKL/solidcraft-wood-joinery/issues/8)). A tenon more than 6 times as wide as it is thick was split into twin tenons, whatever its width: with the default tenon, a third of an 18 or 22 mm rail, a 60 mm haunched rail got two small tenons instead of one 48 mm tenon. Twins are for wide rails: a tenon is now split only when it is over 6 times its thickness **and** over 75 mm wide. The warning of a tenon still too wide follows the same rule.

Update joints makes such twin tenons again as one tenon in your designs. Other joints, sizes, forms and results are the same as in 0.22.0.

## Tested

142 unit tests, and the end-to-end checks from the command line on SolidCraft 0.64.0 and 0.68.0 (266 checks), with a new check of a 48 mm tenon in a 60 mm haunched rail. `plugin check` passes on both packages.
