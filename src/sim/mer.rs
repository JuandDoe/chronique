//! Les gens de la mer : des voiles remontent le fleuve, prennent le grain, l'or et quelques vivants, et rentrent à leur île. Ils reviennent. Le jour où elles s'arrêtent devant le joueur se joue dans `bulle/mer.rs`.

use super::{mercenaires::or, *};

const HOMMES: &[&str] = &["Hrafn", "Sigurd", "Eirik", "Ketil", "Orm", "Halvard", "Ulf", "Ivar", "Snorri", "Toke", "Bjarn", "Skarde", "Leif", "Arne"];
const FEMMES: &[&str] = &["Sigrun", "Astrid", "Yrsa", "Gudrun", "Ragnhild", "Tove", "Hallgerd", "Solveig", "Ingrid", "Thyra", "Alfhild", "Signe"];
const NOMS: &[&str] = &["Longue-Rame", "de l'Étrave", "du Ressac", "des Brisants", "Brise-Lames", "de la Houle", "du Varech", "Vent-Debout", "de l'Écume", "Sans-Rivage"];

impl Monde {
    /// L'équipage dont p tient une rame.
    pub fn equipage_de(&self, p: Pid) -> Option<&Voile> { self.voiles.iter().find(|v| v.gens.contains(&p)) }
    /// p est-il de la mer, ou emmené par elle ?
    pub fn en_mer(&self, p: Pid) -> bool { self.voiles.iter().any(|v| v.gens.contains(&p) || v.prises.iter().any(|x| x.qui == p)) }
    pub(crate) fn voile_mut(&mut self, chef: Pid) -> Option<&mut Voile> { self.voiles.iter_mut().find(|v| v.gens.contains(&chef)) }
    fn embouchure(&self) -> Option<Lid> { self.fleuve.last().copied() }

    pub(super) fn vie_de_la_mer(&mut self) {
        let Some(mer) = self.embouchure() else { return };
        let mois = self.date.rem_euclid(12);
        for k in (0..self.voiles.len()).rev() { self.compter_l_equipage(k, mer); }
        if self.voiles.is_empty() && (3..8).contains(&mois) && self.alea.sur10k(self.au_temps(Air::Voiles, 700, 45)) { self.lever_un_equipage(mer); }
        for chef in self.voiles.iter().map(|v| v.gens[0]).collect::<Vec<_>>() {
            let v = self.equipage_de(chef).unwrap().clone();
            // L'hiver, on répare la coque et l'on se raconte l'été.
            if self.date >= v.quand && (3..9).contains(&mois) { self.remonter_le_fleuve(chef, v, mer); }
        }
        for v in self.voiles.clone() { for x in &v.prises { self.vivre_au_large(v.gens[0], *x, mer); } }
    }

    /// Un mort ne tient plus de rame, et ne reste pas en cale.
    pub(super) fn nettoyer_les_voiles(&mut self) {
        for v in &mut self.voiles {
            v.gens.retain(|&p| self.personnes[p].mort.is_none());
            v.prises.retain(|x| self.personnes[x.qui].mort.is_none());
        }
    }

    /// Les morts, les vieux. Un équipage trop maigre reste à terre.
    fn compter_l_equipage(&mut self, k: usize, mer: Lid) {
        let mut v = self.voiles[k].clone();
        v.gens.retain(|&p| self.vivant(p) && !self.joue(p) && !self.suite.contains(&p) && self.captif(p).is_none());
        v.prises.retain(|x| self.vivant(x.qui) && !self.joue(x.qui));
        if v.gens.len() >= 3 { self.voiles[k] = v; return; }
        self.voiles.remove(k);
        for x in &v.prises { self.rentrer(*x, "mer_rendu", None, v.evt); }
        let Some(&p) = v.gens.first() else { return };
        for &q in &v.gens { self.placer(q, mer); }
        let t = self.dire("mer_a_terre", Scene { a: Some(p), l: Some(mer), ..Default::default() });
        self.evt(Genre::Mer, mer, 16, format!("{} ne reprend pas la mer", tp(p)), t, &[(Role::Acteur, p)], &[v.evt]);
    }

