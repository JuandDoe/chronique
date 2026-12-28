//! Prendre ce qui n'est pas à soi : détrousser, forcer une porte la nuit, tenir un camp dans les bois. Et ce qu'il en coûte.

use super::*;
use crate::sim::AFFICHE;

/// Une tente et un feu, à l'écart d'une route.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Camp { pub entre: (Lid, Lid) }

/// Ce qu'on veut à celui vers qui l'on marche.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Approche { Parler, Engager, Detrousser }

impl Bulle {
    pub(super) fn commettre(&mut self, e: Eid, n: i64) {
        let moi = self.moi;
        self.w.mettre_a_prix(moi, e, n);
        if let Some(t) = self.w.masque_de(moi).map(|m| format!("On cherche {}. Ce nom vaut {}.", m.nom, pieces(m.somme))) { self.noter(t); }
        else { self.noter(match self.w.prix_de_sa_tete(moi) { n if n < AFFICHE => "On commence à parler de toi.".into(), n => format!("Ta tête vaut {}.", pieces(n)) }); }
        // Les plus droits des tiens n'ont pas signé pour cela.
        for q in self.bande.clone() { if self.w.personnes[q].traits.honneur > 60 { self.w.retenir(q, moi, -9, e, "un sale métier".into()); } }
    }
    fn veille(&self, p: Pid) -> bool { self.w.personnes[p].metier == Metier::Chevalier || self.w.est_garde(p) }

    // ---------- La bourse ou la vie ----------

    /// Le joueur est devant q, la main tendue. q paie, ou se bat.
    pub(super) fn detrousser(&mut self, q: Pid) -> String {
        let (moi, l) = (self.moi, self.lieu);
        if !self.w.adulte(q) { return "« Je le dirai à ma mère ! »".into(); }
        if self.guide(q) { return "« C'est une blague ? »".into(); }
        let (Some(i), Some(j)) = (self.indice(moi), self.indice(q)) else { return String::new() };
        let marchand = self.w.personnes[q].metier == Metier::Marchand && self.route.is_some();
        let t = self.w.personnes[q].traits;
        let mien = self.w.personnes[moi].traits.armes;
        let peur = 30 + mien / 2 + self.corps[i].arme.vaut() / 2 + 22 * self.bande.len() as i32 + (self.w.prix_de_sa_tete(moi) / 4) as i32;
        let cran = t.courage / 2 + t.armes / 2 + if self.veille(q) || self.w.personnes[q].maison.is_some() { 40 } else { 0 } + self.alea.i32(0, 30);
        let resiste = cran > peur;
        if !resiste && self.w.personnes[q].or() == 0 && !marchand { self.fuir(j); return "« Je n'ai rien ! Regarde ! Rien ! »".into(); }
        let e = self.w.detrousser(moi, q, l, resiste);
        let vu = self.route.is_none() && self.proches(j, 18 * CASE).into_iter().any(|k| self.veille(self.corps[k].qui) && self.debout(k) && !self.guide(self.corps[k].qui) && self.corps[k].qui != q);
        if resiste {
            self.querelles.push(Querelle::new(self.les_miens(), vec![q], e));
            self.engager(j, moi, false);
            self.commettre(e, 5);
            return if t.armes > mien { "« Essaie un peu. »" } else { "« Plutôt crever ! »" }.into();
        }
        let n = self.w.personnes[q].or();
        let n = self.w.payer(Bourse::Personne(q), Bourse::Personne(moi), n);
        let mut prise = if n > 0 { pieces(n) } else { String::new() };
        if marchand {
            let d = Denree::de(self.w.lieux[self.w.personnes[q].lieu].terrain);
            let k = (self.portage() - self.commerce.charge()).min(2);
            if k > 0 { *self.commerce.cargaison.entry(d).or_insert(0) += k; prise = format!("{prise}{}{k} de {}", if n > 0 { ", et des ballots : " } else { "des ballots : " }, d.nom()); }
        }
        let nom = self.w.nom(q);
        self.noter(if prise.is_empty() { format!("{nom} n'avait rien que tu puisses porter.") } else { format!("Tu détrousses {nom} : {prise}.") });
        self.fuir(j);
        self.commettre(e, 6 + 4 * self.w.personnes[q].maison.is_some() as i64);
        if vu { self.donner_l_alarme(e); }
        "« Prends ! Prends tout, et laisse-moi. »".into()
    }

