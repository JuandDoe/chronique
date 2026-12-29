---
paths:
  - "jeu/**"
---

# L'image

- **Elle regarde, elle ne décide de rien.** Elle tient la bulle derrière une `Vitre` : on lit tout, on n'écrit que par `ordonner()` et `tic()`. Aucune règle du monde n'entre ici.
- **Elle suit la charte.** Lire [jeu/CHARTE_GRAPHIQUE.md](../../jeu/CHARTE_GRAPHIQUE.md) avant de toucher à ce qui se voit.
- **Toute chose visible se dessine dans les deux rendus**, le simple (`jeu/src/`) d'abord, puis le pixel (`jeu/src/pixel/`), qui le double et n'invente rien.
- Un nouvel ordre prend sa ligne dans `gestes.rs`, la liste `F1` commune au clavier et à la manette. La manette appuie sur les touches du clavier : elle n'a pas de règle à elle.
- Ce qui se prépare au début va dans `Lever`, pas dans `Startup` : la partie n'est pas encore là.
- `--photo` prend une image et échoue si elle enfreint la charte (`pixel/controle.rs`).
- `matiere.wesl` peint les surfaces ; `ecran.wesl` fait contours, reflets, brume et palette.
