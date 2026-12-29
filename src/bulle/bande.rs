//! Ceux qui nous suivent. Chacun a ses raisons, ses rancunes et sa famille, et chacun peut partir.

use super::*;

/// Quelqu'un qu'on a promis de mener sain et sauf.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Escorte { pub qui: Pid, pub de: Lid, pub vers: Lid, pub somme: i64 }

/// Ce qu'on attend une prime, ou une part de prime, en mois.
const PATIENCE: i32 = 8;

impl Bulle {
    /// Le joueur, puis les siens.
    pub(super) fn les_miens(&self) -> Vec<Pid> { [self.moi].into_iter().chain(self.bande.iter().copied()).collect() }

    // ---------- Recruter ----------

    /// Ce que q répond quand on lui propose de nous suivre.
    pub(super) fn negocier(&mut self, q: Pid) -> String {
        let (w, moi) = (&self.w, self.moi);
        let (x, op) = (&w.personnes[q], w.opinion(q, moi));
        if !w.adulte(q) { return "« Ma mère ne voudrait pas. »".into(); }
        if self.maisonnee.restes.contains(&q) && self.bande.len() < self.places() { self.organiser(Offre::Reprendre(q)); return "« Enfin. Je commençais à parler aux poules. »".into(); }
        if self.bande.len() >= self.places() { return "« Vous êtes déjà assez nombreux pour faire peur aux poules. »".into(); }
        if x.maison.is_some() { return "« Me mettre à ton service ? Tu as de l'esprit. »".into(); }
        if w.age(q) > 60 { return "« À mon âge ? Mes jambes ne suivraient pas. »".into(); }
        if let Some(&o) = self.bande.iter().find(|&&o| w.opinion(q, o) <= -40) { return format!("« Marcher à côté {} ? Jamais. »", de(&w.nom(o))); }
        // Une prime promise vaut une avance : on part avec nous pour une part, comme le font les gens d'ici entre eux.
        let part = self.prime.is_some_and(|p| p.faite.is_none()) && !(w.dette(q, moi).is_some() && op > 0 || x.conjoint == Some(moi));
        let prix = if w.dette(q, moi).is_some() && op > 0 || x.conjoint == Some(moi) { 0 } else {
            if op < -10 { return "« Avec toi ? Plutôt crever. »".into(); }
            if x.enfants.iter().any(|&e| w.vivant(e) && w.age(e) < 14) { return "« J'ai des petits à nourrir. Trouve quelqu'un d'autre. »".into(); }
            if x.traits.courage < 35 { return "« Moi ? Non. Je tiens à ma peau. »".into(); }
            // Quitter un foyer se paie plus cher.
            if part { 0 } else { (6 + x.traits.armes as i64 / 6) * if x.conjoint.is_some() { 2 } else { 1 } }
        };
        if w.personnes[moi].or() < prix { return format!("« Pour {prix} pièces d'or, je te suis. Reviens quand tu les auras. »"); }
        self.w.payer(Bourse::Personne(moi), Bourse::Personne(q), prix);
        self.w.accompagner(q, moi, self.lieu);
        self.bande.push(q);
        self.repas.insert(q, self.tic);
        if part { self.a_part.push((q, self.w.date)); }
        let t = format!("{} te suit {}.", self.w.nom(q), if part { "pour une part de la prime" } else { "désormais" });
        self.noter(t);
        let i = self.indice(q).unwrap();
        self.cesser(i);
        self.corps[i].pause = 0;
        if part { "« Une part pour moi, et je prends ma fourche. »".into() } else if prix == 0 { "« Après ce que tu as fait pour moi ? Je te suis. »".into() } else { "« Marché conclu. On va où ? »".into() }
    }

    pub(super) fn quitter_la_bande(&mut self, q: Pid) {
        self.bande.retain(|&p| p != q);
        self.tiennent.retain(|&p| p != q);
        self.a_part.retain(|x| x.0 != q);
        self.oublier_la_consigne(q);
        self.repas.remove(&q);
        self.oublier_sa_tache(q);
        if self.mene == q { self.mene = self.moi; }
    }

    pub(super) fn congedier(&mut self, q: Pid) {
        self.quitter_la_bande(q);
        let t = format!("{} reprend sa vie.", self.w.nom(q));
        self.noter(t);
    }

