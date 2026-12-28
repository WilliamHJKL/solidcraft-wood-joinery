# Wood joinery for SolidCraft

*[Version française](README.fr.md)*

A plugin for [SolidCraft](https://github.com/tangency-labs/solidcraft) that makes woodworking
joints. It has thirteen commands: **Mortise and tenon**, **Groove** (also dados and rabbets),
**Half lap**, **Dowels**, **Box joint**, **Loose tenon**, **Housing**, **Miter**, **Tongue and
groove**, **Scarf joint**, **Dovetails**, **Screws** and **Biscuits**.

Each command adds ordinary features to the timeline (boxes, cylinders, moves and cuts), in one
undo step. A design made with the plugin opens and rebuilds without it.

What it does:

- **Joints a furniture maker uses.** The mortise and tenon comes classic, haunched, through or as a
  bridle, single or twin, with wedges, pegs and drawbore. Dovetails come in a cabinetmaker's or a
  joiner's proportions, in hardwood or softwood.
- **Sizes by the rules of the trade.** Leave a size empty and the plugin works it out from the
  boards: a tenon a third of the rail, dowels to the board, a groove a third of the face. It warns
  when a joint goes against common practice: a thin cheek, a mortise near the end of a stile.
- **A Joints panel.** It lists the joints of the design. Edit one, replace it by another kind, or
  update them all after the boards have changed.
- **Millimetres or inches.** In a design set to inches, the sizes the plugin picks go to inch
  steps (a 1/4 in tenon, 3/8 in dowels) and its messages give inches.
- **In English or in French**, with a preview before each joint is made.

## Install

The plugin is also on the [SolidCraft Workshop](https://workshop.solidcraft.io/plugin/williamhjkl/wood-joinery): open its page and click **Open in SolidCraft**. The Workshop has the English package; the French one is on the releases page below.

You need the SolidCraft desktop application, version 0.62.0 or later (checked up to 0.75.0). On SolidCraft 0.55 to 0.61,
install [version 0.26.2](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.26.2): the same joints,
without the list of joints in the Edit, Replace, Repeat and Delete forms. On SolidCraft 0.50 to 0.54,
install [version 0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1):
it has the same joints, and its notes say what its Joints panel lacks before 0.53. From 0.14.0, the
plugin groups its buttons on the ribbon, which versions before 0.50 refuse. On SolidCraft 0.46 to 0.49, install
[version 0.13.0](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.13.0).
The web version runs no plugins. On SolidCraft 0.42 to 0.45, install
[version 0.10.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.10.1) of
the plugin: from 0.11.0, the forms show a field only when it applies (the haunch fields only for a
haunched tenon, for example), and SolidCraft 0.45 and earlier cannot draw such a form.

1. **Download the package.** Open the
   [latest release](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/latest) and,
   under *Assets*, download one file:
   - `wood-joinery-en.zip` for the English texts;
   - `wood-joinery-fr.zip` for the French texts.

   Do not take the two "Source code" archives: SolidCraft cannot install those. Do not unzip
   the file.
2. **Install it.** In SolidCraft, open *Preferences › Plugins*, click *Install plugin…* and
   choose the file you downloaded.
3. **Confirm.** SolidCraft shows the plugin's name, its version and what it asks for. The
   plugin asks to run thirteen SolidCraft commands: to read the design (`document.inspect`,
   `inspect.measure`, `inspect.interference`, `selection.get`), to make the joints (`solid.box`,
   `solid.cylinder`, `solid.cone`, `solid.move`, `solid.combine`), to keep each joint in its
   timeline folder (`timeline.group`, `timeline.delete`) and its settings in the design
   (`storage.get`, `storage.set`, with the `storage` capability). The `forms` capability lets
   *Edit a joint* open a joint's form filled with its settings, and the `ui` capability adds the
   docked *Joints* panel. It asks for no file, clock or network access. Accept. A new version of the plugin asks again.
4. **Find the commands.** They are in the *Plugins* group of the *Model* tab, in the same five
   buttons with a drop-down as the *Joinery* workspace: *Tenons* (mortise and tenon, loose tenon),
   *Grooves* (groove, tongue and groove, housing), *Corners* (miter, half lap, scarf, box joint,
   dovetails), *Dowels and screws* (dowels, biscuits, screws) and *Joints* (edit, replace, repeat or
   delete a joint, update joints, refresh the Joints panel). Open a design, select two boards, then choose a command.

Each form is in sections: **Boards** first, with *Move the first board into place*, then the joint's
own sizes. Sections that are seldom needed start folded: **Spacing** for dowels, biscuits and
screws, **Pegs** for a tenon, and **Fine settings** (clearances, glue relief, the bodies added) in
every form. Click a heading to open it; a folded field keeps its value. The lists of a tenon's
variants and of dovetail layouts show a picture of each. Hover a field for what an
empty field gives; *More about this field* opens its section of this page.

Install one language only: both packages are the same plugin, with the same id.

**Update.** In *Preferences › Plugins*, click *Remove* on the *Wood joinery* card, then install
the new file as above. Your designs keep their joints: they are ordinary features.

**Uninstall.** In *Preferences › Plugins*, click *Remove* on the plugin's card. The switch on
the same card turns the plugin off without removing it.

**If something goes wrong.**

- *SolidCraft refuses the file*: you took a "Source code" archive, or you unzipped the package.
  Download `wood-joinery-en.zip` or `wood-joinery-fr.zip` again from *Assets*.
- *The Plugins menu shows no command*: check that the plugin's switch is on in
  *Preferences › Plugins*.
- *A form says "This entry needs to be run from the agent or CLI"*: the plugin is older than
  0.4.3. Remove it and install the latest release.

You can also build the packages yourself (see [Build](#build)); they are then in `dist/`.

## Demo designs

The `examples` folder (and `examples-joints.zip` on the releases page) has two designs for each joint. `<joint>-start.sc` has the boards of every variant in place, with no joint: make the joints yourself with the forms. `<joint>.sc` has every variant made. The board sizes are design parameters: change one, then **Update joints**. `examples/build.py` makes them again and checks them: `python3 examples/build.py <solidcraft-cli>`.

A guide on the releases page, `joint-sheets-wood-joinery.pdf` in English and `fiches-assemblages-bois.pdf` in French, takes each joint step by step with these designs.

New to SolidCraft? [The simple table](https://solidcraft-table-simple-8d5602.gitlab.io/en/), a tutorial in English and French, goes from the sizes to the drawing: four legs, four rails and a top, the rails tenoned into the legs with this plugin.

## Choose the boards

Every command picks its boards as Extrude picks its profiles (SolidCraft 0.48 and later):

- **In the form.** The first board field is active when the form opens: click the board in the
  view or in the browser, and the field shows its name. The next field then takes the next
  click. Click a field to pick its board again; its cross empties it. A selected face or edge
  counts as its board.
- **Before the form.** Boards selected before you open the command fill the first board field.
  With both board fields empty, the command takes the two selected boards when it runs, the one
  selected first as the first board (the rail for a mortise and tenon).

For a groove, select one flat face and leave both Board and Face empty: the groove goes in that
face.

## Move the first board into place

Every joint has a **Move the first board into place** box (`align` in a script). With it on, the plugin
moves the first board into place before it cuts. The second board never moves. The move and
the joint are one undo step.

| Joint | Where the first board goes |
|---|---|
| Mortise and tenon, Dowels, Loose tenon, Housing, Tongue and groove, Screws, Biscuits | Against the second board: along its length when there is a gap that way, otherwise across the gap. Sideways, it moves only as far as it must to land on the second board. A board already in place does not move |
| Box joint, Dovetails, Miter | Its end on the second board, at the nearest end of that board, centred across the width. Each board is read by its thickness, its smallest side, so a panel may be taller than it is long. Two boards lying flat make an L: the end of the first against the edge of the second, flush with its nearest end |
| Half lap | Into the plane of the second board. The boards must already cross when seen from above |
| Scarf joint | End to end against the second board, level with it; then it slides over it by the slope |

With the box off, the boards must be in place already, and the plugin says so when they are not,
with three exceptions where the plugin brings them together by itself when they are at most
100 mm apart: a half lap of boards edge to edge or end to end, a scarf of boards end to end, and
screws between boards with their faces the same way (laid one on the other). Farther apart, tick
the box.

## Mortise and tenon

![A tenon in a leg, the leg drawn see-through](docs/mortise-tenon.png)

Select, or type the names of the rail and the stile, as the browser shows them. The plugin adds the tenon
to the end of the rail and cuts the matching mortise in the stile. The rail's bounding box then
includes its tenons, so a cut list reads the true length of the blank.

The end of the rail must touch a face of the stile before you run the command, unless you
tick **Move the first board into place**.

The form shows the words in brackets; a script gives the value in the first column.

| Joint | What it makes |
|---|---|
| `classic` (Classic, blind; the default) | A blind mortise. The tenon has a shoulder on each edge. |
| `haunched` (Haunched, blind) | A blind mortise with a short haunch, on the rail edge nearest the end of the stile. |
| `through` (Through) | A tenon through the whole stile. |
| `bridle` (Bridle) | An open slot at the end of the stile. The tongue runs the full width of the rail. |

Every size is optional, in millimetres. An empty field follows common cabinetmaking practice.
The form gives each rule in the field's tooltip, and the fixed defaults in the fields: 2 mm of
glue relief, no clearance, no offset. It shows a field only when it applies: the haunch for
`haunched`, the wedges for `through`, the peg diameter and drawbore once there are pegs. A
script that gives a hidden field has it left out. SolidCraft also checks a script's values
against the form: each board is a list of one name (`["Rail"]`), and a choice is given by its
script value, `haunched`, in every language.

| Field | Script name | Empty means |
|---|---|---|
| Tenon thickness | `thickness` | A third of the rail thickness |
| Tenon length | `length` | Three quarters of the stile, to the nearest 5 mm; the mortise is 2 mm deeper (glue relief). The whole stile for Through and Bridle; longer, the tenon stands proud, to plane flush after glue-up |
| Shoulder | `shoulder` | The cheek width, at most a fifth of the rail width. None for Bridle |
| Haunch width | `haunch_width` | Enough to keep the mortise twice the tenon thickness (12 mm at least) from the end of the stile, and at least the tenon thickness; at most a third of the rail width |
| Haunch depth | `haunch_depth` | The tenon thickness, at most 0.4 of the tenon length |
| Glue relief | `glue_relief` | 2 mm under a blind tenon |
| Clearance | `clearance` | None |
| Offset | `offset` | The tenon is centred in the rail thickness |
| Double tenon | `double` | Off. On: two tenons side by side across the rail, each a fifth of its thickness, each in its own mortise |
| Tenon position | `position` | `centre`. `low` or `high` puts the tenon level with a face of the rail (a bare-faced tenon). The stile must then be wider than the rail on that side |
| Pegs | `pegs` | 0. Otherwise 1 peg half way along the tenon, or 2 on a diagonal, at a third and two thirds of it, so they do not split the stile along one line. Each peg is a new body named `Peg 1`, `Peg 2`… |
| Peg diameter | `peg_diameter` | 6 mm, 8 mm when the tenon is 30 mm long or more |
| Drawbore | `drawbore` | 0: plain pegs. Otherwise the hole in the tenon sits that much nearer the shoulder than the hole in the stile (1 to 2 mm), so the peg pulls the joint tight as it goes in |
| Wedges | `wedges` | 0. Otherwise 1 or 2 wedges in the end of a `through` tenon, three quarters of its length deep. Each wedge is a new body named `Wedge 1`, `Wedge 2`… |
| Wedge thickness | `wedge_thickness` | 4 mm |
| Flared mortise | `flare` | On: with wedges, the mortise flares toward the far face |
| Stile without grain | `no_grain` | Off. On for plywood or MDF: no warning of a mortise across the grain |

A tenon is at most 6 times as wide as it is thick (a double tenon counts as one), unless it is
under 75 mm wide: a 48 mm tenon in a 60 mm rail stays whole. A wider rail gets twin tenons, each a third of the width left, with a stub as deep as a haunch between them:
the mortises stay short and the rail can move. Every variant but `bridle` does this, and pegs and
wedges go in each tenon. The reply then gives `twin_tenons: 2`.

The reply warns, without refusing, of five things common practice avoids: a mortise cheek thinner
than the tenon (or than a quarter of the stile, when that is less), a mortise across the grain of the stile (a rail lying flat), twin tenons still over 6
times as wide as they are thick and over 75 mm, a mortise closer to the end of the stile than twice
the tenon (12 mm at least), and a mortise less than half the tenon (3 mm at least) from another
hollow in the stile, such as the mortise of a rail on the next face of a leg. SolidCraft's plugin log shows the warnings too.

Example: an 18 x 45 mm rail against a 35 x 35 mm stile gets a 6 x 33 x 25 mm tenon in a
27 mm deep mortise.

![A double tenon held by two pegs, the leg drawn see-through](docs/pegged-tenon.png)

![A through tenon with two wedges in its end, spread into a flared mortise, the leg drawn see-through](docs/wedged-tenon.png)

A wedge fills a slot of its own shape in the end of the tenon. With wedges, the mortise flares
toward the far face of the stile, as it is cut in the workshop: each side of the tenon by half the
wedges' thickness put together (2 mm with one 4 mm wedge, 4 mm with two), from the tip of the wedges
to the far face. The tenon is drawn spread by its wedges, so it fills the flared mortise, and the
reply gives `flare_mm`. Turn `flare` off for a straight mortise.

The plugin refuses a joint it cannot make, and says why: a blind tenon that would come through
the stile, a tenon as thick as the rail, a rail that does not touch the stile, a bridle away
from the end of the stile.

### A sloping stile (a splayed leg)

The face of the stile may slope across the rail, as the inner edge of a splayed leg does: shape
the leg first, then make the joint. The plugin reads the faces of the two boards. The tenon still
runs along the rail; its length, and the depth of the mortise, are measured from the edge of the
leg in the middle of the rail end. When the end of the rail does not follow the edge, the plugin
fits the shoulder: it fills the gap under a square end, or trims an end that runs into the leg,
so the shoulder lies on the edge all along. The reply gives `stile_slope_deg` and
`shoulder_fitted`. **Update joints** fits the shoulder again after a change.

A through tenon or a bridle still needs a face square to the rail, and is refused on a sloping
one. The face may slope by up to 45 degrees; the rail itself must lie along an axis.

## Groove

![A leg with two stopped grooves](docs/groove.png)

Select, or type the name of the board and choose a face. The groove runs along the longer side of that
face, from end to end, unless you choose another **Direction**.

| Field | Script name | Empty means |
|---|---|---|
| Face | `face` | The selected face. Otherwise `+x`, `-x`, `+y`, `-y`, `+z` or `-z` |
| Direction | `along` | The groove runs along the longer side of the face. Otherwise the axis it runs along: `x`, `y` or `z` |
| Panel that goes in | `panel` | No panel. Otherwise the body that sits in the groove: the width is its thickness plus the clearance, and the groove is centred on it |
| Clearance with the panel | `clearance` | 0.2 mm |
| Width | `width` | A third of the face, 6 mm at most (6 mm from an 18 mm board), or the panel's thickness plus the clearance. Give the width or the panel, not both |
| Depth | `depth` | 8 mm |
| Offset | `offset` | Centred, or on the panel. Otherwise the distance from the edge of the face nearest the origin to the groove. Zero makes a rabbet |
| Stop at start | `stop_start` | The groove runs out of the board. Otherwise that much wood stays uncut at the end nearest the origin |
| Stop at end | `stop_end` | The same, at the other end |

On a face that is wider than it is long, the same command makes a dado.

**A groove that follows its panel.** Pick the panel that goes in the groove, for example a plywood bottom. The joint keeps the panel's name, not its size: when the panel changes thickness or moves, the Joints panel shows the groove *to update*, and **Update joints** makes it again at the new thickness and place. The panel must reach the face of the groove; otherwise the command says to choose the face the panel goes into.

## Half lap

![Two boards crossing in a half lap, one drawn see-through](docs/half-lap.png)

Select, or type the names of two boards that cross. Each loses half its thickness where they overlap, so
they end up in one plane. The same command makes a cross lap, a T lap and a corner lap.
Boards standing on edge that cross, as in an egg-crate divider, each lose half their height
instead.

Boards that cross must overlap in the model: draw each board at its full size, one through the
other. **Move the first board into place** brings a board that lies above or below the other into the
same plane.

Two boards along the same line need not overlap: drawn edge to edge (a shiplap) or end to end
(an end lap), touching or a little apart, the first slides over the second by the **overlap**,
then both are notched through their thickness. The panel gets narrower, or the two boards
shorter end to end, by that overlap.

| Field | Script name | Empty means |
|---|---|---|
| Depth in the first board | `depth` | Half the thickness. The second board loses the rest |
| Swap sides | `flip` | Off: the first board is cut on its side away from the origin |
| Overlap | `overlap` | Boards edge to edge: half their thickness. End to end: the width of the first board |

## Dowels

![Two dowels between a rail and a leg, both drawn see-through](docs/dowels.png)

Select, or type the names of two boards that touch. The plugin drills matching holes in both, in a row
along the longer side of the contact, and adds each dowel as a new body named `Dowel 1`,
`Dowel 2` and so on.

| Field | Script name | Empty means |
|---|---|---|
| Diameter | `diameter` | 5, 6, 8, 10 or 12 mm: the largest that is at most half the thinner side of the contact |
| Dowel length | `length` | Five diameters. Half goes in each board. A thin board keeps 3 mm under the hole, and the other board takes the rest |
| Number of dowels | `count` | Two when there is room, then one every 96 mm or so |
| First one from the front edge | `front_distance` | Spread evenly by the number (see *Distances from the edges*) |
| Last one from the back edge | `back_distance` | The same as from the front |
| Max pitch | `max_pitch` | 96 mm, once a distance is given |
| Fixed step | `step` | None: evenly spaced. 96 with 37 from the front is the 32 mm system |
| Front edge on the far side | `flip_front` | Off: the front edge is the one at the smallest X, Y or Z |
| Glue relief | `glue_relief` | 1 mm at the bottom of each hole |
| Add the dowels | `dowel_bodies` | On. Off drills the holes only |

Boards under 11 mm thick are refused: they leave less than 3 to 5 mm of wood beside a dowel.

Example: an 18 x 45 mm rail against a 35 x 35 mm stile gets two 8 x 40 mm dowels, 20 mm in each
board, in holes 21 mm deep.

## Box joint

![A box joint at a corner, the front drawn see-through](docs/box-joint.png)

Select, or type the name of the board whose end touches the other board, then the name of that other
board. The first board gets square fingers that go through the second one, and the second one
gets the matching sockets. As with a tenon, the first board then measures its true length.

| Field | Script name | Empty means |
|---|---|---|
| Number of divisions | `count` | Fingers and gaps across the width: the odd number that makes them nearest to square, at least 3 |
| Start with a finger | `swap` | Off: the first board starts with a gap at the edge nearest the origin |
| Clearance | `clearance` | 0. Added to each socket between two fingers, half on each side: 0.1 to 0.2 for a machine-cut joint |

Example: two 18 x 100 mm boards get five divisions of 20 mm, with two fingers on the first board.

## Loose tenon

![A loose tenon between a rail and a leg, both drawn see-through](docs/loose-tenon.png)

Select, or type the names of two boards that touch. The plugin cuts matching mortises in both,
and adds each loose tenon as a new body named `Loose tenon 1`, `Loose tenon 2` and so on.

| Field | Script name | Empty means |
|---|---|---|
| Festool Domino | `domino` | `custom`: a square-ended tenon to the sizes below. A size such as `8x40` (thickness x length) makes Festool Dominos instead: see below |
| Second mortise width | `domino_fit` | `medium`. Shown for a Domino only: see below |
| Tenon thickness | `thickness` | 5, 6, 8 or 10 mm: the largest that is at most a third of the thinner side of the contact |
| Tenon width | `width` | The width of the joint, less a shoulder on each side |
| Tenon length | `length` | Five thicknesses, rounded up to 10 mm. Half goes in each board. A thin board keeps 3 mm under the mortise, and the other board takes the rest |
| Number of tenons | `count` | One, then one every 120 mm or so |
| Glue relief | `glue_relief` | 1 mm at the bottom of each mortise |
| Add the tenons | `tenon_bodies` | On. Off cuts the mortises only |

Example: an 18 x 45 mm rail against a 35 x 35 mm stile gets one 6 x 33 x 30 mm tenon, 15 mm in
each board, in mortises 16 mm deep.

### Festool Dominos

Choose a size in **Festool Domino** and the tenons are Dominos: their thickness, width and length
are Festool's, and their mortises and the tenons have half round ends, as the machine cuts them.
The thickness, width and length fields are then hidden; the number of tenons, the glue relief and
the bodies work as above, and the bodies are named `Domino 1`, `Domino 2` and so on.

| Domino | Width | Machine |
|---|---|---|
| `4x20`, `5x30`, `6x40` | 16.6, 18.8, 19.8 mm | DF 500, 28 mm deep at most |
| `8x40`, `8x50`, `10x50` | 21.9, 21.9, 23.9 mm | DF 500 |
| `8x80`, `8x100`, `10x80`, `10x100` | 21.9, 21.9, 23.9, 23.9 mm | DF 700, 70 mm deep at most |
| `12x100`, `14x100`, `14x140` | 25.9, 27.9, 27.9 mm | DF 700 |

The first mortise is cut tight, as wide as the Domino. **Second mortise width** sets the other
one, as the machine's width knob does: `tight`; `medium`, 6 mm wider on the DF 500 and 3 mm on
the DF 700; `wide`, 10 mm wider on the DF 500 and 3 mm on the DF 700 (it has two settings only).
The play lets the boards be lined up at glue-up.

The length is shared as for any loose tenon, half in each board, less in a thin board. A Domino
that needs a mortise deeper than its machine cuts is refused: take a shorter one. The tenon is
drawn at its nominal length; a real Domino is about 2 mm shorter, which the glue relief stands
for.

## Housing

![A shelf let into a side panel, in a housing stopped short of the front edge](docs/housing.png)

Select, or type the name of the shelf, then the name of the side panel. The end of the shelf
must touch a face of the side. The plugin cuts a housing as wide as the shelf is thick, and
makes the shelf longer by the depth of the housing, so it measures its true length.

| Field | Script name | Empty means |
|---|---|---|
| Depth | `depth` | A third of the side, to the nearest millimetre |
| Clearance around the shelf | `clearance` | 0: the housing is the shelf's thickness. Otherwise the housing is that much wider, half on each side of the shelf. Square housings only |
| Stop at start | `stop_start` | The housing runs out of the side. Otherwise that much wood stays uncut at the end nearest the origin |
| Stop at end | `stop_end` | The same, at the other end |
| Dovetail slope 1:N | `slope` | 0: a square housing. Otherwise a sliding dovetail, from 4 to 10: the tongue widens into the side at that slope, 6 for 1:6 |

Example: an 18 mm shelf goes 6 mm into an 18 mm side.

![A shelf with a dovetailed tongue, slid part of the way out of its housing](docs/sliding-dovetail.png)

A sliding dovetail holds the side against the shelf. At 1:6 and 6 mm deep, the tongue is 18 mm
wide at the bottom and 16 mm at the neck.

## Miter

![Two flat boards cut at 45 degrees, drawn slightly apart](docs/miter.png)

Select, or type the names of two boards that meet at a corner. Each is cut along the plane that
runs from the outer corner to the inner one: at 45 degrees when the boards are equally thick,
at another angle when they are not.

The boards may be drawn through each other at the corner, or one may stop at the other: that
one is first made to reach the outer corner. The command works for boards on edge, as the sides
of a box, and for boards lying flat, as the sides of a picture frame.

Each cut adds three features to the timeline: a tool box, the move that turns it, and the cut.
The spline depth and the loose tenons show only when there is a spline.

| Field | Script name | Empty means |
|---|---|---|
| Spline thickness | `spline` | 0: no spline. Otherwise a loose spline of that thickness across the cut, half way along it. It is a new body named `Miter spline 1`… |
| Spline depth in each board | `spline_depth` | A third of the thinner board |
| Loose tenons instead | `keys` | 0: one spline the length of the cut. Otherwise that many keys (up to 8), each half its share of the cut long, named `Miter key 1`… |
| Festool Dominos | `domino` | `none`. Otherwise Dominos of that size, in place of a spline: see below. `auto` (*By the board thickness*) picks the biggest Domino at most a third of the thinner board thick whose row fits the cut, and the reply names it (`domino`): a 4 x 20 in an 18 mm box |
| Number of Dominos | `count` | As many as fit along the cut of a frame, with half a Domino's width of wood between two; one every 120 mm or so up the corner of a box. At most 8 |
| Second mortise width | `domino_fit` | `tight`, as Festool cuts a frame. `medium` or `wide` widen the second board's mortises along the row |
| Add the Dominos as bodies | `tenon_bodies` | Yes: bodies named `Domino 1`… |

**Dominos across a miter.** Each Domino stands square to the cut, half its length in each board,
as the DF 500 or DF 700 cuts it into a mitered face. The row follows the longer way of the cut:

- In a frame lying flat, it runs along the cut from the outer tip to the inner corner, the
  Dominos at mid-thickness. A mortise runs from the cut towards the outer edges of the rails, so
  it keeps its depth and 2 mm of wood from the outer tip, but only 2 mm from the heel, the inner
  corner, both square to the edges: the row lies nearer the heel. Festool's stool top, 60 x 20
  rails, takes two 5 x 30 Dominos, 15 mm deep in each rail; a frame of 30 mm rails takes one.
- In a mitered box, it runs up the corner, the Dominos across the middle of the cut when they
  fit there. The wood grows towards the inner corner, the heel of the miter: when half way is too
  thin, the row moves towards the heel, just enough to keep 2 mm of wood to the outer faces and
  never less than 2 mm to the inner ones, square to the faces. The reply gives where it crosses
  the cut, `domino_from_outer_corner_mm`. An 18 mm box takes 4 x 20 Dominos, 2.1 mm towards the
  heel; a 22 mm one takes 5 x 30. A longer one is refused, with the longest that fits.

The command refuses a Domino with a spline. Loose tenon refuses two boards a miter already joins:
its tenons would follow the boards' boxes instead of the cut.

![A miter with a loose spline across the cut, the boards drawn see-through](docs/miter-spline.png)

## Tongue and groove

![Two boards of a panel, one with a tongue and one with a groove, drawn apart](docs/tongue-groove.png)

Select, or type the names of two boards that touch edge to edge. The first board gets a tongue
along the whole edge, the second one the matching groove.

| Field | Script name | Empty means |
|---|---|---|
| Tongue thickness | `thickness` | A third of the thickness of the boards, centred. A tongue board thinner than the other and level with it on one face gets a bastard tongue: half its thickness, against its other face, with one shoulder only |
| Tongue length | `depth` | Half the thickness of the boards, to the nearest millimetre, at most 10 mm |
| Glue relief | `glue_relief` | 1 mm at the bottom of the groove |
| Loose spline | `spline` | Off. On: both boards are grooved, and a separate strip, `Spline 1`, fills the two grooves, 2 mm short of them |

Example: two 18 mm boards get a 6 x 9 mm tongue in a groove 10 mm deep.

## Scarf joint

![Two boards joined end to end by a long slope, drawn slightly apart](docs/scarf.png)

Select, or type the names of two boards that run the same way and overlap, end over end. Each
is cut along one slope that runs over the whole overlap, from one face to the other. The length
of the overlap sets the slope: eight thicknesses give 1:8.

Boards drawn end to end that only touch, or lie a little apart, in line, need not overlap: the
first slides over the second by the length of the **slope**, 1:8 unless you give another, then
both are cut. The two boards are then shorter end to end by that length.

| Field | Script name | Empty means |
|---|---|---|
| Turn the slope over | `flip` | Off: the slope starts on the face away from the origin |
| Tabled, with a key | `key` | Off: one plain slope. On: a tabled scarf, see below |
| Key width | `key_width` | Half the boards' thickness, at most a third of the overlap. Shown when the key is on |
| Slope 1:N for boards that only meet | `slope` | 8. Boards that already overlap keep their overlap |

With **Move the first board into place**, the first board is moved so that the two overlap by eight
thicknesses, level across their width and thickness.

![A tabled scarf: two hooked boards and the key between them, one board drawn see-through](docs/scarf-key.png)

A tabled scarf has two steps in place of the slope. Each board keeps a hook, 3/8 of the
thickness up to the middle of the overlap and 5/8 past it, and a key fills the step between
the two hooks: it stops the boards from pulling apart. The key is a new body named
`Scarf key 1`. It is half a thickness long, unless **Key width** says otherwise (at most a third of the overlap). The overlap must be
three thicknesses or more. The ends are cut square, not squinted.

## Dovetails

![Four dovetails laid out as a cabinetmaker, the pin board drawn see-through](docs/dovetail.png)

Select, or type the name of the tail board, whose end touches the other board, then the name of
the pin board. The tail board gets tails that go through the pin board, and the pin board gets
the matching sockets. Give a **Lap** for half-blind dovetails.

The **Layout** follows one of two French practices:

- **Cabinetmaker** (*ébéniste*), the default. The module `a` is a fifth of the tail length: the
  thickness of the pin board, less the lap. Pins are `a` wide at their narrow end and `3a` at
  their base, so the slope is 1:5 (about 79°); the edge pins are `2a` and `3a`, square on the
  outside. The number of tails is `(L - 3a) / (e + a)`, rounded down, `L` being the width of the
  joint and `e` the thickness of the pin board; the tails share what the pins leave.
- **Joiner** (*menuisier*). The cube rule: the width is divided into an even number of divisions
  about one thickness of the tail board wide. At mid-length, tails and pins are each one division
  wide, with a half pin at each edge. The slope is 1:6.

![Three dovetails laid out as a joiner, on the same boards](docs/dovetail-joiner.png)

| Field | Script name | Empty means |
|---|---|---|
| Layout | `style` | `cabinetmaker`; or `joiner` |
| Number of tails | `count` | By the layout, from the width |
| Wood | `wood` | `any`; `softwood` gives a slope of 6, `hardwood` a slope of 8, when the slope is left empty |
| Slope 1:N | `slope` | 5 for a cabinetmaker, 6 for a joiner. From 4 to 10; outside 1:5 to 1:8, the usual range, a warning is shown |
| Pin width at its narrow end | `pin` | `a` for a cabinetmaker; for a joiner, one division less the lean of one side. Edge pins are twice as wide for a cabinetmaker, half as wide for a joiner |
| Lap | `lap` | 0: through dovetails. Otherwise the wood left in front of the tails, for half-blind dovetails: 4 or 5 mm on a drawer front |

Example: two 18 x 100 mm boards. As a cabinetmaker, `a` = 3.6 mm: four tails 18.7 mm wide at
the end and 11.5 mm at the base, between pins of 3.6 mm and edge pins of 7.2 mm at their narrow
end. As a joiner: six divisions of 16.7 mm, three tails 19.7 mm wide at the end and 13.7 mm at
the base, pins of 13.7 mm.

Each tail adds nine features to the timeline: the tail is first made as a body of its own, its
two sides are cut at the slope, then it cuts its socket and joins the tail board.

## Screws

Select, or type the name of the board the screw goes through, then the name of the board it
bites into. The two must touch. The plugin drills a clearance hole through the first board,
with a countersink for the head, and a pilot hole in the second one. It adds no screw body.

Two boards with their faces the same way, such as two planks lying flat, that overlap seen from
above need not touch: drawn in one plane or apart, the first is laid on the second, face on
face, before it is screwed.

Screws and dowels together (0.27.2 and later): on a joint that already has dowels, left to
themselves the screws go between them, one between each two dowels and one between each edge
and the dowel next to it, so two dowels get three screws. A number of screws or distances that
would put a screw on a dowel are refused, with where they fall. Dowels or pins that are part of
a board's body are not the board: the screws go by its faces, not by the pins' tips.

| Field | Script name | Empty means |
|---|---|---|
| Screw diameter | `diameter` | 4 mm. The clearance hole is 0.5 mm wider, the pilot hole 0.7 of the screw |
| Screw length | `length` | Two and a half times the first board, to the nearest 5 mm, but no longer than both boards less 3 mm |
| Number of screws | `count` | One, two from 60 mm, then one every 150 mm or so |
| First one from the front edge | `front_distance` | Spread evenly by the number (see *Distances from the edges*) |
| Last one from the back edge | `back_distance` | The same as from the front |
| Max pitch | `max_pitch` | 150 mm, once a distance is given |
| Fixed step | `step` | None: evenly spaced. 96 with 37 from the front is the 32 mm system |
| Front edge on the far side | `flip_front` | Off: the front edge is the one at the smallest X, Y or Z |
| Countersink the heads | `countersink` | On: a 90 degree countersink as wide as two diameters |
| Wood | `wood` | `any`: a pilot hole of 0.7 diameter; `softwood`: 0.55 diameter, the screw holds better in soft wood |

Example: an 18 mm side on a shelf end gets two 4 x 45 mm screws: 4.5 mm holes countersunk to
8 mm, and 3 mm pilot holes 27 mm deep.

## Biscuits

Select, or type the names of two boards that touch. The plugin cuts in each board the slot that
the 100 mm blade of a biscuit joiner leaves, 4 mm thick, and adds each biscuit as a new body
named `Biscuit 1`, `Biscuit 2` and so on.

| Field | Script name | Empty means |
|---|---|---|
| Biscuit size | `size` | 20. Sizes 0, 10 and 20 go 8, 10 and 12 mm into each board |
| Number of biscuits | `count` | One every 150 mm or so |
| First one from the front edge | `front_distance` | Spread evenly by the number (see *Distances from the edges*) |
| Last one from the back edge | `back_distance` | The same as from the front |
| Max pitch | `max_pitch` | 150 mm, once a distance is given |
| Fixed step | `step` | None: evenly spaced. 96 with 37 from the front is the 32 mm system |
| Front edge on the far side | `flip_front` | Off: the front edge is the one at the smallest X, Y or Z |
| Add the biscuits as bodies | `biscuit_bodies` | On. Off cuts the slots only |

The boards must be at least 10 mm thick where they touch.

## Distances from the edges

Dowels, screws and biscuits stand in a row along the contact of the two boards. With only a number,
or nothing, the row is spread evenly, with half a pitch at each end. Four fields place it from the
edges instead:

- **First one from the front edge** and **Last one from the back edge**, to the centres. Give one
  only, and the other end takes the same distance.
- **Max pitch**: the row takes as few as keep the centres that close, evenly spaced between the
  first and the last. Or give the number, not both. A max pitch alone spreads the row with half a
  pitch at each end.
- **Fixed step**, for the 32 mm system: the first at the front distance, then one every step, and none
  nearer the back edge than the back distance (empty: that of the front). Nothing is spread, so what is
  left over stays at the back. With a number, only that many. It needs the front distance, and does
  not go with a max pitch.

The plugin does not know which side of a cabinet is its front. The *front edge* is the end of the
contact at the smallest X, Y or Z along the row: for a side and a bottom drawn with the front of
the cabinet at Y = 0, the front. Tick **Front edge on the far side** when the front is at the other
end. The distances are measured where the two boards touch: from the front of a shelf that is set
back, not from the front of the side. A fixed step is the exception: its grid is that of the board
bored in its face, so a shelf set back in a side is still joined at 37, 133, 229 mm... from the front of
the side, on the same grid as the bottom and the top. A place too near the shelf's own front is left out.

Example: `front_distance` 37 and `back_distance` 32 on a 597 mm deep side. With `step` 96, six screws, at
37, 133, 229, 325, 421 and 517 mm. With `max_pitch` 96, seven: the first at 37 mm, then one every
88 mm, the last 32 mm from the back.

In a design in inches, type the unit with a metric size: `96 mm`. A bare 96 is 96 inches. A step or a
max pitch over 800 mm is refused, so that this slip does not pass for a row of one.

A distance too short for the fastener, or a row that does not fit, is refused with the reason.

## Repeat a joint on many boards

**Repeat joint** (ribbon), or **Repeat…** (under the Joints panel), makes a joint again on other
boards, with the same settings. Make the joint once with its own form, on one pair, and check it.
Then pick it in the panel, click **Repeat…**, and pick the first boards (say the bottom, the top and
the fixed shelves) and the second boards (the two sides). Each first board gets the joint with each
second board it touches.

- *Joint* names the joint to repeat: choose it in the list, which holds the design's joints by name
  (`Screws: Bottom / Left`). **Repeat…** fills it in; when the design has only one joint,
  it may stay empty.
- *First* and *second* are those of the joint: for screws, the boards under the heads, then the
  boards they bite; for a mortise and tenon, the rails, then the stiles.
- Each pair gets a joint of its own, with its folder in the timeline, its row in the panel and its
  settings: edit, replace or delete one without the others. **Update joints** makes them again. The
  whole run is one undo step.
- For screws, a pair picked the other way round (a shelf first, then the side it stands against) is
  swapped by itself: the screws go through the side into the shelf's edge. The plugin log names it.
- A pair that already has this kind of joint is left as it is. So the joint you repeat may be among
  the boards, and after you add a shelf you can run the same repeat again.
- No board is moved, and boards that do not touch are not a pair. A first board that touches none of
  the second ones is named in the plugin log.
- If the joint does not fit one of the pairs, the message names the pair and nothing is changed.
- It is a long job, as Update joints. On a very large run (some sixty rows of seven dowels) it makes
  what fits and says how many are left: run it again on the same boards to finish.
- A groove is cut in one board, so it cannot be repeated.
- A script may give the kind of joint and its settings instead of a joint already made:
  `{"with": "dowels", "settings": {"front_distance": 37, "step": 96}, "first": ["Bottom", "Top"], "second": ["Left", "Right"]}`.
  With `joint`, `settings` holds the fields to change. The reply gives `made`, `remaining`,
  `already_joined`, `touching_none` and `swapped`.

## Update joints after a change

A joint's cuts are plain boxes and cylinders at fixed sizes: they do not follow a parameter. So
the plugin keeps each joint it makes in the design, with its settings and the boards it joined,
and puts the joint's features in a timeline folder of their own, such as
`Mortise and tenon: Rail / Stile`.

After a change of parameters, click **Update joints**. It deletes every joint's folder and makes
the joints again, in the order they were made, on the boards as they are now, with the settings
they were made with. A joint made from the selection is made again on the same boards, with
nothing selected. All of it is one undo step.

- To remove a joint, pick it in the Joints panel and click **Delete** (0.17.0 and later), or
  delete its folder in the timeline: Update joints then forgets it. Do not ungroup a joint's
  folder: Update joints would stop, as it can no longer find that folder.
- A joint that no longer fits, for example a rail moved away from its stile, stops the update. The
  message names the joint, and nothing is changed.
- A board renamed in the navigator (0.27.1 and later): the Joints panel shows it under its new
  name at once. The next run of the plugin that changes the joints (Update joints, a new joint,
  Edit, Replace, Repeat, Delete) gives the joints the new name, and renames their folders. A board
  renamed and changed at once is found by the joints' own features, and shows *to update* until
  then. Before 0.27.1, Update joints stopped: no body had the old name.
- A rail whose shoulder follows a sloping stile (a splayed leg, its shoulder cut on the slant)
  reaches a little into the stile's box. From 0.13.0, its tenon is made again on the face of the
  stile it enters, the same as for a rail cut square.
- The features a joint makes go to the end of the timeline again. A feature you made after a
  joint, on the same board, comes before it after an update. A feature that uses a board, such
  as a Combine that cuts a shelf with the legs, then sees the board without its joints.
- Update joints is a long job (0.16.0 and later): it makes every joint again in one run, however
  many there are. While it runs, a row in the operations panel, at the bottom right of the view,
  names the joint being made and fills its bar; its red X stops the update and leaves the design
  as it was. Before 0.16.0, an ordinary run had 256 commands, and a design with some thirty
  joints needed several runs.
- A very large update (some sixty rows of seven dowels) makes what fits and says in the plugin log how
  many joints are left: run it again to finish.
- A script can still split the update: pass `call_budget` (for example 256) and it makes what fits
  in that many commands and keeps the rest for the next run (it reads `remaining` in its reply).
- When nothing changed since the last update ran to its end (the same joints, and every body the
  same size and in the same place), Update joints makes nothing again and leaves the design as it
  is (a script reads `unchanged` in its reply). Tick **Make every joint again, even if nothing
  changed** to make them all again anyway.
- Joints made with versions before 0.12.0 are not kept: delete them and make them again to
  update them.

## The Joints panel

The *Joints* panel, docked on the right, lists the joints of the open design: their kind, their
boards and their state. Its status line says whether the joints need an update.

- A joint is *made*; *to update* when one of its boards changed since it was made (a parameter,
  a board you moved or cut), or when an update stopped before it; *gone* when its folder was
  deleted by hand.
- On SolidCraft 0.53 and later, the panel follows the design by itself: open a design, change a
  parameter, undo, and the list and its states follow. On a design whose measure is too long to
  compare board by board within the little time SolidCraft gives the panel (some forty bodies or
  more), the status line only says *Changed: press Update joints. Refresh shows which joints.*;
  click **Refresh** to see which. Above 60 joints, only the status line follows by itself.
- **Update joints** runs Update joints (see above).
- **Refresh** reads the joints again and checks each one: its boards, and whether its folder is
  still in the timeline. Before SolidCraft 0.53 the panel does not follow the design by itself,
  and its list starts empty: Refresh fills it. Every joint the plugin makes or edits refreshes it
  too.
- Under the table, **Edit**, **Replace…**, **Repeat…** and **Delete** act on the row you picked (SolidCraft
  0.53 and later; before, they take the boards selected in the view). **A double click on a row**
  opens that joint's form, as Edit does (SolidCraft 0.51 and later).

Drag the panel's title to dock it at the bottom or on the left. Closed it? Joints ▾ in the ribbon
› *Refresh the Joints panel* opens it again, and so does entering the *Joinery* workspace.

## The Joinery workspace

From 0.16.0, on SolidCraft 0.51.2 and later, the plugin adds a **Joinery** workspace beside Design
and Render: pick it in the workspace switcher, at the left end of the ribbon. Its one ribbon tab
shows every joint as its own button, in five groups (Tenons, Grooves, Corners, Dowels and screws,
Joints), with the Joints panel on the right, the browser and the timeline. Switch back to Design
to draw or move the boards. On SolidCraft 0.53 and later the panel lists the joints of the open
design by itself; before, click **Refresh**.

After updating the plugin, restart SolidCraft before you enter the workspace again.

## Edit a joint

**Edit joint** opens a joint's own form again, filled with the settings it was made with. Select
the joint's boards first (one board is enough when it has only one joint), or choose the joint in
the form's Joint list, then **Edit**, or double-click the joint in the Joints panel. The list holds the
design's joints by name; a script gives the name, or part of the joint's folder name. In the joint's form, change what you need and click Apply: the
joint is made again in its place, and Update joints keeps its new settings.

- The form shows, greyed at the foot of *Fine settings*, the joint it edits (*Joint being edited*). It replaces that
  joint only when it runs on the same boards: pick another board and you make a new joint
  beside the old one.
- Opening the form changes nothing, so Apply works at the first click, and the edit is one undo
  step.
- A script cannot open a form. It gives the fields to change in `settings`, and the joint is made
  again at once: `{"joint": "Rail / Stile", "settings": {"length": 20}}`. SolidCraft's MCP tools
  take it too: Edit, Replace, Repeat and Update joints accept fields beyond their form
  (`settings`, `with`, `call_budget`), where the other entries take only their own.

## Replace a joint by another kind

From 0.17.0, **Replace…** changes a joint's kind on the same boards: a dovetail becomes a mortise
and tenon, a tenon becomes dowels. Pick the joint in the Joints panel and click **Replace…** (or
**Replace joint** in the ribbon, with the joint's boards selected or the joint chosen in its
list). A small form asks for the new kind; **Replace** opens that kind's own form, filled with the two
boards. Set it and click Apply: the old joint is taken away, the boards are as they were before
it, and the new joint takes its place in the list. Update joints then makes the new one.

- The new joint's form shows, greyed at the foot of *Fine settings*, the joint it replaces. It replaces that joint
  only when its boards are the old joint's boards; a groove takes one of them.
- The new joint's features go to the end of the timeline, as after an update. Replacing is one
  undo step.
- A script gives the kind and the new joint's settings, and the joint is replaced at once:
  `{"joint": "Rail / Stile", "with": "dowels", "settings": {"count": 3}}`.

**Delete** (panel, or **Delete joint** in the ribbon) takes a joint away: its folder leaves the
timeline, its boards are as before it, and the plugin forgets it. One undo brings it back.

## Limits of this version

- Boards must lie along the X, Y or Z axis. The plugin reads each body's bounding box, so a
  board at an angle is not supported. A face picked for a groove must be square to an axis too.
  The face of a stile may slope for a mortise and tenon (see *A sloping stile*); the other
  joints still need square faces.
- The stile depth is its bounding box along the joint, so a stile with a foot or a return is
  measured too deep. Set the tenon length yourself in that case.
- Sizes are numbers. They do not follow a parameter by themselves: after a change, click
  **Update joints** (see above). A joint that rebuilds by itself needs the parametric plugin
  features that SolidCraft's plugin RFC plans for a later phase.
- Work with the top component active. A board in a component that was turned or moved is not
  supported yet: turn the body itself, not its component. The plugin checks where each joint
  landed, and when it is not where it was planned it changes nothing and says so.
- A tenon does not yet adjust itself to a groove already cut in the rail or the stile.
- A joint does not see the other joints. Dowels from two rails on opposite faces of a thin
  stile can meet in the middle: give a shorter length in that case. Two boards already joined
  by tenons, fingers or tails can take dowels, screws or biscuits: they are read as touching
  on the face that the first board enters.
- A tabled scarf has square ends and one plain key, not a pair of folding wedges. A miter is cut across the whole board.
- The cuts at an angle add many features: six for a miter or a scarf, nine for each dovetail.
- SolidCraft stops a plugin command after 30 seconds. So one call makes at most 30 dowels,
  30 biscuits, 40 loose tenons (24 Dominos with their bodies, 36 without), 15 screws, 20 dovetails
  or 60 box joint divisions. Above that,
  the command refuses and changes nothing. A count worked out from the length stops at the same
  number: on a very long joint, the pieces are further apart.
- Biscuits, dowels, loose tenons and mortises lie inside the boards, where SolidCraft's preview
  cannot show them. In a joint window's preview, each one is marked by a thin orange plate
  through the board, 0.5 mm proud of its faces. **Make the joint** never makes these plates.
- The French package gives its messages in French; the names of the joints' folders
  (*Mortise and tenon: Rail / Stile*) stay in English, as designs keep them.

## Run from a script

With `solidcraft-cli`, inspect the plugin, then pass the `approval` value it returns to
`plugin.run`. The entries are `mortise-tenon`, `groove`, `half-lap`,
`dowels`, `box-joint`, `loose-tenon`, `housing`, `miter`, `tongue-groove`, `scarf`, `dovetail`,
`screws` and `biscuits`, `update-joints`, which takes no params, `edit-joint` (see Edit a joint),
`replace-joint` and `delete-joint` (see Replace a joint by another kind), `repeat-joint` (see Repeat a
joint on many boards), and `panel-refresh`, whose reply
lists each joint with its state and the status line.
All joints but the first two take the two bodies as `first` and `second`.
Each body is a list of one name, `["Rail"]`, or the reference a pick sends,
`[{"type": "body", "name": "Rail"}]`: SolidCraft refuses a plain name. A script may leave the
bodies out and set the selection with `select.set` first.

```json
[{"command": "plugin.inspect", "params": {"path": "dist/wood-joinery"}}]
```

```json
[{"command": "plugin.run", "params": {
  "path": "dist/wood-joinery",
  "approval": "THE_APPROVAL_FROM_INSPECT",
  "entry": "mortise-tenon",
  "params": {"rail": ["Rail"], "stile": ["Stile"], "variant": "haunched"}
}}]
```

```json
[{"command": "plugin.run", "params": {
  "path": "dist/wood-joinery",
  "approval": "THE_APPROVAL_FROM_INSPECT",
  "entry": "groove",
  "params": {"body": ["Leg"], "face": "+x", "offset": 6, "stop_start": 80}
}}]
```

```json
[{"command": "plugin.run", "params": {
  "path": "dist/wood-joinery",
  "approval": "THE_APPROVAL_FROM_INSPECT",
  "entry": "dowels",
  "params": {"first": ["Rail"], "second": ["Stile"], "diameter": 8, "count": 2}
}}]
```

## Build

Needs Rust with the `wasm32-unknown-unknown` target (`rustup target add wasm32-unknown-unknown`)
and Python 3.

```sh
./build.sh
```

This writes one package per language: `dist/wood-joinery-en.zip` (English) and
`dist/wood-joinery-fr.zip` (French). The French package has a component of its own, built with
the `fr` feature, so that its messages are in French.

## Release

The packages of a release are built by CI, not on a workstation
(`.github/workflows/release.yml`). Set the new version in `Cargo.toml`, `plugin/plugin.json` and
`solidcraft-workshop.json`, write `docs/release-notes-<version>.md`, then push a tag:

```sh
git tag v0.27.0 && git push origin v0.27.0
```

The workflow checks that the tag and the three versions agree, runs the tests, builds the
packages from the tagged commit, attests their build provenance, and attaches them to the
release with `SHA256SUMS.txt`. Check a downloaded package with:

```sh
gh attestation verify wood-joinery-fr.zip --repo WilliamHJKL/solidcraft-wood-joinery
```

## Test

```sh
cargo test                                   # the arithmetic of each cut
tests/check.py /path/to/solidcraft-cli       # the packed plugin in a real SolidCraft
tools/plugin_test.py /path/to/solidcraft-cli # the cases of plugin/tests, with SolidCraft's plugin test
tools/solidcraft_checks.sh /path/to/solidcraft-cli  # plugin check, the cases and check.py, as the CI does
tests/shapes.py /path/to/solidcraft-cli      # every joint, its boards turned 12 ways, makes the same joint
```

`tests/check.py` runs every command, compares the measured volumes with values worked
out by hand, and checks undo, refusals, a saved design reopened without the plugin, and each
translated package.

`plugin/tests/` holds one case or more for each entry, in the form SolidCraft's
`solidcraft-cli plugin test --require-cases` reads: the entry, its fields, the starting design
(one of `examples/`) and what to expect. `tools/plugin_test.py` puts them beside a copy of the
package, as the published zips carry no tests. On each push the CI runs
`tools/solidcraft_checks.sh` on the packages it built, in the oldest SolidCraft the manifest
accepts and in the latest release; a release runs it too before it is published.

## Translate

SolidCraft shows a plugin's texts as its manifest gives them, in one language. The English
texts are in `plugin/plugin.json`. A translation is one file, `plugin/locales/<language>.json`,
that maps each English text to its translation; `plugin/locales/fr.json` is the model.
The values of a choice are translated too. A translated value ends with the script value in
brackets, as in `à renfort (haunched)`: the plugin reads the brackets.

SolidCraft refuses a manifest over 64 KiB (16 KiB before 0.45). The form texts are kept short
all the same: the rule of a field goes in its title, as in "Tenon thickness (empty = 1/3 of the
rail)", and this README holds the longer explanations. The build fails above 56 KiB, to keep
room for more joints.

`./build.sh` then writes `dist/wood-joinery-<language>.zip`. The build fails when a text has no
translation, or when a translation is no longer used, so a language cannot fall behind.

The plugin's messages are translated apart, in `plugin/messages/<language>.json`: each English
message with `{}` where a value goes, and its translation (see `src/lang.rs`). A language with a
messages file and a feature of its name in `Cargo.toml` gets its own component; a message with
no template stays in English.

## Licence

MIT OR Apache-2.0, like SolidCraft. `wit/plugin.wit` is SolidCraft's plugin interface
(`craft:plugin@0.2.0`), copied from its repository under the same licence.
