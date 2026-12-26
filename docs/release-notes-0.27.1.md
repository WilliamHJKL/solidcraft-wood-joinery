Woodworking joints for SolidCraft, as a command plugin. This version follows a board renamed in the navigator. It needs SolidCraft 0.62.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.62.0 or later**. Checked on SolidCraft 0.62.0 and 0.73.0. On SolidCraft 0.55 to 0.61, install [v0.26.2](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.26.2) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for two commands more than 0.27.0: `timeline.inspect`, to read which boards a joint's features act on, and `timeline.rename_group`, to rename a joint's folder.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints, and scripts keep working.

The packages are built by GitHub Actions from the tag, with a build attestation. Check a downloaded package with `gh attestation verify wood-joinery-fr.zip --repo WilliamHJKL/solidcraft-wood-joinery`.

## Fixed

- **A board renamed in the navigator.** A joint keeps its boards by name, and SolidCraft's features follow a renamed body while the joint did not: its folder kept the old name, and Update joints stopped, as no body had that name any more. Now:
  - the Joints panel shows the board under its new name at once, and the joint stays *made* when nothing else changed;
  - the next run of the plugin that changes the joints (Update joints, a new joint, Edit, Replace, Repeat, Delete) gives the joints the new name and renames their folders;
  - a board renamed and changed at once is found by the boards the joint's own features act on, and the update makes the joint on it.

  The panel cannot rename the folders by itself: SolidCraft does not let a listener or Refresh change the design.
