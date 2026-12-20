Woodworking joints for SolidCraft, as a command plugin. This version follows a review of the plugin by a woodworker's eye: it refuses boards turned by an angle, warns of a mortise too near the end of a stile, bounds the slope of dovetails, and adds a wood choice, a box joint clearance and a stile without grain. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.64.0 and 0.68.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.21.0.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs (`examples-joints.zip`) and the guides (`joint-sheets-wood-joinery.pdf`, `fiches-assemblages-bois.pdf`) are the ones of 0.20.0.

## Fixed

- **Boards turned by an angle.** A joint is worked out on boards that lie along X, Y and Z. On boards turned by, say, 30 degrees, a mortise and tenon was made with its tenon in the air, and biscuits were refused with a misleading reason. Every joint now checks the faces of its boards first and refuses turned ones: make the joint before turning the boards, then turn them together. Boards turned by 90 degrees are square, and still work.

## New

- **A mortise near the end of a stile** is warned of when less than twice the tenon thickness, and 12 mm at least, is left: the short grain there may break out. Leave a horn, take a wider shoulder, or use the haunched variant, which is never warned of; nor is a bridle.
- **Dovetail slope from 1:4 to 1:10**, for dovetails and sliding dovetails. Outside the usual 1:5 to 1:8, the joint is made with a warning.
- **Wood** (`wood`), in Dovetail and Screws: any, softwood or hardwood. With the slope left empty, dovetails are cut at 1:6 in softwood and 1:8 in hardwood. Screws in softwood get a pilot hole of 0.55 of their diameter instead of 0.7. Any keeps the defaults of earlier versions.
- **Box joint clearance** (`clearance`): added to each socket between two fingers, half on each side; 0.1 to 0.2 for a machine-cut joint. Empty is 0, as before.
- **Stile without grain** (`no_grain`), in Mortise and tenon: for plywood or MDF, no warning of a mortise across the grain.
- **Clearer forms**: the shoulder and the haunch fields give their limits, a tooltip says what the pins of a dovetail are, and the tenon length says that a longer through tenon stands proud, to plane flush.

## Changed

- **Groove width left empty**: a third of the face, 6 mm at most. From an 18 mm board it is 6 mm as before; on a 12 mm board it is 4 mm. Update joints narrows such a groove in a board under 18 mm.

Other joints, sizes, forms and results are the same as in 0.21.0.

## Tested

142 unit tests, and the end-to-end checks from the command line on SolidCraft 0.64.0 and 0.68.0 (265 checks), with new checks of turned boards, of the warnings near the end and across the grain, of the slope bounds, of the wood choice and of the box joint clearance. `plugin check` passes on both packages.
