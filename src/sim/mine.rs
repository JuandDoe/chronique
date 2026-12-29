//! La mine et le bagne : ceux qui creusent l'or pour payer leur crime, la galerie qui tombe, la pépite dans la botte, et la nuit où ils remontent tous ensemble. Le joueur y descend dans `bulle/mine.rs`.

use super::*;

/// En dessous, la peine se purge au cachot.
pub(crate) const FORCAT: i32 = 10;

impl Monde {
    /// La mine où la maison m envoie ses condamnés : la sienne, sinon celle du Haut-Siège.
    pub(crate) fn mine_pour(&self, m: Mid) -> Option<Lid> { [m, self.trone].into_iter().find_map(|m| self.terres(m).into_iter().find(|&l| self.lieux[l].mine)) }
    /// Ceux qu'on tient au fond de la mine de l.
    pub fn forcats(&self, l: Lid) -> Vec<Pid> { self.captifs.iter().filter(|k| k.mine && k.lieu == l && self.vivant(k.qui) && self.personnes[k.qui].lieu == l).map(|k| k.qui).collect() }
    pub fn galerie(&self, l: Lid) -> Option<&Galerie> { self.galeries.iter().find(|g| g.lieu == l) }
    pub(crate) fn galerie_mut(&mut self, l: Lid) -> Option<&mut Galerie> { self.galeries.iter_mut().find(|g| g.lieu == l) }

    pub(crate) fn envoyer_a_la_mine(&mut self, p: Pid, m: Mid, l: Lid, cause: Option<Eid>) -> Eid {
        let t = self.dire("bagne", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = cause.into_iter().collect();
        let e = self.evt(Genre::Mine, l, 20, format!("{} à la mine {}", tp(p), dl(l)), t, &[(Role::Evoque, p)], &causes);
        self.lier_maison(e, m);
        e
    }

    pub(super) fn vie_des_mines(&mut self) {
        for l in self.galeries.iter().map(|g| g.lieu).collect::<Vec<_>>() {
            self.des("vie_des_mines", l as u64);
            let gens = self.forcats(l);
            let n = gens.len() as i32;
            let mois = self.date;
            let g = self.galerie_mut(l).unwrap();
            g.peril = (g.peril + (l as i32 + mois) % 2 + n / 2).min(100);
            g.hargne = if n == 0 { 0 } else { (g.hargne + n).min(100) };
            let (peril, hargne) = (g.peril, g.hargne);
            if peril > 25 && self.alea.sur10k(peril * 2) { self.ebouler(l); }
            let gens = self.forcats(l);
            for &p in &gens {
                if !self.alea.pct(4) { continue; }
                // L'or appartient au seigneur, jusqu'à la semelle.
                self.payer(Bourse::Lieu(l), Bourse::Personne(p), 4);
                if self.alea.pct(30) { self.cacher_une_pepite(p, l); }
            }
            if gens.len() >= 2 && self.alea.pct(4) { self.fraterniser(gens[0], gens[1]); }
            if !gens.is_empty() && self.alea.sur10k(gens.len() as i32 * 150 + hargne * 14) {
                let meneur = gens.iter().copied().filter(|&p| self.personnes[p].traits.courage > 45).max_by_key(|&p| (self.personnes[p].traits.courage + self.personnes[p].traits.ruse, p));
                if let Some(p) = meneur {
                    let mut eux = vec![p];
                    eux.extend(gens.iter().copied().filter(|&q| q != p));
                    // Ceux qui creusent pour vivre n'aiment pas plus le seigneur que ceux qui creusent pour un crime.
                    let colere = self.lieux[l].colere;
                    let libres: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| self.creuse(q) && self.personnes[q].traits.courage + colere * 2 + self.opinion(q, p) > 66).take(4).collect();
                    eux.extend(libres);
                    if eux.len() >= 2 { self.remonter_en_armes(p, &eux, l); }
                }
            }
        }
    }

    /// Un homme ou une femme du village qui creuse pour vivre.
    fn creuse(&self, p: Pid) -> bool { self.disponible(p) && self.personnes[p].metier == Metier::Paysan && self.age(p) < 60 && Some(p) != self.joueur }

