//! Des gens sans terre qui prennent la route ensemble. Chacun a sa tâche, et la garde tant qu'il marche.

use super::*;

/// Combien marchent ensemble, au plus.
const COMPAGNIE: usize = 5;
/// Une compagnie de plus pour tant de personnes suivies.
const RARETE: usize = 160;

impl Monde {
    pub fn compagnie_de(&self, p: Pid) -> Option<&Compagnie> { self.compagnies.iter().find(|c| c.gens.iter().any(|g| g.0 == p)) }
    /// Ce que p fait le mieux, parmi ce que personne ne fait encore.
    pub(crate) fn emploi_pour(&self, p: Pid, pris: &[Emploi]) -> Emploi {
        let q = &self.personnes[p];
        let don = |e: Emploi| match e {
            Emploi::Garder => self.vigueur(p),
            Emploi::Chasser => self.savoir(p, Savoir::Tir) + if q.jet == Jet::Rien { 12 } else { 45 } + if self.lieux[q.lieu].terrain == Terrain::Foret { 15 } else { 0 },
            Emploi::Forger => self.savoir(p, Savoir::Forge) + if q.metier == Metier::Artisan { 20 } else { 0 },
            Emploi::Soigner => self.savoir(p, Savoir::Soins) + q.traits.compassion / 3,
            Emploi::Peiner => self.savoir(p, Savoir::Champs),
        };
        Emploi::TOUS.into_iter().max_by_key(|&e| (don(e) - if pris.contains(&e) { 60 } else { 0 }, std::cmp::Reverse(e))).unwrap()
    }

    /// Libre de tout quitter : ni conjoint, ni petits, ni maître.
    fn sans_attache(&self, p: Pid) -> bool {
        let q = &self.personnes[p];
        self.disponible(p) && self.age(p) < 45 && q.maison.is_none() && q.conjoint.is_none() && q.serment.is_none() && self.tete_de(p).is_none() && !self.est_garde(p)
            && self.compagnie_de(p).is_none() && !matches!(q.metier, Metier::Pretre) && !q.enfants.iter().any(|&e| self.vivant(e) && self.age(e) < 16) && !self.lieux.iter().any(|l| l.maitre() == Some(p))
    }

    pub(super) fn vie_des_compagnies(&mut self) {
        if self.date.rem_euclid(12) == 4 && self.compagnies.len() < self.vivants.len() / RARETE { self.fonder_une_compagnie(); }
        for evt in self.compagnies.iter().map(|c| c.evt).collect::<Vec<_>>() { self.des_sur("compagnies", evt); self.vivre_en_compagnie(evt); }
    }

