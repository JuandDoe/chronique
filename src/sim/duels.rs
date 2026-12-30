//! Se battre selon les règles : le gant jeté devant témoins, et la lice du Haut-Siège. Les coups du joueur sont dans `bulle/duels.rs`.

use super::*;

/// Le temps de fourbir ses armes et de faire la route, en mois.
const DELAI: i32 = 3;

impl Monde {
    // ---------- Le duel ----------

    pub(crate) fn refuser_le_duel(&mut self, p: Pid, c: Pid, motif: String, causes: Vec<Eid>) {
        let l = self.personnes[c].lieu;
        let t = self.dire("duel_refuse", Scene { a: Some(p), b: Some(c), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Affront, l, 16 + self.rang(p).max(self.rang(c)) * 6, format!("{} refuse le duel", tp(c)), format!("{motif} {t}"), &[(Role::Acteur, p), (Role::Acteur, c)], &causes);
        // La honte dépend de l'endroit où l'on refuse.
        self.reputer(c, Renom::Lache, match self.coutume(l, Usance::Duel) { 1 => 95, 0 => 75, _ => 20 }, e);
        self.retenir(c, p, -26, e, "un défi lancé devant tous".into());
        // La honte de l'autre console à moitié.
        for x in self.personnes[p].souvenirs.iter_mut().filter(|x| x.cible == c && x.poids < 0) { x.poids /= 2; }
    }
    pub(super) fn duel(&mut self, p: Pid, c: Pid, motif: String, causes: Vec<Eid>) {
        let (a, b) = (self.vigueur(p) + self.alea.i32(0, 60), self.vigueur(c) + self.alea.i32(0, 60));
        let mortel = self.alea.pct(60);
        let (g, v) = if a >= b { (p, c) } else { (c, p) };
        let e = self.conclure_le_duel(p, c, g, mortel, motif, causes);
        if !mortel && self.personnes[g].traits.compassion + self.personnes[g].traits.honneur <= 105 && self.vivant(v) && self.alea.pct(50) { self.laisser_une_marque(g, v, e); }
    }

    /// p avait défié c, et g l'emporte.
    /// g tient v à sa merci et ne le tue pas : une fois sur trois il lui prend la main qui tenait l'arme, sinon il le marque au visage. Vrai si c'est la main.
    pub(crate) fn laisser_une_marque(&mut self, g: Pid, v: Pid, e: Eid) -> bool {
        let entiers = self.personnes[v].membres.iter().filter(|&&m| m == Moignon::Entier).count();
        let main = self.personnes[v].membres[1] == Moignon::Entier && entiers > 2 && self.alea.pct(33);
        if main { self.mutiler(g, v, e, MEMBRES_PERDABLES[1]); } else { self.marquer(v, 0, e); }
        main
    }

    pub(crate) fn conclure_le_duel(&mut self, p: Pid, c: Pid, g: Pid, mortel: bool, motif: String, mut causes: Vec<Eid>) -> Eid {
        let l = self.personnes[c].lieu;
        let v = if g == p { c } else { p };
        causes.dedup();
        let poids = 26 + self.rang(p).max(self.rang(c)) * 9;
        let defi = self.dire("duel", Scene { a: Some(p), b: Some(c), l: Some(l), ..Default::default() });
        let fin = self.dire(if mortel { "duel_mort" } else { "duel_vie" }, Scene { a: Some(g), b: Some(v), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Duel, l, if mortel { poids } else { poids - 14 }, if mortel { format!("{} tue {} en duel", tp(g), tp(v)) } else { format!("Duel {} et {}", dp(p), dp(c)) },
            format!("{motif} {defi} {fin}").trim().into(),
            &[(Role::Acteur, p), (Role::Acteur, c)], &causes);
        for x in [p, c] { if x != v || !mortel { self.reputer(x, Renom::Brave, if x == p { 30 } else { 20 }, e); } }
        if mortel {
            for q in self.parente(v) {
                let w = match self.proche(q, v) { 3 => -62, 2 => -42, _ => continue };
                self.retenir(q, g, if self.coutume(l, Usance::Duel) > 0 { w / 2 } else { w }, e, format!("la mort {} en duel", dp(v)));
            }
            let cs = self.accorder(v, "tué en duel");
            self.ensanglanter(g, v, e);
            self.mourir(v, cs, e);
            if !self.joue(g) { self.prendre_sa_lame(g, v, l); }
            self.repondre_d_un_duel(g, v, l, e);
        } else {
            self.retenir(v, g, -30, e, "un duel perdu devant tous".into());
            // Entre habitants, on tire au sort ce que la bulle joue coup par coup.
            if !self.joue(v) && !self.joue(g) && self.alea.pct(35) { let k = self.alea.i32(0, 1) as usize; self.marquer(v, k, e); }
            // L'affaire est vidée, du moins aux yeux des autres.
            for (x, y) in [(p, c), (c, p)] { if self.joue(y) { for s in self.personnes[x].souvenirs.iter_mut().filter(|s| s.cible == y && s.poids < 0 && s.evt != e) { s.poids /= 2; } } }
            if !self.joue(g) && self.personnes[v].traits.honneur < 50 && self.alea.pct(20) { self.jurer(v, g, e); }
            let nobles_coeurs = self.personnes[g].traits.honneur > 50 && self.personnes[v].traits.honneur > 50;
            if self.alea.pct(50) { self.nouer(v, g, nobles_coeurs, if nobles_coeurs { "ami_duel" } else { "rival_duel" }, vec![e]); }
        }
        e
    }
    /// Les mots d'un défi : ce qu'il y a entre eux, s'il y a quelque chose.
    pub(crate) fn raison_d_un_duel(&mut self, p: Pid, c: Pid) -> (String, Vec<Eid>) {
        match self.pire_contre(p, c) { Some(s) => (self.motif_de(p, &s), vec![s.evt]), None => (String::new(), vec![]) }
    }
    /// v tourne le dos au milieu d'un duel.
    pub(crate) fn fuir_un_duel(&mut self, v: Pid, g: Pid, causes: &[Eid]) {
        let l = self.personnes[g].lieu;
        let t = self.dire("duel_fui", Scene { a: Some(v), b: Some(g), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Affront, l, 18 + self.rang(v) * 5, format!("{} fuit devant {}", tp(v), tp(g)), t, &[(Role::Acteur, v), (Role::Acteur, g)], causes);
        self.reputer(v, Renom::Lache, 75, e);
    }

    // ---------- Le tournoi ----------

    pub(crate) fn annoncer_un_tournoi(&mut self, roi: Pid) {
        if self.tournoi.is_some() { return; }
        let l = self.maisons[self.trone].siege;
        let t = self.dire("tournoi_annonce", Scene { a: Some(roi), l: Some(l), ..Default::default() });
        let evt = self.evt(Genre::Cour, l, 10, format!("On prépare un tournoi {}", al(l)), t, &[(Role::Acteur, roi)], &[]);
        self.tournoi = Some(Tournoi { lieu: l, quand: self.date + DELAI, evt });
    }

    /// Ceux qui peuvent entrer en lice, du plus faible au plus fort.
    pub(crate) fn jouteurs(&self) -> Vec<Pid> {
        let mut v: Vec<Pid> = self.nobles().into_iter().chain(self.par_lieu[self.maisons[self.trone].siege].iter().copied().filter(|&p| self.personnes[p].maison.is_none() && self.personnes[p].metier == Metier::Chevalier))
            .filter(|&p| (18..52).contains(&self.age(p)) && self.personnes[p].traits.armes > 40 && !self.joue(p) && !self.suite.contains(&p) && !self.a_l_ecart(p) && !self.malade(p)).collect();
        v.sort_by_key(|&p| (self.vigueur(p), p));
        v
    }

    /// La lice ferme le mois d'après : si le joueur n'y est pas allé, elle a vécu sans lui.
    pub(super) fn vie_du_tournoi(&mut self) {
        let Some(k) = self.tournoi.filter(|k| self.date > k.quand) else { return };
        self.tournoi = None;
        let Some(hote) = self.decideur(self.trone) else { return };
        let mut joutes: Vec<(i32, Pid)> = self.jouteurs().into_iter().map(|p| (self.vigueur(p) + self.alea.i32(0, 50), p)).collect();
        joutes.sort_unstable_by(|a, b| b.cmp(a));
        let [(_, mut g), (_, mut s), ..] = joutes[..] else { return };
        // Celui qui va perdre a parfois pris ses précautions.
        let t = self.personnes[s].traits;
        let triche = t.ruse > 52 && t.honneur < 45 && self.alea.pct(55);
        let pris = triche && self.alea.pct(50);
        if triche && !pris { std::mem::swap(&mut g, &mut s); }
        self.payer(Bourse::Maison(self.trone), Bourse::Personne(g), 12);
        let mut txt = self.dire("tournoi", Scene { a: Some(hote), b: Some(g), l: Some(k.lieu), ..Default::default() });
        if triche { let x = self.dire(if pris { "triche_vue" } else { "triche" }, Scene { a: Some(if pris { s } else { g }), b: Some(if pris { g } else { s }), ..Default::default() }); txt.push_str(&format!(" {x}")); }
        let mortel = !triche && self.alea.pct(12) && s != hote;
        if mortel { txt.push_str(&format!(" En finale, la lance éclate, et {} ne se relève pas.", tp(s))); }
        let e = self.evt(Genre::Cour, k.lieu, if mortel { 44 } else if triche { 32 } else { 24 }, format!("Tournoi {}", al(k.lieu)), txt, &[(Role::Acteur, hote), (Role::Acteur, g), (Role::Evoque, s)], &[k.evt]);
        self.palmares = Some((self.date, g, e));
        if mortel {
            for q in self.parente(s) {
                let w = match self.proche(q, s) { 3 => -52, 2 => -36, _ => continue };
                self.retenir(q, g, w, e, format!("la mort {} au tournoi", dp(s)));
            }
            let c = self.accorder(s, "tué");
            self.mourir(s, format!("{c} dans un tournoi"), e);
        } else if pris {
            self.punir_une_triche(s, g, e);
        } else {
            self.reputer(g, Renom::Brave, 25, e);
            let dur = self.personnes[g].traits.compassion < 38 && self.alea.pct(50);
            self.quitter_la_lice(g, s, dur, e);
        }
        self.parier(k.lieu, e);
    }
    pub(crate) fn punir_une_triche(&mut self, x: Pid, autre: Pid, e: Eid) {
        self.reputer(x, Renom::Parjure, 60, e);
        self.retenir(autre, x, -50, e, "une sangle coupée".into());
    }

    /// Le vaincu est à terre. g tend la main, ou rit avec la foule.
    pub(crate) fn quitter_la_lice(&mut self, g: Pid, s: Pid, humilie: bool, cause: Eid) {
        if !humilie {
            self.retenir(s, g, 22, cause, "un combat loyal".into());
            if self.alea.pct(45) { self.nouer(s, g, false, "rival_tournoi", vec![cause]); }
            return;
        }
        let l = self.evts[cause].lieu;
        let t = self.dire("lice_humiliation", Scene { a: Some(g), b: Some(s), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Affront, l, 16 + self.rang(s) * 6, format!("{} humilie {} dans la lice", tp(g), tp(s)), t, &[(Role::Acteur, g), (Role::Acteur, s)], &[cause]);
        self.retenir(s, g, -40 - self.personnes[s].traits.ambition / 5, e, "la boue de la lice, et les rires".into());
        self.nouer(s, g, false, "rival_tournoi", vec![e]);
    }

    /// Dans les tribunes, on parie. Quelqu'un y laisse toujours trop.
    fn parier(&mut self, l: Lid, e: Eid) {
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].or() >= 8 && self.personnes[p].traits.avidite > 45).collect();
        if v.len() < 2 || !self.alea.pct(60) { return; }
        let (a, b) = (self.tirer(&v).unwrap(), self.tirer(&v).unwrap());
        if a == b { return; }
        let n = self.payer(Bourse::Personne(b), Bourse::Personne(a), (self.personnes[b].or() * 2 / 3).min(40));
        let t = self.dire("pari", Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("n", n.to_string())] });
        let f = self.evt(Genre::Affront, l, 12, format!("Un pari perdu par {}", tp(b)), t, &[(Role::Acteur, b), (Role::Acteur, a)], &[e]);
        if self.personnes[b].traits.honneur < 50 { self.retenir(b, a, -24, f, "un pari perdu".into()); }
    }

