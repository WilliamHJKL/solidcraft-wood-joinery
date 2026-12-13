Woodworking joints for SolidCraft, as a command plugin. This version makes a mortise and tenon on a sloping stile, such as the inner edge of a splayed leg, and groups the plugin's buttons in the Model tab into three menus. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.57.0, 0.59.0 and 0.62.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file.
4. Restart SolidCraft.

SolidCraft asks you to approve the plugin again: it now also reads the faces of the boards (the `model.faces` command), to find the edge of a sloping stile. It asks for the same capabilities as 0.18.3.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs (`examples-joints.zip`) and the guides (`joint-sheets-wood-joinery.pdf`, `fiches-assemblages-bois.pdf`) of 0.18.2 are attached again. The guides still show the ribbon of 0.18, with a Tenon button of its own.

## New

- **A mortise and tenon on a sloping stile.** The plugin used to read only the bounding boxes of the boards. On a splayed leg, it measured the tenon from the face of the leg's box, not from its edge: on a leg sloping by 6.4 degrees, the tenon went 6 to 9 mm less deep than asked, and on a rail lower down the leg it started in the air. That is why a leg had to be joined while still a straight blank, and shaped afterwards.

  The plugin now reads the faces of the two boards, so you can shape the leg first and join it afterwards:

  - The tenon still runs along the rail. Its length, and the depth of the mortise, are measured from the edge of the leg, in the middle of the rail end.
  - When the end of the rail does not follow the edge, the plugin fits the shoulder. It fills the gap under a square end, or trims an end that runs into the leg, so the shoulder lies on the edge all along. There is no triangle to draw by hand any more.
  - The reply gives `stile_slope_deg` and `shoulder_fitted`.
  - Update joints fits the shoulder again after a change.

  On square boards, the joint is the same as before. A through tenon or a bridle still needs a face square to the rail, and is refused on a sloping one. The face may slope by up to 45 degrees; the rail itself must lie along an axis.

- **Three menus in the Model tab.** The Plugins group of the Model tab now shows three drop-down buttons instead of six:
  - **Tenons and grooves**: mortise and tenon, loose tenon, groove, tongue and groove, housing.
  - **Corners, dowels and screws**: miter, half lap, scarf, box joint, dovetail, dowels, biscuits, screws.
  - **Joints**: edit, replace, delete, update joints, refresh the panel.

  The Joinery workspace keeps its own ribbon, with a large button for each joint.

## Tested

125 unit tests, and 233 end-to-end checks from the command line on SolidCraft 0.57.0, 0.59.0 and 0.62.0. The four new checks are on a leg whose inner edge slopes from Y = −98 at the top to −143 at the floor, with a 100 mm rail:

- exact volumes and no overlap;
- the slope read and the shoulder fitted;
- a through tenon refused;
- Update joints after the rail is made lower, which gives the same result as a joint made on the lower rail.

In the 0.62.0 app: the three menus and their entries, a tenon form opened from its menu, the Joinery workspace, and Update joints after a parameter change.
