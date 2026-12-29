//! Les sièges : une guerre qui tourne mal finit devant une porte. On dresse des échelles, on pousse un bélier, on creuse, ou l'on attend que ceux d'en face aient mangé leurs chevaux ; et parfois quelqu'un ouvre de l'intérieur.
//!
//! Ce que le joueur en voit, d'un côté ou de l'autre des pieux, est dans `bulle/murs.rs`.

use super::*;

/// Une galerie assez longue pour qu'un mur s'y couche.
pub(crate) const GALERIE: i32 = 3;
/// Ce que vaut une clé, une nuit.
pub(crate) const POTERNE: i64 = 25;
/// Au bout de tant de mois, on a froid des deux côtés.
const LONG: i32 = 9;

impl Voie {
    /// Ce que valent encore les murs, en centièmes, pour ceux qui les tiennent.
    fn mur(self) -> i32 { match self { Voie::Echelles => 165, Voie::Belier => 150, Voie::Sape => 105, Voie::Poterne => 70 } }
    fn cle(self) -> &'static str { match self { Voie::Echelles => "siege_echelles", Voie::Belier => "siege_belier", Voie::Sape => "siege_sape", Voie::Poterne => "siege_poterne" } }
}

impl Monde {
    /// Le siège mené devant le manoir de ce village.
    pub fn siege_devant(&self, l: Lid) -> Option<&Siege> { self.sieges.iter().find(|s| s.lieu == l) }
    pub(crate) fn siege_mut(&mut self, evt: Eid) -> Option<&mut Siege> { self.sieges.iter_mut().find(|s| s.evt == evt) }
    /// Ceux de la maison assiégée qui sont derrière les pieux.
    pub(crate) fn assieges(&self, s: &Siege) -> Vec<Pid> { self.par_lieu[s.lieu].iter().copied().filter(|&p| self.personnes[p].maison == Some(s.contre) && self.captif(p).is_none()).collect() }

    pub(super) fn vie_des_sieges(&mut self) {
        for s in self.sieges.clone() { self.des("sieges", s.lieu as u64); self.tenir_un_siege(s); }
        if !(2..8).contains(&self.date.rem_euclid(12)) { return; }
        for g in 0..self.guerres.len() {
            self.des_sur("vie_des_sieges", self.guerres[g].evt);
            let w = &self.guerres[g];
            if w.finie || w.score == 0 || self.sieges.iter().any(|s| s.guerre == g) { continue; }
            let (par, contre) = if w.score > 0 { (w.attaque[0], w.defense[0]) } else { (w.defense[0], w.attaque[0]) };
            let l = self.maisons[contre].siege;
            if self.lieux[l].proprietaire != contre || self.siege_devant(l).is_some() || self.isole(l) || self.decideur(par).is_none() || self.decideur(contre).is_none() || self.decideur(par).is_some_and(|d| self.joue(d)) || !self.alea.pct(11) { continue; }
            self.mettre_le_siege(g, par, contre, l);
        }
    }

    pub(crate) fn mettre_le_siege(&mut self, g: usize, par: Mid, contre: Mid, l: Lid) {
        let Some(chef) = self.decideur(par) else { return };
        let causes: Vec<Eid> = [self.guerres[g].evt].into_iter().chain(self.guerres[g].batailles.last().copied()).collect();
        let t = self.dire("siege_commence", Scene { a: Some(chef), b: self.decideur(contre), l: Some(l), mots: &[("m", tm(contre))] });
        let evt = self.evt(Genre::Siege, l, 46, format!("Le siège {}", dl(l)), t, &[(Role::Acteur, chef)], &causes);
        for m in [par, contre] { self.lier_maison(evt, m); }
        let vivres = 3 + (self.lieux[l].grenier / 120).clamp(0, 5) as i32;
        self.sieges.push(Siege { guerre: g, lieu: l, par, contre, evt, depuis: self.date, vivres, sape: 0, belier: false, rates: 0, assaut: None, camp: None });
    }

