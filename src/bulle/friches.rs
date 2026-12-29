//! Traverser une terre morte : le verre sous les semelles, ce qui marche à côté de nous, ce qui brille par terre, et ce qu'on oublie. Ce qu'elle fait aux villages est dans `sim/friches.rs`.
//!
//! Repères : Les terres mortes (`Friche`, `friche_sur()`, `Sol::Verre`), leurs bêtes (`Espece::Bleme`), les éclats (`eclats_de()`) que `payer_le_prix()` consomme, la raison qui s'use, ce qu'on oublie. Aussi : `src/sim/friches.rs`, `jeu/src/verre.rs`.

use super::*;
use crate::sim::friches::{ECLAT, REFERMER};

impl Bulle {
    /// La terre morte de la route où l'on marche.
    pub fn friche(&self) -> Option<usize> { let (a, b) = self.en_chemin()?; self.w.friche_sur(a, b) }
    fn dans_le_verre(&self, i: usize) -> bool { self.plan.sol(self.case(i)) == Sol::Verre }

    pub(super) fn deviner_la_friche(&mut self) {
        let Some(k) = self.friche() else { return };
        if self.friches_vues.insert(self.w.friches[k].evt) {
            let t = Plume::new(&self.w).texte(&self.w.nom_de_friche(k), false);
            self.noter(format!("L'herbe s'arrête d'un coup. Devant, la route brille. On appelle cela {t}."));
        } else { self.noter("Le verre, encore. Les oiseaux font le tour.".into()); }
    }

    /// Une fois par seconde, pour nous et pour les nôtres.
    pub(super) fn fouler_le_verre(&mut self) {
        let (Some(k), Some(i)) = (self.friche(), self.indice(self.moi)) else { return };
        let moi = self.moi;
        for q in self.les_miens() {
            if !self.indice(q).is_some_and(|j| self.dans_le_verre(j)) { continue; }
            self.w.user_la_raison(q, 1);
            if q != moi && self.w.personnes[q].raison <= 45 && self.bande.contains(&q) {
                let nom = self.w.nom(q);
                self.noter(format!("{nom} s'est arrêté{}. « On m'appelle, là-bas. » Il n'y a rien, là-bas.", self.w.e(q)));
                self.quitter_la_bande(q);
            }
        }
        if !self.dans_le_verre(i) || self.sonne(i) { return; }
        if self.verre != Some(self.scene) {
            self.verre = Some(self.scene);
            self.murmure = 100;
            if self.betes.is_empty() && self.alea.pct(75) {
                let n = 1 + self.w.friches[k].force / 60;
                let (x, y) = self.case(i);
                let c = (2 * CENTRE.0 - x, 2 * CENTRE.1 - y);
                self.lacher(&Meute { id: usize::MAX, espece: Espece::Bleme, nombre: n, lieu: self.lieu, tues: 0, evt: None, nom: None, depuis: self.w.date }, c);
                self.noter("Quelque chose se lève, en face, et le verre ne le reflète pas.".into());
            }
        }
        let scene = self.scene;
        self.murmurer(k);
        // On s'est perdu : on n'est déjà plus là.
        if self.scene != scene { return; }
        // Un des nôtres a pu partir : on se retrouve.
        let Some(i) = self.indice(moi) else { return };
        // Ce qui brille est à portée de main : on se baisse, si l'on en a le temps.
        let ici = self.case(i);
        let Some(n) = self.plan.eclats.iter().position(|c| (c.0 - ici.0).abs() <= 1 && (c.1 - ici.1).abs() <= 1).filter(|_| self.tranquille(i)) else { return };
        self.plan.eclats.remove(n);
        let Some(k) = self.friche() else { return };
        self.w.friches[k].eclats = (self.w.friches[k].eclats - 1).max(0);
        self.w.donner_des_eclats(moi, 1);
        self.noter("Un éclat, chaud comme une main. Tu l'enveloppes dans un chiffon.".into());
    }

