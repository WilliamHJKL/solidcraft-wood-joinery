Woodworking joints for SolidCraft, as a command plugin. This version changes nothing in the plugin: it adds the listing file for the [SolidCraft Workshop](https://workshop.solidcraft.io), so the plugin can be found and installed from there. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.64.0 and 0.68.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.23.0.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs (`examples-joints.zip`) and the guides (`joint-sheets-wood-joinery.pdf`, `fiches-assemblages-bois.pdf`) are new: made again on SolidCraft 0.68.0 with this version.

## New

- **The guides and the demo designs, made again.** Their screenshots are of SolidCraft 0.68.0 and this version. The Mortise and tenon sheet tells the default haunch, the 75 mm rule for twin tenons, the flared mortise of a wedged tenon and the warnings. In `mortise-tenon.sc`, the 70 mm rails now have one tenon each, as 0.22.1 makes them, where they had twin tenons.
- **A listing for the SolidCraft Workshop.** `solidcraft-workshop.json`, at the root of the repository, describes the plugin for the Workshop: the English package, the README as description and its pictures. The French package stays on this page.

## Tested

The joints are those of 0.23.0: the unit tests and the end-to-end checks pass on SolidCraft 0.64.0 and 0.68.0.
