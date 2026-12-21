Woodworking joints for SolidCraft, as a command plugin. This version works on the mortise and tenon: a default haunch that keeps enough wood at the end of a leg, a warning when two mortises in one leg come too close, and a flared mortise for wedged tenons. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.64.0 and 0.68.0. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same commands as 0.22.1.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs (`examples-joints.zip`) and the guides (`joint-sheets-wood-joinery.pdf`, `fiches-assemblages-bois.pdf`) are the ones of 0.20.0.

## Fixed

- **The default haunch was too narrow.** It was as wide as the tenon is thick, so a rail flush with the top of a leg left the mortise one tenon thickness from the end of the leg: 7.3 mm with a 22 mm rail. The default haunch now keeps the mortise twice the tenon thickness, and 12 mm at least, from the end of the leg, and is still a third of the rail at most. A haunch you give keeps its width.
- **The end-wood warning skipped the haunched variant.** A haunch too narrow, given by hand or held to a third of a narrow rail, is now warned of too, with its own advice: give a wider haunch.

## New

- **Two mortises too close in one leg.** Two rails into one leg at the same height, as on a table, put two mortises side by side, and long tenons left only a thin wall between them (1.3 mm with 22 mm tenons in a 45 mm leg). Before cutting, the plugin now measures the leg around the new mortise, and warns when another hollow (a mortise, a hole) is closer than half the tenon thickness, 3 mm at least. Shorten the tenons, mitre their ends, or move a rail. The measure leaves nothing in the design, and a sloping leg is not measured.
- **A flared mortise for wedged tenons** (`flare`, on by default). A wedged through mortise now flares toward the far face of the stile, as it is cut in the workshop: each side of the tenon by half the wedges' thickness put together, so 2 mm with one 4 mm wedge and 4 mm with two, from the tip of the wedges to the far face. The tenon is drawn spread by its wedges, so it fills the flared mortise, and the reply gives `flare_mm`. Turn Flared mortise off for the straight mortise of earlier versions.

## Changed

- The Haunch width field and the READMEs give the new default, and the READMEs list the five warnings of the mortise and tenon.

Update joints remakes haunched tenons with the new default haunch, unless you gave one, and wedged tenons with a flared mortise. Other joints, sizes, forms and results are the same as in 0.22.1.

## Tested

144 unit tests, and the end-to-end checks from the command line on SolidCraft 0.64.0 and 0.68.0 (270 checks), with new checks of the default haunch, of two mortises in one leg with 22 and 18 mm tenons, and of the flared mortise: its volumes, the straight mortise when turned off, and no overlap between the spread tenon and the stile. Every length field of every joint was also tried with -5, 0 and 1,000,000: none made the plugin fail, and each was refused with a reason or used as it should be. `plugin check` passes on both packages.