    /// La prime est sur la table : à chacun sa part, et une double pour nous. Ensuite, ils rentrent chez eux.
    pub(super) fn partager_la_prime(&mut self, n: i64) {
        let v: Vec<Pid> = self.a_part.iter().map(|x| x.0).filter(|q| self.bande.contains(q)).collect();
        for &q in &v {
            let k = self.w.payer(Bourse::Personne(self.moi), Bourse::Personne(q), n / (v.len() as i64 + 2));
            self.w.fraterniser(q, self.moi);
            self.quitter_la_bande(q);
            self.noter(format!("{} compte {}, te serre la main, et reprend sa vie.", self.w.nom(q), pieces(k)));
        }
        self.a_part.clear();
    }
    /// Une prime qu'on ne va jamais chercher ne nourrit personne : le village cherche quelqu'un d'autre, et les associés s'en vont.
    pub(super) fn lasser_les_associes(&mut self) {
        let date = self.w.date;
        self.a_part.retain(|x| self.bande.contains(&x.0));
        if let Some(p) = self.prime.filter(|p| p.faite.is_none() && date - p.depuis >= PATIENCE) {
            self.prime = None;
            self.noter(Plume::new(&self.w).texte(&format!("On ne t'attend plus {} : la route {}, ce sera pour quelqu'un d'autre.", crate::sim::al(p.de), crate::sim::dl(p.vers)), false));
        }
        for (q, d) in self.a_part.clone() {
            if date - d < PATIENCE { continue; }
            self.quitter_la_bande(q);
            self.noter(format!("« Ta prime, je n'en ai pas vu la couleur. » {} s'en va.", self.w.nom(q)));
        }
    }

    /// Partage ce qu'on a dans le sac : à lui le meilleur, à nous ce qu'il portait.
    pub(super) fn equiper(&mut self, q: Pid) {
        let Some(j) = self.indice(q).filter(|_| self.bande.contains(&q)) else { return };
        let mut recu = vec![];
        for n in (0..self.sac.len()).rev() {
            if let Objet::Jet(x) = self.sac[n].quoi { if x > self.jet_de(q) { let vieux = self.prendre_un_jet(q, x); recu.push(self.sac.remove(n).quoi.nom()); self.ranger(Objet::Jet(vieux)); } continue; }
            if self.sac[n].quoi == Objet::Manteau { if !self.w.personnes[q].manteau { self.w.personnes[q].manteau = true; recu.push(self.sac.remove(n).quoi.nom()); } continue; }
            let Some(vieux) = self.endosser(j, self.sac[n]) else { continue };
            recu.push(self.sac.remove(n).quoi.nom());
            self.ranger_use(vieux);
        }
        let nom = self.w.nom(q);
        self.noter(if recu.is_empty() { format!("Rien dans ton sac qui vaille mieux que ce que porte {nom}.") } else { format!("Tu donnes à {nom} : {}.", recu.join(", ")) });
    }

    // ---------- Vivre ensemble ----------

    /// Chaque mois : ils ont leur propre vie, et leurs propres limites.
    pub(super) fn compter_les_siens(&mut self) {
        self.pleurer();
        for q in self.bande.clone() {
            let nom = self.w.nom(q);
            let raison = if self.w.personnes[q].lieu != self.lieu { "part vivre ailleurs." } else if self.w.opinion(q, self.moi) < -25 { "ne veut plus te suivre." } else { continue };
            self.noter(format!("{nom} {raison}"));
            self.quitter_la_bande(q);
        }
        if let Some(x) = self.escorte.filter(|x| !self.w.vivant(x.qui)) { let t = format!("{} n'arrivera jamais.", self.w.nom(x.qui)); self.noter(t); self.escorte = None; }
        if self.captif.is_some() { return; }
        // À force de partager le feu, on devient amis, ou l'on ne se supporte plus.
        for (n, &a) in self.bande.clone().iter().enumerate() { for &b in &self.bande.clone()[n + 1..] {
            let entente = self.w.opinion(a, b).min(self.w.opinion(b, a));
            if entente >= 0 && self.alea.pct(22) { if self.w.fraterniser(a, b) { let t = format!("{} et {} ne se quittent plus.", self.w.nom(a), self.w.nom(b)); self.noter(t); } }
            else if entente < -8 && self.comptoir.is_none() && self.alea.pct(35) {
                let (na, nb) = (self.w.nom(a), self.w.nom(b));
                self.proposer(
                    format!("{na} et {nb} en viennent aux mains"),
                    "Ils attendent que tu tranches.".into(),
                    vec![
                        (format!("donner raison à {na}"), 0, Offre::Trancher(a, b)),
                        (format!("donner raison à {nb}"), 0, Offre::Trancher(b, a)),
                        ("les renvoyer dos à dos".into(), 0, Offre::Separer(a, b)),
                    ],
                );
            }
        } }
    }

