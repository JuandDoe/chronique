//! Nos enfants : ce qu'on leur montre, ce qu'on leur promet, la route qu'on fait pour les ramener. Celui qui nous suivra sera celui qu'on aura élevé. Les autres familles sont dans `sim/enfants.rs`.
//!
//! Repères : Élever les siens (`Jour`, `montrer()`), les fugues (`Fugue`), à qui l'on a tout promis (`testaments`, `prefere()`), les héritages disputés ; l'héritier qui refuse la clé (`renier()`). Aussi : `src/sim/enfants.rs`.

use super::*;
use crate::sim::{Jour, BOUDE, HERITAGE};

impl Bulle {
    /// Un enfant à nous, qui n'est pas encore grand.
    fn a_nous(&self, q: Pid) -> bool { self.w.personnes[self.moi].enfants.contains(&q) && (6..18).contains(&self.w.age(q)) }

    pub(super) fn parler_a_son_enfant(&self, q: Pid) -> Option<Choses> {
        if !self.a_nous(q) || self.captif.is_some() { return None; }
        let (w, moi) = (&self.w, self.moi);
        let nom = &w.personnes[q].prenom;
        if w.fugues.iter().any(|f| f.qui == q) {
            if self.eduques.get(&q) == Some(&w.date) { return None; }
            return Some(vec![("t'asseoir à côté, et lui demander de rentrer".into(), 0, Offre::Ramener(q, true)), (format!("dire à {nom} de prendre son sac, tout de suite"), 0, Offre::Ramener(q, false)), ("lui laisser de quoi manger, et repartir".into(), 5, Offre::Laisser(q))]);
        }
        let mut v: Choses = vec![];
        if self.route.is_none() && self.eduques.get(&q) != Some(&w.date) {
            if let Some(s) = w.meilleur_savoir(moi).filter(|&s| w.savoir(moi, s) > w.su(q, s) + 5) { v.push((format!("passer la journée à lui montrer : {}", s.nom()), 0, Offre::Montrer(q))); }
            if w.age(q) >= 12 && w.personnes[moi].traits.armes > w.personnes[q].traits.armes + 5 { v.push(("lui donner un bâton, et un poteau à qui en vouloir".into(), 0, Offre::Poteau(q))); }
            v.push(("lui raconter ce que tu as fait, et où".into(), 0, Offre::Raconter(q)));
            if w.age(q) >= 10 { v.push(("l'envoyer aux champs des autres, pour deux pièces".into(), 0, Offre::Envoyer(q))); }
            v.push(("lui parler durement".into(), 0, Offre::Gronder(q)));
        }
        if w.prefere(moi) != Some(q) && w.personnes[moi].enfants.iter().filter(|&&c| w.vivant(c)).count() > 1 { v.push(("lui promettre tout ce que tu as".into(), 0, Offre::ToutLaisser(q))); }
        (!v.is_empty()).then_some(v)
    }
    /// Un frère, une sœur, et un coffre entre vous.
    pub(super) fn parler_de_l_heritage(&self, q: Pid) -> Option<Choses> {
        let w = &self.w;
        if !w.adulte(q) || !w.personnes[q].souvenirs.iter().any(|s| s.cible == self.moi && s.motif == HERITAGE) { return None; }
        let n = (w.personnes[self.moi].or() / 2).max(4);
        Some(vec![(format!("ouvrir ta bourse, et partager : {}", pieces(n)), 0, Offre::Partage(q, n))])
    }

