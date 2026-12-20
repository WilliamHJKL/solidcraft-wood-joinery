Woodworking joints for SolidCraft, as a command plugin. This version makes the preview of the joints hidden inside the wood visible: biscuits, dowels, loose tenons and mortises are marked by orange plates while a joint window is open. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.64.0 and 0.68.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for two more commands than 0.20.0, `plugin.preview` and `appearance.assign`, which act on the open design only.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs (`examples-joints.zip`) and the guides (`joint-sheets-wood-joinery.pdf`, `fiches-assemblages-bois.pdf`) are the ones of 0.20.0.

## New

- **A preview you can see for joints inside the wood** ([#8](https://github.com/WilliamHJKL/solidcraft-wood-joinery/issues/8)). SolidCraft draws a plugin's preview on the boards as they are, opaque: biscuits, dowels, loose tenons and the mortise of a mortise and tenon lie inside them, so their preview showed nothing until Run. While a joint window is open, each of these pieces is now marked by a thin orange plate the shape of the piece, through the thinner board (the whole stile for a mortise) and 0.5 mm proud of both its faces. The plates are see-through from SolidCraft 0.68; before, they are drawn in the New Body colour. Run never makes them: the plugin asks SolidCraft whether it runs as a preview. When a joint has more pieces than the commands left in the run allow, one plate covers the whole row.

## Fixed

- **40 Dominos without their bodies** used up the 256 commands of a run and were refused, in 0.20.0 and earlier: each rounded mortise takes three. The most Dominos without their bodies is now 36; with their bodies it stays 24, and other loose tenons stay at 40.
- **A board in a turned component.** SolidCraft 0.68 places bodies in a turned component right, and the joint now comes out as on a loose board. Before 0.68 it is still refused, with the same reason.

Other joints, sizes, forms and results are the same as in 0.20.0.

## Tested

135 unit tests, and the end-to-end checks from the command line on SolidCraft 0.64.0 and 0.68.0 (251 checks), with new checks of the marks in a preview, of no mark after Run, and of previews with the most pieces one call makes (30 biscuits, 30 dowels, 24 and 36 Dominos). `plugin check` passes on both packages.