    /// Un des nôtres est mort : ses amis, sa famille et la bande ne l'oublieront pas.
    pub(super) fn pleurer(&mut self) {
        for q in self.bande.clone() {
            if self.w.vivant(q) { continue; }
            self.quitter_la_bande(q);
            self.w.pleurer_un_compagnon(q, self.moi, &self.bande);
            let t = format!("{} est mort{} à tes côtés. Il faudra le dire aux siens.", self.w.nom(q), self.w.e(q));
            self.noter(t);
        }
    }

    pub(super) fn trancher(&mut self, o: Offre) {
        match o {
            // Le temps de choisir, l'un des deux est mort.
            Offre::Trancher(a, b) | Offre::Separer(a, b) | Offre::Accompagner(a, b) | Offre::Retenir(a, b) if !self.w.vivant(a) || !self.w.vivant(b) => self.noter("Il n'y a plus rien à trancher.".into()),
            Offre::Trancher(a, b) => {
                let e = self.w.trancher_dispute(self.moi, a, b, self.lieu, true);
                self.w.retenir(a, self.moi, 12, e, "un arbitrage juste".into());
                self.w.retenir(b, self.moi, -18, e, "un arbitrage injuste".into());
                let t = format!("{} ravale sa colère.", self.w.nom(b));
                self.noter(t);
            }
            Offre::Separer(a, b) => { self.w.trancher_dispute(self.moi, a, b, self.lieu, false); self.noter("Chacun son côté du feu, ce soir.".into()); }
            // Un vieux compte : on y va ensemble, ou l'on retient celui qui veut y aller.
            Offre::Accompagner(q, x) => if let Some(i) = self.indice(q) {
                if self.indice(x).is_none_or(|j| !self.debout(j)) { return self.noter("Porte close. Ce sera pour plus tard.".into()); }
                self.engager(i, x, false);
            },
            Offre::Retenir(q, x) => {
                let e = self.w.pire_contre(q, x).map(|s| s.evt);
                if let Some(e) = e { self.w.retenir(q, self.moi, -14, e, "une vengeance empêchée".into()); }
                let t = format!("{} te suit sans un mot.", self.w.nom(q));
                self.noter(t);
            }
            _ => {}
        }
    }

    /// En arrivant quelque part : l'un des nôtres y a-t-il un ennemi ?
    pub(super) fn reconnaitre(&mut self) {
        let trouve = self.bande.iter().find_map(|&q| {
            self.corps
                .iter()
                .filter(|c| {
                    self.habite_ici(c.qui)
                        && !self.guide(c.qui)
                        && self.w.adulte(c.qui)
                        && self.w.proche(q, c.qui) < 2
                        && self.w.pire_contre(q, c.qui).is_some_and(|s| self.w.poids_actuel(&s) <= -40)
                })
                .map(|c| c.qui)
                .next()
                .map(|x| (q, x))
        });
        let Some((q, x)) = trouve else { return };
        let motif = self.w.pire_contre(q, x).map_or(String::new(), |s| majuscule(&Plume::new(&self.w).texte(&s.motif, false)));
        let (n, m) = (self.w.nom(q), self.w.nom(x));
        self.proposer(format!("{n} s'arrête net"), format!("« {m} vit ici. {motif}. Je n'ai jamais oublié. »"), vec![("y aller ensemble".into(), 0, Offre::Accompagner(q, x)), ("le retenir".replace("le ", if self.w.femme(q) { "la " } else { "le " }), 0, Offre::Retenir(q, x))]);
    }

    /// Un ennemi est tombé sous nos coups : ceux des nôtres qui le haïssaient nous en savent gré.
    pub(super) fn regler_les_comptes(&mut self, x: Pid) {
        self.accomplir(x);
        for q in self.bande.clone() {
            let Some(s) = self.w.pire_contre(q, x).filter(|s| self.w.poids_actuel(s) <= -40) else { continue };
            self.w.retenir(q, self.moi, 35, s.evt, "un vieux compte réglé ensemble".into());
        }
    }

