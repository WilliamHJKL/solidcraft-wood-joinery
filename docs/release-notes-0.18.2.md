Woodworking joints for SolidCraft, as a command plugin. This version fixes the Joints panel when you come back to the Joinery workspace, and needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked again on SolidCraft 0.59.0 (December 9): all tests pass, and the Joinery workspace, the Joints panel and Update joints work. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same capabilities as 0.18.1.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs of 0.18.1 are attached again (`examples-joints.zip`). The guides are updated: `joint-sheets-wood-joinery.pdf` and `fiches-assemblages-bois.pdf` now open with a chapter on joints and links (the four ways boards meet, the reference faces, which joint for which meeting), and each sheet shows its variants as close-up thumbnails.

## Fixed

- **Joints panel.** When you open the Joinery workspace, the panel now lists the joints of the open design only. Before, rows of another design could stay below them.
- **Loose tenons.** The limit of 24 Dominos per run applies only when the Domino bodies are made. Without the bodies, the limit is the same as for tenons.
- **Long updates.** Update joints keeps more host calls back for its last steps (24 instead of 8).
- A storage error while reading the panel's summary is now reported instead of being taken for a design with no joints.

## Changed

- The plugin declares SolidCraft 0.55.0 as its minimum version.
- The packages are built the same way each time: two builds from the same source give the same zip files.

Joints, sizes, forms and results are the same as in 0.18.1.

## Tested

On SolidCraft 0.57.0 and 0.55.0: 120 unit tests and 229 end-to-end checks from the command line. In the 0.57.0 app, French package: with a tenon design, then a groove design, then an empty design, the panel lists the joints of each design only when you come back to the Joinery workspace.
