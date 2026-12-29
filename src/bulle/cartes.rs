//! La carte qu'on se fait soi-même : blanche au départ, juste là où l'on est passé, et ailleurs aussi fausse que ceux qui en parlent.
//!
//! Repères : Ce que chacun sait du pays (`Repere`, `de_memoire()`), les cartes qu'on dessine, vend et fausse (`Carte`, `suivre_la_carte()`). `Bulle.carte` est la nôtre : l'image ne montre qu'elle. Aussi : `src/sim/cartes.rs`, `jeu/src/carte.rs`.

use super::*;

const COPIE: i64 = 8;

impl Bulle {
    /// On revient : ce qui n'est plus comme avant.
    fn trouver_change(&mut self, l: Lid, d: Date) {
        let w = &self.w;
        let change = w.change_depuis(l, d);
        // Quelques mois, on a vu le chantier. Quelques années, on cherche la porte.
        if change.is_empty() || w.date - d < 24 { return; }
        let (nom, v) = (w.lieux[l].nom.clone(), &w.lieux[l].visage);
        let neuf = |e: Option<Eid>| e.is_some_and(|e| change.contains(&e));
        let mut dit = vec![];
        if neuf(v.murs.map(|m| m.evt)) { dit.push("des murs"); }
        if neuf(v.bourg) { dit.push("un marché"); }
        if neuf(v.pont) { dit.push("un pont de pierre"); }
        if v.defriches.iter().any(|&e| neuf(Some(e))) { dit.push("un champ là où il y avait des arbres"); }
        if v.ronces.iter().any(|&e| neuf(Some(e))) { dit.push("des ronces là où il y avait un champ"); }
        if dit.is_empty() { return; }
        let ans = (w.date - d) / 12;
        self.noter(format!("Tu n'étais pas venu à {nom} depuis {ans} ans. Il y a {}.", match dit.split_last() { Some((d, v)) if !v.is_empty() => format!("{} et {d}", v.join(", ")), _ => dit[0].into() }));
    }

    /// On y est : ce qu'on voit remplace ce qu'on croyait.
    pub(super) fn relever_le_lieu(&mut self) {
        if self.route.is_some() || !self.w.vivant(self.moi) { return; }
        let l = self.lieu;
        let x = &self.w.lieux[l];
        let r = Repere { x: x.x, y: x.y, maitre: x.proprietaire, date: self.w.date, vu: true };
        let avant = self.carte.insert(l, r);
        if let Some(a) = avant.filter(|a| !a.vu && self.w.erreur(l, a) > 30) {
            let ou = cote(a.x, a.y, r.x, r.y);
            self.noter(format!("Ta carte mettait {} bien trop {ou}. Tu corriges.", self.w.lieux[l].nom));
        }
        if let Some(a) = avant.filter(|a| a.vu) { self.trouver_change(l, a.date); }
        // Le poteau de chaque route dit un nom et une direction. Pas la distance.
        for (v, _) in self.plan.sorties.clone() {
            let v = self.w.etape(l, v);
            self.chemins.insert((l.min(v), l.max(v)));
            if self.carte.contains_key(&v) { continue; }
            let y = &self.w.lieux[v];
            let k = 70 + (v * 37 + l * 11) as i32 % 60;
            self.carte.insert(v, Repere { x: r.x + (y.x - r.x) * k / 100, y: r.y + (y.y - r.y) * k / 100, maitre: y.proprietaire, date: self.w.date, vu: false });
        }
    }

    /// Ce que sait déjà celui dont on reprend la vie : son village, et ceux d'à côté.
    pub(super) fn se_souvenir_du_pays(&mut self, qui: Pid) {
        let chez = self.w.personnes[qui].lieu;
        for l in (0..self.w.lieux.len()).filter(|&l| l == chez || self.w.lieux[chez].voisins.contains(&l) || self.w.personnes[qui].venu.is_some_and(|v| v.0 == l)) { let r = Repere { vu: true, ..self.w.de_memoire(qui, l) }; self.carte.insert(l, r); }
    }

    /// Les villages dont q peut nous parler, et que nous ne connaissons pas, ou mal. Les plus proches d'abord.
    fn a_raconter(&self, q: Pid) -> Vec<Lid> {
        let ici = &self.w.lieux[self.w.personnes[q].lieu];
        let mut v: Vec<Lid> = (0..self.w.lieux.len()).filter(|&l| self.w.lieux[l].hameau.is_none() && !self.carte.contains_key(&l)).collect();
        v.sort_by_key(|&l| { let x = &self.w.lieux[l]; ((x.x - ici.x).pow(2) + (x.y - ici.y).pow(2), l) });
        v
    }
    pub(super) fn parler_du_pays(&self, q: Pid) -> Option<Choses> {
        if !self.w.adulte(q) || self.guide(q) || self.w.opinion(q, self.moi) < -30 { return None; }
        let mut v: Choses = vec![];
        if !self.a_raconter(q).is_empty() && !self.renseignes.contains(&q) { v.push(("demander ce qu'il y a plus loin".into(), 0, Offre::Chemin(q))); }
        let vend = self.w.personnes[q].metier == Metier::Marchand || self.w.cartes.iter().any(|c| c.auteur == q);
        if vend && !self.copiees.contains(&q) { v.push(("copier sa carte sur la tienne".into(), COPIE, Offre::Copier(q))); }
        (!v.is_empty()).then_some(v)
    }

