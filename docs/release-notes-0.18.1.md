Woodworking joints for SolidCraft, as a command plugin. This version adds demo designs for every joint, with a guide in English and in French, and has every message of the French package in French.

## Install

You need the SolidCraft desktop application, **version 0.53.0 or later** for everything. On 0.51.2 and 0.52, everything works but two things of the Joints panel: it does not follow the design by itself, and its Edit, Replace and Delete buttons take the boards selected in the view, not the row you picked. On 0.51.0 and 0.51.1 the Joinery workspace is missing too. On SolidCraft 0.46 to 0.49, install [v0.13.0](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.13.0) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same capabilities as 0.18.0.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

## New

- **Demo designs.** `examples-joints.zip` below has two designs for each of the 13 joints. `<joint>-start.sc` has the boards of every variant in place, with no joint: make the joints yourself with the forms. `<joint>.sc` has every variant made: a haunched, through, bridle, double, pegged and wedged tenon, a groove sized by its panel, a sliding dovetail housing, half blind dovetails, and more. The sizes of the boards are design parameters: change one, then Update joints. The same files are in the `examples` folder of the repository, with the script that builds and checks them.
- **A guide, in English and in French.** `joint-sheets-wood-joinery.pdf` (English) and `fiches-assemblages-bois.pdf` (French) below take each joint step by step with the demo designs: when to use it, how to fill its form, what each variant gives, and what the common messages mean. Each is made from captures of the app in its language.

## Changed

- **French messages.** 18 messages were still in English in the French package, among them "the two boards do not touch" and "the end of the rail does not lie on a face of the stile". They are now in French, as are the messages 0.18.0 added. The package build now fails on a message with no French template.
- A groove whose panel does not reach the face says so as "the panel `Bottom`: it does not reach this face: choose the face it goes into".

Joints, sizes, forms and results are the same as in 0.18.0.

## Tested

On SolidCraft 0.53.0: 119 unit tests and 229 end-to-end checks from the command line. The demo designs: each joint changes its boards, no two bodies overlap, and after a size change Update joints makes every variant again with no overlap. In the 0.53.0 app, French package, with the mouse: each of the 13 forms filled as the guide says gives the same boards as the finished demo design.
