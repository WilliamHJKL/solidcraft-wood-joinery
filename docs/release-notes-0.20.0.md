Woodworking joints for SolidCraft, as a command plugin. This version brings three rules closer to French woodworking practice: dovetails now follow a cabinetmaker's or a joiner's layout, the thin-cheek warning of the mortise and tenon follows the rule of thirds, and thin boards get 5 mm dowels. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.62.0, 0.63.0 and 0.64.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same capabilities as 0.19.0.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs (`examples-joints.zip`) are made again: `dovetail.sc` shows a cabinetmaker's layout, a half-blind one, and a joiner's layout in place of the four tails. The guides (`joint-sheets-wood-joinery.pdf`, `fiches-assemblages-bois.pdf`) are made again on SolidCraft 0.63.0: the ribbon in three lists, the Layout field of the dovetails, and new screenshots.

## New

- **Dovetails: a cabinetmaker's or a joiner's layout.** The Dovetails window has a new **Layout** field.
  - **Cabinetmaker** (*ébéniste*), the default. The module `a` is a fifth of the tail length: the pin board, less the lap. Pins are `a` wide at their narrow end and `3a` at their base, so the slope is 1:5 (about 79°); the edge pins are `2a` and `3a`. There are `(L - 3a) / (e + a)` tails, rounded down, `L` being the width and `e` the pin board. Two 18 x 100 mm boards get four tails between 3.6 mm pins.
  - **Joiner** (*menuisier*). The cube rule: an even number of divisions about one board thickness wide, tails and pins as wide as each other at mid-length, a half pin at each edge, a slope of 1:6. The same boards get three tails between 13.7 mm pins.

  The number of tails, the slope and the pin width can still be set by hand. Empty, the slope is 5 for a cabinetmaker and 6 for a joiner.

## Changed

- **Dovetails made by an earlier version change** when you run Update joints: until 0.19, the plugin laid them out its own way, one tail every two and a half thicknesses between pins half a thickness wide, at 1:6, which neither practice uses. They are now laid out as a cabinetmaker would, unless the joint set its tails and pins by hand; the slope stays the one they were made with, 1:6 when the window filled it in. To keep the old look, edit the joint, choose the joiner's layout, and give its number of tails, a slope of 6 and a pin width of half the board: that is the layout of 0.19 exactly.
- **Thin mortise cheeks.** The mortise and tenon warned of any mortise cheek under 8 mm. A tenon at a third of the wood, the usual rule and the default, leaves cheeks of a third too: every stile under 24 mm was warned of, though made by the rule (a 20 mm leg with an 8 mm tenon keeps 6 mm cheeks). It now warns when a cheek is thinner than the tenon, or than a quarter of the stile when that is less. A thick tenon against one face still gets the warning.
- **Dowels in thin boards.** The default dowel was the largest of 6, 8, 10 and 12 mm that is at most half the thinner board. Between 11 and 12 mm, none fitted, and the plugin took a third of the board: a 3.7 mm dowel, a size nobody sells. 5 mm dowels are now in the list: an 11 mm board, the thinnest taken, gets a 5 mm dowel with 3 mm of wood on each side.

Other joints, sizes, forms and results are the same as in 0.19.1.

## Tested

129 unit tests, among them the worked example of the course (a 120 x 20 mm drawer front with a 5 mm lap: a = 3 mm, four tails), and the end-to-end checks from the command line on SolidCraft 0.62.0, 0.63.0 and 0.64.0 (239 checks), with new checks of both layouts, of an unknown layout refused, and of a thin cheek still warned of. `plugin check` passes on both packages.