    fn lever_le_camp(&mut self, s: &Siege, cle: &'static str) {
        self.sieges.retain(|x| x.evt != s.evt);
        let t = self.dire(cle, Scene { a: self.decideur(s.par), l: Some(s.lieu), mots: &[("m", tm(s.par))], ..Default::default() });
        let gens: Vec<(Role, Pid)> = self.decideur(s.par).map(|p| (Role::Evoque, p)).into_iter().collect();
        let e = self.evt(Genre::Siege, s.lieu, 26, format!("On lève le siège {}", dl(s.lieu)), t, &gens, &[s.evt]);
        self.lier_maison(e, s.par);
        self.lier_maison(e, s.contre);
    }

    /// Un mois devant des pieux. Personne ne se lave.
    fn tenir_un_siege(&mut self, s: Siege) {
        if self.siege_mut(s.evt).is_none() { return; }
        if self.guerres[s.guerre].finie || self.lieux[s.lieu].proprietaire != s.contre || !self.active(s.par) { return self.lever_le_camp(&s, "siege_paix"); }
        let (Some(da), Some(dd)) = (self.decideur(s.par), self.decideur(s.contre)) else { return self.lever_le_camp(&s, "siege_paix") };
        let l = s.lieu;
        let x = self.siege_mut(s.evt).unwrap();
        x.vivres -= 1;
        let ici = self.joueur.is_some_and(|j| self.vivant(j) && self.personnes[j].lieu == l && !self.a_l_ecart(j));
        if !ici { self.siege_mut(s.evt).unwrap().camp = None; }
        // Un assaut annoncé au joueur, et qu'il n'a pas joué, se règle sans lui.
        if let Some((_, a)) = s.assaut.filter(|x| self.date > x.0) { self.siege_mut(s.evt).unwrap().assaut = None; self.donner_l_assaut(s.evt, a); return; }
        if s.assaut.is_some() { return; }
        let s = self.siege_mut(s.evt).unwrap().clone();
        if s.vivres <= 0 { self.avoir_faim(&s, dd); if self.siege_devant(l).is_none() { return; } }
        if self.date.rem_euclid(12) == 11 && self.alea.pct(45) || self.date - s.depuis > LONG { return self.lever_le_camp(&s, "siege_leve"); }
        // Une dette, une rancune, une fille à marier : il suffit d'une clé.
        let louche = |p: Pid| { let q = &self.personnes[p]; (q.maison == Some(s.contre) || q.metier == Metier::Chevalier) && (self.opinion(p, dd) < -35 || q.traits.avidite > 66 && q.traits.honneur < 38) };
        let traitre = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && p != dd && louche(p)).min_by_key(|&p| (self.opinion(p, dd), p));
        if let Some(p) = traitre.filter(|_| self.alea.pct(9)) { self.ouvrir_la_poterne(s.evt, p); return self.donner_l_assaut(s.evt, Voie::Poterne); }
        if s.belier && self.alea.pct(16) { self.sortir_brider_le_belier(s.evt, None); return; }
        // Celui qui mène en face est impatient, prudent, ou les deux selon les jours.
        let t = self.personnes[da].traits;
        if s.camp == Some(0) { return; }
        if s.sape >= GALERIE { return self.annoncer_l_assaut(s.evt, Voie::Sape); }
        if t.ruse > t.courage && self.alea.pct(60) { self.creuser_sous_les_murs(s.evt); return; }
        if !s.belier && self.alea.pct(30) { self.siege_mut(s.evt).unwrap().belier = true; return; }
        if !self.alea.pct(10 + t.courage / 5) { return; }
        self.annoncer_l_assaut(s.evt, if s.belier { Voie::Belier } else { Voie::Echelles });
    }

    /// Si le joueur est derrière les pieux, on lui laisse le temps de boucler sa ceinture.
    fn annoncer_l_assaut(&mut self, evt: Eid, a: Voie) {
        let date = self.date;
        if let Some(s) = self.siege_mut(evt).filter(|s| s.camp == Some(1)) { s.assaut = Some((date, a)); return; }
        self.donner_l_assaut(evt, a);
    }

    pub(crate) fn creuser_sous_les_murs(&mut self, evt: Eid) -> bool {
        let Some(s) = self.siege_mut(evt) else { return false };
        s.sape += 1;
        let (s, l) = (s.clone(), s.lieu);
        if s.sape != 2 || !self.alea.pct(45) { return true; }
        // En face aussi, on a posé une bassine d'eau par terre, et l'on regarde si elle tremble.
        let v: Vec<Pid> = self.hommes_d_armes(s.par, 6).into_iter().filter(|&p| self.personnes[p].maison.is_none()).collect();
        let Some(p) = self.tirer(&v) else { return true };
        let t = self.dire("siege_sapeur", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Siege, l, 20, format!("La galerie s'effondre {}", al(l)), t, &[(Role::Victime, p)], &[evt]);
        let mort = self.accorder(p, "enseveli sous un mur");
        self.mourir(p, mort, e);
        self.siege_mut(evt).unwrap().sape = 0;
        false
    }

    /// Les chevaux d'abord. Ensuite, on ne demande plus.
    fn avoir_faim(&mut self, s: &Siege, dd: Pid) {
        let l = s.lieu;
        let dedans = self.assieges(s);
        if self.alea.pct(28) {
            let faibles: Vec<Pid> = dedans.iter().copied().filter(|&p| p != dd && !self.joue(p) && self.age(p) > 50).collect();
            if let Some(p) = self.tirer(&faibles) {
                let t = self.dire("siege_faim", Scene { a: Some(p), l: Some(l), ..Default::default() });
                let e = self.evt(Genre::Siege, l, 26, format!("La faim {}", al(l)), t, &[(Role::Victime, p)], &[s.evt]);
                self.lier_maison(e, s.contre);
                let mort = self.accorder(p, "mort de faim derrière les murs");
                self.mourir(p, mort, e);
            }
        }
        if s.camp == Some(1) || self.joue(dd) { return; }
        let t = self.personnes[dd].traits;
        if self.vivant(dd) && self.alea.pct((55 - t.courage / 3 - 9 * s.vivres).clamp(12, 80)) { self.rendre_les_murs(s.evt, dd); }
    }

    /// Un drap blanc à une fenêtre.
    pub(crate) fn rendre_les_murs(&mut self, evt: Eid, d: Pid) {
        let Some(s) = self.sieges.iter().find(|s| s.evt == evt).cloned() else { return };
        let t = self.dire("siege_rendu", Scene { a: Some(d), b: self.decideur(s.par), l: Some(s.lieu), mots: &[("m", tm(s.par))] });
        let e = self.evt(Genre::Siege, s.lieu, 44, format!("{} se rend", tl(s.lieu)), t, &[(Role::Acteur, d)], &[evt]);
        self.prendre_les_murs(&s, e, false);
    }

    /// p a une clé, et une raison.
    pub(crate) fn ouvrir_la_poterne(&mut self, evt: Eid, p: Pid) {
        let Some(s) = self.sieges.iter().find(|s| s.evt == evt).cloned() else { return };
        let n = self.payer(Bourse::Maison(s.par), Bourse::Personne(p), POTERNE);
        let rancune: Vec<Eid> = [evt].into_iter().chain(self.decideur(s.contre).and_then(|d| self.pire_contre(p, d)).map(|x| x.evt).filter(|&e| e != evt)).collect();
        let t = self.dire("siege_traitre", Scene { a: Some(p), l: Some(s.lieu), mots: &[("n", mercenaires::or(n))], ..Default::default() });
        let e = self.evt(Genre::Siege, s.lieu, 40, format!("{} ouvre la poterne", tp(p)), t, &[(Role::Acteur, p)], &rancune);
        self.lier_maison(e, s.contre);
        for q in self.par_maison[s.contre].clone() { self.retenir(q, p, -80, e, "une porte ouverte de l'intérieur".into()); }
        self.reputer(p, Renom::Parjure, 70, e);
    }

    /// De nuit, avec des torches et de la graisse. `par` : le joueur, s'il mène la sortie.
    pub(crate) fn sortir_brider_le_belier(&mut self, evt: Eid, par: Option<(Pid, bool)>) -> Option<Eid> {
        let s = self.sieges.iter().find(|s| s.evt == evt)?.clone();
        let brave = |w: &Monde| w.par_lieu[s.lieu].iter().copied().filter(|&p| w.disponible(p) && w.age(p) < 55 && (w.personnes[p].maison == Some(s.contre) || w.personnes[p].metier == Metier::Chevalier)).max_by_key(|&p| (w.vigueur(p), p));
        let (p, ok) = match par { Some(x) => x, None => { let p = brave(self)?; let v = self.vigueur(p); (p, self.alea.pct((v + 10).min(80))) } };
        let t = self.dire(if ok { "siege_sortie" } else { "siege_sortie_ratee" }, Scene { a: Some(p), l: Some(s.lieu), ..Default::default() });
        let e = self.evt(Genre::Siege, s.lieu, 28, if ok { format!("{} brûle le bélier", tp(p)) } else { format!("Une sortie {}", al(s.lieu)) }, t, &[(Role::Acteur, p)], &[evt]);
        self.lier_maison(e, s.contre);
        if ok { self.siege_mut(evt).unwrap().belier = false; self.reputer(p, Renom::Brave, 30, e); }
        else if !self.joue(p) {
            let v = self.hommes_d_armes(s.par, 4);
            if let Some(k) = self.tirer(&v).filter(|_| self.alea.pct(35)) { self.tomber_a_la_bataille(p, k, k, s.lieu, e); }
        }
        Some(e)
    }

    // ---------- L'assaut ----------

    /// Ceux qui montent, et ceux qui les attendent. `siens` : le joueur et sa bande ; `mien` : leur camp.
    pub(crate) fn former_l_assaut(&mut self, evt: Eid, a: Voie, siens: &[Pid], mien: usize) -> Option<Champ> {
        let s = self.sieges.iter().find(|s| s.evt == evt)?.clone();
        let g = &self.guerres[s.guerre];
        let (alliers, tenants) = if g.attaque.contains(&s.par) { (g.attaque.clone(), g.defense.clone()) } else { (g.defense.clone(), g.attaque.clone()) };
        let mut sauf: Vec<Pid> = siens.to_vec();
        let mut dedans: Vec<Pid> = self.par_lieu[s.lieu].iter().copied().filter(|&p| self.disponible(p) && !siens.contains(&p) && self.age(p) < 60 && (self.personnes[p].maison == Some(s.contre) || self.personnes[p].metier == Metier::Chevalier || self.est_garde(p))).collect();
        dedans.sort_by_key(|&p| (std::cmp::Reverse(self.vigueur(p)), p));
        // La faim a déjà fait une partie du travail.
        dedans.truncate(if s.vivres <= 0 { 5 } else { 8 });
        sauf.extend(&dedans);
        let manque = 5usize.saturating_sub(dedans.len());
        let levee = self.lever(&tenants, manque, &sauf);
        dedans.extend(levee);
        sauf.extend(&dedans);
        let dehors = self.lever(&alliers, 9, &sauf);
        if dehors.len() < 3 || dedans.is_empty() { return None; }
        let chef = self.decideur(s.par).filter(|d| dehors.contains(d)).unwrap_or(dehors[0]);
        let t = self.dire(a.cle(), Scene { a: Some(chef), b: dedans.first().copied(), l: Some(s.lieu), mots: &[("m", tm(s.contre))] });
        let mut acteurs = vec![(Role::Acteur, chef)];
        acteurs.extend(siens.iter().chain(dedans.iter().take(2)).filter(|&&p| p != chef).map(|&p| (Role::Acteur, p)));
        let poterne = self.evts.iter().rposition(|e| e.lieu == s.lieu && e.date == self.date && e.titre.ends_with("ouvre la poterne"));
        let causes: Vec<Eid> = [evt].into_iter().chain(poterne.filter(|_| a == Voie::Poterne)).collect();
        let e = self.evt(Genre::Siege, s.lieu, 48, format!("L'assaut {}", dl(s.lieu)), t, &acteurs, &causes);
        for m in [s.par, s.contre] { self.lier_maison(e, m); }
        if a == Voie::Sape { self.siege_mut(evt).unwrap().sape = 0; }
        Some(Champ { motif: Motif::Siege(evt), evt: e, lieu: s.lieu, maisons: [s.par, s.contre], camps: [dehors, dedans], mien })
    }

    /// Un assaut dont le joueur n'est pas.
    fn donner_l_assaut(&mut self, evt: Eid, a: Voie) {
        let Some(c) = self.former_l_assaut(evt, a, &[], 0) else { return };
        let force = |w: &Monde, v: &[Pid]| v.iter().map(|&p| 20 + w.vigueur(p)).sum::<i32>();
        let (x, y) = (force(self, &c.camps[0]) * self.alea.i32(75, 125), force(self, &c.camps[1]) * a.mur() / 100 * self.alea.i32(75, 125));
        let v = (y >= x) as usize;
        for (n, pct) in [(0, if v == 0 { 6 } else { 14 }), (1, if v == 0 { 14 } else { 5 })] {
            for p in c.camps[n].clone() {
                if !self.vivant(p) || !self.alea.pct(pct) { continue; }
                let en_face: Vec<Pid> = c.camps[1 - n].iter().copied().filter(|&q| self.vivant(q)).collect();
                if let Some(k) = self.tirer(&en_face) { self.mourir_au_combat(p, k, &c); }
            }
        }
        self.finir_l_assaut(&c, v);
    }

    pub(super) fn finir_l_escalade(&mut self, c: &Champ, evt: Eid, vainqueur: usize) {
        let Some(s) = self.sieges.iter().find(|s| s.evt == evt).cloned() else { return };
        if vainqueur == 0 {
            let t = self.dire("siege_pris", Scene { a: c.camps[0].iter().copied().find(|&p| self.vivant(p)).or(self.joueur), l: Some(s.lieu), mots: &[("m", tm(s.contre))], ..Default::default() });
            self.evts[c.evt].texte.push_str(&format!(" {t}"));
            return self.prendre_les_murs(&s, c.evt, true);
        }
        let t = self.dire("siege_tenu", Scene { a: c.camps[1].iter().copied().find(|&p| self.vivant(p)).or(self.joueur), l: Some(s.lieu), mots: &[("m", tm(s.par))], ..Default::default() });
        self.evts[c.evt].texte.push_str(&format!(" {t}"));
        for &p in c.camps[1].iter().take(2) { self.reputer(p, Renom::Brave, 25, c.evt); }
        let x = self.siege_mut(evt).unwrap();
        (x.belier, x.rates) = (false, x.rates + 1);
        if x.rates >= 2 { let s = x.clone(); self.guerres[s.guerre].score -= if self.guerres[s.guerre].attaque.contains(&s.par) { 1 } else { -1 }; self.lever_le_camp(&s, "siege_brise"); }
    }

    /// Les murs ont changé de main. On cherche le coffre, puis les vivants.
    fn prendre_les_murs(&mut self, s: &Siege, e: Eid, force: bool) {
        self.sieges.retain(|x| x.evt != s.evt);
        self.lier_maison(e, s.par);
        self.lier_maison(e, s.contre);
        let w = &mut self.guerres[s.guerre];
        w.score = if w.attaque.contains(&s.par) { w.score.max(0) + 2 } else { w.score.min(0) - 2 };
        w.batailles.push(e);
        let or = self.maisons[s.contre].or();
        let n = self.payer(Bourse::Maison(s.contre), Bourse::Maison(s.par), or * if force { 60 } else { 35 } / 100);
        if n > 0 { let t = self.dire("siege_coffre", Scene { l: Some(s.lieu), mots: &[("n", mercenaires::or(n))], ..Default::default() }); self.evts[e].texte.push_str(&format!(" {t}")); }
        let l = &mut self.lieux[s.lieu];
        (l.malheur, l.colere, l.grenier) = (Some(e), l.colere + if force { 14 } else { 4 }, l.grenier / 2);
        let Some(d) = self.decideur(s.contre) else { return };
        if let Some(x) = self.decideur(s.par) { for q in self.membres(s.contre) { self.retenir(q, x, if force { -45 } else { -22 }, e, format!("les murs {}", dl(s.lieu))); } }
        // Un prisonnier vaut mieux qu'un serment.
        let v: Vec<Pid> = self.assieges(s).into_iter().filter(|&p| p != d && self.disponible(p) && self.age(p) < 60).collect();
        if let Some(p) = self.tirer(&v).filter(|_| self.alea.pct(if force { 55 } else { 25 })) { self.arreter(p, s.par, Some(e)); }
    }
}