    /// Au manoir : une carte faite par quelqu'un qui a marché vaut de l'or.
    pub(super) fn choix_de_la_carte(&self, m: Mid) -> Choses {
        let n = self.pas_a_pas();
        if n < 5 || self.carte_vendue.is_some_and(|d| self.w.date - d < 120) || self.w.decideur(m) == Some(self.moi) { return vec![]; }
        vec![(format!("vendre ta carte, {}", pieces(self.valeur(n))), 0, Offre::VendreCarte(false)), ("la vendre, après avoir déplacé quelques villages".into(), 0, Offre::VendreCarte(true))]
    }
    fn pas_a_pas(&self) -> usize { self.carte.values().filter(|r| r.vu).count() }
    fn valeur(&self, n: usize) -> i64 { (2 * n as i64).min(30).min(self.w.maisons[self.w.lieux[self.lieu].proprietaire].or()) }

    pub(super) fn tracer(&mut self, o: Offre, prix: i64) {
        let moi = self.moi;
        match o {
            Offre::Chemin(q) => {
                self.renseignes.insert(q);
                let ici = &self.w.lieux[self.lieu];
                let (x, y) = (ici.x, ici.y);
                let mut dits = vec![];
                for l in self.a_raconter(q).into_iter().take(2) {
                    let mut r = self.w.de_memoire(q, l);
                    // Qui ne nous aime pas nous envoie de l'autre côté.
                    if self.w.opinion(q, moi) <= -10 { (r.x, r.y) = (2 * x - r.x, 2 * y - r.y); }
                    self.carte.insert(l, r);
                    let jours = (((r.x - x).pow(2) + (r.y - y).pow(2)) as f64).sqrt() as i32 / 90;
                    dits.push(format!("{} ? Plus {}, {}. C'est aux {}.", self.w.lieux[l].nom, cote(x, y, r.x, r.y), match jours { 0 | 1 => "une journée".into(), n => format!("{n} jours") }, self.w.nom_maison(r.maitre)));
                }
                let t = format!("« {} » Tu le notes, au crayon.", dits.join(" "));
                self.parole = Some((q, t, self.tic));
            }
            Offre::Copier(q) => {
                self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(q), prix);
                self.copiees.insert(q);
                let sienne: BTreeMap<Lid, Repere> = self.w.cartes.iter().find(|c| c.auteur == q).map_or_else(|| (0..self.w.lieux.len()).map(|l| (l, self.w.de_memoire(q, l))).collect(), |c| c.reperes.clone());
                let avant = self.carte.len();
                for (l, r) in sienne { if self.carte.get(&l).is_none_or(|a| !a.vu) { self.carte.insert(l, Repere { vu: false, ..r }); } }
                // Les routes d'une carte copiée sont celles qu'on y a tracées.
                for l in 0..self.w.lieux.len() { for &v in &self.w.lieux[l].voisins { if self.carte.contains_key(&l) && self.carte.contains_key(&v) { self.chemins.insert((l.min(v), l.max(v))); } } }
                self.noter(format!("Une soirée à recopier des traits. {} nom{} de plus sur ta carte, et rien ne dit lesquels sont au bon endroit.", self.carte.len() - avant, if self.carte.len() - avant > 1 { "s" } else { "" }));
            }
            Offre::VendreCarte(fausse) => {
                let m = self.w.lieux[self.lieu].proprietaire;
                let n = self.valeur(self.pas_a_pas());
                self.carte_vendue = Some(self.w.date);
                self.w.acheter_la_carte_du_joueur(moi, m, self.carte.clone(), fausse, n);
                self.noter(if fausse { "On déroule ta carte sur la grande table, et l'on y pose des petits soldats de bois. Tu ne dis rien.".into() } else { "On déroule ta carte sur la grande table. Quelqu'un pose le doigt sur un col, et sourit.".to_string() });
            }
            _ => {}
        }
    }
}

/// De (x, y), dans quelle direction se trouve (a, b).
pub(super) fn cote(x: i32, y: i32, a: i32, b: i32) -> &'static str {
    let (dx, dy) = (a - x, b - y);
    match (dx.abs() > 2 * dy.abs(), dy.abs() > 2 * dx.abs(), dx > 0, dy > 0) {
        (true, _, true, _) => "à l'est", (true, _, false, _) => "à l'ouest", (_, true, _, true) => "au sud", (_, true, _, false) => "au nord",
        (_, _, true, true) => "au sud-est", (_, _, true, false) => "au nord-est", (_, _, false, true) => "au sud-ouest", _ => "au nord-ouest",
    }
}
