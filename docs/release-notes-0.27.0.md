Woodworking joints for SolidCraft, as a command plugin. This version makes the forms easier to read for people new to 3D or to woodworking: words instead of codes, sections, pictures, a list of the design's joints. It needs SolidCraft 0.62.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.62.0 or later**. Checked on SolidCraft 0.62.0 and 0.73.0, and seen in the 0.71.0 window. On SolidCraft 0.55 to 0.61, install [v0.26.2](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.26.2) instead: the same joints, with the older forms.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.26.2, and for the `dialog` capability: the forms that name a joint ask the plugin for the list of joints.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints, and scripts keep working: they send the same values as before.

The packages are built by GitHub Actions from the tag, with a build attestation. Check a downloaded package with `gh attestation verify wood-joinery-fr.zip --repo WilliamHJKL/solidcraft-wood-joinery`.

## New

- **Words in every list.** The choices show what they mean, "Haunched, blind", "Flush with the face nearer the origin", "Right", "Left to right", "4 × 20 (DF 500)", in English or in French, instead of codes such as `haunched`, `+x` or `4x20`. Scripts still send the codes.
- **Sections.** Each form starts with its **Boards**, then the joint's own sizes. What is seldom needed is folded: **Spacing** for dowels, biscuits and screws, **Pegs** for a tenon, and **Fine settings** (clearances, glue relief, the bodies added) in every form.
- **Short titles, tooltips and help links.** Each field has a short name; its tooltip says what it does and what an empty field means. "More about this field" opens the README at the right place, in the package's language.
- **Pictures.** The tenon's variants and the dovetail layouts show a picture of each in their list.
- **A list of the design's joints** in Edit, Replace, Repeat and Delete, in place of typing part of a folder name. Its first choice is the joint of the boards selected, or of the row picked in the Joints panel.
- **Run buttons that say what they do**: "Make the joint", "Edit", "Replace", "Repeat", "Delete", "Update".
- **Dominos by the board thickness** in a miter: the biggest Domino at most a third of the thinner board thick whose row fits the cut. An 18 mm box gets a 4 × 20. The reply names the size picked.

## Changed

- **The ribbon** of the Model tab has the same five groups as the Joinery workspace: Tenons, Grooves, Corners, Dowels and screws, Joints. Refresh the Joints panel, last in Joints, has an icon of its own.
- **Move the first board into place** is the new name of "Align the boards first", and says which board moves.
- **The second Domino mortise's tooltip** says why its default differs: medium for a loose tenon, tight for a miter's frame.
- The plugin needs **SolidCraft 0.62.0**.
