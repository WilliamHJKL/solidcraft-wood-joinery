Woodworking joints for SolidCraft, as a command plugin. This version opens the Joints panel again when you enter the Joinery workspace, on SolidCraft 0.63. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.57.0, 0.62.0 and 0.63.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same capabilities as 0.19.0.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs (`examples-joints.zip`) and the guides (`joint-sheets-wood-joinery.pdf`, `fiches-assemblages-bois.pdf`) of 0.19.0 are attached again. The guides still show the ribbon of 0.18, with a separate Tenon button.

## Fixed

- **The Joints panel in the Joinery workspace.** On SolidCraft 0.63, entering the Joinery workspace showed the joint buttons but not the Joints panel, and the status line said "the hook entry panel-refresh must accept {"workspace": <id>}". SolidCraft checks what it gives the workspace's entry hook against that entry's inputs, and Refresh the Joints panel declared none. It now accepts that input, which its window does not show, and the hook opens the panel itself: SolidCraft 0.63 no longer opens the panels a plugin workspace lists. On older versions the panel opened anyway; nothing changes there.

Joints, sizes, forms and results are the same as in 0.19.0.

## Tested

125 unit tests, and the end-to-end checks from the command line on SolidCraft 0.57.0, 0.62.0 and 0.63.0, with a new check that the workspace hook accepts its input. In the 0.57.0 and 0.63.0 apps, French package: entering the Joinery workspace opens the Joints panel without an error, and Refresh the Joints panel still opens its window with no field.