    /// Ce qui se dit en marchant.
    pub(super) fn propos_de_route(&self, q: Pid) -> Vec<String> {
        let (w, x) = (&self.w, &self.w.personnes[q]);
        let t = x.traits;
        let mut v = vec![];
        if self.faim(q) > 0 { v.push("« J'ai le ventre qui parle plus fort que toi. »".into()); }
        if self.corps_de(q).is_some_and(|c| c.sante.mal_en_point()) { v.push("« Ça ira. Ne me regarde pas comme ça. »".into()); }
        v.push(if t.courage > 70 { "« On s'ennuie. Trouve-nous des ennuis. »" } else if t.compassion > 60 { "« Si on peut éviter le sang, évitons-le. »" } else if t.avidite > 60 { "« Ce qu'on ramasse, on le partage, hein ? »" } else { "« Je suis là. »" }.into());
        for &o in self.bande.iter().filter(|&&o| o != q) {
            let n = w.opinion(q, o);
            if n > 30 { v.push(format!("« {}, je lui confierais ma vie. »", w.personnes[o].prenom)); }
            if n < -8 { v.push(format!("« {}, un jour, je vais lui casser le nez. »", w.personnes[o].prenom)); }
        }
        if let Some(s) = x.souvenirs.iter().filter(|s| w.vivant(s.cible) && !self.guide(s.cible) && w.poids_actuel(s) <= -40).min_by_key(|s| s.poids) { v.push(format!("« À {}, il y a {} que je voudrais revoir. Seul à seul. »", w.lieux[w.personnes[s.cible].lieu].nom, w.nom(s.cible))); }
        if let Some(c) = x.conjoint.filter(|&c| w.vivant(c)) { v.push(format!("« {} m'attend. Ne me fais pas mourir pour rien. »", w.personnes[c].prenom)); }
        v
    }

    // ---------- Marcher et se battre ----------

    /// Ils se battent à nos côtés, nous pansent, se pansent entre eux, et nous suivent de près.
    pub(super) fn accompagner(&mut self) {
        if self.bande.iter().any(|&q| !self.w.vivant(q)) { self.pleurer(); }
        if !self.tic.is_multiple_of(5) { return; }
        let moi = self.moi;
        let Some(j) = self.indice(moi) else { return };
        let miens = self.les_miens();
        // Ils attendent le premier coup : on ne commence pas une guerre sur un malentendu.
        if self.duel.is_some() { return; }
        let attaques: Vec<Pid> = miens.iter().filter_map(|&p| self.corps_de(p)?.combat.contre).chain(self.corps.iter().filter(|c| c.combat.contre.is_some_and(|q| self.guide(q))).map(|c| c.qui)).collect();
        let ennemis: Vec<Pid> = attaques.into_iter().filter(|&e| !self.guide(e) && miens.iter().any(|&p| self.querelle(p, e).is_some_and(|n| self.querelles[n].vue)) && self.indice(e).is_some_and(|k| self.debout(k))).collect();
        let suite: Vec<Pid> = self.bande.iter().copied().chain(self.escorte.map(|x| x.qui)).collect();
        for (rang, q) in suite.into_iter().enumerate() {
            let Some(i) = self.indice(q).filter(|&i| q != self.mene || self.corps[i].combat.contre.is_none()) else { continue };
            self.rappeler(i, q);
            if !self.tranquille(i) || q == self.mene && !self.corps[i].chemin.is_empty() { continue; }
            let combattant = self.bande.contains(&q);
            if combattant && self.suivre_la_consigne(i, q, &ennemis) { continue; }
            if combattant && !self.corps[i].sante.mal_en_point() {
                // Chacun prend le plus proche.
                let ici = self.ou(i);
                if let Some(&e) = ennemis.iter().min_by_key(|&&e| (self.indice(e).map_or(i32::MAX, |k| self.ecart(k, ici)), e)) { self.corps[i].dedans = None; self.engager(i, e, false); continue; }
            }
            if combattant && ennemis.is_empty() {
                let blesse = miens.iter().copied().find(|&p| p != q && self.corps_de(p).is_some_and(|c| c.sante.saigne > 0 && !c.en_combat() && c.dedans.is_none() && !c.occupe()) && !self.corps.iter().any(|c| c.combat.tache == Some(Tache::Panser(p))));
                if let Some(p) = blesse { self.entreprendre(i, Tache::Panser(p)); continue; }
            }
            if combattant && ennemis.is_empty() && self.vaquer(i, q, rang) { continue; }
            self.corps[i].fait = Fait::Suit;
            if self.corps[i].cible.take().is_some() { (self.corps[i].dedans, self.corps[i].pause) = (None, 0); }
            if self.tiennent.contains(&q) || self.captif.is_some() { continue; }
            // Chacun à sa distance : on ne se marche pas sur les pieds.
            if self.ecart(i, self.ou(j)) > (2 + rang as i32) * CASE + 100 {
                if self.tic.is_multiple_of(10) || self.corps[i].chemin.is_empty() { let c = self.case(j); self.diriger(i, c); }
            } else { self.corps[i].chemin.clear(); }
        }
    }

