//! Prendre une barque, passer sous une chaîne, tomber sur des pirates, tirer quelqu'un de l'eau. Le fleuve lui-même est dans `sim/fleuve.rs`.
//!
//! Repères : Le fleuve (`Monde.fleuve`, d'amont en aval) : passeurs, chaînes (`Peage`), crues (`Crue`), pirates, noyés. Son tracé a son propre hasard ; l'eau du plan est dans `plan.rs` (`Sol::Eau`, `quai`). Aussi : `src/sim/fleuve.rs`.

use super::*;
use crate::sim::fleuve::{BARQUE, PASSAGE};

/// Une journée à ramer pour les autres.
const JOURNEE: i64 = 4;

/// Quelqu'un que le courant emporte. Passé `fin`, c'est trop tard.
#[derive(Clone, Copy, Debug)]
pub struct Noye { pub qui: Pid, pub fin: u64,
    /// Celui qui l'a poussé, et la querelle.
    par: Option<(Pid, Eid)> }

impl Bulle {
    fn a_ma_barque(&self) -> bool { self.w.passeurs.contains(&self.moi) }

    /// Chez le passeur : où l'eau peut nous mener, et à quel prix.
    pub(super) fn choix_du_port(&self) -> (String, Choses) {
        let (w, l) = (&self.w, self.lieu);
        let Some(k) = w.port(l) else { return (String::new(), vec![]) };
        let mienne = self.a_ma_barque();
        let mut v: Choses = vec![];
        let mut mots = if w.crue_ici(l).is_some() { "L'eau est brune, et elle va vite. Des arbres entiers passent.".to_string() } else { "Des cordes, des nasses, l'odeur de la vase.".into() };
        if let Some(d) = w.peage_de(l) { mots += &format!(" Une chaîne barre le fleuve : {}.", pieces(d.somme)); }
        let passeur = w.passeur_de(l);
        if passeur.is_none() && !mienne { mots += " Personne pour t'emmener."; }
        if self.ciel() == Ciel::Tempete { mots += " Par ce temps, personne ne met une barque à l'eau."; }
        else if passeur.is_some() || mienne {
            let bouches = 1 + self.bande.len() as i64;
            // Les plus proches d'abord, en aval puis en amont.
            let mut buts: Vec<(usize, bool, Lid)> = w.fleuve.iter().enumerate().filter(|x| x.0 != k).map(|(j, &x)| (j.abs_diff(k), j < k, x)).collect();
            buts.sort_unstable();
            for (n, amont, vers) in buts.into_iter().take(5) {
                let prix = if mienne { 0 } else { (PASSAGE + amont as i64) * n as i64 * (1 + bouches) / 2 };
                let chaines: i64 = self.chaines_vers(vers).iter().map(|x| x.1).sum();
                let sens = if amont { "remonter" } else { "descendre" };
                let ou = Plume::new(w).texte(&format!("{sens} jusqu'{}", crate::sim::al(vers)), false);
                v.push((if chaines > 0 { format!("{ou}, chaînes comprises") } else { ou.clone() }, prix + chaines, Offre::Embarquer(vers, false)));
                if chaines > 0 && v.len() < 7 { v.push((format!("{ou}, de nuit, sous les chaînes"), prix, Offre::Embarquer(vers, true))); }
            }
        }
        if mienne { v.push(("passer les gens d'une rive à l'autre jusqu'au soir".into(), 0, Offre::Ramer)); } else { v.push(("acheter une barque".into(), BARQUE, Offre::Barque)); }
        (mots, v)
    }

    /// Les chaînes qu'on rencontre d'ici à là-bas, hors la nôtre.
    fn chaines_vers(&self, vers: Lid) -> Vec<(Lid, i64)> {
        self.w.descente(self.lieu, vers).into_iter().filter(|&x| self.w.lieux[x].maitre() != Some(self.moi)).filter_map(|x| self.w.peage_de(x).map(|d| (x, d.somme))).collect()
    }

    /// Pour un seigneur dont le village touche l'eau.
    pub(super) fn choix_de_la_chaine(&self) -> Option<(String, i64, Offre)> {
        self.w.port(self.lieu)?;
        Some(if self.w.peage_de(self.lieu).is_some() { ("ôter la chaîne du fleuve".into(), 0, Offre::Chaine) } else { ("tendre une chaîne en travers du fleuve".into(), 10, Offre::Chaine) })
    }