    fn lever_un_equipage(&mut self, mer: Lid) {
        let n = self.alea.entre(5, 7) as usize;
        let mut gens = vec![];
        for _ in 0..n {
            let nom = *self.alea.choix(NOMS);
            let f = self.famille(nom);
            let s = if self.alea.pct(30) { Sexe::F } else { Sexe::H };
            let age = self.alea.i32(20, 38);
            let p = self.adulte_neuf(f, s, age, mer, Metier::Paysan, None);
            let libres: Vec<&str> = (if s == Sexe::F { FEMMES } else { HOMMES }).iter().copied().filter(|n| gens.iter().all(|&q: &Pid| self.personnes[q].prenom != *n)).collect();
            let prenom = self.alea.choix(&libres).to_string();
            let (courage, armes) = (self.alea.i32(58, 90), self.alea.i32(48, 80));
            let q = &mut self.personnes[p];
            (q.prenom, q.traits.courage, q.traits.armes, q.genes, q.manteau) = (prenom, courage, armes, 0, true);
            gens.push(p);
        }
        gens.sort_by_key(|&p| (std::cmp::Reverse(self.personnes[p].traits.armes + self.personnes[p].traits.ambition), p));
        let chef = gens[0];
        let t = self.dire("mer_voiles", Scene { a: Some(chef), l: Some(mer), ..Default::default() });
        let evt = self.evt(Genre::Mer, mer, 34, format!("Des voiles au large {}", dl(mer)), t, &[(Role::Acteur, chef)], &[]);
        self.voiles.push(Voile { gens, prises: vec![], evt, quand: self.date + 1, coups: 0 });
    }

    /// Un village par mois, en remontant, jusqu'à ce que la cale soit pleine ou qu'une chaîne tienne.
    fn remonter_le_fleuve(&mut self, chef: Pid, v: Voile, mer: Lid) {
        let n = self.fleuve.len();
        let k = n as i64 - 1 - (v.coups as i64 * 2 + self.alea.entre(0, 1)).min(n as i64 - 1);
        let l = self.fleuve[k as usize];
        if self.isole(l) || self.crue_ici(l).is_some() { return; }
        let chaine = self.descente(mer, l).into_iter().chain([mer]).find(|&x| self.peage_de(x).is_some());
        if let Some(x) = chaine.filter(|_| self.alea.pct(40)) { return self.buter_sur_la_chaine(chef, x); }
        if self.joueur.is_some_and(|j| self.vivant(j) && self.personnes[j].lieu == l && !self.a_l_ecart(j)) {
            self.voile_mut(chef).unwrap().quand = self.date + 1;
            return self.aller_trouver(chef, Affaire::Voiles, v.evt);
        }
        // Certains villages ont compris qu'un sac d'or coûte moins cher.
        if self.lieux[l].or() >= 35 && self.alea.pct(22) { let n = (self.lieux[l].or() / 3).min(35); self.acheter_les_voiles(chef, l, n, None); return; }
        self.subir_un_raid(chef, l);
    }
    /// Le raid a lieu sans que personne ne le voie d'en haut. Rend son événement.
    pub(crate) fn subir_un_raid(&mut self, chef: Pid, l: Lid) -> Eid {
        let c = self.debarquer(chef, l, &[]);
        let force = |w: &Monde, v: &[Pid]| v.iter().map(|&p| 20 + w.vigueur(p)).sum::<i32>();
        // Derrière un mur, six fourches en valent dix.
        let mur = if self.emmure(l).is_some() { 160 } else { 100 };
        let (a, d) = (force(self, &c.camps[0]) * self.alea.i32(75, 125), force(self, &c.camps[1]) * self.alea.i32(65, 135) * mur / 100);
        let gagne = (d > a) as usize;
        for (n, pct) in [(gagne, 5), (1 - gagne, 16)] {
            for p in c.camps[n].clone() {
                if !self.vivant(p) || !self.alea.pct(pct) { continue; }
                let face: Vec<Pid> = c.camps[1 - n].iter().copied().filter(|&q| self.vivant(q)).collect();
                if let Some(q) = self.tirer(&face).filter(|&q| !self.sauver_par_sa_cotte(p, q, l, c.evt)) { self.mourir_au_combat(p, q, &c); }
            }
        }
        self.finir_le_raid(&c, chef, gagne);
        c.evt
    }

