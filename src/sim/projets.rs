//! Les projets : ce qu'on poursuit pendant des années. Trois étapes, des échecs, et une fin, bonne ou mauvaise.
//!
//! Chaque étape cite la précédente comme cause. Quand le porteur meurt, un héritier peut reprendre.

use super::*;

/// Au troisième échec, ou après vingt ans, on renonce.
const ECHECS: u8 = 3;
const PATIENCE: i32 = 240;

/// Ce qu'on bâtit, puis comment on en parle une fois debout.
pub(super) const PONT: usize = 0;
pub(super) const HALLE: usize = 3;
pub const OUVRAGES: [(&str, &str); 5] = [("un pont", "le pont"), ("un hospice", "l'hospice"), ("une bibliothèque", "la bibliothèque"), ("une halle", "la halle"), ("un beffroi", "le beffroi")];

/// Le but, à l'infinitif : « venger {p:3} ».
pub(crate) fn intention(but: Dessein) -> String {
    match but {
        Dessein::Terre(l) => format!("reprendre {}", tl(l)),
        Dessein::HautSiege(x) => format!("marier {} au Haut-Siège", tp(x)),
        Dessein::Venger(v) => format!("venger {}", tp(v)),
        Dessein::Batir(l, i) => format!("bâtir {} {}", OUVRAGES[i].0, al(l)),
    }
}

impl Monde {
    pub(crate) fn projet_de(&self, p: Pid) -> Option<&Projet> {
        self.projets.iter().find(|k| k.qui == p)
    }

    /// p prépare-t-il déjà sa vengeance contre c ? Alors il n'improvise pas.
    pub(super) fn poursuit(&self, p: Pid, c: Pid) -> bool {
        self.projet_de(p).is_some_and(|k| k.cible == Some(c))
    }

    /// Gardé pour un mariage au Haut-Siège, d'un côté ou de l'autre : on ne le marie pas ailleurs.
    pub(super) fn reserve(&self, x: Pid) -> bool {
        self.projets.iter().any(|k| k.but == Dessein::HautSiege(x) || k.cible == Some(x) && matches!(k.but, Dessein::HautSiege(_)))
    }

    pub(super) fn vie_des_projets(&mut self) {
        for p in self.vivants.clone() {
            if (p as i32 + self.date) % 12 == 6 && self.adulte(p) && !self.joue(p) && self.projet_de(p).is_none() { self.concevoir(p); }
        }
        let mut i = 0;
        while i < self.projets.len() {
            let k = self.projets[i].clone();
            match self.poursuivre(k) {
                Some(k) => { self.projets[i] = k; i += 1; }
                None => { self.projets.remove(i); }
            }
        }
    }

    // ---------- Naissance d'un projet ----------

    fn concevoir(&mut self, p: Pid) {
        let t = self.personnes[p].traits;
        // Les humbles n'ont pas les moyens de poursuivre un puissant, mais le joueur n'en est pas un.
        if t.courage > 30 && (self.rang(p) > 0 || self.joueur.is_some()) {
            if let Some((v, c, e)) = self.parent_a_venger(p).filter(|x| self.rang(p) > 0 || self.joue(x.1)) {
                if self.alea.pct(60) { self.lancer(p, Dessein::Venger(v), Some(c), "projet_venger", vec![e]); }
                return;
            }
        }
        let Some(m) = self.personnes[p].maison.filter(|&m| self.decideur(m) == Some(p)) else { return };
        let perdue = (0..self.lieux.len()).find(|&l| {
            let x = &self.lieux[l];
            x.proprietaire != m && self.maisons[x.proprietaire].siege != l && x.ancien.is_some_and(|a| a.0 == m && self.date - self.evts[a.1].date < 480) && !self.deja_tente(p, Dessein::Terre(l))
        });
        if let Some(l) = perdue {
            let e = self.lieux[l].ancien.unwrap().1;
            if self.alea.pct(9) { return self.lancer(p, Dessein::Terre(l), None, "projet_terre", vec![e]); }
        }
        if m != self.trone && t.ambition > 40 && self.alea.pct(60) {
            let x = self.par_maison[m].iter().copied().find(|&x| (18..=30).contains(&self.age(x)) && self.proche(p, x) == 3 && self.personnes[x].conjoint.is_none()
                && self.promis(x).is_none() && !self.deja_tente(p, Dessein::HautSiege(x)) && self.parti_royal(x).is_some());
            if let Some(x) = x { let q = self.parti_royal(x); self.lancer(p, Dessein::HautSiege(x), q, "projet_haut", vec![]); return; }
        }
        if self.maisons[m].or() >= 120 && t.compassion + t.piete > 95 && self.alea.pct(12) {
            let l = *self.alea.choix(&self.terres(m));
            let i = self.alea.entre(0, OUVRAGES.len() as i64 - 1) as usize;
            // Un pont, il faut de l'eau dessous.
            let i = if i == PONT && self.port(l).is_none() { HALLE } else { i };
            if !self.lieux[l].ouvrages.contains(&i) && !self.deja_tente(p, Dessein::Batir(l, i)) { self.lancer(p, Dessein::Batir(l, i), None, "projet_batir", vec![]); }
        }
    }