    pub(super) fn fonder_une_compagnie(&mut self) {
        let v: Vec<Pid> = self.vivants.iter().copied().filter(|&p| self.sans_attache(p) && self.personnes[p].traits.courage > 58 && self.vigueur(p) >= 42).collect();
        let Some(a) = self.tirer(&v) else { return };
        let l = self.personnes[a].lieu;
        let mut v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| p != a && self.sans_attache(p) && self.personnes[p].traits.courage > 40 && self.opinion(p, a) >= 0).collect();
        v.sort_by_key(|&p| (std::cmp::Reverse(self.opinion(p, a) + self.vigueur(p) / 2), p));
        v.truncate(self.alea.entre(2, 3) as usize);
        if v.len() < 2 { return; }
        let mut gens: Vec<(Pid, Emploi)> = vec![];
        for p in std::iter::once(a).chain(v) { let pris: Vec<Emploi> = gens.iter().map(|g| g.1).collect(); gens.push((p, self.emploi_pour(p, &pris))); }
        let roles = gens[1..].iter().map(|g| format!("{} {}", tp(g.0), g.1.verbe())).collect::<Vec<_>>().join(", ");
        let t = self.dire("compagnie_fondee", Scene { a: Some(a), l: Some(l), mots: &[("r", roles)], ..Default::default() });
        let acteurs: Vec<_> = gens.iter().map(|g| (Role::Acteur, g.0)).collect();
        let evt = self.evt(Genre::Compagnie, l, 22, format!("{} prend la route avec les siens", tp(a)), t, &acteurs, &[]);
        self.compagnies.push(Compagnie { gens, evt, depuis: self.date, faits: 0, lames: false });
    }

    /// Un mois sur la route.
    fn vivre_en_compagnie(&mut self, evt: Eid) {
        if !self.serrer_les_rangs(evt) { return; }
        let c = self.compagnies.iter().find(|c| c.evt == evt).unwrap().clone();
        let (chef, mut l) = (c.gens[0].0, self.personnes[c.gens[0].0].lieu);
        // Sous contrat, on reste là où l'on est payé.
        let loue = self.contrat_de(chef).is_some();
        if !loue && self.date - c.depuis > 36 && self.alea.pct(if self.age(chef) > 48 { 8 } else { 1 }) { return self.poser_les_sacs(&c, l); }
        // La neige ferme les routes pour tout le monde.
        if !loue && self.alea.pct(14) && !(10..12).contains(&self.date.rem_euclid(12)) {
            let v: Vec<Lid> = self.lieux[l].voisins.clone();
            if !v.is_empty() {
                let vers = *self.alea.elire(&v);
                let barree = self.bande_sur(l, vers).map(|b| b.evt);
                if let Some(b) = barree { return self.se_heurter(&c, b, l, vers); }
                for g in &c.gens { self.placer(g.0, vers); }
                l = vers;
            }
        }
        for &(p, e) in &c.gens { self.tenir_son_emploi(p, e, l, evt); }
        // Le même feu, tous les soirs.
        if self.alea.pct(9) {
            let n = c.gens.len() as i64;
            let (x, y) = (c.gens[self.alea.entre(0, n - 1) as usize].0, c.gens[self.alea.entre(0, n - 1) as usize].0);
            if x == y { return; }
            if self.opinion(x, y) >= 0 && self.opinion(y, x) >= 0 && self.alea.pct(75) { self.fraterniser(x, y); return; }
            let pour = self.alea.pct(50);
            let d = self.trancher_dispute(chef, x, y, l, pour);
            self.retenir(y, x, -20, d, "une dispute autour du feu".into());
            if y != chef && self.alea.pct(35) {
                let t = self.dire("compagnie_quittee", Scene { a: Some(y), b: Some(x), l: Some(l), ..Default::default() });
                self.evt(Genre::Compagnie, l, 12, format!("{} quitte la compagnie {}", tp(y), dp(chef)), t, &[(Role::Acteur, y), (Role::Evoque, x)], &[d]);
                if let Some(c) = self.compagnies.iter_mut().find(|c| c.evt == evt) { c.gens.retain(|g| g.0 != y); }
            }
        }
        // Un mois de chasse ou de garde peut coûter son chef à la compagnie.
        if self.vivant(chef) && c.gens.len() < COMPAGNIE && self.alea.pct(10) {
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.sans_attache(p) && self.personnes[p].traits.courage > 45 && c.gens.iter().all(|g| self.opinion(p, g.0) > -10)).collect();
            if let Some(q) = self.tirer(&v) {
                let pris: Vec<Emploi> = c.gens.iter().map(|g| g.1).collect();
                let e = self.emploi_pour(q, &pris);
                self.accompagner(q, chef, l);
                if let Some(c) = self.compagnies.iter_mut().find(|c| c.evt == evt) { c.gens.push((q, e)); }
            }
        }
    }

    /// Les morts, les captifs, les mariés ne marchent plus. Faux s'il ne reste personne pour marcher.
    fn serrer_les_rangs(&mut self, evt: Eid) -> bool {
        let c = self.compagnies.iter().find(|c| c.evt == evt).unwrap().clone();
        let ancien = c.gens[0].0;
        let l = self.personnes[ancien].lieu;
        let reste: Vec<(Pid, Emploi)> = c.gens.iter().copied().filter(|&(p, _)| self.disponible(p) && self.personnes[p].maison.is_none() && self.personnes[p].conjoint.is_none() && self.personnes[p].lieu == l).collect();
        let debout: Vec<Pid> = reste.iter().map(|g| g.0).collect();
        for &(p, _) in &c.gens { if !self.vivant(p) && p != ancien && debout.contains(&ancien) { self.pleurer_un_compagnon(p, ancien, &debout); } }
        if reste.len() < 2 { self.compagnies.retain(|c| c.evt != evt); return false; }
        if reste[0].0 != ancien {
            let a = reste[0].0;
            let t = self.dire(if self.vivant(ancien) { "compagnie_sans_chef" } else { "compagnie_chef_mort" }, Scene { a: Some(a), b: Some(ancien), l: Some(l), ..Default::default() });
            let causes: Vec<Eid> = std::iter::once(evt).chain(self.personnes[ancien].evt_mort).collect();
            self.evt(Genre::Compagnie, l, 20, format!("{} mène la compagnie {}", tp(a), dp(ancien)), t, &[(Role::Acteur, a), (Role::Evoque, ancien)], &causes);
        }
        self.compagnies.iter_mut().find(|c| c.evt == evt).unwrap().gens = reste;
        true
    }

    /// Une bande barre la route. On ne fait pas demi-tour.
    fn se_heurter(&mut self, c: &Compagnie, bande: Eid, l: Lid, vers: Lid) {
        let nous: Vec<Pid> = c.gens.iter().map(|g| g.0).collect();
        if self.bandes.iter().find(|b| b.evt == bande).is_some_and(|b| b.gens.iter().any(|&g| nous.iter().any(|&p| self.proche(p, g) >= 2))) { return; }
        if self.deloger(&nous, bande, l, vers) { if let Some(k) = self.compagnies.iter_mut().find(|k| k.evt == c.evt) { k.faits += 1; } }
    }

    /// Ce que chacun fait de son mois, et ce que le village y gagne.
    fn tenir_son_emploi(&mut self, p: Pid, e: Emploi, l: Lid, evt: Eid) {
        if !self.vivant(p) { return; }
        let salaire = |w: &mut Monde, n: i64| if w.lieux[l].or() > 30 { w.payer(Bourse::Lieu(l), Bourse::Personne(p), n); };
        match e {
            Emploi::Garder => {
                if !self.alea.pct(5) { return; }
                let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| self.personnes[q].metier == Metier::Marchand && self.disponible(q) && self.compagnie_de(q).is_none() && self.personnes[q].or() >= 6).collect();
                let Some(q) = self.tirer(&v) else { return };
                self.payer(Bourse::Personne(q), Bourse::Personne(p), 3);
                self.mener_a_bon_port(p, q, l);
            }
            Emploi::Chasser => {
                if self.lieux[l].gibier < 15 || !self.alea.pct(35 + self.savoir(p, Savoir::Tir) / 2) { return; }
                self.lieux[l].gibier -= 3;
                self.pratiquer(p, Savoir::Tir, 60);
                if self.a_faim(l) {
                    self.lieux[l].grenier += 1;
                    if self.alea.pct(40) { self.bienfait(p, l, evt, "compagnie_nourrit", "partage sa chasse", "de la viande, une année de rien"); }
                } else { salaire(self, 1); if self.alea.pct(4) { self.bienfait(p, l, evt, "compagnie_chasse", "partage sa chasse", "un cerf pour tout le village"); } }
            }
            Emploi::Forger => { self.pratiquer(p, Savoir::Forge, 50); if self.alea.pct(50) { salaire(self, 1); } }
            Emploi::Peiner => { self.pratiquer(p, Savoir::Champs, 50); if self.alea.pct(40) { salaire(self, 1); } }
            Emploi::Soigner => {
                self.pratiquer(p, Savoir::Soins, 50);
                let peste = self.peste_ici(l).is_some();
                if self.alea.pct(if peste { 25 } else { 2 }) { self.bienfait(p, l, evt, if peste { "compagnie_peste" } else { "compagnie_soigne" }, "soigne ceux du village", "des soins, sans rien demander"); }
            }
        }
    }

    /// Un village n'oublie pas ceux qui se sont arrêtés.
    fn bienfait(&mut self, p: Pid, l: Lid, evt: Eid, cle: &'static str, verbe: &str, motif: &str) {
        let causes: Vec<Eid> = std::iter::once(evt).chain(self.lieux[l].malheur.filter(|_| matches!(cle, "compagnie_nourrit" | "compagnie_peste"))).collect();
        let t = self.dire(cle, Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Compagnie, l, 16, format!("{} {verbe}, {}", tp(p), al(l)), t, &[(Role::Acteur, p)], &causes);
        for q in self.par_lieu[l].clone() { if self.adulte(q) && self.alea.pct(25) { self.retenir(q, p, 14, e, motif.into()); } }
        if let Some(c) = self.compagnies.iter_mut().find(|c| c.evt == evt) { c.faits += 1; }
    }

    /// Un village où l'on s'arrête pour de bon.
    fn poser_les_sacs(&mut self, c: &Compagnie, l: Lid) {
        let chef = c.gens[0].0;
        let ans = ((self.date - c.depuis) / 12).to_string();
        let t = self.dire(if c.faits > 2 { "compagnie_finie_bien" } else { "compagnie_finie" }, Scene { a: Some(chef), l: Some(l), mots: &[("n", ans)], ..Default::default() });
        let acteurs: Vec<_> = c.gens.iter().map(|g| (Role::Acteur, g.0)).collect();
        self.evt(Genre::Compagnie, l, 18, format!("La compagnie {} pose ses sacs {}", dp(chef), al(l)), t, &acteurs, &[c.evt]);
        self.compagnies.retain(|k| k.evt != c.evt);
    }

    /// Ceux-ci vont chercher une bande dans les bois. Vrai si la route est libre après eux.
    pub(super) fn deloger(&mut self, nous: &[Pid], evt: Eid, l: Lid, vers: Lid) -> bool {
        let Some(gens) = self.bandes.iter().find(|b| b.evt == evt).map(|b| b.gens.iter().copied().filter(|&p| self.vivant(p) && self.captif(p).is_none()).collect::<Vec<_>>()).filter(|v| !v.is_empty()) else { return false };
        let (a, chef) = (nous[0], gens[0]);
        let e = self.agresser(a, chef);
        let force = |w: &Monde, v: &[Pid]| v.iter().map(|&p| 20 + w.vigueur(p)).sum::<i32>();
        // Un mot crié à temps vaut un homme de plus, des deux côtés.
        let cris = [a, chef].map(|p| self.crier_aux_siens(p));
        let cri = |k: usize| if cris[k].is_some() { 20 } else { 0 };
        let (x, y) = (force(self, nous) * (self.alea.i32(90, 170) + cri(0)), force(self, &gens) * (self.alea.i32(75, 125) + cri(1)));
        if let Some(cle) = cris[(x < y) as usize] { let (g, p) = if x >= y { (a, chef) } else { (chef, a) }; self.completer_rixe(e, cle, g, p); }
        if x >= y {
            let butin = self.vider_la_cachette(a, &gens);
            for &g in &gens {
                if self.alea.pct(28) { self.tuer_en_rixe(a, g, e, false, &[]); } else if self.alea.pct(50) { let m = self.lieux[l].proprietaire; self.arreter(g, m, Some(e)); }
            }
            self.bandes.retain(|b| b.evt != evt);
            let prime = self.prix_d_une_prime(l);
            let gain = self.payer(Bourse::Lieu(l), Bourse::Personne(a), prime) + butin;
            for &q in &nous[1..] { self.payer(Bourse::Personne(a), Bourse::Personne(q), gain / (2 * nous.len() as i64 - 1)); self.fraterniser(q, a); }
            self.nettoyer_la_route(a, l, vers, e);
            return true;
        }
        // Le meneur qui voit que c'est perdu, et qui le dit, ramène tout le monde.
        let t = self.personnes[a].traits;
        if self.alea.pct((t.ruse + t.compassion) / 4) { self.completer_rixe(e, "cri_repli", a, chef); for &q in &nous[1..] { self.retenir(q, a, 12, e, "un ordre donné à temps".into()); } return false; }
        self.completer_rixe(e, "rixe_chute", chef, a);
        for &q in &nous[1..] { if self.personnes[q].traits.courage < 65 && self.alea.pct(50) { self.abandonner(q, a, l); } }
        if self.alea.pct(35) { self.tuer_en_rixe(chef, a, e, false, &[]); for &q in &nous[1..] { self.pleurer_un_compagnon(a, q, &[]); } } else { self.apres_les_coups(chef, a, l, e); }
        false
    }
}