    // ---------- Le joueur en lice ----------

    /// p est allé au bout du tournoi, ou s'est fait prendre à tricher.
    pub(crate) fn finir_en_lice(&mut self, p: Pid, dernier: Pid, triche: bool) -> Eid {
        let k = self.tournoi.take();
        let (l, hote) = (self.maisons[self.trone].siege, self.decideur(self.trone).unwrap_or(dernier));
        let mut t = String::new();
        if !triche { t = self.dire("tournoi", Scene { a: Some(hote), b: Some(p), l: Some(l), ..Default::default() }); }
        else { let x = self.dire("triche_vue", Scene { a: Some(p), b: Some(dernier), ..Default::default() }); t.push_str(&x); }
        let causes: Vec<Eid> = k.map(|k| k.evt).into_iter().collect();
        let e = self.evt(Genre::Cour, l, 32, if triche { format!("{} chassé{} de la lice", tp(p), self.e(p)) } else { format!("Tournoi {}", al(l)) }, t, &[(Role::Acteur, hote), (Role::Acteur, p), (Role::Evoque, dernier)], &causes);
        if triche { self.punir_une_triche(p, dernier, e); self.tournoi = k; return e; }
        self.payer(Bourse::Maison(self.trone), Bourse::Personne(p), 25);
        self.reputer(p, Renom::Brave, 50, e);
        self.palmares = Some((self.date, p, e));
        e
    }
}
