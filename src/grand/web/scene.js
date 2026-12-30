// Ce qui prend la main sur le temps et sur la carte : une journée de bataille, une nouvelle qui court, un film.
//
// Repères : `Scene` est ce qu'on regarde en ce moment, ou rien ; `horloge()` rend ce qui tient le temps. Un `Tableau` a déjà les commandes ; chacun y ajoute ce qu'il montre : `peindre(p, vue, px)` pour la carte graphique, `ecrire()` pour le canevas, `frise(p, l, h)`, `titre()`, `survoler()`, `cliquer()`, `viser(jeton)`, `adresse()`.

let Scene = null;
const horloge = () => Scene || Temps;

/// Entre `a` et `b`, de zéro à un, sans à-coup.
const doux = (a, b, x) => { const t = borner((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };

class Tableau {
  /// `allures` : ce qui passe pendant une seconde, de la plus lente à la plus rapide.
  constructor(evt, allures, allure) { Object.assign(this, { evt, allures, allure, t: 0, debut: 0, bout: 1, joue: false, suit: true, dits: [] }); }
  aller(t) { this.t = borner(t, this.debut, this.bout); sale = true; }
  jouer() { if (this.t >= this.bout - .01) this.t = this.debut; this.joue = true; $("#jouer").textContent = "Arrêter"; sale = true; }
  arreter() { this.joue = false; $("#jouer").textContent = "Lire"; sale = true; retenir(); }
  regler(k) { this.allure = borner(this.allure + k, 0, this.allures.length - 1); this.dire(); }
  dire() { $("#vitesse").textContent = this.nommer_(this.allures[this.allure]); }
  avancer(dt) { if (!this.joue) return; this.t += dt * this.allures[this.allure]; if (this.t >= this.bout) { this.t = this.bout; this.arreter(); } sale = true; }
  /// On a pris la carte en main : elle ne suit plus toute seule.
  lacher() { this.suit = false; }
  /// `page` : ce qu'on lit à droite ; `j` : son nom ; `quitter` : ce que dit le bouton pour en sortir.
  entrer(date, page, j, quitter) {
    Temps.arreter(); Temps.aller(date); Gens.choisi = 0; Scene = this; document.body.classList.add("scene"); $("#sortir").textContent = quitter;
    if (page) montrerFiche(page, j); Frise.survol = null; this.dire(); $("#jouer").textContent = "Lire"; sale = true;
  }
  sortir() { Scene = null; document.body.classList.remove("scene"); $("#dit").hidden = true; Temps.dire(); direOu(Temps.date); $("#jouer").textContent = "Lire"; if (V.e > 40) voler(V.x, V.y, 40, 1200); this.apres(); sale = true; }
  /// La page qu'on retrouve en sortant.
  apres() { lire("e" + this.evt); }
  /// Un trait doré à l'instant où l'on est, et ce qui n'est pas encore arrivé dans l'ombre.
  curseur(p, x, sol) { p.fillStyle = "rgba(15,23,32,.55)"; p.fillRect(x(this.t), 0, x(this.bout) - x(this.t), sol); }
  aiguille(p, x, sol) { p.fillStyle = "#e9c46a"; p.fillRect(x(this.t) - .75, 0, 1.5, sol); p.beginPath(); p.arc(x(this.t), sol, 4.5, 0, 7); p.fill(); }
  /// Ce qu'on lit en passant le doigt sur la frise.
  etiquette(p, x, l, sol, s) {
    p.font = `600 12px ${OUTIL}`; const w = p.measureText(s).width + 14, q = borner(x, w / 2 + 4, l - w / 2 - 4);
    p.fillStyle = "#e8e4da"; p.fillRect(x - .5, 0, 1, sol); p.fillStyle = "#1e2a38"; p.fillRect(q - w / 2, 8, w, 19); p.fillStyle = "#e8e4da"; p.textAlign = "center"; p.textBaseline = "middle"; p.fillText(s, q, 18);
  }
}
