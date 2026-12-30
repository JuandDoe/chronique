//! Les foires : une fois l'an, un village triple. On s'y jette dans la sciure, on y fait courir des chevaux, on y vide des poches, et l'on y croise tous ceux qu'on évitait.
//!
//! Ce que le joueur y fait est dans `bulle/foires.rs`.

use super::*;

/// Le mois où on la crie, et celui où on la tient.
const CRIEE: i32 = 7;
const PRINTEMPS: i32 = 3;
/// Ce que gagne celui qui reste debout, ou qui arrive devant.
pub(crate) const PRIX: i64 = 10;

impl Monde {
    /// La foire est-elle là, ce mois-ci ?
    pub fn foire_ici(&self, l: Lid) -> bool { self.foire.is_some_and(|f| f.lieu == l && f.quand == self.date) && self.siege_devant(l).is_none() }
    /// Ceux qui viennent : les gens d'ici, et ceux d'à côté.
    pub(crate) fn forains(&self, l: Lid) -> Vec<Pid> {
        let mut v: Vec<Pid> = [l].into_iter().chain(self.lieux[l].voisins.iter().copied()).flat_map(|v| self.par_lieu[v].iter().copied()).filter(|&p| self.disponible(p) && self.age(p) < 68 && !self.malade(p)).collect();
        v.sort_unstable();
        v.dedup();
        v
    }

    pub(super) fn vie_des_foires(&mut self) {
        // Elle ferme le mois d'après : ce que le joueur n'y a pas fait, d'autres l'ont fait.
        if let Some(f) = self.foire.filter(|f| self.date > f.quand) { self.foire = None; self.tenir_la_foire(f); }
        // Aux belles années, une foire au printemps en plus de celle d'août. Quand on se bat ou qu'on a froid, il n'y en a pas toujours une.
        let mois = self.date.rem_euclid(12);
        let deux = self.au_temps(Air::Or, 1, 0) == 1;
        if mois != CRIEE && !(deux && mois == PRINTEMPS) || self.foire.is_some() { return; }
        if self.epoque().is_some_and(|x| matches!(x.air, Air::Fer | Air::Froid)) && self.alea.pct(40) { return; }
        let v: Vec<Lid> = (0..self.lieux.len()).filter(|&l| self.lieux[l].hameau.is_none() && self.lieux[l].voisins.len() >= 2 && self.par_lieu[l].len() > 10 && self.siege_devant(l).is_none() && self.crue_ici(l).is_none() && !self.par_lieu[l].iter().any(|&p| self.malade(p))).collect();
        if v.is_empty() { return; }
        let l = *self.alea.elire(&v);
        // Une foire, c'est un village entier qui se compte.
        let d = self.decideur(self.lieux[l].proprietaire);
        let craint = d.filter(|&d| self.lieux[l].colere > 50 && !self.joue(d) && self.adulte(d) && self.personnes[d].traits.ruse > 45);
        // Il se souvient de la dernière fois qu'on a crié sous ses fenêtres.
        let avant = craint.and_then(|_| (0..self.evts.len()).rev().take_while(|&e| self.date - self.evts[e].date < 240).find(|&e| self.evts[e].lieu == l && matches!(self.evts[e].genre, Genre::Revolte | Genre::Famine | Genre::Guerre)));
        if let (Some(d), Some(avant)) = (craint, avant) {
            let t = self.dire("foire_interdite", Scene { b: Some(d), l: Some(l), ..Default::default() });
            self.evt(Genre::Foire, l, 20, format!("Pas de foire {}", al(l)), t, &[(Role::Acteur, d)], &[avant]);
            self.lieux[l].colere += 6;
            return;
        }
        let t = self.dire("foire_criee", Scene { l: Some(l), ..Default::default() });
        let evt = self.evt(Genre::Foire, l, 9, format!("On crie la foire {}", dl(l)), t, &[], &[]);
        self.foire = Some(Foire { lieu: l, quand: self.date + 1, evt, lutte: false, course: false });
    }

