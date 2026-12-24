Woodworking joints for SolidCraft, as a command plugin. This version fixes the Dominos of a mitered box in thin boards, adds a key width field to the scarf joint, and checks every package in a real SolidCraft before it is published. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.55.0 and 0.71.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.26.0.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The packages are built by GitHub Actions from the tag, with a build attestation. Check a downloaded package with `gh attestation verify wood-joinery-fr.zip --repo WilliamHJKL/solidcraft-wood-joinery`.

## Fixed

- **Dominos of a mitered box in thin boards.** Half way across the cut, a mortise left too little wood towards the outer face in 18 mm boards, so Miter refused even 4 x 20 Dominos. The row now moves towards the heel (inner corner) just as far as it needs: an 18 mm box takes 4 x 20 Dominos, 2.1 mm off the middle, and a 22 mm box takes 5 x 30. The reply gives `domino_from_outer_corner_mm`. A frame lying flat is unchanged.
- **French messages.** The list of a design's bodies, given when a name is unknown, now ends in French ("et 2 autres").

## New

- **Key width of a scarf joint.** Scarf has a *Key width along the boards* field, shown when the key is on. Empty, the key is half the boards' thickness, as before.
- **Scripts and agents.** Edit, Replace, Repeat and Update joints take their extra fields (`settings`, `with`, `call_budget`) through SolidCraft's MCP tools too.
- **Checks in SolidCraft.** Each package is checked by `solidcraft-cli plugin check` and `plugin test`, with a test case for every command, on SolidCraft 0.55.0 and on the latest release, before it is published.
