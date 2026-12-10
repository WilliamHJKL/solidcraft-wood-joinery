Woodworking joints for SolidCraft, as a command plugin. This version gives a clearer message when a board is in a component that was turned, on SolidCraft 0.60. It needs SolidCraft 0.55.0 or later.

## Install

You need the SolidCraft desktop application, **version 0.55.0 or later**. Checked on SolidCraft 0.57.0, 0.59.0 and 0.60.2. On SolidCraft 0.50 to 0.54, install [v0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) instead.

1. Download `wood-joinery-en.zip` (English) or `wood-joinery-fr.zip` (French) below. Do not take the "Source code" archives, and do not unzip the file.
2. In SolidCraft, open Preferences › Extensions. If an older version is installed, click Remove on its card first.
3. Click Install plugin… and pick the file. It asks for the same capabilities as 0.18.2.
4. Restart SolidCraft.

Install one package only. Both have the same plugin id. Your designs keep their joints.

The demo designs (`examples-joints.zip`) and the guides (`joint-sheets-wood-joinery.pdf`, `fiches-assemblages-bois.pdf`) of 0.18.2 are attached again.

## Fixed

- **A board in a turned component.** On SolidCraft 0.60, a joint on a board inside a component that was turned or moved is refused with "the joint would cut … in two pieces", where earlier versions said it "did not land". The joint is still refused and nothing is changed, but that message only said to check which board is first. It now also says what to do about the component: activate the top component, or turn the body itself and not its component.

Joints, sizes, forms and results are the same as in 0.18.2.

## Tested

120 unit tests, and 229 end-to-end checks from the command line on SolidCraft 0.57.0, 0.59.0 and 0.60.2. In the 0.60.2 app, French package of 0.18.2: the Joinery workspace, the Joints panel, Update joints after a parameter change, the panel after saving and reopening, and the joint forms in the docked feature card.
