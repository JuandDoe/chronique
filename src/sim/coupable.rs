//! À chaque malheur, son coupable. Une famine, un toit brûlé, la peste, l'eau dans les rues : quelqu'un montre quelqu'un du doigt. L'étranger, le mage, celui qu'on n'aimait déjà pas ; et de temps en temps, le bon.
//!
//! Repères : `chercher_un_coupable()` choisit qui accuse et qui l'on accuse, `vrai_coupable()` sait qui y est pour quelque chose, `montrer_du_doigt()` ce qui en sort. Le deuil d'un meurtre a ses soupçons à lui, dans `src/sim/intrigue.rs`.

use super::*;

/// Le malheur dont on cherche le coupable.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Malheur { Faim, Feu, Peste, Eau }

impl Monde {
    fn quel_malheur(&self, e: Eid) -> Option<Malheur> {
        let x = &self.evts[e];
        if self.lieux[x.lieu].hameau.is_some() { return None; }
        match x.genre {
            Genre::Famine if x.titre.starts_with("Famine") => Some(Malheur::Faim),
            Genre::Peste if x.titre.starts_with("La peste") || x.titre.starts_with("La grande peste") => (!x.titre.contains("quitte")).then_some(Malheur::Peste),
            Genre::Feu if x.poids >= 10 && !x.acteurs.iter().any(|a| a.0 == Role::Acteur) => Some(Malheur::Feu),
            Genre::Fleuve if x.titre.starts_with("Le fleuve en crue") => Some(Malheur::Eau),
            _ => None,
        }
    }

    pub(super) fn chercher_les_coupables(&mut self, depuis: Eid) {
        for e in depuis..self.evts.len() {
            let Some(m) = self.quel_malheur(e) else { continue };
            self.des_sur("chercher_les_coupables", e);
            if self.alea.pct(match m { Malheur::Faim | Malheur::Peste => 60, Malheur::Eau => 45, Malheur::Feu => 35 }) { self.chercher_un_coupable(e, m); }
        }
    }

    /// Celui qui y est vraiment pour quelque chose, si quelqu'un y est pour quelque chose.
    fn vrai_coupable(&self, e: Eid, m: Malheur) -> Option<Pid> {
        let l = self.evts[e].lieu;
        match m {
            Malheur::Faim => self.lieux[l].fief().filter(|t| t.taille > seigneurie::JUSTE).map(|t| t.maitre)
                .or_else(|| self.par_lieu[l].iter().copied().filter(|&p| self.personnes[p].metier == Metier::Marchand && self.personnes[p].or() > 60 && self.personnes[p].traits.avidite > 55).max_by_key(|&p| (self.personnes[p].or(), p))),
            // Celui qui est arrivé avec, su ou pas.
            Malheur::Peste => self.malades.iter().filter(|k| self.personnes[k.qui].lieu == l).map(|k| k.qui).find(|&p| self.etranger(p)),
            // Celui qui a mené la coupe, là-haut, il y a vingt ans.
            Malheur::Eau => self.evts[e].causes.iter().filter(|&&c| self.evts[c].genre == Genre::Pays).flat_map(|&c| self.evts[c].acteurs.iter().map(|a| a.1)).next(),
            // Une torche a déjà ses soupçons à elle, dans `feu.rs`. Ici, il n'y avait qu'une braise.
            Malheur::Feu => None,
        }.filter(|&p| self.vivant(p) && self.adulte(p))
    }