    fn deja_tente(&self, p: Pid, but: Dessein) -> bool { self.personnes[p].desseins.contains(&but) }

    /// Un parent assassiné, celui que p croit coupable, et la rumeur qui l'accuse.
    fn parent_a_venger(&self, p: Pid) -> Option<(Pid, Pid, Eid)> {
        self.personnes[p].croyances.keys().find_map(|&r| match self.rumeurs[r].sujet {
            Sujet::Meurtre { tueur: c, victime: v } if c != p && (self.parents(p).contains(&v) || self.joue(c) && self.proche(p, v) >= 2) && self.vivant(c) && self.adulte(c) && self.proche(p, c) < 3
                && !self.deja_tente(p, Dessein::Venger(v)) && self.vrai_meurtre(v).is_none_or(|(t, _)| t != p) => Some((v, c, self.rumeurs[r].evt)),
            _ => None,
        })
    }

    fn vrai_meurtre(&self, v: Pid) -> Option<(Pid, Cid)> {
        self.rumeurs.iter().enumerate().find_map(|(i, r)| match r.sujet { Sujet::Meurtre { tueur, victime } if r.vraie && victime == v => Some((tueur, i)), _ => None })
    }

    /// Qui épouser, dans la maison qui tient le Haut-Siège ? Le plus proche du chef, ou le chef lui-même.
    fn parti_royal(&self, x: Pid) -> Option<Pid> {
        let chef = self.maisons[self.trone].chef?;
        self.par_maison[self.trone].iter().copied().filter(|&q| (18..=if self.femme(q) { 38 } else { 50 }).contains(&self.age(q)) && self.personnes[q].sexe != self.personnes[x].sexe
            && self.personnes[q].conjoint.is_none() && self.promis(q).is_none() && self.proche(x, q) == 0 && (self.age(x) - self.age(q)).abs() < 16)
            .max_by_key(|&q| (q == chef, self.proche(q, chef), q))
    }

    fn lancer(&mut self, p: Pid, but: Dessein, cible: Option<Pid>, cle: &'static str, causes: Vec<Eid>) {
        let mut k = Projet { qui: p, maison: self.personnes[p].maison, but, cible, etape: 0, echecs: 0, evt: 0, debut: self.date, prochain: 0 };
        let titre = format!("{} veut {}", tp(p), intention(but));
        self.raconter(&mut k, cle, titre, 26 + self.rang(p) * 3, causes);
        self.attendre(&mut k);
        self.personnes[p].desseins.push(but);
        self.projets.push(k);
    }

    // ---------- La vie d'un projet ----------