    fn murmurer(&mut self, k: usize) {
        let r = self.w.personnes[self.moi].raison;
        let palier = match r { 71.. => 100, 51..=70 => 70, 26..=50 => 50, _ => 25 };
        if palier >= self.murmure { return; }
        self.murmure = palier;
        match palier {
            70 => self.noter("On dit ton prénom, tout bas, avec l'accent de chez toi. Il n'y a personne.".into()),
            50 => {
                // Quelqu'un que l'on a connu, et qui n'est plus là.
                let w = &self.w;
                let p = w.parente(self.moi).into_iter().chain(w.personnes[self.moi].souvenirs.iter().map(|s| s.cible)).find(|&p| !w.vivant(p)).unwrap_or(w.friches[k].mage);
                let (nom, mort) = (w.nom(p), w.personnes[p].mort);
                self.noter(match mort {
                    Some(d) if w.date - d >= 24 => format!("{nom} marche à ta hauteur, sans rien dire. {} depuis {} ans.", if w.femme(p) { "Elle est morte" } else { "Il est mort" }, (w.date - d) / 12),
                    _ => format!("{nom} marche à ta hauteur, sans rien dire, et ne laisse pas de traces."),
                });
            }
            _ => self.se_perdre(),
        }
    }

    /// On rouvre les yeux au bord du puits. Il manque des heures, des éclats, et quelqu'un.
    fn se_perdre(&mut self) {
        let (moi, evt) = (self.moi, self.friche().map(|k| self.w.friches[k].evt));
        self.passer_des_heures(9, &mut []);
        if !self.w.vivant(moi) { return; }
        let n = (self.w.eclats_de(moi) + 1) / 2;
        self.w.donner_des_eclats(moi, -n);
        self.w.personnes[moi].raison = 55;
        let q = self.w.oublier_quelqu_un(moi, evt);
        self.etre_emmene(self.lieu);
        let nom = q.map(|q| self.w.nom(q));
        self.noter(format!("Tu rouvres les yeux au village. On t'a vu{} rentrer en marchant, dit-on, et parler tout du long.{}", self.w.e(moi), nom.map_or(String::new(), |n| format!(" {n} te salue. Tu ne sais pas qui c'est."))));
    }

    // ---------- Ce que vaut le verre ----------

    pub(super) fn parler_des_eclats(&self, q: Pid) -> Option<Choses> {
        let w = &self.w;
        let n = (w.eclats_de(self.moi) as i64).min(w.personnes[q].or() / ECLAT);
        if n < 1 || !w.adulte(q) || self.guide(q) || !self.sait_mage(q) && w.personnes[q].metier != Metier::Marchand || w.opinion(q, self.moi) < -30 { return None; }
        Some(vec![(format!("ouvrir le chiffon, et lui vendre {} : {}", if n == 1 { "un éclat".into() } else { format!("{n} éclats") }, pieces(n * ECLAT)), 0, Offre::Eclats(q))])
    }
    /// Le don, les deux mains sur le verre.
    pub(super) fn refermer_ici(&self, i: usize) -> Option<(String, i64, Offre)> { self.friche().filter(|_| self.dans_le_verre(i)).map(|_| (format!("refermer cette terre : {} ans de ta vie", REFERMER.0), 0, Offre::Refermeture)) }

    pub(super) fn trafiquer_du_verre(&mut self, o: Offre) {
        let moi = self.moi;
        match o {
            Offre::Eclats(q) => {
                let or = self.w.vendre_des_eclats(moi, q, self.w.eclats_de(moi), &[]);
                self.parole = Some((q, if self.sait_mage(q) { "« Donne. Ne le touche plus. Donne. »" } else { "« Je connais quelqu'un, dans le sud, qui ne demande pas d'où ça vient. »" }.into(), self.tic));
                self.noter(format!("{}, et tes doigts refroidissent enfin.", majuscule(&pieces(or))));
            }
            Offre::Refermeture => {
                let Some(k) = self.friche() else { return };
                self.w.refermer_la_terre(moi, k);
                self.plan.reverdir();
                self.scene += 1;
                for k in 0..self.betes.len() { if !self.betes[k].morte && self.betes[k].espece == Espece::Bleme { self.betes[k].morte = true; } }
                self.noter("Tu poses les deux mains. Le verre se fend, puis se tait. Quand tu te relèves, il y a de l'herbe, et tu as mal partout.".into());
            }
            _ => {}
        }
    }
}