    fn tenir_la_foire(&mut self, f: Foire) {
        let l = f.lieu;
        if self.siege_devant(l).is_some() { return; }
        let v = self.forains(l);
        if v.len() < 8 { return; }
        if !f.lutte && self.alea.pct(70) {
            let mut forts: Vec<Pid> = v.iter().copied().filter(|&p| self.age(p) < 50).collect();
            forts.sort_by_key(|&p| (std::cmp::Reverse(self.vigueur(p)), p));
            forts.truncate(8);
            // Deux à deux, jusqu'au dernier debout.
            let mut dernier = None;
            while forts.len() > 1 {
                let mut reste = vec![];
                for k in forts.chunks(2) { if let &[a, b] = k { let g = if self.l_emporte(a, b, 0) { a } else { b }; reste.push(g); dernier = Some(a + b - g); } else { reste.push(k[0]); } }
                forts = reste;
            }
            if let (Some(&g), Some(b)) = (forts.first(), dernier) { self.gagner_a_la_lutte(g, b, l, f.evt); }
        }
        if !f.course && self.alea.pct(75) {
            let mut c: Vec<(i32, Pid)> = v.iter().copied().filter(|&p| self.bete_de(p, Betail::Cheval).is_some() && self.age(p) < 60).collect::<Vec<_>>().into_iter().map(|p| (self.personnes[p].traits.ruse / 2 + self.alea.i32(0, 60), p)).collect();
            c.sort_unstable_by(|a, b| b.cmp(a));
            if let [(_, g), (_, b), ..] = c[..] { self.gagner_la_course(g, b, l, f.evt); }
        }
        if self.alea.pct(55) {
            let mains: Vec<Pid> = v.iter().copied().filter(|&p| self.personnes[p].traits.ruse > 55 && self.personnes[p].traits.honneur < 45 && self.personnes[p].maison.is_none()).collect();
            let bourses: Vec<Pid> = v.iter().copied().filter(|&p| self.personnes[p].or() >= 6).collect();
            if let (Some(p), Some(q)) = (self.tirer(&mains), self.tirer(&bourses)) {
                if p != q && self.proche(p, q) < 2 { let ok = self.alea.pct(30 + self.personnes[p].traits.ruse / 2); self.couper_une_bourse(p, q, l, f.evt, ok); }
            }
        }
        if self.alea.pct(45) {
            let riches: Vec<Pid> = v.iter().copied().filter(|&p| self.personnes[p].or() >= 20).collect();
            if let Some(p) = self.tirer(&riches) {
                let aime = self.par_lieu[self.personnes[p].lieu].iter().copied().filter(|&q| q != p && self.adulte(q) && !self.joue(q)).max_by_key(|&q| (self.opinion(p, q), q)).filter(|&q| self.opinion(p, q) > 15);
                if let Some(q) = aime { self.payer(Bourse::Personne(p), Bourse::Lieu(l), 8); self.rapporter_de_la_foire(p, q, l, f.evt); }
            }
        }
        // Ils habitent à deux jours l'un de l'autre, et c'était très bien ainsi.
        let mut haines: Vec<(Pid, Pid)> = vec![];
        for &a in &v { for s in &self.personnes[a].souvenirs { let b = s.cible; if a != b && v.binary_search(&b).is_ok() && self.personnes[a].lieu != self.personnes[b].lieu && self.proche(a, b) < 2 && self.opinion(a, b) <= -45 { haines.push((a, b)); } } }
        haines.dedup();
        if !haines.is_empty() && self.alea.pct(60) { let (a, b) = *self.alea.choix(&haines); self.renverser_un_etal(a, b, l, f.evt); }
    }

