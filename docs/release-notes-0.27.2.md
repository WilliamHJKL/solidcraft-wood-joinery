Woodworking joints for SolidCraft, as a command plugin. This version puts screws and dowels together in one joint. It needs SolidCraft 0.62.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.62.0 or later**. Checked on SolidCraft 0.62.0 and 0.75.0. On SolidCraft 0.55 to 0.61, install [v0.26.2](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.26.2) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.27.1.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints, and scripts keep working.

The packages are built by GitHub Actions from the tag, with a build attestation. Check a downloaded package with `gh attestation verify wood-joinery-fr.zip --repo WilliamHJKL/solidcraft-wood-joinery`.

## Fixed

- **Screws beside pins that are part of a board.** A board whose body has pins or dowels sticking out of a face was measured from the tips of the pins: the clearance hole stopped short, the countersink was cut in the air and the pilot hole was about half as deep. The screws now go by the board's faces, whatever sticks out of them.
- **Screws on a joint that already has dowels.** With as many screws as dowels, the screws fell exactly on the dowels, and the joint was refused with a message about components that had nothing to do with it. Now:
  - left to themselves, the screws go between the dowels, one between each two and one between each edge and the dowel next to it: two dowels get three screws;
  - a number of screws or distances that would put a screw on a dowel are refused, with where the screws would fall;
  - dowels that are part of one board, in their holes in the other, are no longer taken for a tenon: the boards are screwed by their faces.
