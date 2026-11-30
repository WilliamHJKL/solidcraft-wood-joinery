Woodworking joints for SolidCraft, as a command plugin. This version updates every joint in one run, and adds a Joinery workspace.

## Install

You need the SolidCraft desktop application, **version 0.51.2 or later** for everything. On 0.51.0 and 0.51.1 everything works but the Joinery workspace; on 0.50, opening a joint's form from the Joints panel does not work either. On SolidCraft 0.46 to 0.49, install [v0.13.0](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.13.0) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. The plugin asks for the same commands and capabilities as 0.15.1.
4. Restart SolidCraft before you enter the Joinery workspace.

Install one package only. Both have the same plugin id. Your designs keep their joints.

## New

- **Update joints in one run.** Update joints is now a long job. SolidCraft gives it at least 1,048,576 commands, so it makes every joint again in one run, however many there are. Before, an ordinary run had 256 commands, and a design with some thirty joints needed several runs. While it runs, a row in the operations panel, at the bottom right of the view, names the joint being made and fills its bar. Its red X stops the update and leaves the design as it was.
- **The Joinery workspace** (SolidCraft 0.51.2 and later). Pick *Joinery* in the workspace switcher, beside Design and Render. Its ribbon tab shows every joint as its own button, in five groups: Tenons, Grooves, Corners, Dowels and screws, Joints. The Joints panel, the browser and the timeline stay. Switch back to Design to draw or move the boards.

## Changed

- The Update joints window no longer has *Open this window again while joints are left*: nothing is left after a run. A script can still split an update with `call_budget` (for example 256); it then reads `remaining` in the reply, as before.

Joints, sizes, forms and results are the same as in 0.15.1.

## Tested

On SolidCraft 0.52.0 and 0.51.2: 96 unit tests and 209 end-to-end checks from the command line, including 60 grooves updated in one run, and in two runs with `call_budget` 256. On 0.52.0: 13 joints in 12 orientations each. In the 0.52.0 app: the Joinery workspace in the switcher, its ribbon, the panel and the timeline; the panel's Update joints on 60 grooves after a parameter change, in one run, with the result equal to the same part made at its new size; Update joints from the ribbon, with its progress bar.