    /// Vider les poches de quelqu'un qu'on a soi-même mis à terre, c'est voler.
    pub(super) fn depouiller(&mut self, q: Pid, n: i64) {
        let Some(k) = self.querelle(self.moi, q).filter(|_| n > 0) else { return };
        let x = &self.querelles[k];
        if x.a.contains(&self.moi) && self.bataille.is_none() { let e = x.evt; self.commettre(e, 4); }
    }

    // ---------- Forcer une porte ----------

    pub(super) fn porte_close(&mut self, b: usize, mots: String) {
        let nuit = !(5..22).contains(&self.heure().0);
        if !nuit { return self.noter(mots); }
        self.proposer("Une porte close".into(), "Pas une lumière. Un chien, loin.".into(), [Some(("forcer la porte, sans bruit".into(), 0, Offre::Forcer(b))), self.torche(b)].into_iter().flatten().collect());
    }

    pub(super) fn chez(&self, b: usize) -> &'static str { match self.plan.batiments[b].usage { Usage::Manoir => "au manoir", Usage::Taverne => "à la taverne", Usage::Forge => "à la forge", Usage::Atelier => "à l'atelier", _ => "dans une maison" } }

    fn forcer(&mut self, b: usize) {
        let (moi, l) = (self.moi, self.lieu);
        let Some(t) = self.plan.batiments.get(b).cloned() else { return };
        let nuit = (l, b, (self.tic - 6 * HEURE) / JOUR);
        if self.forces.contains(&nuit) { return self.noter("Pas deux fois la même nuit.".into()); }
        self.forces.retain(|x| x.2 == nuit.2);
        self.forces.push(nuit);
        let dedans: Vec<Pid> = self.corps.iter().filter(|c| self.est_dans(c, b) && self.w.adulte(c.qui) && !self.guide(c.qui)).map(|c| c.qui).collect();
        let chance = 58 + self.w.personnes[moi].traits.ruse / 4 + self.w.savoir(moi, Savoir::Discretion) / 2 - 3 * dedans.len().min(5) as i32 - 6 * self.bande.len() as i32 - if t.usage != Usage::Manoir { 0 } else if self.aux_couleurs_d_ici() { -15 } else { 20 };
        self.pratiquer(moi, Savoir::Discretion, 160);
        if !self.alea.pct(chance.clamp(10, 95)) {
            let e = self.w.voler(moi, l, self.chez(b), &dedans, true);
            self.noter("Une planche craque. Une chandelle s'allume. « Au voleur ! »".into());
            self.commettre(e, 8);
            return self.donner_l_alarme(e);
        }
        self.entree = Some((self.scene, b));
        self.noter("La porte cède. Dedans, ça sent la cendre froide et le sommeil.".into());
        self.aller_au_coffre(b);
    }

    fn vider_le_coffre(&mut self, b: usize) {
        let (moi, l) = (self.moi, self.lieu);
        let usage = self.plan.batiments[b].usage;
        let jour = (l, b + 1000, (self.tic - 6 * HEURE) / JOUR);
        if self.forces.contains(&jour) { return self.noter("Il n'y a plus rien.".into()); }
        self.forces.push(jour);
        if self.vider_a_plusieurs(b) { return; }
        let (dedans, vu): (Vec<Pid>, bool) = {
            let v: Vec<&Corps> = self.corps.iter().filter(|c| self.est_dans(c, b) && self.w.adulte(c.qui) && !self.guide(c.qui) && c.sante.sonne == 0).collect();
            (v.iter().map(|c| c.qui).collect(), v.iter().any(|c| c.fait != Fait::Dort))
        };
        let mut butin: Vec<String> = vec![];
        let bourse = match usage { Usage::Manoir => Some((Bourse::Maison(self.w.lieux[l].proprietaire), self.alea.entre(12, 30))), Usage::Taverne => Some((Bourse::Lieu(l), self.alea.entre(4, 10))), _ => None };
        if let Some((x, n)) = bourse { let n = self.w.payer(x, Bourse::Personne(moi), n); if n > 0 { butin.push(pieces(n)); } }
        match usage {
            Usage::Logis => {
                let mut n = 0;
                for q in self.corps.iter().filter(|c| self.logis(c.qui) == b && self.habite_ici(c.qui) && !self.guide(c.qui)).map(|c| c.qui).collect::<Vec<_>>() { let k = self.w.personnes[q].or(); n += self.w.payer(Bourse::Personne(q), Bourse::Personne(moi), k); }
                if n > 0 { butin.push(pieces(n)); }
            }
            Usage::Forge | Usage::Atelier => {
                let o = if usage == Usage::Atelier { Objet::Armure(*self.alea.choix(&Morceau::TOUS), Armure::Cuir) } else { Objet::Arme(match self.alea.i32(0, 9) { 0 | 1 => Arme::Epee, 2..=5 => Arme::Marteau, _ => Arme::Couteau }) };
                if self.ranger(o) { butin.push(o.nom().into()); }
            }
            _ => {}
        }
        if butin.is_empty() { self.noter("Des sabots, une marmite, une odeur de soupe. Rien à prendre.".into()); } else { self.noter(format!("Tu prends : {}.", butin.join(", "))); }
        if butin.is_empty() && !vu { return; }
        let e = self.w.voler(moi, l, self.chez(b), &dedans, vu);
        if !vu { return; }
        self.noter("« Repose ça ! »".into());
        self.commettre(e, 8);
        self.donner_l_alarme(e);
    }

