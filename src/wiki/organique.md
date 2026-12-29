# Ce qui tient le monde

Un monde peut être plein d'événements et rester mécanique : tout arrive partout à la fois, chacun a du temps pour tout, le plus fort gagne toujours. Treize règles l'en empêchent. Aucune n'ajoute de contenu ; chacune remplace un chiffre qui tombait du ciel par quelque chose qui se passe entre des gens.

## Ce qui se compte

- **Le temps.** Une année a douze mois pour tout le monde. Un procès, un complot, un siège se prennent sur les mêmes jours que la moisson, et `evt()` les fait payer à ceux qui agissent. Un seigneur qui part laisse les clés à l'un des siens. Plus il tarde, plus l'autre s'y fait.
- **Ce qui marche.** Une nouvelle, une fièvre, une chanson, un prix n'arrivent quelque part qu'avec quelqu'un qui a fait la route. Un mort dont personne ne savait le nom reste attendu chez lui. Une maison ne remplace pas un chef tant qu'elle ne sait pas qu'il est mort.
- **L'or et les prix.** Un champ, une lame, une mule valent ce que deux personnes d'ici ont accepté la dernière fois.

## Ce qui tient dans les têtes

- **Obéir.** Un village paie parce qu'il croit que les autres paieront. Une défaite, un chef mort, un voisin qui refuse, et l'idée se défait, parfois de proche en proche.
- **Se taire.** Chacun attend, pour se lever, que d'autres soient déjà debout : l'un a besoin d'un voisin, l'autre de vingt. Une foire, un enterrement font voir combien l'on est. Le même village, moins une personne, ne bouge pas.
- **Se battre.** Chaque maison se fait une idée de la force des autres, juste ou non. D'accord sur celui qui perdrait, on plie ; on ne se bat que faute d'être d'accord.
- **Se souvenir.** Un champ tient à trois voisins qui ont vu, ou à une feuille dans un coffre. Quand le dernier meurt, quelqu'un essaie, et ce que dit le juge devient vrai.

```
use chronique::{modele::*, sim};

let mut w = sim::creer(Config { graine: 3, annees: 60, population: 300 });
w.simuler();
// Rien de tout cela n'est écrit d'avance : on le retrouve dans l'histoire, avec ce qui l'a provoqué.
let refus: Vec<&Evenement> = w.evts.iter().filter(|e| e.titre.ends_with("ne paie plus")).collect();
let pourquoi = refus.iter().filter(|e| !e.causes.is_empty()).count();
assert!(pourquoi * 2 > refus.len());
```

## Ce qui se passe entre les gens

- **Un coupable.** À chaque famine, chaque peste, chaque crue, quelqu'un montre quelqu'un du doigt : l'étranger, le mage, celui qu'on n'aimait déjà pas. De temps en temps, c'est le bon. Le fleuve déborde plus là où l'on a coupé les bois en amont.
- **Par les siens.** On juge aussi quelqu'un d'après ceux qu'il aime et ceux qu'il hait.
- **Se donner raison.** On finit par détester celui à qui l'on a fait du mal : il faut bien qu'il l'ait cherché.
- **Vouloir pareil.** Un rêve se prend chez un voisin qui a réussi. Deux amis qui veulent la même place ne le restent pas longtemps.
- **Trop d'héritiers.** Une maison qui dure a plus de fils que de terres. Les cadets se taillent une part, fondent un hameau ou prennent les bois.

Et sous tout cela, [chacun tire ses propres dés](crate::wiki::hasard) : ce qui change ici ne change là-bas que si quelqu'un l'y porte.

## Ce qu'on surveille

`cargo run --release --no-default-features --example organique` joue seize mondes de trois cents ans et mesure ce que ces règles doivent donner : des maisons qui montent et qui tombent, des attaquants qui perdent une fois sur deux, de l'or qui ne dort pas. Un point marque ce qui n'est pas encore où on le veut.
