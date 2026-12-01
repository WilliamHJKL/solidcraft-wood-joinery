Woodworking joints for SolidCraft, as a command plugin. In this version a groove can follow the panel that goes in it, and a housing can have a clearance.

## Install

You need the SolidCraft desktop application, **version 0.53.0 or later** for everything. On 0.51.2 and 0.52, everything works but two things of the Joints panel: it does not follow the design by itself, and its Edit, Replace and Delete buttons take the boards selected in the view, not the row you picked. On 0.51.0 and 0.51.1 the Joinery workspace is missing too. On SolidCraft 0.46 to 0.49, install [v0.13.0](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.13.0) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same capabilities as 0.17.0.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

## New

- **A groove that follows its panel.** The Groove form has two new fields after Face: **Panel that goes in** and **Clearance with the panel** (0.2 mm when empty). Pick the panel, for example a plywood drawer bottom: the groove is the panel's thickness plus the clearance, centred on the panel unless you type an offset. The joint keeps the panel's name, not its size. When the panel changes thickness or moves, the Joints panel shows the groove *to update*, and **Update joints** makes it again at the new thickness and place. A panel flush with an edge of the face makes a rabbet. Give the width or the panel, not both. A panel that does not reach the face is refused: choose the face it goes into.
- **A clearance around a housed shelf.** The Housing form has a **Clearance around the shelf** field. The housing in the side is that much wider, half on each side of the shelf; the shelf keeps its thickness. Empty is 0, as before, so housings you made already do not change when you update them. A sliding dovetail housing takes no clearance.

## Changed

- A slope 1:N has no unit: a wrong one now says "expected a number", not "a number of millimetres".
- The repository checks every pull request: the unit tests, clippy on the native and wasm builds (English and French), and the packages.

Other joints, sizes, forms and results are the same as in 0.17.0.

## Tested

On SolidCraft 0.53.0, 0.52.0, 0.51.2 and 0.51.1: 118 unit tests and 229 end-to-end checks from the command line. The new ones: a 12 mm panel gives a 12.2 mm groove centred on it; a clearance of 0.5; the joint keeps the panel's name; a panel going from 12 to 11.6 mm marks its groove to update, and the update makes the same groove as one made at 11.6; a width and a panel together, and a panel away from the face, are refused; a housing with a 0.4 mm clearance; a clearance on a sliding dovetail is refused. In the 0.53.0 app, French package, with the mouse: the two groove fields show after Face, the preview sits under the panel, and the groove removes the expected volume.