    pub(super) fn aller_sur_l_eau(&mut self, o: Offre, prix: i64) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Barque => {
                self.w.devenir_passeur(moi, l);
                self.noter("Elle prend un peu l'eau à l'avant. Elle est à toi, et elle t'attendra à chaque port.".into());
            }
            Offre::Ramer => {
                if !self.s_appliquer(6) { return self.noter("Tu ramènes la barque avant l'heure.".into()); }
                self.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), JOURNEE);
                self.apprendre_l_effort();
                self.noter("Des sacs, une chèvre, un curé, et la même blague à chaque voyage. Tes épaules brûlent.".into());
            }
            Offre::Chaine => if self.w.peage_de(l).is_some() { self.w.lever_la_chaine(l, "chaine_levee", Some(moi)); self.noter("La chaîne tombe au fond, et personne ne la regrette.".into()); }
                else { self.w.tendre_la_chaine(moi, l); self.noter("D'une rive à l'autre, grosse comme le bras. Tout ce qui flotte s'arrêtera devant toi.".into()); },
            Offre::Embarquer(vers, nuit) => {
                // Le passeur garde sa part ; le reste ira aux chaînes, une par une.
                let chaines: i64 = if nuit { 0 } else { self.chaines_vers(vers).iter().map(|x| x.1).sum() };
                if let Some(q) = self.w.passeur_de(l) { self.w.payer(Bourse::Lieu(l), Bourse::Personne(q), prix - chaines); }
                self.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), chaines);
                self.naviguer(vers, nuit);
            }
            _ => {}
        }
    }
    fn apprendre_l_effort(&mut self) { if self.alea.pct(20) && self.w.personnes[self.moi].traits.armes < 40 { self.w.personnes[self.moi].traits.armes += 1; } }

    /// De village en village au fil de l'eau, jusqu'où l'on va, ou jusqu'à ce que quelque chose nous arrête.
    fn naviguer(&mut self, vers: Lid, nuit: bool) {
        let mut ici = self.lieu;
        let etapes = self.w.descente(ici, vers);
        if etapes.is_empty() { return; }
        let amont = self.w.port(vers) < self.w.port(ici);
        if nuit { while self.heure().0 < 21 && self.heure().0 > 3 { if !self.s_appliquer(1) { return self.noter("Ce ne sera pas pour cette nuit.".into()); } } }
        let (mut avec, _) = self.quitter();
        // Sur l'eau, plus personne ne nous suit.
        self.querelles.clear();
        for v in etapes {
            self.voguer(ici, amont, &mut avec);
            if !self.w.vivant(self.moi) { return self.accoster(avec, v, ici); }
            if (self.w.crue_ici(ici).or(self.w.crue_ici(v)).is_some()) && self.alea.pct(14) { self.chavirer(&mut avec); return self.accoster(avec, v, ici); }
            if self.w.bande_sur(ici, v).is_some() && self.alea.pct(45) { return self.etre_aborde(avec, ici, v); }
            if let Some(d) = self.w.peage_de(v).copied().filter(|_| self.w.lieux[v].maitre() != Some(self.moi)) {
                let nom = self.w.lieux[v].nom.clone();
                if !nuit { let caisse = self.w.caisse_du_port(v); self.w.payer(Bourse::Personne(self.moi), caisse, d.somme); }
                else if self.alea.pct(46 + self.w.savoir(self.moi, Savoir::Discretion) / 2 - 5 * self.bande.len() as i32) { self.pratiquer(self.moi, Savoir::Discretion, 160); self.noter(format!("{nom}. La chaîne passe au-dessus de ta tête, froide, à deux doigts.")); }
                else {
                    let e = self.w.surprendre_un_fraudeur(self.moi, v, d);
                    let caisse = self.w.caisse_du_port(v);
                    if self.w.payer(Bourse::Personne(self.moi), caisse, d.somme * 4) < d.somme * 4 { self.w.mettre_a_prix(self.moi, e, 6); }
                    self.accoster(avec, v, ici);
                    return self.noter(format!("Une lanterne s'allume juste devant toi. {nom} garde sa chaîne, et te fait payer quatre fois."));
                }
            }
            ici = v;
        }
        let avant = self.w.fleuve[if amont { self.w.port(vers).unwrap() + 1 } else { self.w.port(vers).unwrap() - 1 }];
        self.accoster(avec, vers, avant);
    }

    /// Les heures sur l'eau : vite en descendant, à la rame en remontant.
    fn voguer(&mut self, a: Lid, amont: bool, avec: &mut [Corps]) { self.passer_des_heures(1 + amont as u64 + (amont && self.w.lieux[a].terrain == Terrain::Montagne) as u64, avec); }

    /// Pose tout le monde sur le quai de l.
    pub(super) fn accoster(&mut self, avec: Vec<Corps>, l: Lid, depuis: Lid) {
        for c in &avec { if self.w.vivant(c.qui) { self.w.placer(c.qui, l); } }
        self.lieu = l;
        self.peupler();
        self.poser(avec, depuis);
        if let Some((c, d)) = self.plan.quai {
            // Un pas en arrière, sur la berge.
            let c = self.plan.praticable((c.0 - 6 * d.0, c.1 - 6 * d.1)).unwrap_or(CENTRE);
            for p in self.les_miens() { if let Some(i) = self.indice(p) { (self.corps[i].x, self.corps[i].y) = Self::repere(p, c); } }
        }
        let t = Plume::new(&self.w).texte(&format!("La barque touche les planches. Te voilà {}.", crate::sim::al(l)), false);
        self.noter(t);
        self.debarquer();
    }

    /// La barque se retourne. On perd ce qu'on portait, et l'on nage.
    fn chavirer(&mut self, avec: &mut [Corps]) {
        for c in avec.iter_mut() { c.sante.meurtrir(18); *self.froid.entry(c.qui).or_insert(0) += 6; }
        let charge = self.commerce.charge();
        self.commerce.perdre();
        if self.a_ma_barque() { let moi = self.moi; self.w.passeurs.retain(|&p| p != moi); }
        self.noter(if charge > 0 { "Un tronc, un choc, et le ciel passe dessous. Tu nages. Tes ballots, non.".into() } else { "Un tronc, un choc, et le ciel passe dessous. Tu nages jusqu'à ne plus savoir comment.".into() });
    }

    /// Entre deux villages, des hommes dans l'eau jusqu'à la taille tirent la barque vers la berge.
    fn etre_aborde(&mut self, avec: Vec<Corps>, a: Lid, b: Lid) {
        self.route = Some((a, b));
        self.plan = Plan::route(&self.w, a, b);
        self.scene += 1;
        self.poser(avec, a);
        let bord = self.plan.chemin(self.plan.sorties[0].1, self.plan.sorties[1].1).and_then(|t| t.get(t.len() / 2).copied()).unwrap_or(CENTRE);
        for p in self.les_miens() { if let Some(i) = self.indice(p) { (self.corps[i].x, self.corps[i].y) = Self::repere(p, bord); } }
        self.noter("Une corde sort de l'eau et se tend. La barque s'arrête net, et la berge vient vers toi.".into());
        self.piller(a, Some((bord.0 + 5, bord.1 + 5)));
    }

    // ---------- Quelqu'un dans l'eau ----------

    /// Chaque mois où l'eau est haute : un pas de trop, et quelqu'un crie.
    pub(super) fn entendre_crier(&mut self) {
        if self.route.is_some() || self.noye.is_some() || self.captif.is_some() || self.w.crue_ici(self.lieu).is_none() || !self.alea.pct(60) { return; }
        let Some((c, d)) = self.plan.quai else { return };
        let v: Vec<Pid> = self.corps.iter().map(|c| c.qui).filter(|&q| self.w.adulte(q) && !self.guide(q) && !self.en_visite(q) && self.w.personnes[q].lieu == self.lieu && self.w.captif(q).is_none()).collect();
        if v.is_empty() { return; }
        let q = *self.alea.choix(&v);
        let i = self.indice(q).unwrap();
        let bord = self.plan.praticable((c.0 - d.0, c.1 - d.1)).unwrap_or(c);
        (self.corps[i].x, self.corps[i].y) = Self::repere(q, bord);
        self.corps[i].chemin.clear();
        (self.corps[i].dedans, self.corps[i].cible, self.corps[i].fait) = (None, None, Fait::Attend);
        // La chronique attend trois heures du matin ; lui, il attendra qu'on se lève.
        let fin = self.tic + 7 * HEURE;
        self.corps[i].pause = fin;
        self.noye = Some(Noye { qui: q, fin, par: None });
        self.noter(format!("Des cris, du côté des planches. {} est dans l'eau, accroché à une corde.", self.w.nom(q)));
    }
    pub fn dans_l_eau(&self, q: Pid) -> bool { self.noye.is_some_and(|n| n.qui == q) }

    /// Le temps passe pour celui qui s'accroche. Si personne ne vient, un autre plonge, ou pas.
    pub(super) fn tenir_la_corde(&mut self) {
        let Some(n) = self.noye else { return };
        if self.route.is_some() || !self.w.vivant(n.qui) || self.indice(n.qui).is_none() { return self.laisser_filer(n); }
        if self.tic >= n.fin { self.laisser_filer(n); }
    }
    fn pourquoi_dans_l_eau(&self, n: Noye, l: Lid) -> Vec<Eid> { self.w.crue_ici(l).into_iter().chain(n.par.map(|x| x.1)).collect() }

    /// Poussé du bord. Un habitant s'accroche où il peut, et attend une main ; les autres en sortent trempés.
    pub(super) fn jeter_a_l_eau(&mut self, i: usize, j: usize) {
        let (a, b) = (self.corps[i].qui, self.corps[j].qui);
        let seul = self.noye.is_none() && self.route.is_none() && self.bataille.is_none() && !self.guide(b) && !self.en_visite(b) && !self.en_duel(b) && self.w.personnes[b].lieu == self.lieu && self.w.captif(b).is_none();
        let nom = self.w.nom(b);
        if let Some(e) = self.querelle(a, b).map(|q| self.querelles[q].evt).filter(|_| seul) {
            self.cesser(i);
            self.cesser(j);
            let fin = self.tic + 2 * HEURE;
            (self.corps[j].fait, self.corps[j].pause) = (Fait::Attend, fin);
            self.noye = Some(Noye { qui: b, fin, par: Some((a, e)) });
            return self.noter(format!("{nom} bascule dans l'eau, et s'accroche à ce qui dépasse."));
        }
        self.corps[j].sante.meurtrir(10);
        *self.froid.entry(b).or_insert(0) += 6;
        self.corps[j].main.ouvert = self.tic + 3 * TICS_PAR_SECONDE;
        self.noter(if b == self.moi { "L'eau se referme sur toi. Tu remontes en crachant.".into() } else { format!("{nom} tombe à l'eau, et remonte en crachant.") });
        self.reagir(j, a);
    }
    fn laisser_filer(&mut self, n: Noye) {
        self.noye = None;
        if !self.w.vivant(n.qui) { return; }
        let l = self.w.personnes[n.qui].lieu;
        let causes = self.pourquoi_dans_l_eau(n, l);
        let brave = self.w.par_lieu[l].iter().copied().filter(|&q| q != n.qui && self.w.adulte(q) && !self.guide(q) && !self.w.a_l_ecart(q)).max_by_key(|&q| (self.w.personnes[q].traits.courage + 20 * self.w.proche(q, n.qui), q));
        if let Some(q) = brave.filter(|_| self.alea.pct(50)) { self.w.repecher(q, n.qui, l, &causes); if let Some(i) = self.indice(n.qui) { self.corps[i].pause = 0; } return; }
        match n.par {
            Some((x, e)) => { let vu: Vec<Pid> = brave.into_iter().filter(|&q| q != x).collect(); self.w.tuer_en_rixe(x, n.qui, e, true, &vu); }
            None => self.w.se_noyer(n.qui, l, &causes),
        }
        let w = &self.w;
        self.corps.retain(|c| w.vivant(c.qui));
        if self.lieu == l && self.route.is_none() { self.noter(format!("La corde est toujours là. {} n'y est plus.", self.w.nom(n.qui))); }
    }

    pub(super) fn devant_l_eau(&mut self, q: Pid) {
        let nom = self.w.personnes[q].prenom.clone();
        self.proposer(format!("{nom} s'accroche"), "L'eau tire. La corde aussi. « Vite. »".into(), vec![("plonger".into(), 0, Offre::Plonger(q)), ("regarder ailleurs".into(), 0, Offre::Silence)]);
    }
    pub(super) fn plonger(&mut self, q: Pid) {
        let Some(n) = self.noye.filter(|n| n.qui == q) else { return };
        let (moi, l) = (self.moi, self.lieu);
        let i = self.indice(moi).unwrap();
        let force = 74 + self.w.personnes[moi].traits.armes / 5 - self.w.declin(moi) - if self.corps[i].sante.mal_en_point() { 25 } else { 0 };
        *self.froid.entry(moi).or_insert(0) += 4;
        if self.alea.pct(force.clamp(15, 95)) {
            self.noye = None;
            let causes = self.pourquoi_dans_l_eau(n, l);
            self.w.repecher(moi, q, l, &causes);
            if let Some(j) = self.indice(q) { self.corps[j].pause = 0; }
            self.parole = Some((q, "Il tousse, il jure, il te tient le bras et ne le lâche plus.".replace("Il ", if self.w.femme(q) { "Elle " } else { "Il " }).replace(" il ", if self.w.femme(q) { " elle " } else { " il " }), self.tic));
            return self.noter(format!("Tu ne sens plus tes mains, mais {} est sur les planches.", self.w.nom(q)));
        }
        self.corps[i].sante.meurtrir(22);
        self.noter("Le courant te retourne, te cogne contre un pieu, et te rend à la berge les mains vides.".into());
        // Une chance de moins pour l'autre.
        self.noye = Some(Noye { fin: n.fin.saturating_sub(3 * HEURE).max(self.tic + 1), ..n });
    }
}