    fn buter_sur_la_chaine(&mut self, chef: Pid, l: Lid) {
        let (Some(v), Some(d)) = (self.equipage_de(chef).cloned(), self.peage_de(l).copied()) else { return };
        let t = self.dire("mer_chaine", Scene { a: Some(chef), l: Some(l), ..Default::default() });
        self.evt(Genre::Mer, l, 20, format!("La chaîne tient {}", al(l)), t, &[(Role::Acteur, chef)], &[v.evt, d.evt]);
        self.lieux[l].colere = (self.lieux[l].colere - 12).max(0);
        self.reprendre_le_large(chef, false);
    }

    /// La saison continue, ou la cale est pleine.
    pub(crate) fn reprendre_le_large(&mut self, chef: Pid, encore: bool) {
        let (date, repos) = (self.date, self.alea.i32(22, 54));
        let Some(v) = self.voile_mut(chef) else { return };
        if encore && v.coups < 2 { (v.quand, v.coups) = (date + 1, v.coups + 1); } else { (v.quand, v.coups) = (date + repos, 0); }
    }

    /// L'or du village contre leur départ.
    pub(crate) fn acheter_les_voiles(&mut self, chef: Pid, l: Lid, n: i64, par: Option<Pid>) -> Eid {
        let n = self.payer(Bourse::Lieu(l), Bourse::Personne(chef), n);
        let cause = self.equipage_de(chef).map(|v| v.evt);
        let t = self.dire("mer_tribut", Scene { a: Some(chef), b: par, l: Some(l), mots: &[("n", or(n))] });
        let mut acteurs = vec![(Role::Acteur, chef)];
        acteurs.extend(par.map(|p| (Role::Acteur, p)));
        let e = self.evt(Genre::Mer, l, 24, format!("{} paie les gens de la mer", tl(l)), t, &acteurs, &cause.into_iter().collect::<Vec<_>>());
        self.lieux[l].colere += 4;
        self.reprendre_le_large(chef, true);
        e
    }

