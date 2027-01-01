# Chronique

Un monde médiéval avec magie qui vit tout seul. Il se lit comme une chronique dans Obsidian, se regarde sur une carte animée, et se vit de l'intérieur dans un jeu vu de dessus.

Personne n'écrit les histoires. Environ mille personnes croient, aiment, mentent et se vengent pendant 200 ans, et chaque événement garde ce qui l'a provoqué. Même graine, même monde.

## Lancer

Sans rien installer : la page [Releases](https://github.com/JuandDoe/chronique/releases) donne une archive pour Linux et une pour Windows. On la décompresse, on lance `jeu`.

Depuis le code :

Installer Rust : https://rustup.rs (sur Windows, accepter les « Visual Studio Build Tools » proposés).

| Pour | Dans le dossier du projet |
|---|---|
| lire une histoire dans Obsidian | `cargo run --release -- --graine 10` |
| faire vivre le monde en direct, avec sa carte | `cargo run --release -- vivre --graine 10` |
| garder la carte animée dans une page | `cargo run --release -- observer --graine 10` |
| regarder naître un monde de millions d'habitants | `cargo run --release -- creer --graine 1` |
| rouvrir ce royaume | `cargo run --release -- explorer monde-1-royaume` |
| en faire un coffre Obsidian | `cargo run --release -- raconter monde-1-royaume` |
| en tirer l'affiche à imprimer | `cargo run --release -- affiche monde-1-royaume` |
| exporter un lieu d'un grand monde | `cargo run --release -- descendre monde-1-royaume Montfaucon --sortie /tmp/montfaucon.chr` |
| exporter le lieu d'une personne de tout le registre | `cargo run --release -- descendre monde-1-royaume --qui '#14884' --sortie /tmp/josselin.chr` |
| retrouver les proches réels d'une personne | `cargo run --release -- siens monde-1-royaume '#14884' --an 200` |
| traduire cet instantané en petit monde | `cargo run --release -- traduire /tmp/montfaucon.chr --maximum 40` |
| regarder cet instantané dans le jeu pixel | `cd jeu && cargo run --release -- --instantane /tmp/montfaucon.chr --rendu pixel` |
| jouer | `cd jeu && cargo run --release` |

La première commande crée `monde-10`. Dans Obsidian : « Ouvrir un dossier comme coffre », puis `Accueil.md`.

| Option | Effet |
|---|---|
| `--graine N` | même graine, même monde |
| `--annees N` | durée de l'histoire (200 ans, ou 1 000 pour `creer`) |
| `--population N` | personnes suivies en même temps (1000) |
| `--sortie CHEMIN` | où écrire ; le programme refuse d'écraser un dossier existant |
| `--recits N` | affiche N récits dans le terminal |
| `--sans-fichiers` | simule sans rien écrire |
| `--taille T` | pour `creer` : `village`, `royaume` (par défaut), `continent`, `monde`, `auto` (la plus grande que la machine porte) ou `LARGEURxHAUTEUR` (ex. `8192x4608`) |
| `--rythme R` | pour `creer` : combien d'années du monde passent par seconde réelle quand on l'ouvre (défaut : 1) |
| `--an N` | pour `descendre` ou `siens` : année regardée (dernière par défaut) |
| `--qui QUI` | pour `descendre` ou `siens` : nom entier ou `#Aid` dans tout le registre |
| `--maximum N` | pour `traduire`, ou pour `--instantane` dans `jeu/` : personnes au maximum (120 par défaut, 500 au maximum) |

## Jouer

Tu arrives à pied dans un village, inconnu, avec cinq pièces. Personne ne t'attend, et rien ne t'explique quoi faire. Ou bien tu reprends la vie d'un habitant, avec ses dettes et ses ennemis (`--destin mage`, par exemple). Ou bien tu ne joues personne, et tu regardes (`--regarder`). Travailler, voler, soigner, commercer, servir un seigneur ou lui tenir tête, fonder un hameau, mourir et continuer avec ton héritier : les habitants font tout cela aussi, sans toi.

`F1` montre ce que tu peux faire. La partie se sauvegarde toute seule, et `F9` ouvre la liste.

Un lieu exporté par `descendre` s'ouvre avec `--instantane FICHIER` : le mode spectateur est implicite et aucune partie n'est écrite. Le jeu traduit au plus 120 personnes par défaut (`--maximum N`, jusqu'à 500) dans un monde d'accueil technique ; il ne copie pas le plan physique du grand monde.
Avec `--session`, le jeu écrit au contraire un `.session` qui embarque les octets exacts du `.chr` et le journal des ordres.
`--reprendre F.session` le rouvre sans le fichier d'origine ; `--session-de F.session` en recommence une neuve depuis la source embarquée.
Sans `--session`, le mode éphémère ne change pas.

La première compilation prend quelques minutes, à cause du moteur graphique Bevy. Sous Debian ou Ubuntu, il lui faut `libudev-dev`, `libwayland-dev` et `libxkbcommon-dev`.

## En savoir plus

- [Jouer](src/wiki/jouer.md) : les touches, et tout ce qu'on peut faire.
- [Regarder](src/wiki/regarder.md) : le direct, l'observatoire, la base de données, les limites.
- [Les grands mondes](src/wiki/grand.md) : un royaume, un continent ou un monde, où chaque habitant existe.
- [Ce qui produit les histoires](src/wiki/histoires.md) : croyances, guerres, peste, magie, reliques.

Ces pages font partie d'un wiki tiré du code, qui explique aussi comment le programme marche. Il s'ouvre dans le navigateur, avec une recherche :

```sh
cargo wiki
```

## Changer de version

Un monde vivant ou une partie se reprend tant que seul le dernier chiffre de la version a changé : de 0.9.0 à 0.9.1, oui ; de 0.9 à 0.10, non. Le programme refuse les autres sans y toucher.

Les parties du jeu ont mieux : chaque version laisse une copie d'elle-même à côté d'elles, et `F9` rouvre une ancienne partie avec la version qui l'a vue naître.

## Modifier le programme

`cargo test` vérifie les lois du monde : aucun mort n'agit, l'or ne vient que des mines, une même graine redonne le même monde. `./verifier` y ajoute tout le reste, robots compris, et Git refuse d'envoyer `main` sans lui. Les règles à respecter sont dans [CLAUDE.md](CLAUDE.md).

`cargo build --release --no-default-features` compile sans SQLite, donc sans aucune dépendance externe.
