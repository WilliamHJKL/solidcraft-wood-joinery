Woodworking joints for SolidCraft, as a command plugin. This patch brings back the *Joints* panel once you have closed it.

## Install

You need the SolidCraft desktop application, **version 0.51.0 or later**. On 0.50 everything works but opening a joint's form from the Joints panel. On SolidCraft 0.46 to 0.49, install [v0.13.0](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.13.0) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions (Plugins before 0.51). If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. The plugin asks for the same commands and capabilities as 0.15.0.

Install one package only. Both have the same plugin id. Your designs keep their joints.

## Fixed

- **A closed Joints panel opens again.** SolidCraft has no menu to bring back a plugin's panel. *Refresh the Joints panel*, under Joints ▾ in the ribbon's Extensions group, now opens the panel as well as filling it.

Joints, sizes, forms and results are the same as in 0.15.0.

## Tested

On SolidCraft 0.51.2: 96 unit tests, 208 end-to-end checks and 13 joints in 12 orientations each, from the command line. In the 0.51.2 app: the Joints panel closed, then *Refresh the Joints panel* from the ribbon, which opened it again.