    /// Écrit un pas du projet, et s'en souvient pour que le suivant le cite.
    fn raconter(&mut self, k: &mut Projet, cle: &'static str, titre: String, poids: i32, mut causes: Vec<Eid>) -> Eid {
        let p = k.qui;
        let (b, l) = match k.but {
            Dessein::Terre(l) => (self.decideur(self.lieux[l].proprietaire).filter(|&x| x != p), l),
            Dessein::HautSiege(x) => (Some(x), self.maisons[self.trone].siege),
            Dessein::Venger(v) => (Some(v), self.personnes[p].lieu),
            Dessein::Batir(l, _) => (None, l),
        };
        let mut mots = vec![("but", intention(k.but)), ("m", tm(self.lieux[l].proprietaire))];
        if let Some(c) = k.cible { mots.push(("c", tp(c))); }
        if let Some(r) = self.decideur(self.trone) { mots.push(("roi", tp(r))); }
        if let Dessein::Batir(_, i) = k.but { mots.push(("un", OUVRAGES[i].0.into())); mots.push(("le", OUVRAGES[i].1.into())); mots.push(("Le", crate::export::majuscule(OUVRAGES[i].1))); }
        if let Dessein::HautSiege(x) = k.but { mots.push(("lien", self.lien(p, x).unwrap_or("un parent").into())); }
        let t = self.dire(cle, Scene { a: Some(p), b, l: Some(l), mots: &mots });
        let mut ac = vec![(if self.vivant(p) { Role::Acteur } else { Role::Evoque }, p)];
        ac.extend(b.into_iter().chain(k.cible).map(|x| (Role::Evoque, x)));
        if k.evt > 0 { causes.push(k.evt); }
        k.evt = self.evt(Genre::Projet, l, poids, titre, t, &ac, &causes);
        if let Some(m) = k.maison { self.lier_maison(k.evt, m); }
        k.evt
    }

    fn attendre(&mut self, k: &mut Projet) {
        let (min, max) = if matches!(k.but, Dessein::Venger(_)) { (4, 12) } else { (8, 22) };
        k.prochain = self.date + self.alea.i32(min, max);
    }

    /// Un ami pousse, un rival freine, et le nom qu'on porte ouvre ou ferme les portes.
    fn reussir(&mut self, p: Pid, base: i32) -> bool {
        let mut s = base;
        if self.ami_de(p, |_| true).is_some() { s += 10; }
        if self.rival_de(p).is_some() { s -= 12; }
        s += match self.personnes[p].renom { Some(Renom::Juste | Renom::Brave) => 8, Some(Renom::Parjure | Renom::Lache) => -12, _ => 0 };
        self.alea.pct(s.clamp(10, 90))
    }

    fn rival_de(&self, p: Pid) -> Option<Pid> {
        self.personnes[p].liens.iter().find(|x| !x.ami && self.vivant(x.avec)).map(|x| x.avec)
    }

