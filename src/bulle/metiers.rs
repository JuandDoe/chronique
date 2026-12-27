//! Ce qu'on sait faire de ses mains. Cela s'apprend en le faisant, ou auprès de quelqu'un qui sait.

use super::*;

const LECON: i64 = 6;

/// Ce qu'on peut fabriquer : l'objet, avec quoi, combien, et ce qu'il faut savoir.
const OUVRAGES: [(Objet, Denree, i64, i32); 11] = [
    (Objet::Jet(Jet::Arc), Denree::Fourrures, 1, 20), (Objet::Jet(Jet::Arbalete), Denree::Fer, 2, 45),
    (Objet::Manteau, Denree::Fourrures, 1, 0),
    (Objet::Arme(Arme::Couteau), Denree::Fer, 1, 15), (Objet::Arme(Arme::Marteau), Denree::Fer, 1, 30), (Objet::Armure(Morceau::Torse, Armure::Cuir), Denree::Fourrures, 1, 30),
    (Objet::Armure(Morceau::Tete, Armure::Mailles), Denree::Fer, 1, 40), (Objet::Armure(Morceau::Bras, Armure::Mailles), Denree::Fer, 1, 45), (Objet::Armure(Morceau::Jambes, Armure::Mailles), Denree::Fer, 1, 48),
    (Objet::Arme(Arme::Epee), Denree::Fer, 2, 50), (Objet::Armure(Morceau::Torse, Armure::Mailles), Denree::Fer, 2, 65),
];

impl Bulle {
    /// Celui des nôtres qui s'y connaît le mieux : c'est lui qui s'y colle.
    pub(super) fn le_plus_habile(&self, s: Savoir) -> Pid {
        let ici = |q: &Pid| self.indice(*q).is_some_and(|i| !self.sonne(i));
        self.les_miens().into_iter().filter(ici).max_by_key(|&q| (self.w.savoir(q, s), q == self.moi, std::cmp::Reverse(q))).unwrap_or(self.moi)
    }

    /// p apprend en faisant. Plus on en sait, plus c'est lent.
    pub(super) fn pratiquer(&mut self, p: Pid, s: Savoir, effort: i32) {
        let avant = self.w.savoir(p, s);
        self.w.pratiquer(p, s, effort);
        let n = self.w.savoir(p, s);
        if !self.guide(p) || n / 10 == avant / 10 { return; }
        let t = if p == self.moi { format!("Tes mains savent mieux : {} {n}.", s.nom()) } else { format!("{} apprend : {} {n}.", self.w.nom(p), s.nom()) };
        self.noter(t);
    }

    /// Le temps que prend un travail, en tics, selon ce qu'on en sait.
    pub(super) fn a_son_rythme(&self, tics: u64, s: Savoir) -> u64 { tics * (120 - self.w.savoir(self.moi, s).min(100) as u64 * 6 / 10) / 100 }

    /// Ce que ce lieu permet de fabriquer avec ce qu'on transporte.
    pub(super) fn ouvrages_possibles(&self, u: Usage) -> Vec<(String, i64, Offre)> {
        let q = self.le_plus_habile(Savoir::Forge);
        let n = self.w.savoir(q, Savoir::Forge);
        OUVRAGES.iter().enumerate().filter(|(_, (_, d, combien, faut))| (*d == Denree::Fer) == (u == Usage::Forge) && n >= *faut && self.commerce.cargaison.get(d).copied().unwrap_or(0) >= *combien)
            .map(|(k, (o, d, combien, _))| (format!("fabriquer : {}, avec {combien} de {}{}", o.nom(), d.nom(), if q == self.moi { String::new() } else { format!(" ({})", self.w.personnes[q].prenom) }), 0, Offre::Fabriquer(k))).collect()
    }

    /// Ce que q pourrait nous apprendre.
    pub(super) fn enseigner(&self, q: Pid) -> Option<Vec<(String, i64, Offre)>> {
        let (w, moi) = (&self.w, self.moi);
        if !w.adulte(q) || self.route.is_some() || !(7..16).contains(&self.heure().0) || w.opinion(q, moi) < 0 { return None; }
        let s = match w.personnes[q].metier { Metier::Artisan => Savoir::Forge, Metier::Pretre => Savoir::Soins, _ if w.personnes[q].jet != Jet::Rien && w.savoir(q, Savoir::Tir) >= 30 => Savoir::Tir, Metier::Paysan => Savoir::Champs, _ => return None };
        (w.savoir(q, s) > w.savoir(moi, s) + 5).then(|| vec![(format!("passer la journée à apprendre : {}", s.nom()), LECON, Offre::Etudier(q, s))])
    }