    pub(crate) fn gagner_a_la_lutte(&mut self, g: Pid, b: Pid, l: Lid, foire: Eid) -> Eid {
        self.payer(Bourse::Lieu(l), Bourse::Personne(g), PRIX);
        let t = self.dire("foire_lutte", Scene { a: Some(g), b: Some(b), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Foire, l, 15, format!("{} reste debout {}", tp(g), al(l)), t, &[(Role::Acteur, g), (Role::Acteur, b)], &[foire]);
        self.reputer(g, Renom::Brave, 18, e);
        if self.personnes[b].traits.honneur < 45 { self.retenir(b, g, -14, e, "de la sciure plein la bouche".into()); } else { self.retenir(b, g, 8, e, "une belle prise".into()); }
        e
    }
    pub(crate) fn gagner_la_course(&mut self, g: Pid, b: Pid, l: Lid, foire: Eid) -> Eid {
        self.payer(Bourse::Lieu(l), Bourse::Personne(g), PRIX);
        let nom = self.bete_de(g, Betail::Cheval).map_or("un cheval d'emprunt".to_string(), |a| self.animaux[a].nom.clone());
        let t = self.dire("foire_course", Scene { a: Some(g), b: Some(b), l: Some(l), mots: &[("x", nom)] });
        let e = self.evt(Genre::Foire, l, 15, format!("{} gagne la course {}", tp(g), dl(l)), t, &[(Role::Acteur, g), (Role::Acteur, b)], &[foire]);
        if self.personnes[b].traits.ambition > 55 { self.retenir(b, g, -10, e, "la poussière d'un autre cheval".into()); }
        e
    }
    /// Un petit couteau, une foule, une bourse. Rend ce qu'il y avait dedans.
    pub(crate) fn couper_une_bourse(&mut self, p: Pid, q: Pid, l: Lid, foire: Eid, ok: bool) -> (Eid, i64) {
        let n = if ok { self.payer(Bourse::Personne(q), Bourse::Personne(p), (self.personnes[q].or() * 2 / 3).clamp(1, 25)) } else { 0 };
        let t = self.dire(if ok { "foire_bourse" } else { "foire_poignet" }, Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("n", mercenaires::or(n))] });
        // Une bourse coupée n'a pas de nom ; une main dans un sac, si.
        let e = self.evt(Genre::Foire, l, 14, if ok { format!("La bourse {}", dp(q)) } else { format!("{} la main dans un sac", tp(p)) }, t, &[(Role::Acteur, p), (Role::Victime, q)], &[foire]);
        if !ok { self.retenir(q, p, -30, e, "une main dans mon sac".into()); self.reputer(p, Renom::Parjure, 14, e); }
        (e, n)
    }
    /// Quelque chose qu'on ne trouve pas chez soi.
    pub(crate) fn rapporter_de_la_foire(&mut self, p: Pid, q: Pid, l: Lid, foire: Eid) -> String {
        let x = self.verbe.choix(&["un miroir grand comme la main", "un oiseau vert dans une cage", "trois oranges", "un peigne en corne de licorne", "une boîte qui sent la mer", "un ruban d'un bleu qu'on ne fait pas ici"]).to_string();
        let t = self.dire("foire_cadeau", Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("x", x.clone())] });
        let e = self.evt(Genre::Foire, l, 10, format!("{} rapporte quelque chose de la foire", tp(p)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &[foire]);
        self.retenir(q, p, 24, e, x.clone());
        x
    }
    /// Deux qui s'évitaient, devant le même étal.
    fn renverser_un_etal(&mut self, a: Pid, b: Pid, l: Lid, foire: Eid) {
        let causes: Vec<Eid> = [foire].into_iter().chain(self.pire_contre(a, b).map(|s| s.evt)).collect();
        let g = if self.l_emporte(a, b, 0) { a } else { b };
        let v = a + b - g;
        let t = self.dire("foire_ennemis", Scene { a: Some(g), b: Some(v), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Foire, l, 20, format!("{} et {} se retrouvent à la foire", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Acteur, b)], &causes);
        self.retenir(v, g, -26, e, "un étal renversé, et moi dessous".into());
        if self.alea.pct(25) { let k = self.alea.i32(0, 1) as usize; self.marquer(v, k, e); }
        if self.alea.pct(20) { self.jurer(v, g, e); }
    }
}