    pub(crate) fn cacher_une_pepite(&mut self, p: Pid, l: Lid) {
        let t = self.dire("pepite", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = self.captif(p).map(|k| k.evt).into_iter().collect();
        self.evt(Genre::Mine, l, 8, format!("{} garde une pépite", tp(p)), t, &[(Role::Acteur, p)], &causes);
    }

    /// Le plafond tombe : sur les forçats d'abord, puis sur ceux du village qui creusent pour vivre.
    fn ebouler(&mut self, l: Lid) {
        let mut v: Vec<Pid> = self.forcats(l);
        let libres: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.creuse(p)).take(6).collect();
        v.extend(libres);
        let n = self.alea.entre(1, 3) as usize;
        let mut pris = vec![];
        while pris.len() < n && !v.is_empty() { let k = self.alea.entre(0, v.len() as i64 - 1).min(self.alea.entre(0, v.len() as i64 - 1)) as usize; pris.push(v.remove(k)); }
        if pris.is_empty() { return; }
        let e = self.eboulement(l, &pris);
        for p in pris {
            if !self.vivant(p) { continue; }
            let brave = v.iter().copied().filter(|&q| self.vivant(q) && (self.personnes[q].traits.courage > 50 || self.opinion(q, p) > 15)).max_by_key(|&q| (self.personnes[q].traits.courage + self.opinion(q, p), q));
            match brave.filter(|_| self.alea.pct(55)) { Some(q) => self.degager(q, p, l, e), None => if self.alea.pct(50) { self.ensevelir(p, l, e); } }
        }
    }
    pub(crate) fn eboulement(&mut self, l: Lid, pris: &[Pid]) -> Eid {
        let t = self.dire("eboulement", Scene { l: Some(l), ..Default::default() });
        let acteurs: Vec<(Role, Pid)> = pris.iter().map(|&p| (Role::Victime, p)).collect();
        let e = self.evt(Genre::Mine, l, 24, format!("La mine s'effondre {}", al(l)), t, &acteurs, &[]);
        if let Some(g) = self.galerie_mut(l) { g.peril /= 5; g.hargne = (g.hargne + 25).min(100); }
        self.lieux[l].colere = (self.lieux[l].colere + 5).min(150);
        e
    }
    pub(crate) fn degager(&mut self, q: Pid, p: Pid, l: Lid, cause: Eid) {
        let t = self.dire("degage", Scene { a: Some(q), b: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Mine, l, 14, format!("{} sort {} de la pierre", tp(q), tp(p)), t, &[(Role::Acteur, q), (Role::Victime, p)], &[cause]);
        self.retenir(p, q, 55, e, "des mains nues dans l'éboulis".into());
    }
    pub(crate) fn ensevelir(&mut self, p: Pid, l: Lid, cause: Eid) {
        let t = self.dire("enseveli", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Mine, l, 16, format!("{} reste sous la pierre", tp(p)), t, &[(Role::Victime, p)], &[cause]);
        let mort = self.accorder(p, "enseveli dans la mine");
        self.mourir(p, mort, e);
    }

    /// Ils remontent tous ensemble, les pioches à la main.
    fn remonter_en_armes(&mut self, p: Pid, gens: &[Pid], l: Lid) {
        let gardes: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| self.disponible(q) && (self.personnes[q].metier == Metier::Chevalier || self.est_garde(q))).collect();
        let eux: i32 = 55 + gardes.iter().map(|&q| self.vigueur(q) / 2).sum::<i32>();
        let nous: i32 = gens.iter().map(|&q| self.vigueur(q) / 2).sum();
        let e = self.lever_le_bagne(p, gens, l);
        if nous + self.alea.i32(0, 60) >= eux + self.alea.i32(0, 40) {
            if let Some(&q) = gardes.first().filter(|_| self.alea.pct(35)) { self.tuer_en_rixe(p, q, e, true, &[]); }
            self.s_echapper_du_bagne(gens, e);
        } else {
            let t = self.dire("bagne_mate", Scene { a: Some(p), l: Some(l), ..Default::default() });
            let f = self.evt(Genre::Mine, l, 18, format!("Le bagne {} est maté", dl(l)), t, &[(Role::Acteur, p)], &[e]);
            for k in self.captifs.iter_mut().filter(|k| gens.contains(&k.qui)) { k.mois += 5; }
            if self.alea.pct(45) { let mort = self.accorder(p, "pendu à l'entrée de la mine"); self.mourir(p, mort, f); }
        }
        if let Some(g) = self.galerie_mut(l) { g.hargne = 0; }
    }
    pub(crate) fn lever_le_bagne(&mut self, p: Pid, gens: &[Pid], l: Lid) -> Eid {
        let t = self.dire("bagne_leve", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let mut acteurs = vec![(Role::Acteur, p)];
        acteurs.extend(gens.iter().filter(|&&q| q != p).map(|&q| (Role::Acteur, q)));
        let causes: Vec<Eid> = gens.iter().filter_map(|&q| self.captif(q)).map(|k| k.evt).collect();
        self.evt(Genre::Mine, l, 30, format!("Les forçats {} se lèvent", dl(l)), t, &acteurs, &causes)
    }
    /// Libres, avec une tête à prix de plus. Quelques-uns prennent les bois, les autres rentrent la nuit.
    pub(crate) fn s_echapper_du_bagne(&mut self, gens: &[Pid], cause: Eid) {
        for &q in gens {
            if !self.vivant(q) || self.captif(q).is_none() { continue; }
            self.relacher(q);
            self.mettre_a_prix(q, cause, 10);
        }
        if gens.len() > 1 { self.reputer(gens[0], Renom::Brave, 45, cause); }
        for &q in &gens[1..] { self.retenir(q, gens[0], 35, cause, "l'air du dehors".into()); }
    }
}

impl Monde {
    /// La lime n'est pas arrivée jusqu'à q.
    pub(crate) fn agiter_les_gardes(&mut self, p: Pid, q: Pid, l: Lid, cause: Eid) -> Eid {
        let t = self.dire("lime_vue", Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Mine, l, 14, format!("{} voulait délivrer {}", tp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Evoque, q)], &[cause]);
        self.retenir(q, p, 25, e, "un pain rompu en deux".into());
        e
    }
}