    /// Une étape franchie, ou un échec de plus.
    fn pas(&mut self, k: &mut Projet, reussi: bool, cle: &'static str, titre: &str) {
        let p = k.qui;
        let e = self.raconter(k, cle, format!("{} {titre}", tp(p)), 18 + self.rang(p) * 3, vec![]);
        self.attendre(k);
        if reussi { k.etape += 1; return; }
        k.echecs += 1;
        if let Some(r) = self.rival_de(p) {
            if !self.alea.pct(45) { return; }
            let t = self.dire("rival_sabote", Scene { a: Some(p), b: Some(r), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {t}"));
            self.evts[e].acteurs.push((Role::Evoque, r));
            self.personnes[r].evts.push(e);
            self.retenir(p, r, -34, e, "un projet saboté".into());
        }
    }

    /// Un mois de plus. Rend le projet, ou rien s'il est fini.
    fn poursuivre(&mut self, mut k: Projet) -> Option<Projet> {
        let p = k.qui;
        let chef = matches!(k.but, Dessein::Venger(_)) || k.maison.is_some_and(|m| self.active(m) && self.decideur(m) == Some(p));
        if !self.vivant(p) || !chef { return self.heriter(k); }
        if let Some(cle) = self.sans_objet(&k) {
            let titre = format!("{} n'a plus à {}", tp(p), intention(k.but));
            self.raconter(&mut k, cle, titre, 20 + self.rang(p) * 3, vec![]);
            return None;
        }
        if self.accompli(&mut k) { return None; }
        if k.echecs >= ECHECS || self.date - k.debut > PATIENCE { self.renoncer(k); return None; }
        // Une guerre déclarée pour ce projet se joue ailleurs, sur les champs de bataille.
        if self.date < k.prochain || self.guerres.iter().rev().any(|g| g.evt == k.evt && !g.finie) { return Some(k); }
        match k.but {
            Dessein::Terre(l) => self.pour_une_terre(&mut k, l),
            Dessein::HautSiege(x) => self.pour_le_haut_siege(&mut k, x),
            Dessein::Venger(v) => self.pour_venger(&mut k, v),
            Dessein::Batir(l, i) => self.pour_batir(&mut k, l, i),
        }
        // Le dernier pas a pu tout régler, ou tout finir.
        if self.vivant(p) && (k.etape >= 3 || self.accompli(&mut k)) { return None; }
        Some(k)
    }

    /// Le but a disparu sans qu'on l'atteigne.
    fn sans_objet(&self, k: &Projet) -> Option<&'static str> {
        match k.but {
            Dessein::Terre(l) => { let m = self.lieux[l].proprietaire; (Some(m) != k.maison && self.maisons[m].siege == l).then_some("terre_vaine") }
            Dessein::HautSiege(x) => {
                if !self.vivant(x) { Some("haut_mort") }
                else if self.personnes[x].conjoint.is_some() || self.personnes[x].maison != k.maison { Some("haut_ailleurs") }
                else if k.maison == Some(self.trone) { Some("haut_inutile") } else { None }
            }
            Dessein::Venger(_) => {
                let c = k.cible?;
                let e = self.personnes[c].evt_mort?;
                // Mort de notre main, ou d'un procès que nous avons ouvert : c'est une réussite.
                (e != k.evt && !self.evts[e].causes.contains(&k.evt)).then_some("venger_trop_tard")
            }
            Dessein::Batir(l, _) => (Some(self.lieux[l].proprietaire) != k.maison).then_some("batir_perdu"),
        }
    }

    fn accompli(&mut self, k: &mut Projet) -> bool {
        let p = k.qui;
        let (cle, titre, causes) = match k.but {
            Dessein::Terre(l) if Some(self.lieux[l].proprietaire) == k.maison => ("terre_reprise", format!("{} reprend {}", tp(p), tl(l)), self.lieux[l].ancien.map(|a| a.1)),
            Dessein::Venger(v) if k.cible.is_some_and(|c| !self.vivant(c)) && self.sans_objet(k).is_none() => ("venger_fait", format!("{} a vengé {}", tp(p), tp(v)), self.personnes[k.cible.unwrap()].evt_mort),
            _ => return false,
        };
        let ans = (self.date - k.debut) / 12;
        let e = self.raconter(k, cle, titre, 42 + self.rang(p) * 5, causes.into_iter().collect());
        if ans > 1 { self.evts[e].texte.push_str(&format!(" Il aura fallu {ans} ans.")); }
        true
    }

    fn renoncer(&mut self, mut k: Projet) {
        let p = k.qui;
        let titre = format!("{} renonce à {}", tp(p), intention(k.but));
        self.raconter(&mut k, "renonce", titre, 26 + self.rang(p) * 4, vec![]);
        if let (Dessein::Venger(_), Some(c)) = (k.but, k.cible) { for s in self.personnes[p].souvenirs.iter_mut().filter(|s| s.cible == c && s.poids < 0) { s.poids /= 2; } }
    }

    /// Le porteur est mort ou n'a plus le pouvoir : quelqu'un reprend, ou personne.
    fn heriter(&mut self, mut k: Projet) -> Option<Projet> {
        let a = k.qui;
        let libre = |w: &Monde, x: Pid| w.vivant(x) && !w.joue(x) && w.adulte(x) && w.projet_de(x).is_none() && k.cible != Some(x);
        let suivant = match k.but {
            Dessein::Venger(v) => self.personnes[v].enfants.iter().chain(&self.personnes[a].enfants).copied()
                .find(|&x| libre(self, x) && self.vrai_meurtre(v).is_none_or(|(t, _)| t != x) && k.cible.is_some_and(|c| self.vivant(c) && self.proche(x, c) < 3)),
            but => k.maison.filter(|&m| self.active(m)).and_then(|m| self.decideur(m)).filter(|&x| libre(self, x) && but != Dessein::HautSiege(x)),
        };
        let mort = self.personnes[a].evt_mort.into_iter().collect::<Vec<_>>();
        let Some(h) = suivant.filter(|_| self.alea.pct(60)) else {
            self.raconter(&mut k, "projet_meurt", format!("Personne ne reprend le projet {}", dp(a)), 18 + self.rang(a) * 2, mort);
            return None;
        };
        k.qui = h;
        k.debut = self.date;
        let titre = format!("{} reprend le projet {}", tp(h), dp(a));
        let e = self.raconter(&mut k, "projet_repris", titre, 28 + self.rang(h) * 4, mort);
        let t = self.dire("projet_legs", Scene { a: Some(h), b: Some(a), ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {t}"));
        self.evts[e].acteurs.push((Role::Evoque, a));
        self.personnes[a].evts.push(e);
        // Venger, c'est aussi croire ce que l'autre croyait.
        if let (Dessein::Venger(v), Some(c)) = (k.but, k.cible) {
            if let Some(&r) = self.idx_rumeurs.get(&Sujet::Meurtre { tueur: c, victime: v }) { self.apprendre(h, r, None); }
        }
        self.personnes[h].desseins.push(k.but);
        self.attendre(&mut k);
        Some(k)
    }

    // ---------- Les quatre projets ----------

    fn pour_une_terre(&mut self, k: &mut Projet, l: Lid) {
        let (p, m, n) = (k.qui, k.maison.unwrap(), self.lieux[l].proprietaire);
        let Some(dn) = self.decideur(n) else { return self.attendre(k) };
        match k.etape {
            0 => {
                // Qui tient le Haut-Siège est juge et partie.
                if m == self.trone { return self.pas(k, true, "terre_droits_roi", "se donne raison"); }
                let avis = self.decideur(self.trone).map_or(0, |r| self.opinion(r, p) / 3);
                let ok = self.reussir(p, if n == self.trone { 25 } else { 50 + avis.clamp(-30, 30) });
                self.pas(k, ok, if ok { "terre_droits" } else { "terre_droits_non" }, if ok { "fait valoir ses droits" } else { "n'est pas entendu" });
                self.accorder_titre(k);
            }
            1 => {
                let or = (self.maisons[m].or() / 6).min(30);
                self.payer(Bourse::Maison(m), Bourse::Lieu(l), or);
                let ok = self.reussir(p, 45 + self.lieux[l].colere / 4);
                if ok { self.lieux[l].colere += 20; }
                self.pas(k, ok, if ok { "terre_appui" } else { "terre_appui_non" }, if ok { "gagne des appuis" } else { "ne trouve aucun appui" });
            }
            _ => {
                if self.guerres.iter().rev().any(|g| g.evt == k.evt) {
                    self.pas(k, false, "terre_guerre_vaine", "a fait la guerre pour rien");
                    return;
                }
                let t = self.personnes[p].traits;
                if self.maisons[m].or() >= 80 && self.opinion(dn, p) > -25 && self.alea.pct(45) {
                    let prix = (self.maisons[m].or() / 2).min(150);
                    self.payer(Bourse::Maison(m), Bourse::Maison(n), prix);
                    k.etape += 1;
                    let e = self.raconter(k, "terre_rachat", format!("{} rachète {}", tp(p), tl(l)), 34, vec![]);
                    self.evts[e].texte.push_str(&format!(" Prix : {prix} pièces d'or."));
                    self.ceder(l, m, e);
                    return;
                }
                let libres = [m, n].iter().all(|&x| !self.en_guerre(x) && self.maisons[x].lasse_jusqua <= self.date) && self.pacte(m, n).is_none();
                if libres && t.ambition + t.courage > 95 && self.maisons[m].or() >= 40 && self.force(m) * 10 > self.force(n) * 8 && self.alea.pct(50) {
                    let raison = self.dire("terre_guerre", Scene { a: Some(p), l: Some(l), ..Default::default() });
                    self.declarer(m, n, p, Enjeu::Terre(l), vec![k.evt], raison);
                    k.evt = self.guerres.last().unwrap().evt;
                    return;
                }
                let ok = self.reussir(p, 25 + self.lieux[l].colere / 3);
                if ok { k.etape += 1; }
                if !ok {
                    self.pas(k, false, "terre_souleve_non", "échoue à soulever une ville");
                    self.retenir(dn, p, -34, k.evt, "un soulèvement payé par un autre".into());
                    return;
                }
                let e = self.raconter(k, "terre_souleve", format!("{} se soulève pour {}", tl(l), tp(p)), 48, vec![]);
                self.ceder(l, m, e);
                self.retenir(dn, p, -58, e, format!("la perte {}", dl(l)));
            }
        }
    }

    /// « n'est pas entendu » s'accorde avec celle qui parle.
    fn accorder_titre(&mut self, k: &Projet) {
        if self.femme(k.qui) { let t = &mut self.evts[k.evt].titre; *t = t.replace("pas entendu", "pas entendue"); }
    }

    fn pour_le_haut_siege(&mut self, k: &mut Projet, x: Pid) {
        let (p, m) = (k.qui, k.maison.unwrap());
        let Some(roi) = self.decideur(self.trone) else { return self.attendre(k) };
        // Les années passent : le parti espéré a pu mourir, se marier, ou perdre le trône.
        let espere = k.cible.filter(|&q| self.vivant(q) && self.personnes[q].conjoint.is_none() && self.personnes[q].maison == Some(self.trone));
        k.cible = espere.or_else(|| self.parti_royal(x));
        let Some(q) = k.cible else { return self.pas(k, false, "haut_personne", "ne trouve personne à marier au Haut-Siège") };
        match k.etape {
            0 => {
                let or = self.maisons[m].or() / 6;
                self.payer(Bourse::Maison(m), Bourse::Maison(self.trone), or);
                let ok = self.reussir(p, 55 + (self.opinion(roi, p) / 4).clamp(-30, 25));
                self.pas(k, ok, if ok { "haut_faveur" } else { "haut_faveur_non" }, if ok { "gagne une oreille au Haut-Siège" } else { "attend dans l'antichambre" });
                if ok { self.retenir(roi, p, 20, k.evt, "un présent bien choisi".into()); }
            }
            1 => {
                let y = &self.personnes[x];
                // On ne marie pas sans son accord quelqu'un qui aime ailleurs et qui ose le dire.
                if y.amour.is_some_and(|a| a != q && self.vivant(a)) && y.traits.courage > 45 {
                    self.pas(k, false, "haut_refus", "se heurte au refus de son enfant");
                    self.retenir(p, x, -24, k.evt, "un refus devant toute la cour".into());
                    return;
                }
                let ok = self.reussir(p, 65);
                self.pas(k, ok, if ok { "haut_presente" } else { "haut_presente_non" }, if ok { "présente son enfant à la cour" } else { "voit son enfant ignoré à la cour" });
                if ok && self.personnes[x].amour.is_none() && self.personnes[q].amour.is_none() && self.alea.pct(30) {
                    self.personnes[x].amour = Some(q);
                    self.personnes[q].amour = Some(x);
                    let t = self.dire("haut_coup", Scene { a: Some(x), b: Some(q), ..Default::default() });
                    self.evts[k.evt].texte.push_str(&format!(" {t}"));
                }
            }
            _ => {
                let elan = if self.personnes[q].amour == Some(x) { 25 } else { 0 };
                let avis = self.opinion(roi, p) + self.terres(m).len() as i32 * 5 + elan;
                if !self.reussir(p, 45 + avis.clamp(-60, 60) / 2) {
                    self.pas(k, false, "haut_demande_non", "essuie un refus au Haut-Siège");
                    self.retenir(p, roi, -32, k.evt, "une alliance refusée par le Haut-Siège".into());
                    return;
                }
                let e = self.celebrer(x, q, None, vec![k.evt]);
                k.etape += 1;
                self.raconter(k, "haut_noces", format!("{} marie son enfant au Haut-Siège", tp(p)), 42 + self.rang(p) * 5, vec![e]);
            }
        }
    }

    fn pour_venger(&mut self, k: &mut Projet, v: Pid) {
        let (p, c) = (k.qui, k.cible.unwrap());
        let t = self.personnes[p].traits;
        match k.etape {
            0 => {
                if !self.reussir(p, 45 + t.ruse / 5) { return self.pas(k, false, "venger_preuve_non", "cherche des preuves en vain"); }
                let Some((vrai, r)) = self.vrai_meurtre(v).filter(|x| x.0 != c) else { return self.pas(k, true, "venger_preuve", "tient sa preuve") };
                // On trouve souvent ce qu'on cherche, même quand c'est faux.
                if self.alea.pct(50) { return self.pas(k, true, "venger_preuve_fausse", "croit tenir sa preuve"); }
                // Ce n'était pas lui. La rancune change de porte.
                let innocent = c;
                k.cible = Some(vrai);
                self.pas(k, true, "venger_erreur", "découvre un autre coupable");
                self.evts[k.evt].acteurs.push((Role::Evoque, innocent));
                self.personnes[innocent].evts.push(k.evt);
                let faute = self.idx_rumeurs.get(&Sujet::Meurtre { tueur: innocent, victime: v }).map(|&r| self.rumeurs[r].evt);
                for s in self.personnes[p].souvenirs.iter_mut().filter(|s| s.cible == innocent && Some(s.evt) == faute) { s.poids /= 5; }
                self.apprendre(p, r, None);
            }
            1 => {
                let ok = self.reussir(p, 65 + t.courage / 5);
                if ok { let a = &mut self.personnes[p].traits.armes; *a = (*a + 6).min(99); }
                self.pas(k, ok, if ok { "venger_pret" } else { "venger_pret_non" }, if ok { "se prépare" } else { "n'est pas à la hauteur" });
            }
            _ => self.face_a_face(k, v, c),
        }
    }

    fn face_a_face(&mut self, k: &mut Projet, v: Pid, c: Pid) {
        let p = k.qui;
        let t = self.personnes[p].traits;
        if self.proche(p, c) == 3 || t.compassion > 60 && self.alea.pct(45) {
            k.etape += 1;
            let e = self.raconter(k, "venger_pardon", format!("{} laisse vivre {}", tp(p), tp(c)), 40 + self.rang(p) * 5, vec![]);
            for s in self.personnes[p].souvenirs.iter_mut().filter(|s| s.cible == c && s.poids < 0) { s.poids /= 4; }
            self.reputer(p, Renom::Juste, 55, e);
            self.retenir(c, p, 45, e, "un pardon inattendu".into());
            return;
        }
        self.attendre(k);
        if self.joue(c) {
            // On saura à la prochaine étape si cette visite a suffi.
            k.echecs += 1;
            return self.aller_trouver(p, Affaire::Venger, k.evt);
        }
        let avant = (self.personnes[c].maison, self.personnes[c].lieu);
        let n = self.evts.len();
        let motif = self.dire("venger_motif", Scene { a: Some(p), b: Some(v), mots: &[("c", tp(c))], ..Default::default() });
        let causes = vec![k.evt];
        let r = self.idx_rumeurs.get(&Sujet::Meurtre { tueur: c, victime: v }).copied();
        let juge = t.honneur > 48 && self.alea.pct(50) && r.is_some_and(|r| self.proces(p, c, r, causes.clone()));
        if !juge {
            let tc = self.personnes[c].traits;
            if t.honneur > 45 && self.age(c) < 65 && !self.a_l_ecart(c) && tc.armes > 25 {
                if tc.courage < 40 && tc.armes < t.armes && self.alea.pct(75) { self.refuser_le_duel(p, c, motif, causes); } else { self.duel(p, c, motif, causes); }
            } else { self.assassiner(p, c, motif, causes); }
        }
        // Rien n'a pu se faire ce mois-ci.
        if self.evts.len() == n { return; }
        k.evt = n;
        self.personnes[p].derniere_action = self.date;
        if !self.vivant(p) || !self.vivant(c) { return; }
        if juge && avant != (self.personnes[c].maison, self.personnes[c].lieu) {
            k.etape += 1;
            self.raconter(k, "venger_justice", format!("{} obtient justice", tp(p)), 40 + self.rang(p) * 5, vec![]);
        } else { k.echecs += 1; }
    }

    fn pour_batir(&mut self, k: &mut Projet, l: Lid, i: usize) {
        let (p, m) = (k.qui, k.maison.unwrap());
        let prix = (self.maisons[m].or() / 5).min(50);
        let base = if self.en_guerre(m) { 25 } else { 65 };
        let ok = prix >= 6 && self.reussir(p, base);
        if ok { self.payer(Bourse::Maison(m), Bourse::Lieu(l), prix); }
        match (k.etape, ok) {
            (0, true) => self.pas(k, true, "batir_plans", "pose la première pierre"),
            (1, true) => self.pas(k, true, "batir_chantier", "voit les murs monter"),
            (_, false) => self.pas(k, false, if prix < 6 { "batir_ruine" } else { "batir_accident" }, "voit son chantier s'arrêter"),
            _ => {
                k.etape += 1;
                self.lieux[l].ouvrages.push(i);
                self.lieux[l].colere = (self.lieux[l].colere - 40).max(0);
                let e = self.raconter(k, "batir_fini", format!("{} achève {} {}", tp(p), OUVRAGES[i].1, dl(l)), 40 + self.rang(p) * 5, vec![]);
                if i == PONT { self.poser_un_pont(l, e); }
                self.reputer(p, Renom::Juste, 50, e);
            }
        }
    }
}