    /// Ils sautent sur le quai. `siens` : le joueur et sa bande, s'ils sont là.
    pub(crate) fn debarquer(&mut self, chef: Pid, l: Lid, siens: &[Pid]) -> Champ {
        let mut v = self.equipage_de(chef).unwrap().clone();
        v.gens.retain(|&p| self.vivant(p));
        let mut defense: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && !siens.contains(&p) && self.age(p) < 56 && (self.personnes[p].metier == Metier::Chevalier || self.est_garde(p) || self.personnes[p].traits.courage > 48)).collect();
        defense.sort_by_key(|&p| (std::cmp::Reverse(self.vigueur(p)), p));
        defense.truncate(6);
        // Quelqu'un qu'ils avaient pris ici connaît le chemin.
        let traitre = v.gens.iter().copied().find(|&p| self.personnes[p].evts.iter().any(|&e| self.evts[e].genre == Genre::Mer && self.evts[e].lieu == l && self.evts[e].acteurs.contains(&(Role::Victime, p))));
        let mut t = self.dire("mer_raid", Scene { a: Some(chef), l: Some(l), ..Default::default() });
        let mut causes = vec![v.evt];
        if let Some(p) = traitre {
            t.push_str(&format!(" {}", self.dire("mer_traitre", Scene { a: Some(p), l: Some(l), ..Default::default() })));
            causes.extend(self.personnes[p].evts.iter().rev().copied().find(|&e| self.evts[e].genre == Genre::Mer && self.evts[e].acteurs.contains(&(Role::Victime, p))));
        }
        let mut acteurs: Vec<(Role, Pid)> = v.gens.iter().map(|&p| (Role::Acteur, p)).collect();
        acteurs.extend(defense.iter().chain(siens).map(|&p| (Role::Acteur, p)));
        let e = self.evt(Genre::Mer, l, 42, format!("Les gens de la mer {}", al(l)), t, &acteurs, &causes);
        let m = self.lieux[l].proprietaire;
        self.lier_maison(e, m);
        if let Some(p) = traitre { for q in self.par_lieu[l].clone() { if q != p && self.adulte(q) && self.alea.pct(35) { self.retenir(q, p, -45, e, format!("{} sur le pont, une hache à la main", pp(p))); } } }
        Champ { motif: Motif::Voiles(chef), evt: e, lieu: l, maisons: [m, m], camps: [v.gens, defense], mien: 1 }
    }

    /// Le quai a tenu, ou non.
    pub(crate) fn finir_le_raid(&mut self, c: &Champ, chef: Pid, vainqueur: usize) {
        let (l, e) = (c.lieu, c.evt);
        // Le chef a pu tomber : un autre crie à sa place.
        let vainqueur = if self.releve(chef).is_some() { vainqueur } else { 1 };
        let chef = self.releve(chef).unwrap_or(chef);
        let debout: Vec<Pid> = c.camps[1].iter().copied().filter(|&p| self.vivant(p)).collect();
        if vainqueur == 1 {
            let t = self.dire("mer_repousses", Scene { a: debout.first().copied().or(self.joueur), l: Some(l), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {t}"));
            for &p in debout.iter().take(2) { self.reputer(p, Renom::Brave, 40, e); }
            self.lieux[l].colere = (self.lieux[l].colere - 10).max(0);
            // Une coque percée ne rentre pas.
            if self.alea.pct(35) {
                let gens: Vec<Pid> = self.equipage_de(chef).map_or(vec![], |v| v.gens.iter().copied().filter(|&p| self.vivant(p)).collect());
                let t = self.dire("mer_coque", Scene { l: Some(l), ..Default::default() });
                self.evts[e].texte.push_str(&format!(" {t}"));
                if let Some(v) = self.voiles.iter_mut().find(|v| v.gens.contains(&chef)) { v.gens.truncate(2); }
                for &p in gens.iter().skip(2) { self.placer(p, l); }
            }
            self.reprendre_le_large(chef, false);
            return;
        }
        let n = self.payer(Bourse::Lieu(l), Bourse::Personne(chef), (self.lieux[l].or() / 2).min(50));
        let grain = self.lieux[l].grenier / 5;
        self.lieux[l].grenier -= grain;
        self.lieux[l].colere = (self.lieux[l].colere + 14).min(150);
        self.lieux[l].malheur = Some(e);
        let t = self.dire("mer_pille", Scene { a: Some(chef), l: Some(l), mots: &[("n", or(n))], ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {t}"));
        // Un seigneur qui n'est pas venu, cela se retient.
        if let Some(d) = self.decideur(c.maisons[1]).filter(|d| !c.camps[1].contains(d)) { for p in self.par_lieu[l].clone() { if p != d && self.disponible(p) && self.alea.pct(20) { self.retenir(p, d, -18, e, "personne n'est venu quand les voiles étaient là".into()); } } }
        if self.alea.pct(30) { let toit: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].maison.is_none()).collect(); if let Some(p) = self.tirer(&toit) { self.partir_en_feu(p, l, None, &[e]); } }
        for _ in 0..self.alea.i32(1, 2) {
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && (18..40).contains(&self.age(p)) && self.personnes[p].maison.is_none() && self.personnes[p].metier != Metier::Pretre).collect();
            if let Some(p) = self.tirer(&v) { self.emmener_en_mer(p, chef, e); }
        }
        let encore = self.alea.pct(55);
        self.reprendre_le_large(chef, encore);
    }

    /// Celui qui mène encore l'équipage de chef.
    pub(crate) fn releve(&self, chef: Pid) -> Option<Pid> { self.equipage_de(chef)?.gens.iter().copied().find(|&p| self.vivant(p)) }

    pub(crate) fn emmener_en_mer(&mut self, p: Pid, chef: Pid, cause: Eid) {
        let (Some(mer), chez) = (self.embouchure(), self.personnes[p].lieu) else { return };
        let t = self.dire("mer_enleve", Scene { a: Some(p), b: Some(chef), l: Some(chez), ..Default::default() });
        let evt = self.evt(Genre::Mer, chez, 22, format!("{} emmène {}", tp(chef), tp(p)), t, &[(Role::Acteur, chef), (Role::Victime, p)], &[cause]);
        for q in self.parente(p) { if self.adulte(q) && self.proche(q, p) >= 2 { self.retenir(q, chef, -60, evt, format!("{}, au fond d'un bateau", pp(p))); } }
        self.placer(p, mer);
        let date = self.date;
        if let Some(v) = self.voile_mut(chef) { v.prises.push(Prise { qui: p, chez, evt, depuis: date }); }
    }

    /// Une année sur une île sans arbres. On attend, on nage, ou l'on finit par tenir une rame.
    fn vivre_au_large(&mut self, chef: Pid, x: Prise, mer: Lid) {
        let p = x.qui;
        if !self.vivant(p) || !self.vivant(chef) { return; }
        let t = self.personnes[p].traits;
        let riche = self.parente(p).into_iter().filter(|&q| self.disponible(q) && self.proche(q, p) >= 2 && self.personnes[q].or() >= 14).max_by_key(|&q| (self.personnes[q].or(), q));
        if let Some(q) = riche.filter(|_| self.alea.pct(5)) {
            self.payer(Bourse::Personne(q), Bourse::Personne(chef), 14);
            self.rentrer(x, "mer_rachete", Some(q), x.evt);
            let e = self.evts.len() - 1;
            return self.retenir(p, q, 55, e, "quatorze pièces, comptées sur une plage".into());
        }
        if self.alea.sur10k(80 + t.courage * 2) {
            if self.alea.pct(35) {
                let t = self.dire("mer_noye", Scene { a: Some(p), l: Some(mer), ..Default::default() });
                let e = self.evt(Genre::Mer, mer, 16, format!("{} n'atteint pas la côte", tp(p)), t, &[(Role::Victime, p)], &[x.evt]);
                let mort = self.accorder(p, "noyé en fuyant à la nage");
                return self.mourir(p, mort, e);
            }
            return self.rentrer(x, "mer_nage", None, x.evt);
        }
        let place = self.equipage_de(chef).is_some_and(|v| v.gens.len() < 8);
        if place && self.date - x.depuis > 8 && t.courage > 46 && self.age(p) < 45 && self.alea.pct(6) { self.prendre_la_rame(p, chef, x.evt); }
    }

    fn quitter_les_prises(&mut self, p: Pid) { for v in &mut self.voiles { v.prises.retain(|x| x.qui != p); } }

    fn rentrer(&mut self, x: Prise, cle: &'static str, par: Option<Pid>, cause: Eid) {
        let p = x.qui;
        self.quitter_les_prises(p);
        if !self.vivant(p) { return; }
        self.placer(p, x.chez);
        let t = self.dire(cle, Scene { a: Some(p), b: par, l: Some(x.chez), ..Default::default() });
        let mut acteurs = vec![(Role::Acteur, p)];
        acteurs.extend(par.map(|q| (Role::Acteur, q)));
        self.evt(Genre::Mer, x.chez, 20, format!("{} revient de la mer", tp(p)), t, &acteurs, &[cause]);
    }

    /// p s'assied au banc des rameurs, et plus personne ne le surveille.
    pub(crate) fn prendre_la_rame(&mut self, p: Pid, chef: Pid, cause: Eid) {
        let Some(mer) = self.embouchure() else { return };
        self.quitter_les_prises(p);
        let t = self.dire("mer_rame", Scene { a: Some(p), b: Some(chef), l: Some(mer), ..Default::default() });
        let e = self.evt(Genre::Mer, mer, 20, format!("{} rame avec {}", tp(p), tp(chef)), t, &[(Role::Acteur, p), (Role::Evoque, chef)], &[cause]);
        for s in self.personnes[p].souvenirs.iter_mut().filter(|s| s.cible == chef && s.poids < 0) { s.poids /= 3; }
        self.retenir(p, chef, 40, e, "une place au banc de nage".into());
        let a = &mut self.personnes[p].traits.armes;
        *a = (*a + 10).min(100);
        if !self.joue(p) { if let Some(v) = self.voile_mut(chef) { v.gens.push(p); } }
    }
}