    pub(super) fn elever(&mut self, o: Offre) {
        let moi = self.moi;
        let dit = |b: &mut Bulle, q: Pid, t: &str| b.parole = Some((q, t.into(), b.tic));
        if let Offre::Montrer(q) | Offre::Poteau(q) | Offre::Raconter(q) | Offre::Envoyer(q) | Offre::Gronder(q) | Offre::Ramener(q, _) | Offre::Laisser(q) = o { self.eduques.insert(q, self.w.date); }
        let route = |b: &Bulle, q: Pid| b.w.fugues.iter().find(|f| f.qui == q).copied();
        match o {
            Offre::Montrer(q) => {
                if !self.s_appliquer(6) { return self.noter("La leçon s'arrête là. « Demain ? » Tu ne réponds pas assez vite.".into()); }
                if !self.w.vivant(q) { return; }
                self.w.montrer(moi, q);
                self.noter(format!("Une journée à refaire dix fois le même geste. À la onzième, {} n'a plus besoin de toi.", self.w.nom(q)));
            }
            Offre::Poteau(q) => {
                if !self.s_appliquer(4) || !self.w.vivant(q) { return; }
                self.w.passer_un_jour(moi, q, Jour::Poteau);
                dit(self, q, "« Et quand le poteau rendra les coups ? »");
            }
            Offre::Raconter(q) => {
                let honte = matches!(self.w.personnes[moi].renom, Some(Renom::Cruel | Renom::Lache | Renom::Parjure));
                self.w.passer_un_jour(moi, q, Jour::Raconter);
                dit(self, q, if honte { "« C'est donc vrai, ce qu'ils disent. »" } else { "« Et après ? » Il n'y a pas toujours d'après." });
            }
            Offre::Envoyer(q) => {
                let avant = self.w.personnes[moi].or();
                self.w.passer_un_jour(moi, q, Jour::Envoyer);
                let n = self.w.personnes[moi].or() - avant;
                if n == 0 { return self.noter("On ne l'a pas payé : il n'y a pas d'or au village. Les ampoules, si.".into()); }
                dit(self, q, "Il pose l'or sur la table sans te regarder.".replace("Il", if self.w.femme(q) { "Elle" } else { "Il" }).as_str());
                self.noter(format!("{} de plus. Des ampoules, aussi, mais pas à toi.", majuscule(&pieces(n))));
            }
            Offre::Gronder(q) => {
                self.w.passer_un_jour(moi, q, Jour::Gronder);
                dit(self, q, "« Oui. » Rien d'autre. Mais c'est entendu.");
            }
            Offre::ToutLaisser(q) => {
                if self.w.promettre_l_heritage(moi, q).is_none() { return; }
                self.noter(format!("Tout ira à {}. Les autres ont cessé de mâcher.", self.w.nom(q)));
            }
            Offre::Ramener(q, doux) => {
                let Some(f) = route(self, q) else { return };
                // On ne ramène pas quelqu'un en le tirant par le bras. Ou alors, pas longtemps.
                let chance = 45 + self.w.opinion(q, moi) + if doux { 25 } else { 0 };
                if doux && !self.alea.pct(chance.clamp(10, 95)) {
                    self.w.retenir(q, moi, 20, f.evt, "avoir fait la route, au moins".into());
                    return dit(self, q, "« Pas encore. » Mais on t'a fait une place sur le banc.");
                }
                let Some(e) = self.w.ramener(q, moi) else { return };
                if !doux { self.w.retenir(q, moi, -48, e, "un sac fait devant tout le monde".into()); }
                if let Some(i) = self.indice(q).filter(|_| f.de != self.lieu) { self.partir(i); }
                self.noter(if doux { format!("{} prend son sac tout seul, et marche devant.", self.w.nom(q)).replace("tout seul", if self.w.femme(q) { "toute seule" } else { "tout seul" }) } else { format!("{} prend son sac. Personne ne parle, sur la route.", self.w.nom(q)) });
            }
            Offre::Laisser(q) => {
                self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(q), 5);
                if let Some(f) = route(self, q) { self.w.retenir(q, moi, 24, f.evt, "de l'or, et pas de question".into()); }
                dit(self, q, "« Tu ne me ramènes pas ? »");
            }
            Offre::Partage(q, n) => {
                let n = self.w.partager_enfin(moi, q, n);
                self.noter(format!("Tu comptes devant {}, une pour toi, une pour l'autre. {} changent de poche.", self.w.nom(q), majuscule(&pieces(n))));
            }
            _ => {}
        }
    }

    /// Chaque mois : ceux qu'on n'a pas vus grandir, et le lit qu'on trouve vide.
    pub(super) fn penser_aux_enfants(&mut self) {
        let (moi, date) = (self.moi, self.w.date);
        for q in self.w.personnes[moi].enfants.clone() {
            if !self.w.vivant(q) || !self.a_nous(q) { continue; }
            if let Some(f) = self.w.fugues.iter().find(|f| f.qui == q && f.depuis == date).copied() {
                let t = Plume::new(&self.w).texte(&format!("Le lit {} est vide, et la fenêtre ouverte. Quelqu'un l'a vu{} sur la route {}.", crate::sim::dp(q), self.w.e(q), crate::sim::dl(f.vers)), false);
                self.noter(t);
                continue;
            }
            if self.route.is_none() && self.w.personnes[q].lieu == self.lieu || self.w.fugues.iter().any(|f| f.qui == q) { self.loin.remove(&q); continue; }
            let n = self.loin.entry(q).or_insert(0);
            *n += 1;
            if *n % 5 == 0 { self.w.passer_un_jour(moi, q, Jour::Absent); }
        }
    }

    /// Celui qui nous succède nous a-t-il pardonné ? Sinon, il ne reprend ni la clé, ni le toit.
    pub(super) fn renier(&mut self, q: Pid, ancien: Pid) {
        if !self.w.personnes[ancien].enfants.contains(&q) || self.w.opinion(q, ancien) >= BOUDE { return; }
        if self.foyer.is_some_and(|f| self.w.lieux[f.lieu].hameau.is_none()) { self.foyer = None; }
        self.renie = true;
    }
}