    /// L'un des nôtres nous survit : on continue avec lui, ses parents, ses rancunes, son nom. Les autres le suivent.
    pub(super) fn succeder(&mut self) -> bool {
        let Some(q) = self.bande.iter().copied().find(|&q| self.w.vivant(q) && self.indice(q).is_some()) else { return false };
        let ancien = format!("{} est mort{}", self.w.nom(self.moi), self.w.e(self.moi));
        let famille = self.heritier().is_some_and(|h| h != q);
        let repas = self.repas.get(&q).copied().unwrap_or(self.tic);
        self.quitter_la_bande(q);
        self.w.devenir(q);
        if !famille { self.w.transmettre(self.moi, q); }
        (self.moi, self.mene) = (q, q);
        (self.captif, self.defaite, self.reveil, self.comptoir, self.labeur) = (None, None, false, None, None);
        self.repas.insert(q, repas);
        self.vies.push(Vie { qui: q, debut: self.w.date });
        // Le toit revient à la famille, s'il en reste une.
        if famille { (self.foyer, self.soirees) = (None, BTreeMap::new()); self.maisonnee.restes.clear(); }
        let t = format!("Tu es {}, maintenant. {ancien}, et tu étais là.", self.w.nom(q));
        self.noter(t);
        true
    }

    // ---------- Escorter ----------

    /// Un marchand d'ici qui a de quoi payer, et peur de la route.
    pub(super) fn marchand_inquiet(&self) -> Option<Escorte> {
        if self.escorte.is_some() || (self.w.date as usize + self.lieu).is_multiple_of(2) { return None; }
        let v = &self.plan.sorties;
        let vers = v[(self.w.date as usize + self.lieu * 3) % v.len()].0;
        let q = self.w.par_lieu[self.lieu]
            .iter()
            .copied()
            .filter(|&p| {
                self.w.personnes[p].metier == Metier::Marchand
                    && self.w.adulte(p)
                    && self.w.age(p) < 65
                    && self.w.personnes[p].maison.is_none()
                    && self.w.personnes[p].or() >= 6
                    && !self.guide(p)
                    && !self.en_visite(p)
                    && self.w.opinion(p, self.moi) > -20
                    && self.indice(p).is_some_and(|i| self.tranquille(i) && !self.corps[i].sante.mal_en_point())
            })
            .max_by_key(|&p| (self.w.personnes[p].or(), p))?;
        Some(Escorte { qui: q, de: self.lieu, vers, somme: (self.w.personnes[q].or() / 2).min(12) })
    }

    pub(super) fn promettre_d_escorter(&mut self, x: Escorte) {
        let Some(i) = self.indice(x.qui) else { return };
        self.cesser(i);
        (self.corps[i].pause, self.corps[i].dedans) = (0, None);
        self.escorte = Some(x);
        self.parole = Some((x.qui, "« Marche devant. Je reste derrière toi, et je ne dis rien de ce que je transporte. »".into(), self.tic));
    }

    /// Arrivé à bon port ?
    pub(super) fn conclure_l_escorte(&mut self) {
        let Some(x) = self.escorte.filter(|x| x.vers == self.lieu) else { return };
        self.escorte = None;
        if self.indice(x.qui).is_none() { return; }
        let n = self.w.payer(Bourse::Personne(x.qui), Bourse::Personne(self.moi), x.somme);
        self.w.mener_a_bon_port(self.moi, x.qui, self.lieu);
        // Il fera ses affaires, puis rentrera chez lui.
        self.w.placer(x.qui, x.de);
        self.parole = Some((x.qui, format!("« Entiers, tous les deux ! Voilà {}, comme promis. »", pieces(n)), self.tic));
        self.noter(format!("On te paie l'escorte : {}.", pieces(n)));
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// La querelle attendait qu'on tranche ; entre-temps, l'un des deux est mort.
    #[test]
    fn on_ne_tranche_pas_pour_un_mort() {
        let mut w = crate::sim::creer(Config { graine: 2, annees: 40, population: 200 });
        w.simuler();
        let l = (0..w.lieux.len()).max_by_key(|&l| w.par_lieu[l].len()).unwrap();
        let mut b = Bulle::new(w, l);
        let mort = (0..b.w.personnes.len()).find(|&p| !b.w.vivant(p) && b.w.age(p) >= 18).unwrap();
        let vif = b.corps.iter().map(|c| c.qui).find(|&q| q != b.moi && b.w.adulte(q)).unwrap();
        for o in [Offre::Trancher(mort, vif), Offre::Trancher(vif, mort), Offre::Separer(vif, mort)] {
            let n = b.w.evts.len();
            b.trancher(o);
            assert_eq!(b.w.evts.len(), n, "un mort s'est disputé");
        }
    }
}
