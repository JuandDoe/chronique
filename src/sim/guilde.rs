//! La guilde : quelqu'un vend des chandelles, et rachète ce qu'on ne lui demande pas d'expliquer.
//!
//! On lui commande une bourse ou une raclée, on monte des coups à plusieurs, et l'un des siens finit toujours par compter ce que vaut son silence. Les coups où se trouve le joueur se jouent dans `bulle/guilde.rs`.

use super::{mercenaires::or, *};

/// Ce que donne le receleur pour une lame qu'on cherche.
pub(crate) const RECEL: i64 = 24;
/// Ce qu'il demande pour une nuit au cachot.
pub(crate) const GRILLE: i64 = 25;
/// Ce qu'une maison donne à qui parle.
pub(crate) const DELATION: i64 = 18;

impl Besogne {
    pub(crate) fn prix(self) -> i64 { match self { Besogne::Bourse => 8, Besogne::Raclee => 12 } }
}

impl Monde {
    pub fn guilde_de(&self, p: Pid) -> Option<&Guilde> { self.guildes.iter().find(|g| g.gens.contains(&p)) }
    pub(crate) fn guilde(&self, evt: Eid) -> Option<&Guilde> { self.guildes.iter().find(|g| g.evt == evt) }
    pub(crate) fn guilde_mut(&mut self, evt: Eid) -> Option<&mut Guilde> { self.guildes.iter_mut().find(|g| g.evt == evt) }
    /// Ceux qui sont libres d'aller quelque part cette nuit, le receleur d'abord.
    pub(crate) fn mains_libres(&self, g: &Guilde) -> Vec<Pid> { g.gens.iter().copied().filter(|&p| self.disponible(p)).collect() }
    /// Le manoir dont on parle à voix basse : celui à qui ce village paie l'impôt.
    fn manoir_de(&self, l: Lid) -> (Mid, Lid) { let m = self.lieux[l].proprietaire; (m, self.maisons[m].siege) }
    fn louche(&self, p: Pid) -> bool {
        let q = &self.personnes[p];
        self.disponible(p) && self.age(p) < 60 && q.maison.is_none() && !matches!(q.metier, Metier::Pretre | Metier::Chevalier) && q.traits.honneur < 46 && q.traits.ruse.max(q.traits.courage) > 50 && self.guilde_de(p).is_none()
    }

    pub(super) fn vie_de_la_guilde(&mut self) {
        for k in (0..self.guildes.len()).rev() { self.compter_la_guilde(k); }
        if self.guildes.len() < 2 && self.alea.sur10k(self.au_temps(Air::Or, 400, 80)) { self.ouvrir_une_guilde(); }
        for evt in self.guildes.iter().map(|g| g.evt).collect::<Vec<_>>() {
            self.des_sur("guildes", evt);
            self.racheter(evt);
            self.prendre_une_commande(evt);
            self.faire_les_besognes(evt);
            self.monter_un_coup(evt);
        }
    }