    // ---------- Le camp ----------

    pub(super) fn au_camp(&self) -> bool { self.camp.is_some_and(|k| self.en_chemin().is_some_and(|(a, b)| k.entre == (a.min(b), a.max(b)))) }
    /// À chaque arrivée sur la route où l'on a planté sa tente.
    pub(super) fn dresser_le_camp(&mut self) { if self.au_camp() { self.plan.camper(); } }
    /// On est plus nombreux quand on a où se cacher.
    pub(super) fn places(&self) -> usize { if self.camp.is_some() { 6 } else { 4 } }

    pub(super) fn choix_du_maquis(&self) -> Option<(String, i64, Offre)> {
        if self.au_camp() { return None; }
        Some((if self.camp.is_some() { "déplacer ton camp ici, à couvert" } else { "planter une tente à couvert : un camp, où l'on ne te cherchera pas" }.into(), 0, Offre::Camper))
    }

    pub(super) fn choix_du_camp(&self) -> Choses {
        let (w, moi) = (&self.w, self.moi);
        if self.hors.is_some() { return [("dormir près du feu".to_string(), 0, Offre::Dormir), ("chasser, et manger ce que donnent les bois".into(), 0, Offre::Chasser)].into_iter().chain(self.choix_de_rapiecer()).collect(); }
        let mut v = vec![("dormir près du feu".to_string(), 0, Offre::Dormir), ("chasser, et manger ce que donnent les bois".into(), 0, Offre::Chasser), ("rester terrés un mois, le temps qu'on t'oublie".into(), 0, Offre::Terrer)];
        if w.personnes[moi].or() > 0 { v.push((format!("enterrer ton or : {}", pieces(w.personnes[moi].or())), 0, Offre::Enterrer)); }
        if w.personnes[moi].cache() > 0 { v.push((format!("déterrer ton or : {}", pieces(w.personnes[moi].cache())), 0, Offre::Deterrer)); }
        v.extend(self.choix_du_barrage());
        v.extend(self.choix_de_rapiecer());
        if let Some((a, b)) = self.route.filter(|_| self.bande.len() < self.places()) {
            let connu = w.prix_de_sa_tete(moi) >= 30;
            let mut n = 0;
            for q in self.brigands(a).into_iter().chain(self.brigands(b)) {
                if n == 3 { break; }
                if self.guide(q) || self.indice(q).is_some() || w.opinion(q, moi) < -10 || w.personnes[q].enfants.iter().any(|&e| w.vivant(e) && w.age(e) < 14) { continue; }
                v.push((format!("faire venir {}, {} : armes {}", w.nom(q), Plume::new(w).metier(q), w.personnes[q].traits.armes), if connu { 0 } else { 6 }, Offre::Rallier(q)));
                n += 1;
            }
        }
        v
    }

