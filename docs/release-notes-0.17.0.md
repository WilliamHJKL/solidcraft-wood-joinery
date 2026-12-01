Woodworking joints for SolidCraft, as a command plugin. In this version the Joints panel follows the design by itself and shows which joints need an update. It can also replace a joint by another kind, or delete one.

## Install

You need the SolidCraft desktop application, **version 0.53.0 or later** for everything. On 0.51.2 and 0.52, everything works but two things of the Joints panel: it does not follow the design by itself, and its Edit, Replace and Delete buttons take the boards selected in the view, not the row you picked. On 0.51.0 and 0.51.1 the Joinery workspace is missing too. On SolidCraft 0.46 to 0.49, install [v0.13.0](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.13.0) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. The plugin asks for one more capability than 0.16.0: `design@0.1`, which lets SolidCraft tell the Joints panel that the design changed. It also reads the user's parameters (`parameters.list`).
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints. In a design last saved with 0.16.0 or earlier, click **Update joints** once: from then on the panel follows the design by itself.

## New

- **The Joints panel follows the design** (SolidCraft 0.53 and later). Open a design, change a parameter, undo: the list and each joint's state follow, with no click. SolidCraft gives this little time, so on a design of some forty bodies or more the status line only says *Changed: press Update joints. Refresh shows which joints.*; above 60 joints, only the status line follows.
- **Each joint's own state.** A joint reads *to update* when one of its boards changed since it was made: a parameter, a board moved or cut. The others stay *made*. Before, the panel could only say that something had changed.
- **Replace…** changes a joint's kind on the same boards: a dovetail becomes a mortise and tenon, a tenon becomes dowels. Pick the joint, click Replace…, pick the new kind. That kind's form opens with the two boards filled in. Apply: the old joint goes, the boards are as they were before it, and the new joint takes its place in the list.
- **Delete** takes a joint away: its folder leaves the timeline, its boards are as before it, and the plugin forgets it. One undo brings it back.
- **Edit, Replace… and Delete buttons** above the table act on the row you picked (SolidCraft 0.53). They are also in the ribbon's Joints list and in the Joinery workspace.

## Changed

- Refresh now checks each joint's boards, as well as whether its folder is still in the timeline. Its reply gives scripts and agents each joint with its state, and the status line.
- A script can replace a joint at once: `{"joint": "Rail / Stile", "with": "dowels", "settings": {"count": 3}}`, or delete one: `{"joint": "Rail / Stile"}`.

Joints, sizes, forms and results are the same as in 0.16.0.

## Tested

On SolidCraft 0.53.0, 0.52.0, 0.51.2 and 0.51.1: 110 unit tests and 221 end-to-end checks from the command line. These include the panel's states before and after a parameter change and after an update, replace and delete with their undo, and the design listener within the 1,000,000 fuel SolidCraft 0.53 gives it, on 60 grooves and on a design of 47 bodies. On 0.53.0: 13 joints in 12 orientations each. In the 0.53.0 app, French package, on a box of eight joints: the panel filled itself after an update and followed a change of length, Replace… turned a box joint into dowels from a picked row, and Delete removed another.