    /// Ce que q sait tirer de plus beau du fer qu'on transporte, s'il reste de la place pour le ranger.
    pub(super) fn ouvrage_au_fer(&self, q: Pid) -> Option<(Objet, i64)> {
        let (n, fer) = (self.w.savoir(q, Savoir::Forge), self.commerce.cargaison.get(&Denree::Fer).copied().unwrap_or(0));
        OUVRAGES.iter().filter(|(_, d, combien, faut)| *d == Denree::Fer && n >= *faut && fer >= *combien && self.sac.len() < SAC).max_by_key(|x| (x.0.prix(), x.2)).map(|x| (x.0, x.2))
    }

    /// Des heures d'ouvrage. Faux si quelqu'un nous a interrompus.
    pub(super) fn s_appliquer(&mut self, heures: u64) -> bool {
        for _ in 0..heures * HEURE { self.tic(); if self.captif.is_some() || !self.indice(self.moi).is_some_and(|i| self.tranquille(i)) || self.menace().is_some() || self.bete_aux_trousses() { return false; } }
        true
    }

    pub(super) fn exercer(&mut self, o: Offre, prix: i64) {
        match o {
            Offre::Etudier(q, s) => {
                self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(q), prix);
                let maitre = self.w.savoir(q, s);
                if !self.s_appliquer(7) { return self.noter("La leçon s'arrête là.".into()); }
                let ecart = (maitre - self.w.savoir(self.moi, s)).max(0);
                self.pratiquer(self.moi, s, 200 + ecart * 14);
                let nom = self.w.nom(q);
                self.noter(format!("Une journée à regarder faire {nom}, puis à refaire. Moins mal à la fin qu'au début."));
            }
            Offre::Fabriquer(k) => {
                let (o, d, combien, faut) = OUVRAGES[k];
                let q = self.le_plus_habile(Savoir::Forge);
                if !self.s_appliquer(4 + combien as u64) { return self.noter("Le travail reste en plan.".into()); }
                let Some(n) = self.commerce.cargaison.get_mut(&d).filter(|n| **n >= combien) else { return };
                *n -= combien;
                if *n == 0 { self.commerce.cargaison.remove(&d); }
                let rate = (40 - 2 * (self.w.savoir(q, Savoir::Forge) - faut)).max(3);
                self.pratiquer(q, Savoir::Forge, 220 + 60 * combien as i32);
                if self.alea.pct(rate) { return self.noter(format!("Raté. Ce qui devait être {} finit au rebut.", o.nom())); }
                // D'un maître, une épée n'est plus tout à fait une épée.
                if o == Objet::Arme(Arme::Epee) && self.w.savoir(q, Savoir::Forge) >= crate::sim::reliques::MAITRE && self.w.relique_de(self.moi, Chose::Lame).is_none() {
                    if let Some(r) = self.w.forger_une_lame(q, self.moi, self.lieu) { self.ceindre_les_lames(); return self.noter(format!("Tu la lèves à la lumière. Celle-là mérite un nom : {}.", self.w.nom_de_relique(r))); }
                }
                if !self.prendre_en_main(o) && !self.ranger(o) { return self.noter("Bien fait, mais ton sac est plein. Tu le laisses sur l'établi.".into()); }
                self.noter(format!("C'est fini, et c'est solide : {}.", o.nom()));
            }
            _ => {}
        }
    }

    /// Porte o si c'est mieux que ce qu'on a, et range l'ancien.
    fn prendre_en_main(&mut self, o: Objet) -> bool {
        if o == Objet::Manteau && !self.w.personnes[self.moi].manteau { self.w.personnes[self.moi].manteau = true; return true; }
        if let Objet::Jet(j) = o { if self.jet_de(self.moi) >= j { return false; } let vieux = self.prendre_un_jet(self.moi, j); self.ranger(Objet::Jet(vieux)); return true; }
        let Some(i) = self.indice(self.moi) else { return false };
        let Some(vieux) = self.endosser(i, EnSac { quoi: o, etat: 100 }) else { return false };
        self.ranger_use(vieux);
        true
    }

    /// Ce qu'on nous donne d'un objet : un tiers à un inconnu, plus à qui sait de quoi il parle.
    pub(super) fn reprise(&self, o: Objet) -> i64 { (o.prix() * (33 + self.w.savoir(self.le_plus_habile(Savoir::Forge), Savoir::Forge) as i64 / 4) / 100).max(1) }

    pub(super) fn savoirs_de(&self, q: Pid) -> Option<String> {
        let v: Vec<String> = Savoir::TOUS.into_iter().map(|s| (s, self.w.savoir(q, s))).filter(|x| x.1 >= 10).map(|(s, n)| format!("{} {n}", s.nom())).collect();
        (!v.is_empty() && self.w.adulte(q)).then(|| majuscule(&v.join(", ")))
    }
}