    pub(super) fn vivre_en_marge(&mut self, o: Offre, prix: i64) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Forcer(b) => self.forcer(b),
            Offre::Coffre(b) => self.vider_le_coffre(b),
            Offre::Camper => {
                let Some((a, b)) = self.route else { return };
                if self.w.personnes[moi].cache() > 0 { return self.noter("Ton or est encore enterré à l'ancien camp.".into()); }
                self.camp = Some(Camp { entre: (a.min(b), a.max(b)) });
                self.dresser_le_camp();
                self.scene += 1;
                // Personne ne reste sous la toile qu'on vient de tendre.
                for i in 0..self.corps.len() { let c = self.case(i); if !self.plan.sol(c).passe() { if let Some(c) = self.plan.praticable(c) { (self.corps[i].x, self.corps[i].y) = Self::repere(self.corps[i].qui, c); } } self.corps[i].chemin.clear(); }
                self.w.prendre_le_maquis(moi, l, if a == l { b } else { a });
                self.noter("Une toile tendue entre deux arbres, un feu sans fumée. Ce n'est pas une maison, mais personne ne sait qu'elle est là.".into());
            }
            Offre::Enterrer => { let n = self.w.personnes[moi].or(); self.w.payer(Bourse::Personne(moi), Bourse::Cache(moi), n); self.noter("Trois pas au nord du rocher, sous la mousse.".into()); }
            Offre::Deterrer => { let n = self.w.personnes[moi].cache(); self.w.payer(Bourse::Cache(moi), Bourse::Personne(moi), n); self.noter(format!("La terre te rend {}.", pieces(n))); }
            Offre::Chasser => {
                for _ in 0..4 * HEURE { self.tic(); if !self.indice(moi).is_some_and(|i| self.tranquille(i)) { return; } }
                self.rassasier();
                self.noter("Un lièvre, des racines. Vous mangez avec les doigts.".into());
            }
            Offre::Terrer => {
                self.tic += JOUR;
                self.mois();
                if !self.w.vivant(moi) { return; }
                self.rassasier();
                for p in self.les_miens() { if let Some(i) = self.indice(p) { self.corps[i].sante = self.corps[i].sante.refaite(); } }
                if let Some(t) = self.w.tetes.iter_mut().find(|t| t.qui == moi) { t.somme = (t.somme - 2).max(1); }
                self.noter("Un mois sous la toile. La pluie, la suie, et personne.".into());
                if self.alea.pct(35) { self.etre_traque(); }
            }
            Offre::Rallier(q) => {
                self.w.payer(Bourse::Lieu(l), Bourse::Personne(q), prix);
                if !self.w.vivant(q) || self.indice(q).is_some() { return; }
                let Some(i) = self.indice(moi) else { return };
                let c = self.case(i);
                self.w.accompagner(q, moi, l);
                self.placer_sur(q, (c.0 + 2, c.1 + 1));
                let j = self.indice(q).unwrap();
                if self.corps[j].arme == Arme::Poings { self.corps[j].arme = Arme::Gourdin; }
                self.bande.push(q);
                self.repas.insert(q, self.tic);
                self.parole = Some((q, if prix == 0 { "« On m'a parlé de toi. Dis-moi où taper. »" } else { "« Une part pour chacun, et pas de questions. »" }.into(), self.tic));
            }
            Offre::Laver => { self.w.payer(Bourse::Lieu(l), Bourse::Maison(self.w.lieux[l].proprietaire), prix); self.w.solder_sa_tete(moi, l); self.noter("L'intendant raye ton nom. « Qu'on ne te revoie pas ici pour la même raison. »".into()); }
            _ => {}
        }
    }

    // ---------- Être recherché ----------

    /// On entre dans un village où des gardes ont ton visage sur une affiche.
    pub(super) fn etre_reconnu(&mut self) {
        let n = self.w.prix_de_sa_tete(self.moi);
        if n < AFFICHE || self.w.lieux[self.lieu].hameau.is_some() { return; }
        let h = self.heure().0;
        let chance = ((20 + n as i32).min(75) - self.w.savoir(self.moi, Savoir::Discretion) / 3).max(5) / if (7..20).contains(&h) { 1 } else { 4 } * self.visibilite() / 100;
        // Sous un autre habit, il faut un œil bien exercé.
        if !self.alea.pct(if self.w.masque_de(self.moi).is_some() { chance / 6 } else { chance }) { return; }
        if self.w.masque_de(self.moi).is_some() { let e = self.w.tete_de(self.moi).map(|t| t.evt); self.w.oter_le_masque(self.moi, e); }
        let e = self.w.tete_de(self.moi).map_or(0, |t| t.evt);
        self.noter("Un garde te regarde deux fois.".into());
        self.donner_l_alarme(e);
    }
}