    fn ouvrir_une_guilde(&mut self) {
        let v: Vec<Pid> = self.vivants.iter().copied().filter(|&p| self.louche(p) && self.age(p) > 25 && self.personnes[p].traits.ruse > 58 && self.lieux[self.personnes[p].lieu].hameau.is_none() && !self.isole(self.personnes[p].lieu)).collect();
        let Some(chef) = self.tirer(&v) else { return };
        let l = self.personnes[chef].lieu;
        if self.guildes.iter().any(|g| g.lieu == l) { return; }
        let mut gens: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| p != chef && self.louche(p) && self.opinion(p, chef) > -20).collect();
        gens.sort_by_key(|&p| (self.personnes[p].traits.honneur, p));
        gens.truncate(3);
        if gens.len() < 2 { return; }
        gens.insert(0, chef);
        let t = self.dire("guilde_nee", Scene { a: Some(chef), l: Some(l), ..Default::default() });
        let acteurs: Vec<(Role, Pid)> = gens.iter().map(|&p| (Role::Acteur, p)).collect();
        let evt = self.evt(Genre::Guilde, l, 24, format!("{} vend des chandelles", tp(chef)), t, &acteurs, &[]);
        let quand = self.date + self.alea.i32(3, 8);
        self.guildes.push(Guilde { gens, lieu: l, evt, quand, coup: None, commandes: vec![] });
    }

    /// Les morts, ceux qui sont partis dans les bois, et celui qui reprend l'étal.
    fn compter_la_guilde(&mut self, k: usize) {
        let mut g = self.guildes[k].clone();
        let ancien = g.gens[0];
        g.gens.retain(|&p| self.vivant(p) && !self.joue(p) && !self.suite.contains(&p) && !self.dans_les_bois(p) && self.age(p) < 66);
        g.commandes.retain(|c| self.vivant(c.cible) && self.date < c.jusqu);
        if let Some(c) = &g.coup { if matches!(c.quoi, Projete::Ami(p) if self.captif(p).is_none_or(|k| k.brigands)) { g.coup = None; } }
        let l = g.lieu;
        if g.gens.len() < 5 && self.alea.pct(4) {
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.louche(p) && g.gens.iter().all(|&q| self.opinion(p, q) > -30)).collect();
            if let Some(p) = self.tirer(&v).filter(|_| !g.gens.is_empty()) {
                let t = self.dire("guilde_entre", Scene { a: Some(p), b: Some(g.gens[0]), l: Some(l), ..Default::default() });
                self.evt(Genre::Guilde, l, 12, format!("{} entre dans la guilde", tp(p)), t, &[(Role::Acteur, p), (Role::Evoque, g.gens[0])], &[g.evt]);
                g.gens.push(p);
            }
        }
        if g.gens.len() < 2 {
            self.guildes.remove(k);
            let t = self.dire("guilde_finie", Scene { a: Some(ancien), l: Some(l), ..Default::default() });
            self.evt(Genre::Guilde, l, 14, format!("Plus de chandelles {}", al(l)), t, &[(Role::Evoque, ancien)], &[g.evt]);
            return;
        }
        let chef = g.gens[0];
        if chef != ancien {
            let t = self.dire("guilde_reprise", Scene { a: Some(chef), b: Some(ancien), l: Some(l), ..Default::default() });
            self.evt(Genre::Guilde, l, 14, format!("{} reprend la guilde", tp(chef)), t, &[(Role::Acteur, chef), (Role::Evoque, ancien)], &[g.evt]);
        }
        self.guildes[k] = g;
    }

    // ---------- Racheter ----------

    /// Une lame volée brûle les doigts. Le receleur, lui, a des gants.
    fn racheter(&mut self, evt: Eid) {
        let Some(g) = self.guilde(evt).cloned() else { return };
        let (chef, l) = (g.gens[0], g.lieu);
        if !self.disponible(chef) || !self.alea.pct(12) { return; }
        if let Some(r) = self.relique_de(chef, Chose::Lame).filter(|&r| self.reliques[r].du.is_some()) {
            // Elle repart loin, chez quelqu'un qui ne pose pas de question.
            let v: Vec<Pid> = self.vivants.iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].lieu != l && self.personnes[p].or() >= 50 && self.relique_de(p, Chose::Lame).is_none() && self.reliques[r].du != Some(p)).collect();
            if let Some(p) = self.tirer(&v) { let ici = self.personnes[p].lieu; self.acheter_la_lame(p, chef, r, ici, Bourse::Personne(p)); }
            return;
        }
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| p != chef && self.disponible(p) && self.personnes[p].traits.honneur < 50 && self.relique_de(p, Chose::Lame).is_some_and(|r| self.reliques[r].du.is_some_and(|d| d != p))).collect();
        if self.personnes[chef].or() >= RECEL && self.relique_de(chef, Chose::Lame).is_none() { if let Some(p) = self.tirer(&v) { let r = self.relique_de(p, Chose::Lame).unwrap(); self.receler(p, chef, r, l); } }
    }

    /// p pose sur le comptoir une lame que quelqu'un cherche.
    pub(crate) fn receler(&mut self, p: Pid, chef: Pid, r: usize, l: Lid) -> i64 {
        let n = self.payer(Bourse::Personne(chef), Bourse::Personne(p), RECEL);
        let causes: Vec<Eid> = self.reliques[r].passe.last().map(|x| x.1).into_iter().collect();
        let nom = self.nom_de_relique(r);
        let t = self.dire("guilde_recel", Scene { a: Some(p), b: Some(chef), l: Some(l), mots: &[("x", nom.clone()), ("n", or(n))] });
        let e = self.evt(Genre::Guilde, l, 20, format!("{nom} passe sous le comptoir"), t, &[(Role::Acteur, p), (Role::Acteur, chef)], &causes);
        self.changer_de_main(r, chef, e);
        n
    }

    // ---------- Les commandes ----------

    /// Quelqu'un a de l'or, une haine, et pas le courage qui va avec.
    fn prendre_une_commande(&mut self, evt: Eid) {
        let Some(g) = self.guilde(evt).cloned() else { return };
        if g.commandes.len() >= 3 || !self.disponible(g.gens[0]) || !self.alea.pct(4) { return; }
        let l = g.lieu;
        let mut v: Vec<(Pid, Pid)> = vec![];
        for &a in self.par_lieu[l].iter().chain(self.lieux[l].voisins.iter().flat_map(|&x| &self.par_lieu[x])) {
            let q = &self.personnes[a];
            if !self.disponible(a) || g.gens.contains(&a) || q.or() < 16 || q.traits.honneur > 58 || q.metier == Metier::Pretre { continue; }
            let pire = q.souvenirs.iter().map(|s| s.cible).filter(|&b| self.vivant(b)
                && self.adulte(b) && !self.a_l_ecart(b) && !self.suite.contains(&b) && !g.gens.contains(&b) && self.proche(a, b) < 2 && self.opinion(a, b) < -40 && !g.commandes.iter().any(|c| c.cible == b)).min_by_key(|&b| (self.opinion(a, b), b));
            if let Some(b) = pire { v.push((a, b)); }
        }
        if v.is_empty() { return; }
        let (a, b) = *self.alea.choix(&v);
        let quoi = if self.joue(b) || self.personnes[b].or() < 5 || self.alea.pct(50) { Besogne::Raclee } else { Besogne::Bourse };
        self.commander_a_la_guilde(evt, a, b, quoi);
    }

    /// a paie, et ne veut rien savoir.
    pub(crate) fn commander_a_la_guilde(&mut self, evt: Eid, a: Pid, b: Pid, quoi: Besogne) {
        let Some((chef, l)) = self.guilde(evt).map(|g| (g.gens[0], g.lieu)) else { return };
        let somme = self.payer(Bourse::Personne(a), Bourse::Personne(chef), quoi.prix());
        let mut causes = vec![evt];
        causes.extend(self.pire_contre(a, b).map(|s| s.evt).filter(|&e| e != evt));
        let t = self.dire(if quoi == Besogne::Bourse { "guilde_commande_bourse" } else { "guilde_commande_raclee" }, Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("n", or(somme))] });
        let e = self.evt(Genre::Guilde, l, 18, if quoi == Besogne::Bourse { format!("{} paie pour la bourse {}", tp(a), dp(b)) } else { format!("{} paie pour faire rosser {}", tp(a), tp(b)) }, t, &[(Role::Acteur, a), (Role::Acteur, chef), (Role::Evoque, b)], &causes);
        let date = self.date;
        if let Some(g) = self.guilde_mut(evt) { g.commandes.push(Commande { par: a, cible: b, quoi, somme, evt: e, quand: date + 2, jusqu: date + 14, prise: false }); }
    }

    fn faire_les_besognes(&mut self, evt: Eid) {
        let Some(g) = self.guilde(evt).cloned() else { return };
        for c in g.commandes {
            if c.prise || self.date < c.quand || !self.alea.pct(35) || self.a_l_ecart(c.cible) || self.suite.contains(&c.cible) || self.isole(self.personnes[c.cible].lieu) { continue; }
            let v: Vec<Pid> = self.guilde(evt).map_or(vec![], |g| self.mains_libres(g)).into_iter().filter(|&p| p != c.cible && self.opinion(p, c.cible) < 30 && self.proche(p, c.cible) < 2).collect();
            let Some(p) = self.tirer(&v) else { continue };
            if self.joue(c.cible) { if !self.visites.iter().any(|v| v.affaire == Affaire::Besogne) { self.aller_trouver(p, Affaire::Besogne, c.evt); self.guilde_mut(evt).unwrap().commandes.retain(|x| x.evt != c.evt); } continue; }
            self.guilde_mut(evt).unwrap().commandes.retain(|x| x.evt != c.evt);
            self.payer(Bourse::Personne(g.gens[0]), Bourse::Personne(p), c.somme / 2);
            self.faire_une_besogne(p, &c);
        }
    }

    fn faire_une_besogne(&mut self, p: Pid, c: &Commande) {
        let (q, l) = (c.cible, self.personnes[c.cible].lieu);
        match c.quoi {
            Besogne::Bourse => {
                let n = self.personnes[q].or();
                let vu = !self.alea.pct((55 + self.personnes[p].traits.ruse / 4 + self.savoir(p, Savoir::Discretion) / 3).min(92));
                if !vu { self.payer(Bourse::Personne(q), Bourse::Personne(p), n); }
                let e = self.voler(p, l, "dans une maison", &[q], vu);
                self.evts[e].causes.push(c.evt);
                self.pratiquer(p, Savoir::Discretion, 160);
                if vu { self.mettre_a_prix(p, e, 8); if self.alea.pct(45) { self.dire_qui_a_paye(p, c, e); } }
            }
            Besogne::Raclee => {
                let e = self.se_presenter(&[p], q, l, Affaire::Besogne, Some(c.evt));
                self.retenir(q, p, -25, e, "des coups qui n'étaient même pas personnels".into());
                if self.l_emporte(p, q, 10) {
                    self.completer_rixe(e, "rixe_chute", p, q);
                    if self.alea.pct(30) { let k = self.alea.i32(0, 1) as usize; self.marquer(q, k, e); }
                    if self.alea.pct(35) { self.dire_qui_a_paye(p, c, e); }
                } else { self.completer_rixe(e, "rixe_chute", q, p); self.dire_qui_a_paye(p, c, e); }
            }
        }
    }

    /// Un nom lâché entre deux coups.
    pub(crate) fn dire_qui_a_paye(&mut self, p: Pid, c: &Commande, e: Eid) {
        if !self.vivant(c.par) { return; }
        let t = self.dire("guilde_nom", Scene { a: Some(p), b: Some(c.par), ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {t}"));
        self.evts[e].acteurs.push((Role::Evoque, c.par));
        self.personnes[c.par].evts.push(e);
        self.retenir(c.cible, c.par, -55, e, "de l'or donné pour lui faire du mal".replace("lui", if self.joue(c.cible) { "te" } else { "lui" }));
    }

    // ---------- Les coups ----------

    fn monter_un_coup(&mut self, evt: Eid) {
        let Some(g) = self.guilde(evt).cloned() else { return };
        let libres = self.mains_libres(&g);
        if let Some(c) = g.coup {
            // On n'attend pas le joueur toute l'année.
            if self.date < c.quand + if c.attendu { 3 } else { 0 } || self.isole(c.lieu) { return; }
            if c.attendu { if let (Some(j), Some(&chef)) = (self.joueur, libres.first()) { self.retenir(chef, j, -15, c.evt, "une nuit entière à attendre quelqu'un".into()); } }
            if libres.len() < 2 { self.guilde_mut(evt).unwrap().coup = None; return; }
            return self.tenter_le_coup(evt, &libres);
        }
        if libres.len() < 2 { return; }
        let (m, siege) = self.manoir_de(g.lieu);
        let pris = g.gens.iter().copied().find(|&p| self.captif(p).is_some_and(|k| !k.brigands && !k.mine));
        if pris.is_none() && (self.date < g.quand || libres.len() < 3) { return; }
        let quoi = if let Some(p) = pris.filter(|_| self.alea.pct(35)) { Projete::Ami(p) }
            else if self.date.rem_euclid(12) == 10 && self.maisons[m].or() >= 30 && self.lieux[g.lieu].fief().is_none() && self.alea.pct(30) { Projete::Convoi }
            else if self.maisons[m].or() >= 45 && self.alea.pct(3) { Projete::Coffre } else { return };
        let l = match quoi { Projete::Ami(p) => self.captif(p).unwrap().lieu, Projete::Convoi => g.lieu, Projete::Coffre => siege };
        self.projeter(evt, quoi, l, libres[0]);
    }

    /// On en parle à voix basse, et cela fait déjà une oreille de trop.
    pub(crate) fn projeter(&mut self, evt: Eid, quoi: Projete, l: Lid, chef: Pid) {
        let ici = self.guilde(evt).unwrap().lieu;
        let (cle, titre) = match quoi {
            Projete::Convoi => ("guilde_plan_convoi", format!("On guette l'impôt {}", dl(ici))),
            Projete::Coffre => ("guilde_plan_coffre", format!("On parle du coffre {}", dl(l))),
            Projete::Ami(p) => ("guilde_plan_ami", format!("On ira chercher {}", tp(p))),
        };
        let (b, causes) = match quoi { Projete::Ami(p) => (Some(p), [Some(evt), self.captif(p).map(|k| k.evt)].into_iter().flatten().collect()), _ => (None, vec![evt]) };
        let t = self.dire(cle, Scene { a: Some(chef), b, l: Some(l), ..Default::default() });
        let mut acteurs = vec![(Role::Acteur, chef)];
        acteurs.extend(b.map(|p| (Role::Evoque, p)));
        let e = self.evt(Genre::Guilde, ici, 22, titre, t, &acteurs, &causes);
        let quand = self.date + 2;
        self.guilde_mut(evt).unwrap().coup = Some(Casse { quoi, lieu: l, quand, evt: e, vendu: None, attendu: false });
        // Celui qui a une tête à racheter, ou qu'on a mal payé la dernière fois.
        let m = self.lieux[l].proprietaire;
        let v: Vec<Pid> = self.guilde(evt).map_or(vec![], |g| self.mains_libres(g)).into_iter().filter(|&p| p != chef && quoi != Projete::Ami(p) && self.personnes[p].traits.honneur < 40 && (self.personnes[p].traits.avidite > 58 || self.opinion(p, chef) < 0 || self.prix_de_sa_tete(p) > 0)).collect();
        if let Some(p) = self.tirer(&v).filter(|_| self.alea.pct(30)) { self.vendre_la_guilde(p, evt, m); }
    }

    /// p dit à l'intendant quelle nuit, et par quelle porte.
    pub(crate) fn vendre_la_guilde(&mut self, p: Pid, evt: Eid, m: Mid) -> i64 {
        let Some(c) = self.guilde(evt).and_then(|g| g.coup) else { return 0 };
        let l = self.maisons[m].siege;
        let n = self.payer(Bourse::Maison(m), Bourse::Personne(p), DELATION);
        let t = self.dire("guilde_vendue", Scene { a: Some(p), l: Some(l), mots: &[("n", or(n))], ..Default::default() });
        let e = self.evt(Genre::Guilde, l, 28, format!("{} parle à l'intendant", tp(p)), t, &[(Role::Acteur, p)], &[c.evt]);
        self.lier_maison(e, m);
        self.tetes.retain(|t| t.qui != p);
        if let Some(c) = self.guilde_mut(evt).and_then(|g| g.coup.as_mut()) { c.vendu = Some((p, e)); }
        n
    }

    /// Qui porte une arme pour la maison m, le meilleur d'abord.
    pub(crate) fn hommes_d_armes(&self, m: Mid, n: usize) -> Vec<Pid> {
        let mut v: Vec<Pid> = self.terres(m).into_iter().flat_map(|l| self.par_lieu[l].iter().copied()).filter(|&p| self.disponible(p)
             && self.age(p) < 58 && self.guilde_de(p).is_none() && (self.personnes[p].metier == Metier::Chevalier || self.personnes[p].maison.is_none() && self.personnes[p].traits.courage > 60 && self.personnes[p].traits.honneur > 40)).collect();
        v.sort_by_key(|&p| (self.personnes[p].metier != Metier::Chevalier, std::cmp::Reverse(self.vigueur(p)), p));
        v.truncate(n);
        v
    }

    fn tenter_le_coup(&mut self, evt: Eid, libres: &[Pid]) {
        let c = self.guilde(evt).and_then(|g| g.coup).unwrap();
        let m = self.lieux[c.lieu].proprietaire;
        let mut gens: Vec<Pid> = libres.iter().copied().filter(|&p| c.vendu.is_none_or(|v| v.0 != p)).take(4).collect();
        if gens.is_empty() { self.guilde_mut(evt).unwrap().coup = None; return; }
        // Le receleur ne sort pas toujours lui-même.
        if gens.len() > 2 && self.alea.pct(50) { gens.remove(0); }
        let a = gens[0];
        if c.vendu.is_some() { self.fermer_le_piege(evt, &gens); return; }
        let adresse = gens.iter().map(|&p| self.personnes[p].traits.ruse / 2 + self.savoir(p, Savoir::Discretion) / 3).max().unwrap_or(0);
        match c.quoi {
            Projete::Coffre => { let ok = self.alea.pct((adresse + 12).min(85)); self.vider_le_manoir(evt, &gens, ok); }
            Projete::Convoi => {
                let garde = self.hommes_d_armes(m, 2);
                let ok = garde.first().is_none_or(|&g| self.l_emporte(a, g, 14 * gens.len() as i32 - 8 * garde.len() as i32));
                let (e, _) = self.arreter_le_convoi(evt, &gens, &garde);
                self.partager_le_convoi(evt, e, &gens, &garde, ok);
            }
            Projete::Ami(p) => {
                if self.alea.pct((adresse + 8).min(80)) { self.ouvrir_la_grille(evt, a, p); }
                else {
                    let e = self.rater_la_nuit(evt, &gens);
                    self.arreter(a, m, Some(e));
                }
            }
        }
    }

    /// Le coup est fini, bien ou mal. On se fait oublier.
    pub(crate) fn se_faire_oublier(&mut self, evt: Eid) { let quand = self.date + self.alea.i32(18, 50); if let Some(g) = self.guilde_mut(evt) { (g.coup, g.quand) = (None, quand); } }

    /// Une part chacun, deux pour celui qui a tenu l'échelle : il compte l'or.
    fn partager(&mut self, gens: &[Pid], n: i64) {
        for &p in &gens[1..] { self.payer(Bourse::Personne(gens[0]), Bourse::Personne(p), n / (gens.len() as i64 + 1)); }
    }

    /// Le coffre du seigneur, à plusieurs. Rend l'événement et ce qu'on y a pris.
    pub(crate) fn vider_le_manoir(&mut self, evt: Eid, gens: &[Pid], ok: bool) -> (Eid, i64) {
        let Some(c) = self.guilde(evt).and_then(|g| g.coup) else { return (evt, 0) };
        let (a, m) = (gens[0], self.lieux[c.lieu].proprietaire);
        if !ok { let e = self.rater_la_nuit(evt, gens); if self.alea.pct(40) && !self.joue(a) { self.arreter(a, m, Some(e)); } return (e, 0); }
        let n = self.payer(Bourse::Maison(m), Bourse::Personne(a), (self.maisons[m].or() / 3).min(60));
        let t = self.dire("guilde_coffre", Scene { a: Some(a), l: Some(c.lieu), mots: &[("n", or(n))], ..Default::default() });
        let acteurs: Vec<(Role, Pid)> = gens.iter().map(|&p| (Role::Acteur, p)).collect();
        let e = self.evt(Genre::Guilde, c.lieu, 36, format!("Le coffre {} est vide", dl(c.lieu)), t, &acteurs, &[c.evt]);
        self.lier_maison(e, m);
        self.partager(gens, n);
        for &p in gens { self.pratiquer(p, Savoir::Discretion, 200); }
        self.se_faire_oublier(evt);
        (e, n)
    }

    /// Une planche, un chien, une chandelle.
    pub(crate) fn rater_la_nuit(&mut self, evt: Eid, gens: &[Pid]) -> Eid {
        let Some(c) = self.guilde(evt).and_then(|g| g.coup) else { return evt };
        let t = self.dire("guilde_rate", Scene { a: Some(gens[0]), l: Some(c.lieu), ..Default::default() });
        let acteurs: Vec<(Role, Pid)> = gens.iter().map(|&p| (Role::Acteur, p)).collect();
        let e = self.evt(Genre::Guilde, c.lieu, 24, format!("Une mauvaise nuit {}", al(c.lieu)), t, &acteurs, &[c.evt]);
        self.lier_maison(e, self.lieux[c.lieu].proprietaire);
        for &p in gens { if !self.joue(p) { self.mettre_a_prix(p, e, 8); } }
        self.se_faire_oublier(evt);
        e
    }

    /// La grille s'ouvre, et ce n'est pas le geôlier.
    pub(crate) fn ouvrir_la_grille(&mut self, evt: Eid, a: Pid, p: Pid) -> Eid {
        let Some((c, k)) = self.guilde(evt).and_then(|g| g.coup).zip(self.captif(p).copied()) else { return evt };
        self.delivrer(a, p, k.lieu, k.evt);
        let e = self.evts.len() - 1;
        self.evts[e].causes.push(c.evt);
        self.retenir(p, a, 60, e, "une grille ouverte de nuit".into());
        self.relacher(p);
        self.mettre_a_prix(p, e, 8);
        self.se_faire_oublier(evt);
        e
    }

    // ---------- La route ----------

    /// Une charrette bâchée, des lances, et un arbre en travers.
    pub(crate) fn arreter_le_convoi(&mut self, evt: Eid, gens: &[Pid], garde: &[Pid]) -> (Eid, Champ) {
        let (c, l) = { let g = self.guilde(evt).unwrap(); (g.coup.unwrap(), g.lieu) };
        let m = self.lieux[l].proprietaire;
        let t = self.dire("guilde_convoi", Scene { a: Some(gens[0]), l: Some(l), ..Default::default() });
        let acteurs: Vec<(Role, Pid)> = gens.iter().chain(garde).map(|&p| (Role::Acteur, p)).collect();
        let e = self.evt(Genre::Guilde, l, 36, format!("L'impôt {} n'arrive pas", dl(l)), t, &acteurs, &[c.evt]);
        self.lier_maison(e, m);
        (e, Champ { motif: Motif::Convoi(evt), evt: e, lieu: l, maisons: [m, m], camps: [gens.to_vec(), garde.to_vec()], mien: 0 })
    }

    /// Le bruit retombe. Il y a de l'or par terre, ou des chapeaux.
    pub(crate) fn partager_le_convoi(&mut self, evt: Eid, e: Eid, gens: &[Pid], garde: &[Pid], gagne: bool) -> i64 {
        let l = self.evts[e].lieu;
        let m = self.lieux[l].proprietaire;
        let vifs = |w: &Monde, v: &[Pid]| v.iter().copied().filter(|&p| w.vivant(p)).collect::<Vec<_>>();
        let (gens, garde) = (vifs(self, gens), vifs(self, garde));
        self.se_faire_oublier(evt);
        if !gagne || gens.is_empty() {
            let t = self.dire("guilde_convoi_passe", Scene { a: gens.first().copied().or(garde.first().copied()), l: Some(l), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {t}"));
            for &p in &gens { if !self.joue(p) { self.mettre_a_prix(p, e, 10); } }
            if let Some(&p) = gens.iter().find(|&&p| !self.joue(p) && !self.suite.contains(&p)).filter(|_| self.alea.pct(55)) { self.arreter(p, m, Some(e)); }
            return 0;
        }
        let n = self.payer(Bourse::Maison(m), Bourse::Personne(gens[0]), (self.maisons[m].or() / 3).min(50));
        let t = self.dire("guilde_convoi_pris", Scene { a: Some(gens[0]), l: Some(l), mots: &[("n", or(n))], ..Default::default() });
        self.evts[e].texte.push_str(&format!(" {t}"));
        self.partager(&gens, n);
        for &p in &garde { self.retenir(p, gens[0], -30, e, "une charrette perdue, et des semaines à en rire".into()); }
        if self.alea.pct(50) { for &p in &gens { if !self.joue(p) { self.mettre_a_prix(p, e, 10); } } }
        if let Some(d) = self.decideur(m) { self.retenir(d, gens[0], -30, e, "l'impôt d'une année, volé sur une route".into()); }
        n
    }
    pub(crate) fn finir_le_convoi(&mut self, c: &Champ, evt: Eid, vainqueur: usize) { self.partager_le_convoi(evt, c.evt, &c.camps[0], &c.camps[1], vainqueur == 0); }

    // ---------- Vendus ----------

    /// Des chandelles s'allument toutes en même temps. `gens` : ceux qui sont venus.
    pub(crate) fn fermer_le_piege(&mut self, evt: Eid, gens: &[Pid]) -> Option<Eid> {
        let c = self.guilde(evt).and_then(|g| g.coup)?;
        let ((x, vente), m) = (c.vendu?, self.lieux[c.lieu].proprietaire);
        let a = gens[0];
        let t = self.dire("guilde_piege", Scene { a: Some(a), l: Some(c.lieu), ..Default::default() });
        let acteurs: Vec<(Role, Pid)> = gens.iter().map(|&p| (Role::Acteur, p)).collect();
        let e = self.evt(Genre::Guilde, c.lieu, 34, format!("On les attendait {}", al(c.lieu)), t, &acteurs, &[c.evt, vente]);
        self.lier_maison(e, m);
        self.se_faire_oublier(evt);
        for &p in gens { if !self.joue(p) { self.mettre_a_prix(p, e, 8); if self.alea.pct(55) { self.arreter(p, m, Some(e)); } } }
        // On recompte qui savait. Cela ne prend pas longtemps.
        if self.vivant(x) && self.alea.pct(65) {
            let reste: Vec<Pid> = self.guilde(evt).map_or(vec![], |g| g.gens.iter().copied().filter(|&p| p != x && self.vivant(p)).collect());
            let Some(&p) = reste.first() else { return Some(e) };
            let t = self.dire("guilde_traitre", Scene { a: Some(p), b: Some(x), l: Some(c.lieu), ..Default::default() });
            let e = self.evt(Genre::Guilde, self.guilde(evt).map_or(c.lieu, |g| g.lieu), 22, format!("La guilde sait qui a parlé : {}", tp(x)), t, &[(Role::Acteur, p), (Role::Evoque, x)], &[e, vente]);
            for &p in &reste { self.retenir(p, x, -70, e, "un nom vendu à l'intendant, contre une poignée d'or".into()); }
            self.reputer(x, Renom::Parjure, 35, e);
            if let Some(g) = self.guilde_mut(evt) { g.gens.retain(|&p| p != x); }
        }
        Some(e)
    }
}