    fn chercher_un_coupable(&mut self, e: Eid, m: Malheur) {
        let l = self.evts[e].lieu;
        // Celui qui parle : un prêtre, ou le plus sûr de lui.
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.adulte(p) && !self.joue(p) && self.personnes[p].maison.is_none()).collect();
        let Some(k) = v.iter().copied().max_by_key(|&p| { let q = &self.personnes[p]; (q.traits.courage + q.traits.piete - q.traits.compassion + if q.metier == Metier::Pretre { 25 } else { 0 }, p) }) else { return };
        let vrai = self.vrai_coupable(e, m);
        let seigneur = self.decideur(self.lieux[l].proprietaire).filter(|_| m == Malheur::Faim);
        let mut candidats: Vec<Pid> = self.par_lieu[l].iter().copied().chain(vrai).chain(seigneur).collect();
        candidats.sort_unstable();
        candidats.dedup();
        let magie = 14 - 10 * self.coutume(l, Usance::Magie);
        let mut choisi: Option<(i32, Pid)> = None;
        for x in candidats {
            if x == k || !self.adulte(x) || self.proche(k, x) >= 2 || self.captif(x).is_some() { continue; }
            let q = &self.personnes[x];
            let s = -self.opinion(k, x) * 2 / 3 + self.alea.i32(0, 30) + if self.etranger(x) { 20 } else { 0 } + if q.don == Don::Connu { magie } else { 0 } + if Some(x) == vrai { 30 } else { 0 }
                + if m == Malheur::Faim && (q.metier == Metier::Marchand || Some(x) == seigneur) { 12 } else { 0 };
            if choisi.is_none_or(|(b, _)| s > b) { choisi = Some((s, x)); }
        }
        let Some((s, x)) = choisi else { return };
        if s >= 44 { self.montrer_du_doigt(k, x, e, m, Some(x) == vrai); }
    }

    /// k le dit devant tout le monde. Ceux qui l'aiment mieux que l'autre le croient.
    fn montrer_du_doigt(&mut self, k: Pid, x: Pid, malheur: Eid, m: Malheur, juste: bool) {
        let l = self.evts[malheur].lieu;
        let cle = match m { Malheur::Faim => "coupable_faim", Malheur::Feu => "coupable_feu", Malheur::Peste => "coupable_peste", Malheur::Eau if juste => "coupable_bois", Malheur::Eau => "coupable_eau" };
        let motif = match m { Malheur::Faim => "le grain qu'on a caché", Malheur::Feu => "le feu, qui n'a pas pris tout seul", Malheur::Peste => "la peste, qui est bien venue de quelque part", Malheur::Eau => "l'eau dans les rues" };
        let t = self.dire(cle, Scene { a: Some(k), b: Some(x), l: Some(l), ..Default::default() });
        let fin = self.dire(if juste { "coupable_juste" } else { "coupable_faux" }, Scene { a: Some(k), b: Some(x), ..Default::default() });
        let e = self.evt(Genre::Rumeur, l, 20 + self.rang(x) * 4, format!("{} montre {} du doigt", tp(k), tp(x)), format!("{t} {fin}"), &[(Role::Acteur, k), (Role::Victime, x)], &[malheur]);
        self.retenir(x, k, -44, e, "un doigt pointé devant tout le monde".into());
        let foule: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != k && q != x && self.adulte(q) && !self.joue(q) && self.proche(q, x) < 2 && self.opinion(q, k) > self.opinion(q, x)).collect();
        self.retenir(k, x, -34, e, motif.into());
        for &q in foule.iter().take(8) { self.retenir(q, x, -22, e, motif.into()); }
        if self.fief_de(x) == Some(l) || self.personnes[x].maison.is_some() { self.lieux[l].colere = (self.lieux[l].colere + 10).min(150); }
        // Qui a trouvé la cause a vite trouvé le remède.
        if self.alea.pct(self.au_temps(Air::Foi, 50, 12)) { self.naitre_un_preche(l, e, k); }
        if self.joue(x) || self.suite.contains(&x) || !self.disponible(x) || self.personnes[x].maison.is_some() || self.fief_de(x).is_some() || self.personnes[x].lieu != l || foule.len() < 5 { return; }
        let v = self.lieux[l].voisins.clone();
        let defend = self.par_lieu[l].iter().copied().find(|&q| q != x && self.disponible(q) && !self.joue(q) && self.opinion(q, x) > 40 && self.personnes[q].traits.courage > 62);
        if let Some(q) = defend {
            let s = self.dire("coupable_defendu", Scene { a: Some(q), b: Some(x), l: Some(l), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {s}"));
            self.evts[e].acteurs.push((Role::Acteur, q));
            self.personnes[q].evts.push(e);
            self.retenir(x, q, 45, e, "quelqu'un qui s'est mis entre la foule et moi".into());
        } else if !v.is_empty() && self.alea.pct(if self.etranger(x) { 45 } else { 18 }) {
            let vers = *self.alea.elire(&v);
            let s = self.dire("coupable_chasse", Scene { a: Some(x), l: Some(vers), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {s}"));
            self.demenager(x, vers);
            self.personnes[x].venu = Some((l, e));
        }
    }
}
