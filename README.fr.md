# Assemblages bois pour SolidCraft

*[English version](README.md)*

Un plugin pour [SolidCraft](https://github.com/tangency-labs/solidcraft) qui réalise des
assemblages de menuiserie. Il apporte treize commandes : **Tenon et mortaise**, **Rainure** (et
aussi entaille et feuillure), **Mi-bois**, **Tourillons**, **Queues droites**, **Faux tenon**,
**Entaille d'étagère**, **Coupe d'onglet**, **Rainure et languette**, **Enture**,
**Queues d'aronde**, **Vis** et **Lamelles**.

Chaque commande ajoute des fonctions ordinaires dans la timeline (boîtes, cylindres, déplacements
et coupes), en une seule étape d'annulation. Un fichier créé avec le plugin s'ouvre et se
reconstruit sans lui.

Ce qu'il fait :

- **Les assemblages du menuisier et de l'ébéniste.** Le tenon et mortaise se fait classique, à
  renfort, traversant ou en enfourchement, simple ou double, avec coins, chevilles et tire-fort.
  Les queues d'aronde suivent les proportions de l'ébéniste ou du menuisier, en bois dur ou tendre.
- **Des cotes selon les règles du métier.** Laissez une cote vide et le plugin la calcule d'après
  les planches : un tenon du tiers de la traverse, des tourillons à la mesure de la planche, une
  rainure du tiers de la face. Il prévient quand un assemblage s'écarte des usages : joue trop
  mince, mortaise trop près du bout d'un montant.
- **Un panneau Assemblages.** Il liste les assemblages du fichier. Modifiez-en un, remplacez-le
  par un autre type, ou mettez-les tous à jour après avoir changé les planches.
- **En millimètres ou en pouces.** Dans un fichier réglé en pouces, les cotes que choisit le plugin
  tombent sur des pas de pouce (tenon de 1/4 in, tourillons de 3/8 in) et ses messages parlent en
  pouces.
- **En français ou en anglais**, avec un aperçu avant de réaliser chaque assemblage.

## Installer

Le module est aussi sur le [Workshop SolidCraft](https://workshop.solidcraft.io/plugin/williamhjkl/wood-joinery) : ouvrez sa page et cliquez sur **Open in SolidCraft**. Le Workshop a le paquet anglais ; le paquet français est sur la page des versions, ci-dessous.

Il faut l'application de bureau SolidCraft, en version 0.62.0 ou plus récente (vérifié jusqu'à la 0.78.0). Avec SolidCraft 0.55
à 0.61, installez la [version 0.26.2](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.26.2) : les mêmes
assemblages, sans la liste des assemblages dans les fenêtres Modifier, Remplacer, Répéter et Supprimer. Avec SolidCraft 0.50
à 0.54, installez la
[version 0.18.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.18.1) : elle a
les mêmes assemblages, et ses notes disent ce qui manque à son panneau Assemblages avant la 0.53.
Depuis la 0.14.0, le plugin regroupe ses boutons sur le ruban, ce que les versions
avant la 0.50 refusent. Avec
SolidCraft 0.46 à 0.49, installez la
[version 0.13.0](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.13.0).
La version web n'exécute aucun plugin. Avec SolidCraft 0.42 à 0.45, installez la
[version 0.10.1](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/tag/v0.10.1) du
plugin : depuis la 0.11.0, les formulaires n'affichent un champ que lorsqu'il sert (les champs du
renfort seulement pour un tenon à renfort, par exemple), et SolidCraft 0.45 ou plus ancien ne sait
pas dessiner un tel formulaire.

1. **Télécharger le paquet.** Ouvrez la
   [dernière version publiée](https://github.com/WilliamHJKL/solidcraft-wood-joinery/releases/latest)
   et, sous *Assets*, téléchargez un seul fichier :
   - `wood-joinery-fr.zip` pour les textes en français ;
   - `wood-joinery-en.zip` pour les textes en anglais.

   Ne prenez pas les deux archives « Source code » : SolidCraft ne peut pas les installer. Ne
   décompressez pas le fichier.
2. **L'installer.** Dans SolidCraft, ouvrez *Preferences › Plugins*, cliquez sur
   *Install plugin…* et choisissez le fichier téléchargé.
3. **Confirmer.** SolidCraft affiche le nom du plugin, sa version et ce qu'il demande. Le plugin
   demande à lancer treize commandes de SolidCraft : pour lire le fichier (`document.inspect`,
   `inspect.measure`, `inspect.interference`, `selection.get`), pour faire les assemblages
   (`solid.box`, `solid.cylinder`, `solid.cone`, `solid.move`, `solid.combine`), pour ranger
   chaque assemblage dans son dossier d'historique (`timeline.group`, `timeline.delete`) et
   garder ses réglages dans le fichier (`storage.get`, `storage.set`, avec la capacité
   `storage`). La capacité `forms` permet à *Modifier un assemblage* d'ouvrir la fenêtre d'un
   assemblage remplie avec ses réglages, et la capacité `ui` ajoute le panneau *Assemblages*.
   Il ne demande aucun accès aux fichiers, à l'horloge ou
   au réseau. Acceptez. Une nouvelle version du plugin redemande cet accord.
4. **Trouver les commandes.** Elles sont dans le groupe *Plugins* de l'onglet *Modèle*, dans les
   mêmes cinq boutons à liste déroulante que l'espace *Menuiserie* : *Tenons* (tenon et mortaise,
   faux tenon), *Rainures* (rainure, rainure et languette, entaille d'étagère), *Angles* (coupe
   d'onglet, mi-bois, enture, queues droites, queues d'aronde), *Chevilles et vis* (tourillons,
   lamelles, vis) et *Assemblages* (modifier, remplacer, répéter ou supprimer un assemblage, mettre
   à jour les assemblages, actualiser le panneau Assemblages). Ouvrez un fichier, sélectionnez deux pièces, puis choisissez une commande.

Chaque formulaire est en sections : **Pièces** d'abord, avec *Mettre d'abord la première pièce en
place*, puis les cotes de l'assemblage. Les sections rarement utiles sont repliées à l'ouverture :
**Répartition** pour les tourillons, lamelles et vis, **Chevilles** pour un tenon, et **Réglages
fins** (jeux, réserve de colle, corps ajoutés) dans chaque formulaire. Cliquez un titre pour
l'ouvrir ; un champ replié garde sa valeur. Les listes des variantes du tenon et des tracés de
queues d'aronde montrent une image de chacun. Survolez un champ pour savoir ce que donne un champ
vide ; *En savoir plus* ouvre sa section de cette page.

N'installez qu'une seule langue : les deux paquets sont le même plugin, avec le même identifiant.

**Mettre à jour.** Dans *Preferences › Plugins*, cliquez sur *Remove* sur la carte
*Assemblages bois*, puis installez le nouveau fichier comme ci-dessus. Vos fichiers gardent
leurs assemblages : ce sont des fonctions ordinaires.

**Désinstaller.** Dans *Preferences › Plugins*, cliquez sur *Remove* sur la carte du plugin.
L'interrupteur de la même carte désactive le plugin sans le retirer.

**En cas de problème.**

- *SolidCraft refuse le fichier* : vous avez pris une archive « Source code », ou décompressé le
  paquet. Téléchargez de nouveau `wood-joinery-fr.zip` ou `wood-joinery-en.zip` sous *Assets*.
- *Le menu Plugins n'affiche aucune commande* : vérifiez que l'interrupteur du plugin est allumé
  dans *Preferences › Plugins*.
- *Un formulaire affiche « This entry needs to be run from the agent or CLI »* : le plugin est
  plus ancien que la 0.4.3. Retirez-le et installez la dernière version.

Vous pouvez aussi construire les paquets vous-même (voir [Construire](#construire)) ; ils sont
alors dans `dist/`.

## Fichiers de démo

Le dossier `examples` (et `examples-joints.zip` sur la page des versions) contient deux conceptions par assemblage. `<assemblage>-start.sc` a les pièces de chaque variante en place, sans assemblage : faites les assemblages vous-même avec les fenêtres. `<assemblage>.sc` a toutes les variantes faites. Les cotes des pièces sont des paramètres de la conception : changez-en une, puis **Mettre à jour les assemblages**. `examples/build.py` les refait et les vérifie : `python3 examples/build.py <solidcraft-cli>`.

Le guide `fiches-assemblages-bois.pdf` (en anglais : `joint-sheets-wood-joinery.pdf`), sur la page des versions, prend chaque assemblage pas à pas avec ces fichiers.

Vous débutez dans SolidCraft ? Le tutoriel [La table simple](https://solidcraft-table-simple-8d5602.gitlab.io/), en français et en anglais, va des cotes au plan : quatre pieds, quatre traverses et un plateau, les traverses assemblées aux pieds par tenons et mortaises avec ce plugin.

## Choisir les pièces

Chaque commande choisit ses pièces comme l'Extrusion choisit ses profils (SolidCraft 0.48 et
suivants) :

- **Dans la fenêtre.** Le premier champ de pièce est actif à l'ouverture : cliquez la pièce dans
  la vue ou dans le navigateur, et le champ affiche son nom. Le champ suivant prend alors le clic
  suivant. Cliquez un champ pour choisir à nouveau sa pièce ; sa croix le vide. Une face ou une
  arête sélectionnée compte pour sa pièce.
- **Avant la fenêtre.** Les pièces sélectionnées avant d'ouvrir la commande remplissent le
  premier champ de pièce. Avec les deux champs de pièce vides, la commande prend à l'exécution
  les deux pièces sélectionnées, la première sélectionnée comme première pièce (la traverse pour
  un tenon et mortaise).

Pour une rainure, sélectionnez une face plane et laissez vides Pièce et Face : la rainure se
fait dans cette face.

## Mettre d'abord la première pièce en place

Chaque assemblage a une case **Mettre d'abord la première pièce en place** (`align` dans un script). Cochée,
elle fait déplacer la première pièce à sa place avant l'usinage. La deuxième pièce ne bouge
jamais. Le déplacement et l'assemblage font une seule étape d'annulation.

| Assemblage | Où va la première pièce |
|---|---|
| Tenon et mortaise, Tourillons, Faux tenon, Entaille d'étagère, Rainure et languette, Vis, Lamelles | Contre la deuxième pièce : dans sa longueur s'il y a un écart dans ce sens, sinon en travers de l'écart. Sur les côtés, elle ne bouge que du nécessaire pour porter sur la deuxième pièce. Une pièce déjà en place ne bouge pas |
| Queues droites, Queues d'aronde, Coupe d'onglet | Son bout sur la deuxième pièce, au bout le plus proche de celle-ci, centrée sur la largeur. Chaque pièce est lue par son épaisseur, son plus petit côté : un panneau peut être plus haut que long. Deux pièces à plat forment un L : le bout de la première contre le chant de la seconde, à fleur de son bout le plus proche |
| Mi-bois | Dans le plan de la deuxième pièce. Les pièces doivent déjà se croiser, vues de dessus |
| Enture | Bout à bout contre la deuxième pièce, de niveau avec elle ; puis elle glisse dessus de la longueur de la pente |

Case décochée, les pièces doivent déjà être en place, et le plugin le dit quand elles ne le
sont pas, sauf dans trois cas où le plugin les rapproche lui-même quand elles sont à 100 mm au plus : le mi-bois
de pièces chant contre chant ou bout à bout, l'enture de pièces bout à bout, et les vis entre
pièces dont les faces regardent dans le même sens (posées l'une sur l'autre). Plus loin, cochez
la case.

## Tenon et mortaise

![Un tenon dans un pied, le pied affiché en transparence](docs/mortise-tenon.png)

Sélectionnez, ou saisissez le nom de la traverse et celui du montant, tels que le navigateur les affiche. Le
plugin ajoute le tenon au bout de la traverse et creuse la mortaise correspondante dans le
montant. La boîte englobante de la traverse comprend alors ses tenons : une fiche de débit lit la
vraie longueur de la pièce brute.

Le bout de la traverse doit toucher une face du montant avant de lancer la commande, sauf si
vous cochez **Mettre d'abord la première pièce en place**.

La liste du formulaire affiche les noms français ; un script donne la valeur de la première colonne,
la même dans toutes les langues.

| Assemblage | Ce qu'il réalise |
|---|---|
| `classic` : classique (par défaut) | Une mortaise borgne. Le tenon a un épaulement sur chaque chant. |
| `haunched` : à renfort | Une mortaise borgne avec un renfort court, sur le chant de la traverse le plus proche du bout du montant. |
| `through` : traversant | Un tenon qui traverse tout le montant. |
| `bridle` : enfourchement | Une fente ouverte au bout du montant. La languette fait toute la largeur de la traverse. |

Le formulaire donne chaque règle dans l'infobulle du champ, et les valeurs fixes dans les
champs : 2 mm de réserve de colle, pas de jeu, pas de décalage. Il n'affiche un champ que
lorsqu'il sert : le renfort pour `haunched`, les coins pour `through`, le diamètre des chevilles
et la cheville à tire dès qu'il y a des chevilles. Un script qui donne un champ masqué le voit
ignoré. SolidCraft vérifie aussi les valeurs d'un script d'après le formulaire : chaque pièce
est une liste d'un nom (`["Rail"]`), et un choix s'écrit par sa valeur de script,
`haunched`, quelle que soit la langue.

Toutes les cotes sont facultatives, en millimètres. Un champ vide suit les usages de la
menuiserie :

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Épaisseur du tenon | `thickness` | Un tiers de l'épaisseur de la traverse |
| Longueur du tenon | `length` | Trois quarts du montant, arrondis à 5 mm ; la mortaise a 2 mm de plus (dégagement de colle). Tout le montant pour Traversant et Enfourchement ; plus long, le tenon dépasse, pour araser après collage |
| Épaulement | `shoulder` | La largeur de la joue, au plus un cinquième de la largeur de la traverse. Aucun pour Enfourchement |
| Largeur du renfort | `haunch_width` | De quoi laisser entre la mortaise et le bout du montant deux fois l'épaisseur du tenon (12 mm au moins), et au moins l'épaisseur du tenon ; au plus un tiers de la largeur de la traverse |
| Profondeur du renfort | `haunch_depth` | L'épaisseur du tenon, au plus 0,4 fois sa longueur |
| Réserve de colle | `glue_relief` | 2 mm sous un tenon borgne |
| Jeu | `clearance` | Aucun |
| Décalage | `offset` | Le tenon est centré dans l'épaisseur de la traverse |
| Tenon double | `double` | Décoché. Coché : deux tenons côte à côte dans l'épaisseur de la traverse, d'un cinquième de cette épaisseur, chacun dans sa mortaise |
| Position du tenon | `position` | Centré. Les deux autres choix mettent le tenon à fleur d'une face de la traverse. Le montant doit alors dépasser la traverse de ce côté |
| Chevilles | `pegs` | 0. Sinon, 1 cheville à mi-longueur du tenon, ou 2 en diagonale, au tiers et aux deux tiers, pour ne pas fendre le montant sur une même ligne. Chaque cheville est un nouveau corps nommé `Peg 1`, `Peg 2`… |
| Diamètre de la cheville | `peg_diameter` | 6 mm, 8 mm si le tenon fait 30 mm de long ou plus |
| Cheville à tire | `drawbore` | 0 : cheville simple. Sinon, le trou du tenon est décalé d'autant vers l'épaulement par rapport à celui du montant (1 à 2 mm) : la cheville serre l'assemblage en entrant |
| Coins | `wedges` | 0. Sinon, 1 ou 2 coins dans le bout d'un tenon traversant, sur les trois quarts de sa longueur. Chaque coin est un nouveau corps nommé `Wedge 1`, `Wedge 2`… |
| Épaisseur des coins | `wedge_thickness` | 4 mm |
| Mortaise évasée | `flare` | Cochée : avec des coins, la mortaise s'évase vers la face de sortie |
| Montant sans fil | `no_grain` | Décoché. Cochez-le pour du contreplaqué ou du MDF : pas d'avertissement de mortaise en travers du fil |

Un tenon fait au plus 6 fois son épaisseur en largeur (un tenon double compte pour un), sauf
s'il fait moins de 75 mm de large : un tenon de 48 mm dans une traverse de 60 mm reste d'une pièce.
Une traverse plus large reçoit des tenons jumelés, chacun d'un tiers de la largeur restante, avec entre
eux un renfort aussi profond qu'un renfort de bout : les mortaises restent courtes et la traverse
peut travailler. Toutes les variantes sauf `bridle` le font, et chevilles et coins vont dans chaque
tenon. La réponse indique alors `twin_tenons: 2`.

La réponse signale, sans refuser, cinq choses que l'usage évite : une joue de mortaise plus mince
que le tenon (ou que le quart du montant, si c'est moins), une mortaise en travers du fil du montant (traverse posée à plat), des tenons jumelés
encore plus larges que 6 fois leur épaisseur et que 75 mm, une mortaise plus près du bout du
montant que deux fois le tenon (12 mm au moins), et une mortaise à moins de la moitié du tenon
(3 mm au moins) d'un autre creux du montant, comme la mortaise d'une traverse sur la face voisine
d'un pied. Le journal des
plugins de SolidCraft les affiche aussi.

Exemple : une traverse de 18 × 45 mm contre un montant de 35 × 35 mm reçoit un tenon de
6 × 33 × 25 mm, dans une mortaise de 27 mm de profondeur.

![Un tenon double tenu par deux chevilles, le pied dessiné en transparence](docs/pegged-tenon.png)

![Un tenon traversant avec deux coins dans son bout, écarté dans une mortaise évasée, le pied dessiné en transparence](docs/wedged-tenon.png)

Un coin remplit une fente à sa propre forme dans le bout du tenon. Avec des coins, la mortaise
s'évase vers la face de sortie du montant, comme on la taille à l'atelier : chaque côté du tenon de
la moitié de l'épaisseur des coins réunis (2 mm avec un coin de 4 mm, 4 mm avec deux), de la pointe
des coins à la face de sortie. Le tenon est dessiné écarté par ses coins, si bien qu'il remplit la
mortaise évasée, et la réponse donne `flare_mm`. Décochez `flare` pour une mortaise droite.

Le plugin refuse un assemblage impossible et dit pourquoi : un tenon borgne qui traverserait le
montant, un tenon aussi épais que la traverse, une traverse qui ne touche pas le montant, un
enfourchement loin du bout du montant.

### Un montant incliné (un pied qui penche)

La face du montant peut être inclinée par rapport à la traverse, comme le chant intérieur d'un
pied qui penche : chantournez d'abord le pied, puis faites l'assemblage. Le plugin lit les faces
des deux pièces. Le tenon reste dans l'axe de la traverse ; sa longueur et la profondeur de la
mortaise se mesurent depuis le chant du pied, au milieu du bout de la traverse. Si le bout de la
traverse ne suit pas le chant, le plugin ajuste l'épaulement : il comble le vide sous un bout
coupé d'équerre, ou retaille un bout qui entre dans le pied, pour que l'épaulement porte sur
tout le chant. La réponse donne `stile_slope_deg` et `shoulder_fitted`. **Mettre à jour les
assemblages** ajuste de nouveau l'épaulement après un changement.

Un tenon traversant ou un enfourchement demande toujours une face d'équerre à la traverse, et
il est refusé sur une face inclinée. La face peut pencher jusqu'à 45 degrés ; la traverse
elle-même doit rester alignée sur un axe.

## Rainure

![Un pied avec deux rainures arrêtées](docs/groove.png)

Sélectionnez, ou saisissez le nom de la pièce et choisissez une face. La rainure suit le grand côté de cette
face, d'un bout à l'autre, sauf si vous choisissez une autre **Direction**.

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Face | `face` | La face sélectionnée. Sinon `+x`, `-x`, `+y`, `-y`, `+z` ou `-z` |
| Direction | `along` | La rainure suit le grand côté de la face. Sinon, l'axe qu'elle suit : `x`, `y` ou `z` |
| Panneau qui s'y loge | `panel` | Aucun panneau. Sinon, le corps qui se loge dans la rainure : la largeur est son épaisseur plus le jeu, et la rainure est centrée sur lui |
| Jeu avec le panneau | `clearance` | 0,2 mm |
| Largeur | `width` | Un tiers de la face, 6 mm au plus (6 mm dès 18 mm d'épaisseur), ou l'épaisseur du panneau plus le jeu. Donnez la largeur ou le panneau, pas les deux |
| Profondeur | `depth` | 8 mm |
| Décalage | `offset` | Centrée, ou sur le panneau. Sinon, la distance entre le bord de la face le plus proche de l'origine et la rainure. Zéro donne une feuillure |
| Arrêt au début | `stop_start` | La rainure débouche. Sinon, cette longueur de bois reste au bout le plus proche de l'origine |
| Arrêt à la fin | `stop_end` | Même chose, à l'autre bout |

Sur une face plus large que longue, la même commande réalise une entaille en travers.

**Une rainure qui suit son panneau.** Choisissez le panneau qui se loge dans la rainure, par exemple un fond en contreplaqué. L'assemblage garde le nom du panneau, pas sa taille : quand le panneau change d'épaisseur ou de place, le panneau *Assemblages* marque la rainure *à mettre à jour*, et **Mettre à jour les assemblages** la refait à la nouvelle épaisseur et à la nouvelle place. Le panneau doit atteindre la face de la rainure ; sinon la commande demande de choisir la face où il entre.

## Mi-bois

![Deux pièces croisées à mi-bois, l'une dessinée en transparence](docs/half-lap.png)

Sélectionnez, ou saisissez les noms de deux pièces qui se croisent. Chacune perd la moitié de son épaisseur à
l'endroit du croisement : elles se retrouvent dans le même plan. La même commande réalise un
mi-bois en croix, en T ou d'angle. Des pièces posées sur chant qui se croisent, comme les
croisillons d'un casier, perdent chacune la moitié de leur hauteur. Deux pièces dans le
prolongement l'une de l'autre donnent un mi-bois en bout.

Des pièces qui se croisent doivent se chevaucher dans le modèle : dessinez chaque pièce à sa
taille complète, l'une à travers l'autre. **Mettre d'abord la première pièce en place** ramène dans le même
plan une pièce posée au-dessus ou au-dessous de l'autre.

Deux pièces dans le même alignement n'ont pas besoin de se chevaucher : dessinées chant contre
chant (feuillure à mi-bois) ou bout à bout (mi-bois en bout), jointives ou un peu écartées, la
première glisse sur la seconde du **recouvrement**, puis les deux sont entaillées dans leur
épaisseur. Le panneau perd d'autant en largeur, ou les deux pièces en longueur.

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Profondeur dans la première pièce | `depth` | La moitié de l'épaisseur. La deuxième pièce perd le reste |
| Inverser les côtés | `flip` | Décoché : la première pièce est entaillée du côté opposé à l'origine |
| Recouvrement | `overlap` | Pièces chant contre chant : la moitié de leur épaisseur. Bout à bout : la largeur de la première pièce |

## Tourillons

![Deux tourillons entre une traverse et un pied, dessinés en transparence](docs/dowels.png)

Sélectionnez, ou saisissez les noms de deux pièces qui se touchent. Le plugin perce des trous en vis-à-vis dans
les deux, alignés sur le grand côté du contact, et ajoute chaque tourillon comme un nouveau
corps nommé `Dowel 1`, `Dowel 2`, etc.

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Diamètre | `diameter` | 5, 6, 8, 10 ou 12 mm : le plus grand qui ne dépasse pas la moitié du petit côté du contact |
| Longueur du tourillon | `length` | Cinq diamètres. Une moitié dans chaque pièce. Une pièce mince garde 3 mm sous le trou, et l'autre pièce reçoit le reste |
| Nombre de tourillons | `count` | Deux s'il y a la place, puis un tous les 96 mm environ |
| Premier, depuis le bord avant | `front_distance` | Répartis selon le nombre (voir *Distances depuis les bords*) |
| Dernier, depuis le bord arrière | `back_distance` | Comme depuis l'avant |
| Entraxe maximal | `max_pitch` | 96 mm, dès qu'une distance est donnée |
| Pas fixe | `step` | Aucun : répartis régulièrement. 96 avec 37 depuis l'avant donne le système 32 mm |
| Bord avant du côté éloigné | `flip_front` | Décoché : le bord avant est celui du plus petit X, Y ou Z |
| Réserve de colle | `glue_relief` | 1 mm au fond de chaque trou |
| Ajouter les tourillons | `dowel_bodies` | Coché. Décoché, seuls les trous sont percés |

Les pièces de moins de 11 mm d'épaisseur sont refusées : il resterait moins de 3 à 5 mm de bois à côté du tourillon.

Exemple : une traverse de 18 × 45 mm contre un montant de 35 × 35 mm reçoit deux tourillons de
8 × 40 mm, 20 mm dans chaque pièce, dans des trous de 21 mm de profondeur.

## Queues droites

![Des queues droites à un angle, la façade dessinée en transparence](docs/box-joint.png)

Sélectionnez, ou saisissez le nom de la pièce dont le bout touche l'autre pièce, puis le nom de cette autre
pièce. La première reçoit des queues carrées qui traversent la deuxième, et la deuxième reçoit
les entailles correspondantes. Comme pour un tenon, la première pièce mesure alors sa vraie
longueur.

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Nombre de divisions | `count` | Queues et vides sur la largeur : le nombre impair qui donne les queues les plus carrées, 3 au minimum |
| Commencer par une queue | `swap` | Décoché : la première pièce commence par un vide, du côté le plus proche de l'origine |
| Jeu | `clearance` | 0. Ajouté à chaque logement entre deux doigts, moitié de chaque côté : 0,1 à 0,2 pour un assemblage usiné |

Exemple : deux pièces de 18 × 100 mm reçoivent cinq divisions de 20 mm, avec deux queues sur la
première pièce.

## Faux tenon

![Un faux tenon entre une traverse et un pied, dessinés en transparence](docs/loose-tenon.png)

Sélectionnez, ou saisissez les noms de deux pièces qui se touchent. Le plugin creuse deux
mortaises en vis-à-vis et ajoute chaque faux tenon comme un nouveau corps nommé
`Loose tenon 1`, `Loose tenon 2`, etc.

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Domino Festool | `domino` | `custom` (sur mesure) : un tenon à bouts carrés, aux cotes ci-dessous. Une taille comme `8x40` (épaisseur × longueur) fait des Dominos Festool : voir plus bas |
| Largeur de la 2e mortaise | `domino_fit` | `medium` (moyenne). Seulement pour un Domino : voir plus bas |
| Épaisseur du tenon | `thickness` | 5, 6, 8 ou 10 mm : la plus grande qui ne dépasse pas le tiers du petit côté du contact |
| Largeur du tenon | `width` | La largeur de l'assemblage, moins un épaulement de chaque côté |
| Longueur du tenon | `length` | Cinq épaisseurs, arrondies aux 10 mm supérieurs. Une moitié dans chaque pièce. Une pièce mince garde 3 mm sous la mortaise, et l'autre pièce reçoit le reste |
| Nombre de tenons | `count` | Un, puis un tous les 120 mm environ |
| Réserve de colle | `glue_relief` | 1 mm au fond de chaque mortaise |
| Ajouter les tenons | `tenon_bodies` | Coché. Décoché, seules les mortaises sont creusées |

Exemple : une traverse de 18 × 45 mm contre un montant de 35 × 35 mm reçoit un faux tenon de
6 × 33 × 30 mm, 15 mm dans chaque pièce, dans des mortaises de 16 mm de profondeur.

### Dominos Festool

Choisissez une taille dans **Domino Festool** : les tenons sont alors des Dominos, aux cotes
de Festool, et les mortaises comme les tenons ont des bouts en demi-cercle, comme les taille la
machine. Les champs épaisseur, largeur et longueur sont alors masqués ; le nombre de tenons, la
réserve de colle et les corps fonctionnent comme plus haut, et les corps s'appellent
`Domino 1`, `Domino 2`, etc.

| Domino | Largeur | Machine |
|---|---|---|
| `4x20`, `5x30`, `6x40` | 16,6, 18,8, 19,8 mm | DF 500, 28 mm de profondeur au plus |
| `8x40`, `8x50`, `10x50` | 21,9, 21,9, 23,9 mm | DF 500 |
| `8x80`, `8x100`, `10x80`, `10x100` | 21,9, 21,9, 23,9, 23,9 mm | DF 700, 70 mm de profondeur au plus |
| `12x100`, `14x100`, `14x140` | 25,9, 27,9, 27,9 mm | DF 700 |

La première mortaise est serrée, de la largeur du Domino. **Largeur de la 2e mortaise** règle
l'autre, comme la molette de la machine : serrée ; moyenne, 6 mm de plus sur la DF 500 et 3 mm
sur la DF 700 ; large, 10 mm de plus sur la DF 500 et 3 mm sur la DF 700 (qui n'a que deux
réglages). Ce jeu permet d'aligner les pièces au collage.

La longueur se partage comme pour tout faux tenon : moitié dans chaque pièce, moins dans une
pièce mince. Un Domino qui demande une mortaise plus profonde que sa machine ne la taille est
refusé : prenez-en un plus court. Le tenon est dessiné à sa longueur nominale ; un vrai Domino
fait environ 2 mm de moins, ce que représente la réserve de colle.

## Entaille d'étagère

![Une étagère logée dans un côté, dans une entaille arrêtée avant le chant avant](docs/housing.png)

Sélectionnez, ou saisissez le nom de l'étagère, puis celui du côté. Le bout de l'étagère doit
toucher une face du côté. Le plugin creuse une entaille de la largeur de l'épaisseur de
l'étagère, et allonge l'étagère de la profondeur de l'entaille : elle mesure ainsi sa vraie
longueur.

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Profondeur | `depth` | Un tiers du côté, arrondi au millimètre |
| Jeu autour de l'étagère | `clearance` | 0 : l'entaille fait l'épaisseur de l'étagère. Sinon, l'entaille est plus large d'autant, moitié de chaque côté de l'étagère. Entaille droite seulement |
| Arrêt au début | `stop_start` | L'entaille débouche. Sinon, cette longueur de bois reste au bout le plus proche de l'origine |
| Arrêt à la fin | `stop_end` | Même chose, à l'autre bout |
| Pente en queue d'aronde 1:N | `slope` | 0 : une entaille droite. Sinon, une queue d'aronde glissée, de 4 à 10 : la languette s'élargit dans le côté selon cette pente, 6 pour 1:6 |

Exemple : une étagère de 18 mm entre de 6 mm dans un côté de 18 mm.

![Une étagère à languette en queue d'aronde, à moitié sortie de son entaille](docs/sliding-dovetail.png)

Une queue d'aronde glissée retient le côté contre l'étagère. À 1:6 et 6 mm de profondeur, la
languette fait 18 mm de large au fond et 16 mm au collet.

## Coupe d'onglet

![Deux pièces à plat coupées à 45 degrés, dessinées légèrement écartées](docs/miter.png)

Sélectionnez, ou saisissez les noms de deux pièces qui se rejoignent à un angle. Chacune est
coupée selon le plan qui va du coin extérieur au coin intérieur : à 45 degrés si les deux pièces
ont la même épaisseur, à un autre angle sinon.

Les pièces peuvent être dessinées l'une à travers l'autre à l'angle, ou l'une peut s'arrêter
contre l'autre : celle-là est d'abord prolongée jusqu'au coin extérieur. La commande vaut pour
des pièces sur chant, comme les côtés d'une boîte, et pour des pièces à plat, comme les côtés
d'un cadre.

Chaque coupe ajoute trois fonctions dans la timeline : une boîte outil, le déplacement qui la
fait pivoter, et la coupe. La profondeur de languette et les faux tenons n'apparaissent que s'il
y a une languette.

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Épaisseur de la languette | `spline` | 0 : pas de languette. Sinon, une languette rapportée de cette épaisseur en travers de la coupe, à mi-longueur. C'est un nouveau corps nommé `Miter spline 1`… |
| Profondeur dans chaque pièce | `spline_depth` | Un tiers de la pièce la plus mince |
| Faux tenons à la place | `keys` | 0 : une languette sur toute la coupe. Sinon, autant de faux tenons (8 au plus), chacun de la moitié de sa part de coupe, nommés `Miter key 1`… |
| Dominos Festool | `domino` | `none`, aucun. Sinon des Dominos de cette taille, à la place d'une languette : voir plus bas. `auto` (*Selon l'épaisseur des pièces*) prend le plus gros Domino d'au plus le tiers de la pièce la plus mince dont la rangée tient dans la coupe, et la réponse le nomme (`domino`) : un 4 × 20 dans un caisson de 18 mm |
| Nombre de Dominos | `count` | Autant qu'il en tient le long de la coupe d'un cadre, avec une demi-largeur de Domino de bois entre deux ; un tous les 120 mm environ le long de l'angle d'une boîte. 8 au plus |
| Largeur de la 2e mortaise | `domino_fit` | `tight`, serrée, comme Festool pour un cadre. `medium` ou `wide` élargissent les mortaises de la deuxième pièce dans le sens de la rangée |
| Ajouter les Dominos comme corps | `tenon_bodies` | Oui : des corps nommés `Domino 1`… |

**Des Dominos dans un onglet.** Chaque Domino est d'équerre à la coupe, la moitié de sa longueur
dans chaque pièce, comme la DF 500 ou la DF 700 le fraise dans une face d'onglet. La rangée suit
le grand côté de la coupe :

- Dans un cadre posé à plat, elle suit la coupe, de la pointe extérieure vers le coin intérieur,
  les Dominos à mi-épaisseur. Une mortaise part de la coupe vers les chants extérieurs des
  traverses : elle garde donc sa profondeur et 2 mm de bois depuis la pointe extérieure, mais
  seulement 2 mm depuis le talon, le coin intérieur, comptés d'équerre aux chants. La rangée est
  donc plus près du talon. Le plateau de tabouret de Festool, en traverses de 60 × 20, prend deux
  Dominos 5 × 30, à 15 mm de profondeur dans chaque traverse ; un cadre en traverses de 30 mm en
  prend un.
- Dans une boîte en onglet, elle suit l'arête de l'angle, les Dominos au milieu de la coupe quand
  ils y tiennent. Le bois s'épaissit vers le coin intérieur, le talon de l'onglet : quand le
  milieu est trop mince, la rangée se décale vers le talon, juste assez pour garder 2 mm de bois
  vers les faces extérieures, et jamais moins de 2 mm vers les faces intérieures, comptés
  d'équerre aux faces. La réponse donne où elle croise la coupe, `domino_from_outer_corner_mm`.
  Une boîte en 18 mm prend des Dominos 4 × 20, décalés de 2,1 mm vers le talon ; une boîte en
  22 mm prend des 5 × 30. Un plus long est refusé, avec la plus grande longueur qui tient.

La commande refuse un Domino avec une languette. Le faux tenon refuse deux pièces déjà assemblées
en onglet : ses tenons suivraient les boîtes des pièces au lieu de la coupe.

![Une coupe d'onglet avec une languette rapportée, les pièces dessinées en transparence](docs/miter-spline.png)

## Rainure et languette

![Deux lames d'un panneau, l'une avec une languette et l'autre avec une rainure, dessinées écartées](docs/tongue-groove.png)

Sélectionnez, ou saisissez les noms de deux pièces qui se touchent chant contre chant. La
première reçoit une languette sur tout le chant, la deuxième la rainure correspondante.

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Épaisseur de la languette | `thickness` | Un tiers de l'épaisseur des pièces, centrée. Une pièce à languette plus mince que l'autre et affleurant sur une face reçoit une languette bâtarde : la moitié de son épaisseur, contre son autre face, avec un seul arasement |
| Longueur de la languette | `depth` | La moitié de l'épaisseur des pièces, arrondie au millimètre, 10 mm au plus |
| Réserve de colle | `glue_relief` | 1 mm au fond de la rainure |
| Fausse languette | `spline` | Décoché. Coché : les deux pièces sont rainurées, et une lame à part, `Spline 1`, remplit les deux rainures, 2 mm plus courte qu'elles |

Exemple : deux pièces de 18 mm reçoivent une languette de 6 × 9 mm dans une rainure de 10 mm de
profondeur.

## Enture

![Deux pièces aboutées par une longue pente, dessinées légèrement écartées](docs/scarf.png)

Sélectionnez, ou saisissez les noms de deux pièces de même direction qui se chevauchent, bout
sur bout. Chacune est coupée selon une pente qui court sur tout le chevauchement, d'une face à
l'autre. La longueur du chevauchement fixe la pente : huit épaisseurs donnent 1:8.

Des pièces dessinées bout à bout, jointives ou un peu écartées, dans l'alignement, n'ont pas
besoin de se chevaucher : la première glisse sur la seconde de la longueur de la **pente**, 1:8
sauf si vous en donnez une autre, puis les deux sont coupées. L'ensemble perd d'autant en longueur.

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Retourner la pente | `flip` | Décoché : la pente part de la face opposée à l'origine |
| À redans, avec une clef | `key` | Décoché : une pente simple. Coché : une enture à redans, voir plus bas |
| Largeur de la clef | `key_width` | La moitié de l'épaisseur des pièces, au plus un tiers du chevauchement. Affiché quand la clef est cochée |
| Pente 1:N de pièces jointives | `slope` | 8. Des pièces qui se chevauchent déjà gardent leur chevauchement |

Avec **Mettre d'abord la première pièce en place**, la première pièce est déplacée pour que les deux se
chevauchent de huit épaisseurs, alignées en largeur et en épaisseur.

![Une enture à redans : deux pièces en crochet et la clef entre elles, une pièce dessinée en transparence](docs/scarf-key.png)

Une enture à redans a deux marches à la place de la pente. Chaque pièce garde un crochet,
3/8 de l'épaisseur jusqu'au milieu du chevauchement et 5/8 au-delà, et une clef remplit la
marche entre les deux crochets : elle empêche les pièces de se séparer. La clef est un nouveau
corps nommé `Scarf key 1`. Elle fait une demi-épaisseur de long, sauf si **Largeur de la clef**
en décide autrement (au plus un tiers du chevauchement). Le chevauchement doit faire au moins trois épaisseurs. Les bouts sont coupés
d'équerre, sans sifflet.

## Queues d'aronde

![Quatre queues d'aronde tracées en ébéniste, la pièce à tenons dessinée en transparence](docs/dovetail.png)

Sélectionnez, ou saisissez le nom de la pièce à queues, dont le bout touche l'autre pièce, puis
le nom de la pièce à tenons. La première reçoit des queues qui traversent la deuxième, et la
deuxième reçoit les entailles correspondantes. Donnez un **Recouvrement** pour des queues
semi-cachées.

Le **Tracé** suit l'un des deux usages :

- **Ébéniste**, par défaut. Le module `a` vaut un cinquième de la longueur de queue :
  l'épaisseur de la pièce à tenons, moins le recouvrement. Les tenons font `a` au petit bout et
  `3a` à la base, d'où une pente de 1:5 (environ 79°) ; les tenons de rive font `2a` et `3a`,
  d'équerre côté extérieur. Le nombre de queues vaut `(L - 3a) / (e + a)`, arrondi à l'entier
  inférieur, `L` étant la largeur de l'assemblage et `e` l'épaisseur de la pièce à tenons ; les
  queues se partagent ce que laissent les tenons.
- **Menuisier**. La règle du cube : la largeur est divisée en un nombre pair de divisions d'environ
  une épaisseur de la pièce à queues. À mi-longueur, queues et tenons font chacun une division,
  avec un demi-tenon à chaque rive. La pente est de 1:6.

![Trois queues d'aronde tracées en menuisier, sur les mêmes pièces](docs/dovetail-joiner.png)

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Tracé | `style` | `cabinetmaker` (ébéniste) ; ou `joiner` (menuisier) |
| Nombre de queues | `count` | Selon le tracé, d'après la largeur |
| Bois | `wood` | `any` (indifférent) ; `softwood` (tendre, résineux) donne une pente de 6, `hardwood` (dur, feuillu) une pente de 8, quand la pente est vide |
| Pente 1:N | `slope` | 5 en ébéniste, 6 en menuisier. De 4 à 10 ; hors de 1:5 à 1:8, l'usage, un avertissement s'affiche |
| Largeur d'un tenon au petit bout | `pin` | `a` en ébéniste ; en menuisier, une division moins le fruit d'un flanc. Les tenons de rive font le double en ébéniste, la moitié en menuisier |
| Recouvrement | `lap` | 0 : queues traversantes. Sinon, le bois laissé devant les queues, pour des queues semi-cachées : 4 ou 5 mm sur une devanture de tiroir |

Exemple : deux pièces de 18 × 100 mm. En ébéniste, `a` = 3,6 mm : quatre queues larges de
18,7 mm au bout et de 11,5 mm à la base, entre des tenons de 3,6 mm et des tenons de rive de
7,2 mm au petit bout. En menuisier : six divisions de 16,7 mm, trois queues larges de 19,7 mm au
bout et de 13,7 mm à la base, des tenons de 13,7 mm.

Chaque queue ajoute neuf fonctions dans la timeline : la queue est d'abord réalisée comme un
corps à part, ses deux flancs sont coupés à la pente, puis elle creuse son entaille et rejoint
la pièce à queues.

## Vis

Sélectionnez, ou saisissez le nom de la pièce que la vis traverse, puis celui de la pièce où
elle mord. Les deux doivent se toucher. Le plugin perce un trou de passage dans la première
pièce, avec une fraisure pour la tête, et un avant-trou dans la deuxième. Il n'ajoute pas de
corps de vis.

Deux pièces dont les faces regardent dans le même sens, comme deux planches à plat, qui se
chevauchent vues de dessus n'ont pas besoin de se toucher : dessinées dans le même plan ou
écartées, la première est posée sur la seconde, face contre face, avant d'être vissée.

Vis et tourillons ensemble (0.27.2 et suivants) : sur un assemblage qui a déjà des tourillons,
les vis laissées à elles-mêmes se placent entre eux, une entre deux tourillons et une entre
chaque bord et le tourillon voisin : deux tourillons reçoivent donc trois vis. Un nombre de vis
ou des distances qui mettraient une vis sur un tourillon sont refusés, avec l'endroit où elle
tomberait. Des tourillons ou des chevilles qui font partie du corps d'une pièce ne sont pas la
pièce : les vis partent de ses faces, pas du bout des chevilles.

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Diamètre de la vis | `diameter` | 4 mm. Le trou de passage fait 0,5 mm de plus, l'avant-trou 0,7 fois la vis |
| Longueur de la vis | `length` | Deux fois et demie la première pièce, arrondie à 5 mm, sans dépasser les deux pièces moins 3 mm |
| Nombre de vis | `count` | Une, deux à partir de 60 mm, puis une tous les 150 mm environ |
| Premier, depuis le bord avant | `front_distance` | Répartis selon le nombre (voir *Distances depuis les bords*) |
| Dernier, depuis le bord arrière | `back_distance` | Comme depuis l'avant |
| Entraxe maximal | `max_pitch` | 150 mm, dès qu'une distance est donnée |
| Pas fixe | `step` | Aucun : répartis régulièrement. 96 avec 37 depuis l'avant donne le système 32 mm |
| Bord avant du côté éloigné | `flip_front` | Décoché : le bord avant est celui du plus petit X, Y ou Z |
| Fraiser les têtes | `countersink` | Coché : une fraisure à 90 degrés, large de deux diamètres |
| Bois | `wood` | `any` : un avant-trou de 0,7 diamètre ; `softwood` : 0,55 diamètre, la vis tient mieux dans un bois tendre |

Exemple : un côté de 18 mm sur un bout d'étagère reçoit deux vis de 4 × 45 mm : trous de 4,5 mm
fraisés à 8 mm, et avant-trous de 3 mm profonds de 27 mm.

## Lamelles

Sélectionnez, ou saisissez les noms de deux pièces qui se touchent. Le plugin creuse dans chaque
pièce la fente que laisse la lame de 100 mm d'une lamelleuse, épaisse de 4 mm, et ajoute chaque
lamelle comme un nouveau corps nommé `Biscuit 1`, `Biscuit 2`, etc.

| Champ | Nom dans un script | Vide signifie |
|---|---|---|
| Taille de la lamelle | `size` | 20. Les tailles 0, 10 et 20 entrent de 8, 10 et 12 mm dans chaque pièce |
| Nombre de lamelles | `count` | Une tous les 150 mm environ |
| Premier, depuis le bord avant | `front_distance` | Répartis selon le nombre (voir *Distances depuis les bords*) |
| Dernier, depuis le bord arrière | `back_distance` | Comme depuis l'avant |
| Entraxe maximal | `max_pitch` | 150 mm, dès qu'une distance est donnée |
| Pas fixe | `step` | Aucun : répartis régulièrement. 96 avec 37 depuis l'avant donne le système 32 mm |
| Bord avant du côté éloigné | `flip_front` | Décoché : le bord avant est celui du plus petit X, Y ou Z |
| Ajouter les lamelles comme corps | `biscuit_bodies` | Coché. Décoché, seules les fentes sont creusées |

Les pièces doivent faire au moins 10 mm d'épaisseur à l'endroit du contact.

## Distances depuis les bords

Les tourillons, les vis et les lamelles se suivent le long du contact des deux pièces. Avec un nombre
seul, ou rien, ils sont répartis régulièrement, avec un demi-entraxe à chaque bout. Quatre champs les
placent plutôt depuis les bords :

- **Premier, depuis le bord avant** et **Dernier, depuis le bord arrière**, jusqu'aux centres. Si
  vous n'en donnez qu'un, l'autre bout prend la même distance.
- **Entraxe maximal** : le plugin en met le moins possible sans dépasser cet écart, répartis
  régulièrement entre le premier et le dernier. Ou donnez le nombre, mais pas les deux. Un entraxe
  maximal seul laisse un demi-entraxe à chaque bout.
- **Pas fixe**, pour le système 32 mm : le premier à la distance avant, puis un à chaque pas, et aucun
  plus près du bord arrière que la distance arrière (vide : celle de l'avant). Rien n'est réparti : le
  reste va à l'arrière. Avec un nombre, seulement autant. Il demande la distance avant, et ne va pas
  avec un entraxe maximal.

Le plugin ne sait pas où est la façade d'un meuble. Le *bord avant* est le bout du contact au plus
petit X, Y ou Z le long de la rangée : pour un côté et un dessous dessinés avec la façade à Y = 0,
c'est l'avant. Cochez **Bord avant du côté éloigné** quand la façade est à l'autre bout. Les distances
se mesurent là où les deux pièces se touchent : depuis l'avant d'une étagère en retrait, pas depuis
l'avant du côté. Le pas fixe fait exception : sa grille est celle de la pièce percée dans sa face. Une
étagère en retrait est donc assemblée à 37, 133, 229 mm… de l'avant du côté, sur la même grille que le
dessous et le dessus. Une position trop près de l'avant de l'étagère est laissée de côté.

Exemple : `front_distance` 37 et `back_distance` 32 sur un côté profond de 597 mm. Avec `step` 96, six
vis, à 37, 133, 229, 325, 421 et 517 mm. Avec `max_pitch` 96, sept : la première à 37 mm, puis une tous
les 88 mm, la dernière à 32 mm de l'arrière.

Dans une conception en pouces, tapez l'unité d'une cote métrique : `96 mm`. Un 96 seul vaut 96 pouces.
Un pas ou un entraxe maximal de plus de 800 mm est refusé, pour que cette étourderie se voie.

Une distance trop courte pour la quincaillerie, ou une rangée qui ne tient pas, est refusée avec la
raison.

## Répéter un assemblage sur plusieurs pièces

**Répéter** (ruban), ou **Répéter…** (sous le panneau Assemblages), refait un assemblage sur d'autres
pièces, avec les mêmes réglages. Faites l'assemblage une fois avec sa propre fenêtre, sur deux pièces,
et vérifiez-le. Choisissez-le ensuite dans le panneau, cliquez **Répéter…**, puis cliquez les
premières pièces (par exemple le dessous, le dessus et les étagères fixes) et les deuxièmes (les deux
côtés). Chaque première pièce reçoit l'assemblage avec chaque deuxième pièce qu'elle touche.

- *Assemblage* nomme l'assemblage à répéter : choisissez-le dans la liste, qui donne les assemblages du
  projet par leur nom (`Screws: Bottom / Left`). **Répéter…** le remplit ; si la conception
  n'a qu'un assemblage, il peut rester vide.
- *Première* et *deuxième* sont celles de l'assemblage : pour des vis, les pièces sous les têtes, puis
  celles où elles mordent ; pour un tenon et mortaise, les traverses, puis les montants.
- Chaque paire reçoit son propre assemblage, avec son dossier dans l'historique, sa ligne dans le
  panneau et ses réglages : modifiez, remplacez ou supprimez l'un sans toucher aux autres. **Mettre à
  jour les assemblages** les refait. Le tout s'annule en une fois.
- Pour des vis, une paire choisie dans l'autre sens (une étagère, puis le côté qu'elle touche) est
  inversée d'elle-même : les vis traversent le côté et entrent dans le chant de l'étagère. Le journal
  du plugin la nomme.
- Une paire qui a déjà cette sorte d'assemblage est laissée telle quelle. L'assemblage répété peut donc
  être parmi les pièces, et après avoir ajouté une étagère vous pouvez relancer la même répétition.
- Aucune pièce n'est déplacée, et deux pièces qui ne se touchent pas ne font pas une paire. Une
  première pièce qui ne touche aucune des deuxièmes est nommée dans le journal du plugin.
- Si l'assemblage ne tient pas dans une des paires, le message la nomme et rien n'est changé.
- C'est une tâche longue, comme la mise à jour. Pour un très grand nombre (une soixantaine de rangées de
  sept tourillons), le plugin fait ce qui tient et dit combien il en reste : relancez sur les mêmes pièces.
- Une rainure se taille dans une seule pièce : elle ne se répète pas.
- Un script peut donner la sorte d'assemblage et ses réglages au lieu d'un assemblage déjà fait :
  `{"with": "dowels", "settings": {"front_distance": 37, "step": 96}, "first": ["Bottom", "Top"], "second": ["Left", "Right"]}`.
  Avec `joint`, `settings` contient les champs à changer. La réponse donne `made`, `remaining`,
  `already_joined`, `touching_none` et `swapped`.

## Mettre à jour les assemblages après un changement

Les usinages d'un assemblage sont de simples boîtes et cylindres à cotes fixes : ils ne suivent
pas les paramètres. Le plugin garde donc dans le fichier chaque assemblage qu'il fait, avec ses
réglages et les pièces qu'il relie, et range ses fonctions dans un dossier de l'historique, par
exemple `Mortise and tenon: Traverse / Montant`.

Après un changement de paramètres, cliquez **Mettre à jour les assemblages**. La commande
supprime le dossier de chaque assemblage et refait les assemblages, dans l'ordre où ils ont été
faits, sur les pièces telles qu'elles sont, avec leurs réglages d'origine. Un assemblage fait à
partir de la sélection est refait sur les mêmes pièces, sans rien sélectionner. Le tout s'annule
en une fois.

- Pour retirer un assemblage, choisissez-le dans le panneau Assemblages et cliquez **Supprimer**
  (0.17.0 et suivants), ou supprimez son dossier dans l'historique : la mise à jour l'oublie.
  Ne dégroupez pas le dossier d'un assemblage : la mise à jour s'arrêterait, faute de le trouver.
- Un assemblage qui ne tient plus, par exemple une traverse éloignée de son montant, arrête la
  mise à jour. Le message nomme l'assemblage, et rien n'est modifié.
- Une pièce renommée dans le navigateur (0.27.1 et suivants) : le panneau Assemblages l'affiche
  aussitôt sous son nouveau nom. La prochaine action du plugin qui touche aux assemblages (Mettre
  à jour, un nouvel assemblage, Modifier, Remplacer, Répéter, Supprimer) leur donne le nouveau nom
  et renomme leurs dossiers. Une pièce renommée et modifiée à la fois est retrouvée par les
  fonctions de ses assemblages, et reste *à mettre à jour* d'ici là. Avant la 0.27.1, la mise à
  jour s'arrêtait : plus aucune pièce ne portait l'ancien nom.
- Une traverse dont l'épaulement suit un montant incliné (un pied qui s'écarte, l'épaulement
  coupé en biais) entre un peu dans la boîte du montant. Depuis la 0.13.0, son tenon est refait sur
  la face du montant où elle entre, comme pour une traverse coupée d'équerre.
- Les fonctions d'un assemblage repartent en fin d'historique. Une fonction faite après un
  assemblage, sur la même pièce, passe devant lui après une mise à jour. Une fonction qui se sert
  d'une pièce, comme une Combinaison qui entaille une tablette avec les pieds, voit alors la pièce
  sans ses assemblages.
- La mise à jour est un long calcul (0.16.0 et suivants) : elle refait tous les assemblages en une
  seule exécution, quel que soit leur nombre. Pendant ce temps, une ligne du panneau des
  opérations, en bas à droite de la vue, nomme l'assemblage en cours et remplit sa barre ; sa croix
  rouge arrête la mise à jour et laisse le fichier tel qu'il était. Avant 0.16.0, une exécution
  ordinaire avait droit à 256 commandes, et un fichier d'une trentaine d'assemblages demandait
  plusieurs passes.
- Une très grande mise à jour (une soixantaine de rangées de sept tourillons) fait ce qui tient et dit
  dans le journal du plugin combien d'assemblages il reste : relancez-la pour finir.
- Un script peut encore découper la mise à jour : avec `call_budget` (par exemple 256), elle refait
  ce qui tient dans ce nombre de commandes et garde le reste pour la passe suivante (il lit
  `remaining` dans la réponse).
- Quand rien n'a changé depuis la dernière mise à jour menée jusqu'au bout (les mêmes
  assemblages, et chaque corps de même taille et à la même place), la mise à jour ne refait rien
  et laisse le fichier tel quel (un script lit `unchanged` dans la réponse). Cochez **Refaire tous
  les assemblages, même sans changement** pour tout refaire quand même.
- Les assemblages faits avec une version antérieure à 0.12.0 ne sont pas gardés : supprimez-les
  et refaites-les pour pouvoir les mettre à jour.

## Le panneau Assemblages

Le panneau *Assemblages*, docké à droite, liste les assemblages du fichier ouvert : leur sorte,
leurs pièces et leur état. Sa ligne d'état dit s'il faut les mettre à jour.

- Un assemblage est *fait* ; *à mettre à jour* quand une de ses pièces a changé depuis qu'il a été
  fait (un paramètre, une pièce déplacée ou recoupée), ou quand une mise à jour s'est arrêtée
  avant lui ; *supprimé* quand son dossier a été effacé à la main.
- Avec SolidCraft 0.53 et suivants, le panneau suit le fichier tout seul : ouvrez un fichier,
  changez un paramètre, annulez, et la liste et les états suivent. Sur un fichier dont la mesure
  est trop longue pour comparer pièce par pièce dans le peu de temps que SolidCraft laisse au
  panneau (une quarantaine de corps ou plus), la ligne d'état dit seulement *Modifié : cliquez
  Mettre à jour les assemblages. Actualiser montre lesquels.* ; cliquez **Actualiser** pour le
  voir. Au-delà de 60 assemblages, seule la ligne d'état suit toute seule.
- **Mettre à jour les assemblages** lance la mise à jour (voir plus haut).
- **Actualiser** relit les assemblages et vérifie chacun : ses pièces, et si son dossier est
  toujours dans l'historique. Avant SolidCraft 0.53, le panneau ne suit pas le fichier tout seul
  et sa liste est vide au départ : Actualiser la remplit. Chaque assemblage que le plugin fait ou
  modifie l'actualise aussi.
- Sous le tableau, **Modifier**, **Remplacer…**, **Répéter…** et **Supprimer** agissent sur la ligne choisie
  (SolidCraft 0.53 et suivants ; avant, ils prennent les pièces sélectionnées dans la vue). **Un
  double clic sur une ligne** ouvre la fenêtre de cet assemblage, comme Modifier (SolidCraft 0.51
  et suivants).

Faites glisser le titre du panneau pour le docker en bas ou à gauche. Vous l'avez fermé ? Dans le
ruban, Assemblages ▾ › *Actualiser le panneau Assemblages* le rouvre, comme le fait d'entrer dans
l'espace *Menuiserie*.

## L'espace de travail Menuiserie

Depuis 0.16.0, avec SolidCraft 0.51.2 et suivants, le plugin ajoute un espace de travail
**Menuiserie** à côté de Conception et Rendu : choisissez-le dans le sélecteur d'espaces, au bout
gauche du ruban. Son onglet unique montre chaque assemblage par son propre bouton, en cinq groupes
(Tenons, Rainures, Angles, Chevilles et vis, Assemblages), avec le panneau Assemblages à droite, le
Navigateur et l'Historique. Repassez en Conception pour dessiner ou déplacer les pièces. Avec
SolidCraft 0.53 et suivants, le panneau liste tout seul les assemblages du fichier ouvert ; avant,
cliquez **Actualiser**.

Après une mise à jour du plugin, redémarrez SolidCraft avant de revenir dans l'espace.

## Modifier un assemblage

**Modifier** rouvre la fenêtre d'un assemblage, remplie avec les réglages qui l'ont fait.
Sélectionnez d'abord les pièces de l'assemblage (une seule suffit quand elle n'a qu'un
assemblage), ou choisissez l'assemblage dans la liste Assemblage de la fenêtre, puis **Modifier** ;
ou double-cliquez l'assemblage dans le panneau Assemblages. La liste donne les assemblages du
projet par leur nom ; un script donne ce nom, ou une partie du nom du dossier de l'assemblage. Dans la fenêtre de
l'assemblage, changez ce qu'il faut et cliquez Appliquer : l'assemblage est refait à sa place, et
la mise à jour garde ses nouveaux réglages.

- La fenêtre indique, grisé au bas des *Réglages fins*, l'assemblage qu'elle modifie (*Assemblage modifié*). Elle
  ne le remplace que si elle s'applique aux mêmes pièces : choisissez une autre pièce et vous
  faites un nouvel assemblage à côté de l'ancien.
- Ouvrir la fenêtre ne change rien : Appliquer marche au premier clic, et la modification tient
  en un pas d'annulation.
- Un script ne peut pas ouvrir de fenêtre. Il donne les champs à changer dans `settings`, et
  l'assemblage est refait aussitôt : `{"joint": "Rail / Stile", "settings": {"length": 20}}`. Les
  outils MCP de SolidCraft l'acceptent aussi : Modifier, Remplacer, Répéter et Mettre à jour les
  assemblages prennent des champs en plus de leur fenêtre (`settings`, `with`, `call_budget`),
  là où les autres entrées ne prennent que les leurs.

## Remplacer un assemblage par une autre sorte

Depuis 0.17.0, **Remplacer…** change la sorte d'un assemblage sur les mêmes pièces : des queues
d'aronde deviennent un tenon et mortaise, un tenon devient des tourillons. Choisissez
l'assemblage dans le panneau Assemblages et cliquez **Remplacer…** (ou **Remplacer** dans le
ruban, ses pièces sélectionnées ou l'assemblage choisi dans sa liste). Une petite fenêtre
demande la nouvelle sorte ; **Remplacer** ouvre la fenêtre de cette sorte, remplie avec les deux
pièces. Réglez-la et cliquez Appliquer : l'ancien assemblage est retiré, les pièces reviennent
comme avant lui, et le nouveau prend sa place dans la liste. La mise à jour refait ensuite le
nouveau.

- La fenêtre du nouvel assemblage montre, grisé au bas des *Réglages fins*, l'assemblage qu'il remplace. Elle ne le
  remplace que si ses pièces sont celles de l'ancien ; une rainure en prend une seule.
- Les fonctions du nouvel assemblage vont à la fin de l'historique, comme après une mise à jour.
  Le remplacement s'annule en une fois.
- Un script donne la sorte et les réglages du nouvel assemblage, et le remplacement est fait tout
  de suite : `{"joint": "Rail / Stile", "with": "dowels", "settings": {"count": 3}}`.

**Supprimer** (panneau, ou **Supprimer** dans le ruban) retire un assemblage : son dossier quitte
l'historique, ses pièces reviennent comme avant lui, et le plugin l'oublie. Une annulation le
remet.

## Limites de cette version

- Les pièces doivent être alignées sur les axes X, Y ou Z. Le plugin lit la boîte englobante de
  chaque corps : une pièce en biais n'est pas prise en charge. Une face cliquée pour
  une rainure doit aussi être d'équerre avec un axe. Pour un tenon et mortaise, la face du
  montant peut être inclinée (voir *Un montant incliné*) ; les autres assemblages demandent
  toujours des faces d'équerre.
- La profondeur du montant est celle de sa boîte englobante dans l'axe de l'assemblage. Un
  montant avec un pied ou un retour est donc mesuré trop profond : fixez alors vous-même la
  longueur du tenon.
- Les cotes sont des nombres. Elles ne suivent pas seules un paramètre : après un changement,
  cliquez **Mettre à jour les assemblages** (voir plus haut). Un assemblage qui se reconstruit
  seul attend les fonctions paramétriques par plugin, prévues pour une phase ultérieure du RFC
  des plugins de SolidCraft.
- Travaillez avec le composant racine actif. Une pièce placée dans un composant qui a été
  tourné ou déplacé n'est pas encore prise en charge : tournez le corps lui-même, pas son
  composant. Le plugin vérifie où chaque assemblage est arrivé ; s'il n'est pas à l'endroit
  prévu, il ne modifie rien et le dit.
- Un tenon ne s'ajuste pas encore à une rainure déjà creusée dans la traverse ou le montant.
- Un assemblage ne voit pas les autres. Les tourillons de deux traverses posées sur deux faces
  opposées d'un montant mince peuvent se rejoindre au milieu : donnez alors une longueur plus
  courte. Deux pièces déjà reliées par des tenons ou des queues peuvent recevoir des tourillons,
  des vis ou des lamelles : elles sont lues comme se touchant sur la face où la première entre.
- L'enture à redans a des bouts d'équerre et une clef simple, pas une paire de coins croisés. La coupe d'onglet traverse toute la pièce.
- Les coupes en biais ajoutent beaucoup de fonctions : six pour un onglet ou une enture, neuf
  par queue d'aronde.
- SolidCraft arrête une commande de plugin au bout de 30 secondes. Un appel fait donc au plus
  30 tourillons, 30 lamelles, 40 faux tenons (24 dominos avec leurs corps, 36 sans), 15 vis,
  20 queues d'aronde ou 60 divisions de
  queues droites. Au-delà, la commande refuse et ne modifie rien. Le nombre calculé d'après la
  longueur s'arrête au même chiffre : sur un très long assemblage, les pièces sont plus espacées.
- Les lamelles, tourillons, faux tenons et mortaises sont à l'intérieur des pièces, là où l'aperçu
  de SolidCraft ne peut pas les montrer. Dans l'aperçu d'une fenêtre d'assemblage, chacun est
  signalé par une fine plaque orange qui traverse la pièce et dépasse de 0,5 mm de ses faces.
  « Tailler l'assemblage » ne crée jamais ces plaques.
- Le paquet français donne ses messages en français ; les noms des dossiers d'assemblage
  (*Mortise and tenon: Rail / Stile*) restent en anglais, tels que les conceptions les gardent.

## Lancer depuis un script

Avec `solidcraft-cli`, inspectez le plugin, puis passez la valeur `approval` qu'il renvoie à
`plugin.run`. Les entrées sont `mortise-tenon`, `groove`, `half-lap`,
`dowels`, `box-joint`, `loose-tenon`, `housing`, `miter`, `tongue-groove`, `scarf`, `dovetail`,
`screws` et `biscuits`, plus `update-joints`, sans paramètre, `edit-joint` (voir Modifier un assemblage),
`replace-joint` et `delete-joint` (voir Remplacer un assemblage par une autre sorte), `repeat-joint`
(voir Répéter un assemblage sur plusieurs pièces), et `panel-refresh`,
dont la réponse donne chaque assemblage avec son état et la ligne d'état.
Tous les assemblages sauf les deux premiers reçoivent les deux corps dans `first` et `second`.
Chaque corps est une liste d'un nom, `["Rail"]`, ou la référence qu'envoie un clic,
`[{"type": "body", "name": "Rail"}]` : SolidCraft refuse un nom seul. Un script peut omettre les
corps et régler d'abord la sélection avec `select.set`.

```json
[{"command": "plugin.inspect", "params": {"path": "dist/wood-joinery"}}]
```

```json
[{"command": "plugin.run", "params": {
  "path": "dist/wood-joinery",
  "approval": "LA_VALEUR_APPROVAL_DE_INSPECT",
  "entry": "mortise-tenon",
  "params": {"rail": ["Rail"], "stile": ["Stile"], "variant": "haunched"}
}}]
```

```json
[{"command": "plugin.run", "params": {
  "path": "dist/wood-joinery",
  "approval": "LA_VALEUR_APPROVAL_DE_INSPECT",
  "entry": "groove",
  "params": {"body": ["Leg"], "face": "+x", "offset": 6, "stop_start": 80}
}}]
```

```json
[{"command": "plugin.run", "params": {
  "path": "dist/wood-joinery",
  "approval": "LA_VALEUR_APPROVAL_DE_INSPECT",
  "entry": "dowels",
  "params": {"first": ["Rail"], "second": ["Stile"], "diameter": 8, "count": 2}
}}]
```

Les noms des paramètres et les valeurs (`haunched`, `+x`…) sont les mêmes dans toutes les
langues : seuls les textes affichés sont traduits.

## Construire

Il faut Rust avec la cible `wasm32-unknown-unknown` (`rustup target add wasm32-unknown-unknown`)
et Python 3.

```sh
./build.sh
```

Le script écrit un paquet par langue : `dist/wood-joinery-en.zip` (anglais) et
`dist/wood-joinery-fr.zip` (français). Le paquet français a son propre composant, construit avec
l'option `fr`, pour que ses messages soient en français.

## Publier une version

Les paquets d'une version sont construits par la CI, pas sur un poste
(`.github/workflows/release.yml`). Mettre la nouvelle version dans `Cargo.toml`,
`plugin/plugin.json` et `solidcraft-workshop.json`, écrire `docs/release-notes-<version>.md`, puis
pousser un tag :

```sh
git tag v0.27.0 && git push origin v0.27.0
```

Le workflow vérifie que le tag et les trois versions concordent, lance les tests, construit les
paquets depuis le commit tagué, atteste leur provenance et les joint à la version avec
`SHA256SUMS.txt`. Pour vérifier un paquet téléchargé :

```sh
gh attestation verify wood-joinery-fr.zip --repo WilliamHJKL/solidcraft-wood-joinery
```

## Tester

```sh
cargo test                                   # le calcul de chaque usinage
tests/check.py /chemin/vers/solidcraft-cli   # le plugin emballé, dans un vrai SolidCraft
tools/plugin_test.py /chemin/vers/solidcraft-cli  # les cas de plugin/tests, avec le plugin test de SolidCraft
tools/solidcraft_checks.sh /chemin/vers/solidcraft-cli  # plugin check, les cas et check.py, comme la CI
tests/shapes.py /chemin/vers/solidcraft-cli  # chaque assemblage, pièces tournées de 12 façons, reste le même
```

`tests/check.py` lance chaque commande, compare les volumes mesurés à des
valeurs calculées à la main, et vérifie l'annulation, les refus, la réouverture d'un fichier
sans le plugin, et chaque paquet traduit.

`plugin/tests/` contient au moins un cas par entrée, au format que lit
`solidcraft-cli plugin test --require-cases` de SolidCraft : l'entrée, ses champs, le design de
départ (un de ceux d'`examples/`) et ce qui est attendu. `tools/plugin_test.py` les pose à côté
d'une copie du paquet, car les zips publiés ne contiennent pas de tests. À chaque envoi, la CI
lance `tools/solidcraft_checks.sh` sur les paquets qu'elle a construits, dans le plus ancien
SolidCraft que le manifeste accepte et dans la dernière version ; une publication le lance
aussi avant de publier.

## Traduire

SolidCraft affiche les textes d'un plugin tels que son manifeste les donne, dans une seule
langue. Les textes anglais sont dans `plugin/plugin.json`. Une traduction tient en un fichier,
`plugin/locales/<langue>.json`, qui associe chaque texte anglais à sa traduction ;
`plugin/locales/fr.json` sert de modèle.

SolidCraft refuse un manifeste de plus de 64 Kio (16 Kio avant la 0.45). Les textes du
formulaire restent courts quand même : la règle d'un champ est dans son titre, comme
« Épaisseur du tenon (vide = 1/3 de la traverse) », et ce README porte les explications longues.
La construction échoue au-delà de 56 Kio, pour garder de la place aux prochains assemblages.

`./build.sh` écrit alors `dist/wood-joinery-<langue>.zip`. La construction échoue si un texte
n'a pas de traduction, ou si une traduction ne sert plus : une langue ne peut pas prendre de
retard.

Les messages du plugin se traduisent à part, dans `plugin/messages/<langue>.json` : chaque
message anglais avec `{}` à la place d'une valeur, et sa traduction (voir `src/lang.rs`). Une
langue qui a un fichier de messages et une option à son nom dans `Cargo.toml` reçoit son propre
composant ; un message sans modèle reste en anglais.

## Licence

MIT OR Apache-2.0, comme SolidCraft. `wit/plugin.wit` est l'interface de plugin de SolidCraft
(`craft:plugin@0.2.0`), copiée de son dépôt sous la même licence.
