//! Les hors-la-loi : une tête mise à prix, ceux que la somme fait lever de table, le cachot, et les bandes dans les bois.

use super::*;

/// En dessous, on en parle au marché ; au-dessus, on l'affiche.
pub(crate) const AFFICHE: i64 = 15;
/// À partir de là, quelqu'un se dit que cela vaut le voyage.
const TENTANT: i64 = 20;
/// Au-delà, on se fait remarquer.
const BANDE: usize = 5;
/// Ce que verse un village pour qu'on nettoie sa route : quelques jours de champs au moins, car on peut y rester. Un village riche paie le double.
const PRIME: (i64, i64) = (15, 30);

impl Monde {
    pub fn tete_de(&self, p: Pid) -> Option<&Tete> { self.tetes.iter().find(|t| t.qui == p) }
    /// Ce que vaut la tête de p, mort ou vif. Vif, surtout.
    pub fn prix_de_sa_tete(&self, p: Pid) -> i64 { self.tete_de(p).map_or(0, |t| t.somme) }
    pub fn captif(&self, p: Pid) -> Option<&Captif> { self.captifs.iter().find(|k| k.qui == p) }
    pub fn bande_de(&self, p: Pid) -> Option<&Bande> { self.bandes.iter().find(|b| b.gens.contains(&p)) }
    pub fn bande_sur(&self, a: Lid, b: Lid) -> Option<&Bande> { self.bandes.iter().find(|k| k.entre == (a.min(b), a.max(b))) }
    /// Avec une bande, de gré ou de force.
    pub fn dans_les_bois(&self, p: Pid) -> bool { self.captif(p).is_some_and(|k| k.brigands) || self.bande_de(p).is_some() || self.en_mer(p) }
    /// Dans un cachot ou dans les bois : on ne le croise plus au village.
    pub fn a_l_ecart(&self, p: Pid) -> bool { self.captif(p).is_some() || self.bande_de(p).is_some() || self.en_mer(p) }
    /// La chronique peut-elle décider pour p, et p est-il libre d'agir ?
    pub(crate) fn disponible(&self, p: Pid) -> bool { self.vivant(p) && self.adulte(p) && !self.joue(p) && !self.suite.contains(&p) && !self.a_l_ecart(p) }
    /// Quelqu'un au hasard. Seul son sceau compte : un inconnu de plus dans la liste ne change le choix que si c'est lui qu'on choisit.
    pub(super) fn tirer(&mut self, v: &[Pid]) -> Option<Pid> {
        if v.is_empty() { return None; }
        let sel = self.alea.brut();
        v.iter().copied().max_by_key(|&p| (crate::alea::brasser(sel ^ self.personnes[p].sceau), p))
    }
    /// Un lieu ou une maison au hasard, de la même façon.
    pub(super) fn elire(&mut self, v: &[usize]) -> Option<usize> { if v.is_empty() { None } else { Some(*self.alea.elire(v)) } }

    /// Ce que le village l promet pour une route libre.
    pub(crate) fn prix_d_une_prime(&self, l: Lid) -> i64 { (self.lieux[l].or() / 8).clamp(PRIME.0, PRIME.1) }
    /// Qui chasse une bande trouve ce qu'elle avait enterré.
    pub(crate) fn vider_la_cachette(&mut self, a: Pid, gens: &[Pid]) -> i64 {
        gens.iter().map(|&g| { let n = self.solde(Bourse::Cache(g)); self.payer(Bourse::Cache(g), Bourse::Personne(a), n) }).sum()
    }

    /// Un crime de plus. Passé un certain prix, on le crie sur les places.
    pub(crate) fn mettre_a_prix(&mut self, p: Pid, crime: Eid, n: i64) {
        if self.endosser(p, n) { return; }
        let l = self.evts[crime].lieu;
        let avant = self.prix_de_sa_tete(p);
        let somme = (avant + n).min(150);
        self.tetes.retain(|t| t.qui != p);
        self.tetes.push(Tete { qui: p, somme, evt: crime, par: self.lieux[l].proprietaire, depuis: self.date });
        if avant >= AFFICHE || somme < AFFICHE { return; }
        let t = self.dire("tete_a_prix", Scene { a: Some(p), l: Some(l), mots: &[("n", somme.to_string())], ..Default::default() });
        let e = self.evt(Genre::Proces, l, 24, format!("La tête {} mise à prix", dp(p)), t, &[(Role::Evoque, p)], &[crime]);
        self.lier_maison(e, self.lieux[l].proprietaire);
        if let Some(t) = self.tetes.last_mut() { t.evt = e; }
    }
    /// La somme est payée, ou la peine purgée.
    pub(crate) fn solder_sa_tete(&mut self, p: Pid, l: Lid) {
        let Some(k) = self.tete_de(p).copied() else { return };
        self.tetes.retain(|t| t.qui != p);
        if self.joue(p) { self.visites.retain(|v| !matches!(v.affaire, Affaire::Prime | Affaire::Justice)); }
        let t = self.dire("tete_soldee", Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evt(Genre::Proces, l, 14, format!("{} a payé sa dette", tp(p)), t, &[(Role::Evoque, p)], &[k.evt]);
    }

    /// p vide les poches de b, sous la menace.
    pub(crate) fn detrousser(&mut self, p: Pid, b: Pid, l: Lid, resiste: bool) -> Eid {
        let t = self.dire(if resiste { "detrousser_rate" } else { "detrousser" }, Scene { a: Some(p), b: Some(b), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Affront, l, 16 + self.rang(b) * 6, format!("{} détrousse {}", tp(p), tp(b)), t, &[(Role::Acteur, p), (Role::Victime, b)], &[]);
        self.retenir(b, p, -35, e, "une bourse volée".into());
        e
    }
    /// Un vol de nuit. Sans témoin, personne ne saura jamais que c'était p.
    pub(crate) fn voler(&mut self, p: Pid, l: Lid, chez: &str, victimes: &[Pid], vu: bool) -> Eid {
        let t = self.dire(if vu { "vol_vu" } else { "vol" }, Scene { a: Some(p), l: Some(l), mots: &[("chez", chez.into())], ..Default::default() });
        let mut acteurs = vec![(Role::Acteur, p)];
        acteurs.extend(victimes.iter().map(|&v| (Role::Victime, v)));
        let e = self.evt(Genre::Affront, l, 14, format!("Un vol {}", al(l)), t, &acteurs, &[]);
        if vu { for &v in victimes { self.retenir(v, p, -40, e, "une porte forcée en pleine nuit".into()); } }
        e
    }

    /// Chaque mois : le prix d'une tête s'oublie lentement, ou fait lever quelqu'un.
    pub(super) fn traquer(&mut self) {
        for mut t in self.tetes.clone() {
            if !self.vivant(t.qui) { self.tetes.retain(|x| x.qui != t.qui); continue; }
            if self.date - t.depuis >= 12 {
                t.somme -= 1;
                if t.somme <= 0 { self.tetes.retain(|x| x.qui != t.qui); continue; }
                if let Some(x) = self.tetes.iter_mut().find(|x| x.qui == t.qui) { x.somme = t.somme; }
            }
            if !self.joue(t.qui) { if !self.suite.contains(&t.qui) && self.captif(t.qui).is_none() { self.poursuivre_un_habitant(t); } continue; }
            if t.somme < TENTANT || self.visites.iter().any(|v| v.affaire == Affaire::Prime) || !self.alea.pct((4 + t.somme as i32 / 6).min(20)) { continue; }
            if let Some(q) = self.chasseur(&t) { self.aller_trouver(q, Affaire::Prime, t.evt); }
        }
    }

    /// Quelqu'un que la somme fait lever de table.
    fn chasseur(&mut self, t: &Tete) -> Option<Pid> {
        let mut v: Vec<Pid> = self.vivants.iter().copied().filter(|&p| {
            let q = &self.personnes[p];
            p != t.qui && self.disponible(p) && self.age(p) < 50 && q.maison.is_none() && q.metier != Metier::Pretre && q.traits.courage > 55 && q.traits.armes >= 25 && self.tete_de(p).is_none() && self.proche(p, t.qui) < 2 && self.opinion(p, t.qui) < 25 && self.date - q.derniere_action > 6
        }).collect();
        v.sort_by_key(|&p| (std::cmp::Reverse(self.personnes[p].traits.armes), p));
        v.truncate(6);
        let q = self.tirer(&v)?;
        self.personnes[q].derniere_action = self.date;
        Some(q)
    }

    /// Un habitant dont la tête a un prix : il paie, on le prend, il file dans les bois, ou quelqu'un vient le chercher.
    fn poursuivre_un_habitant(&mut self, t: Tete) {
        let (p, l) = (t.qui, self.personnes[t.qui].lieu);
        if self.masque_de(p).is_some() || self.asile_de(p).is_some() { return; }
        let dans_les_bois = self.bande_de(p).is_some();
        if !dans_les_bois && self.personnes[p].or() >= t.somme + 3 && self.alea.pct(12) {
            self.payer(Bourse::Personne(p), Bourse::Maison(t.par), t.somme);
            return self.solder_sa_tete(p, l);
        }
        if !dans_les_bois && t.somme >= 6 && self.alea.pct(12) && self.disparaitre(p, t.evt) { return; }
        if !dans_les_bois && t.somme >= AFFICHE {
            let gardes = self.par_lieu[l].iter().any(|&q| q != p && self.adulte(q) && self.personnes[q].metier == Metier::Chevalier && self.captif(q).is_none());
            let vu = ((20 + t.somme as i32).min(75) - self.savoir(p, Savoir::Discretion) / 3).max(5) / 6;
            if gardes && self.alea.pct(vu) { return self.arreter(p, t.par, Some(t.evt)); }
            if t.somme >= TENTANT && self.personnes[p].metier != Metier::Pretre && self.alea.pct(9) { return self.gagner_les_bois(p); }
        }
        if t.somme < TENTANT || !self.alea.pct((4 + t.somme as i32 / 6).min(20) / 3) { return; }
        let Some(q) = self.chasseur(&t) else { return };
        let e = self.se_presenter(&[q], p, l, Affaire::Prime, Some(t.evt));
        if self.semer_au_galop(p, e) { return; }
        let appui = self.bande_de(p).map_or(0, |b| b.gens.len() as i32 - 1) * 14;
        if self.l_emporte(q, p, -appui) {
            if self.alea.pct(65) { self.livrer(q, p, l, Some(e)); return self.arreter(p, t.par, Some(e)); }
            self.tuer_en_rixe(q, p, e, false, &[]);
            self.payer(Bourse::Maison(t.par), Bourse::Personne(q), t.somme / 2);
        } else if self.alea.pct(35) { self.tuer_en_rixe(p, q, e, true, &[]); } else { self.completer_rixe(e, "rixe_chute", p, q); self.retenir(q, p, -30, e, "une prime manquée".into()); }
    }

    // ---------- Le cachot, et ceux qu'on garde dans les bois ----------

    /// p est jeté au cachot de la maison m.
    pub(super) fn arreter(&mut self, p: Pid, m: Mid, cause: Option<Eid>) {
        let Some(d) = self.decideur(m).filter(|&d| self.active(m) && d != p) else { return };
        // On n'arrête personne devant un autel. Celui qui l'ose passe par `violer_l_asile`.
        if self.captif(p).is_some() || !self.vivant(p) || self.asile_de(p).is_some() { return; }
        let (siege, chez, tete) = (self.maisons[m].siege, self.personnes[p].lieu, self.prix_de_sa_tete(p));
        let (mois, somme) = if self.a_du_sang_sur_les_mains(p) { (18, 40) } else { (4, 12) };
        self.quitter_les_bois(p);
        let mois = mois.max((tete / 4).min(24) as i32);
        // Pour un long crime, on creuse.
        let mine = if self.personnes[p].maison.is_none() && (mois >= mine::FORCAT || self.alea.pct(60)) { self.mine_pour(m) } else { None };
        let mois = if mine.is_some() { (mois * 2).clamp(18, 48) } else { mois };
        let evt = match mine { Some(l) => self.envoyer_a_la_mine(p, m, l, cause), None => self.emprisonner(p, m, siege, cause) };
        let siege = mine.unwrap_or(siege);
        self.placer(p, siege);
        self.captifs.push(Captif { qui: p, par: d, brigands: false, mine: mine.is_some(), mois, somme: somme.max(tete), evt, lieu: siege, chez });
    }

    pub(super) fn relacher(&mut self, p: Pid) {
        let Some(k) = self.captif(p).copied() else { return };
        self.captifs.retain(|x| x.qui != p);
        if self.vivant(p) && self.personnes[p].lieu == k.lieu { self.placer(p, k.chez); }
    }

    /// Chaque mois : la peine avance, les proches paient, un ami vient de nuit, ou la corde cède.
    pub(super) fn vie_des_geoles(&mut self) {
        for mut k in self.captifs.clone() {
            self.des_de("vie_des_geoles", k.qui);
            let p = k.qui;
            // Exilé, marié ailleurs, ou gardé par quelqu'un qui n'est plus là : plus rien ne le retient.
            if !self.vivant(p) || self.personnes[p].lieu != k.lieu || k.brigands && self.bande_de(k.par).is_none() { self.relacher(p); continue; }
            k.mois -= 1;
            // Le seigneur est mort : ses clés passent à qui décide après lui. Si c'est le prisonnier, il sort.
            if !self.vivant(k.par) { if let Some(d) = self.decideur(self.lieux[k.lieu].proprietaire) { if d == p { self.relacher(p); continue; } k.par = d; } }
            if let Some(x) = self.captifs.iter_mut().find(|x| x.qui == p) { (x.mois, x.par) = (k.mois, k.par); }
            let t = self.personnes[p].traits;
            if k.mois <= 0 {
                self.relacher(p);
                if !k.brigands { self.solder_sa_tete(p, k.lieu); continue; }
                // Six mois à se battre pour eux. Certains y prennent goût.
                let a = &mut self.personnes[p].traits.armes;
                *a = (*a + 8).min(100);
                let place = self.bande_de(k.par).filter(|b| b.gens.len() < BANDE).map(|b| b.evt);
                if let Some(b) = place.filter(|_| self.personnes[p].maison.is_none() && t.honneur < 45 && self.personnes[p].metier != Metier::Pretre) { self.rejoindre(p, b); }
                continue;
            }
            let caisse = if k.brigands { Bourse::Personne(k.par) } else { Bourse::Maison(self.lieux[k.lieu].proprietaire) };
            let mut proches: Vec<Pid> = self.parente(p).into_iter().filter(|&q| self.proche(p, q) >= 2 && self.disponible(q)).collect();
            proches.extend(self.ami_de(p, |q| self.disponible(q)));
            let bourse = match self.personnes[p].maison {
                Some(m) if self.maisons[m].or() >= k.somme => self.decideur(m).filter(|&d| d != p).map(|d| (d, Bourse::Maison(m))),
                _ => proches
                    .iter()
                    .copied()
                    .filter(|&q| self.personnes[q].or() >= k.somme && self.opinion(q, p) > 0)
                    .max_by_key(|&q| (self.personnes[q].or(), q))
                    .map(|q| (q, Bourse::Personne(q))),
            };
            if let Some((q, b)) = bourse.filter(|_| self.alea.pct(22)) {
                self.payer(b, caisse, k.somme);
                let s = self.dire("rancon", Scene { a: Some(q), b: Some(p), l: Some(k.lieu), mots: &[("n", k.somme.to_string())] });
                let e = self.evt(Genre::Reconciliation, k.lieu, 16 + self.rang(p) * 5, format!("{} rachète la liberté {}", tp(q), dp(p)), s, &[(Role::Acteur, q), (Role::Evoque, p)], &[k.evt]);
                self.retenir(p, q, 45, e, "une liberté rachetée".into());
                if !k.brigands { self.tetes.retain(|t| t.qui != p); }
                self.relacher(p);
                continue;
            }
            let brave = proches.into_iter().find(|&q| { let x = self.personnes[q].traits; x.courage > 62 && x.ruse.max(x.armes) > 55 && self.opinion(q, p) > 20 });
            if let Some(q) = brave.filter(|_| self.alea.pct(4)) {
                self.delivrer(q, p, k.lieu, k.evt);
                let e = self.evts.len() - 1;
                self.retenir(p, q, 60, e, "une grille ouverte de nuit".into());
                self.relacher(p);
            } else if k.brigands && self.personnes[p].traits.armes > 45 && t.courage > 55 && self.alea.pct(10) {
                self.defier(p, k.par, k.lieu, k.evt);
                let e = self.evts.len() - 1;
                if self.l_emporte(p, k.par, 0) { if self.alea.pct(25) { self.tuer_en_rixe(p, k.par, e, false, &[]); } else { self.completer_rixe(e, "rixe_chute", p, k.par); } self.relacher(p); } else { self.completer_rixe(e, "rixe_chute", k.par, p); }
            } else if self.alea.pct((20 + t.ruse / 3 + self.savoir(p, Savoir::Discretion) / 2) / 9) {
                self.s_evader(p, k.par, k.lieu, k.evt);
                self.pratiquer(p, Savoir::Discretion, 180);
                self.relacher(p);
                if !k.brigands && self.personnes[p].maison.is_none() { self.mettre_a_prix(p, self.evts.len() - 1, 10); }
            }
        }
    }

    // ---------- Les bandes ----------

    pub(super) fn quitter_les_bois(&mut self, p: Pid) {
        for b in &mut self.bandes { b.gens.retain(|&q| q != p); }
        self.bandes.retain(|b| !b.gens.is_empty());
    }
    fn rejoindre(&mut self, p: Pid, bande: Eid) {
        let Some(b) = self.bandes.iter().find(|b| b.evt == bande) else { return };
        // Son chef a pu mourir ce mois-ci : on suit le premier encore debout.
        let Some(chef) = b.gens.iter().copied().find(|&q| self.vivant(q)) else { return };
        let l = self.personnes[p].lieu;
        self.accompagner(p, chef, l);
        if let Some(b) = self.bandes.iter_mut().find(|b| b.evt == bande) { b.gens.push(p); }
    }

    /// p disparaît au bord d'une route, et enterre ce qu'il a.
    pub(super) fn gagner_les_bois(&mut self, p: Pid) {
        let l = self.personnes[p].lieu;
        let voisins: Vec<Lid> = self.lieux[l].voisins.iter().copied().filter(|&v| self.etape(l, v) == v).collect();
        if self.lieux[l].hameau.is_some() || voisins.is_empty() { return; }
        let vers = *self.alea.elire(&voisins);
        if let Some((evt, n)) = self.bande_sur(l, vers).map(|b| (b.evt, b.gens.len())) { if n < BANDE { self.rejoindre(p, evt); } return; }
        self.prendre_le_maquis(p, l, vers);
        let or = self.personnes[p].or();
        self.payer(Bourse::Personne(p), Bourse::Cache(p), or / 2);
        self.bandes.push(Bande { gens: vec![p], entre: (l.min(vers), l.max(vers)), evt: self.evts.len() - 1, depuis: self.date });
    }

    /// Chaque mois : on recrute, on guette la route, on se dispute, on se lasse. Et parfois, un village paie pour en finir.
    pub(super) fn vie_des_bandes(&mut self) {
        for evt in self.bandes.iter().map(|b| b.evt).collect::<Vec<_>>() {
            self.des_sur("vie_des_bandes", evt);
            let Some(k) = self.bandes.iter().position(|b| b.evt == evt) else { continue };
            let gens: Vec<Pid> = self.bandes[k].gens.iter().copied().filter(|&p| self.vivant(p) && self.captif(p).is_none() && self.personnes[p].maison.is_none() && !self.joue(p) && !self.suite.contains(&p)).collect();
            self.bandes[k].gens = gens.clone();
            if gens.is_empty() { self.bandes.remove(k); continue; }
            let ((a, b), depuis, chef) = (self.bandes[k].entre, self.bandes[k].depuis, gens[0]);
            let ici = if self.alea.pct(50) { a } else { b };
            if gens.len() < BANDE && self.alea.pct(10) {
                let v: Vec<Pid> = self.par_lieu[ici]
                    .iter()
                    .copied()
                    .filter(|&p| {
                        let q = &self.personnes[p];
                        self.disponible(p)
                            && self.age(p) < 45
                            && q.maison.is_none()
                            && q.or() < 6
                            && q.traits.honneur < 42
                            && q.traits.courage > 48
                            && !matches!(q.metier, Metier::Pretre | Metier::Chevalier)
                            && self.opinion(p, chef) > -10
                            && !q.enfants.iter().any(|&e| self.vivant(e) && self.age(e) < 14)
                    })
                    .collect();
                if let Some(q) = self.tirer(&v) { self.rejoindre(q, evt); }
            }
            if gens.len() >= 2 && self.alea.pct(3) {
                let (x, y) = (gens[self.alea.entre(0, gens.len() as i64 - 1) as usize], gens[self.alea.entre(0, gens.len() as i64 - 1) as usize]);
                if x != y { if self.opinion(x, y) >= 0 && self.alea.pct(60) { self.fraterniser(x, y); } else { let pour = self.alea.pct(50); let e = self.trancher_dispute(chef, x, y, ici, pour); self.retenir(y, x, -20, e, "une dispute autour du feu".into()); } }
            }
            if self.alea.pct(16) { self.guetter_la_route(evt, ici); }
            else if self.date - depuis > 5 && self.lieux[ici].or() >= PRIME.0 && self.alea.pct(9) { self.payer_une_prime(evt, ici, if ici == a { b } else { a }); }
            else if self.date - depuis > 30 && self.alea.pct(5) {
                let t = self.dire("bande_dissoute", Scene { a: Some(chef), l: Some(ici), ..Default::default() });
                self.evt(Genre::Reconciliation, ici, 14, format!("La bande {} se disperse", dp(chef)), t, &[(Role::Acteur, chef)], &[evt]);
                for &p in &gens { let n = self.personnes[p].cache(); self.payer(Bourse::Cache(p), Bourse::Personne(p), n); }
                self.bandes.retain(|b| b.evt != evt);
            }
        }
    }

    /// Un voyageur, une bourse, et plusieurs bâtons.
    fn guetter_la_route(&mut self, evt: Eid, l: Lid) {
        let Some(gens) = self.bandes.iter().find(|b| b.evt == evt).map(|b| b.gens.iter().copied().filter(|&p| self.vivant(p) && self.captif(p).is_none()).collect::<Vec<_>>()).filter(|v| !v.is_empty()) else { return };
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.age(p) < 65 && self.rang(p) < 3 && (self.personnes[p].or() > 3 || self.rang(p) == 2) && gens.iter().all(|&g| self.proche(g, p) < 2)).collect();
        // Un cheval se voit de loin, et se revend bien.
        let montes: Vec<Pid> = v.iter().copied().filter(|&p| self.bete_de(p, Betail::Cheval).is_some()).collect();
        let v = if self.alea.pct(35) && !montes.is_empty() { montes } else { v };
        if let Some(v) = self.tirer(&v) { self.tomber_sur(evt, v, l); }
    }

    /// La bande arrête v. Rend vrai si v passe sans rien laisser.
    pub(super) fn tomber_sur(&mut self, evt: Eid, v: Pid, l: Lid) -> bool {
        let Some(gens) = self.bandes.iter().find(|b| b.evt == evt).map(|b| b.gens.iter().copied().filter(|&p| self.vivant(p) && self.captif(p).is_none()).collect::<Vec<_>>()).filter(|v| !v.is_empty()) else { return true };
        let chef = gens[0];
        let presents = &gens[..gens.len().min(4)];
        let e = self.se_presenter(presents, v, l, Affaire::Piller, Some(evt));
        if self.semer_au_galop(v, e) { return true; }
        let noble = self.personnes[v].maison.is_some();
        let sauveur: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != v && self.disponible(q) && self.personnes[q].traits.courage > 68 && self.personnes[q].traits.honneur > 45 && !gens.contains(&q)).collect();
        let sauveur = if self.alea.pct(14) { self.tirer(&sauveur) } else { None };
        let appui = sauveur.map_or(0, |q| self.vigueur(q) * 2 / 3 + 10) - 12 * (presents.len() as i32 - 1);
        // Seul contre plusieurs, on cherche l'endroit où ils ne viendront qu'un par un. Eux cherchent son dos.
        let brave = self.personnes[v].traits.courage > 50;
        let (dos, derriere) = (brave && presents.len() > 1 && self.crier_aux_siens(v) == Some("cri_passage"), brave && presents.len() > 1 && self.crier_aux_siens(chef) == Some("cri_derriere"));
        let appui = appui + if dos { 10 * (presents.len() as i32 - 1) } else { 0 } - if derriere { 10 } else { 0 };
        if brave && self.l_emporte(v, chef, appui) {
            if dos { self.completer_rixe(e, "cri_seul", v, chef); }
            if let Some(q) = sauveur { self.defendre(q, v, e); }
            let t = self.personnes[chef].traits;
            if presents.len() > 1 && self.alea.pct((t.ruse + t.compassion) / 4) { self.completer_rixe(e, "cri_repli", chef, v); self.reputer(v, Renom::Brave, 15, e); return true; }
            if self.alea.pct(12) { self.tuer_en_rixe(v, chef, e, false, &[]); } else { self.completer_rixe(e, "rixe_chute", v, chef); self.reputer(v, Renom::Brave, 15, e); }
            return true;
        }
        if derriere { self.completer_rixe(e, "cri_derriere", chef, v); }
        let or = self.personnes[v].or();
        let n = self.payer(Bourse::Personne(v), Bourse::Personne(chef), or);
        for &g in &gens[1..] { self.payer(Bourse::Personne(chef), Bourse::Personne(g), n / gens.len() as i64); }
        self.retenir(v, chef, -35, e, "une bourse volée".into());
        if let Some(a) = self.bete_de(v, Betail::Cheval) { self.prendre_le_cheval(chef, a, l, &[e]); }
        self.mettre_a_prix(chef, e, 6 + 4 * noble as i64);
        if self.personnes[v].traits.courage > 60 && self.alea.pct(6) { self.tuer_en_rixe(chef, v, e, true, &[]); }
        else if (noble || n >= 12) && self.alea.pct(30) {
            let k = self.enlever(chef, v, l, Some(e));
            self.captifs.push(Captif { qui: v, par: chef, brigands: true, mine: false, mois: 6, somme: if noble { 30 } else { 12 }, evt: k, lieu: l, chez: l });
        } else if self.alea.pct(20) { self.apres_les_coups(chef, v, l, e); }
        false
    }

    /// Le village met de l'or sur la table. Quelqu'un le ramasse, avec un ami s'il en a un.
    fn payer_une_prime(&mut self, evt: Eid, l: Lid, vers: Lid) {
        let Some(gens) = self.bandes.iter().find(|b| b.evt == evt).map(|b| b.gens.clone()) else { return };
        let v: Vec<Pid> = self.par_lieu[l]
            .iter()
            .copied()
            .filter(|&p| {
                let t = self.personnes[p].traits;
                self.disponible(p)
                    && self.age(p) < 55
                    && self.personnes[p].maison.is_none()
                    && t.courage > 58
                    && self.vigueur(p) >= 48
                    && self.tete_de(p).is_none()
                    && gens.iter().all(|&g| self.proche(p, g) < 2)
            })
            .collect();
        let Some(a) = self.tirer(&v) else { return };
        let ami = v.iter().copied().filter(|&q| q != a && self.opinion(q, a) > 0).max_by_key(|&q| (self.opinion(q, a), q));
        if let Some(q) = ami { self.accompagner(q, a, l); }
        let nous: Vec<Pid> = [Some(a), ami].into_iter().flatten().collect();
        self.deloger(&nous, evt, l, vers);
    }

    /// x livre p au maître des lieux, qui paie ce qu'il peut.
    pub(crate) fn livrer(&mut self, x: Pid, p: Pid, l: Lid, cause: Option<Eid>) {
        let Some(k) = self.tete_de(p).copied() else { return };
        let n = self.payer(Bourse::Maison(k.par), Bourse::Personne(x), k.somme);
        let t = self.dire("livrer", Scene { a: Some(x), b: Some(p), l: Some(l), mots: &[("n", n.to_string())] });
        let causes: Vec<Eid> = cause.into_iter().chain([k.evt]).collect();
        let e = self.evt(Genre::Proces, l, 24, format!("{} livre {}", tp(x), tp(p)), t, &[(Role::Acteur, x), (Role::Evoque, p)], &causes);
        self.reputer(x, Renom::Brave, 20, e);
    }

    /// p plante sa tente là où personne ne passe.
    pub(crate) fn prendre_le_maquis(&mut self, p: Pid, l: Lid, vers: Lid) {
        let t = self.dire("maquis", Scene { a: Some(p), l: Some(l), mots: &[("vers", dl(vers))], ..Default::default() });
        let causes: Vec<Eid> = self.tete_de(p).map(|t| t.evt).into_iter().collect();
        self.evt(Genre::Fondation, l, 14, format!("{} prend le maquis", tp(p)), t, &[(Role::Acteur, p)], &causes);
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Le seigneur meurt, sa geôle reste : la clé passe à qui décide après lui, et personne n'échappe à un mort.
    #[test]
    fn la_cle_passe_a_l_heritier() {
        let mut w = crate::sim::creer(Config { graine: 10, annees: 30, population: 500 });
        w.avancer(24);
        let m = (0..w.maisons.len()).find(|&m| w.active(m) && w.decideur(m).is_some() && w.par_maison[m].iter().filter(|&&p| w.adulte(p)).count() > 2).unwrap();
        let (seigneur, siege) = (w.decideur(m).unwrap(), w.maisons[m].siege);
        let p = w.vivants.iter().copied().find(|&p| w.adulte(p) && w.personnes[p].maison.is_none() && w.captif(p).is_none() && w.asile_de(p).is_none()).unwrap();
        w.arreter(p, m, None);
        let k = w.captifs.iter_mut().find(|k| k.qui == p).unwrap();
        (k.mois, k.somme) = (40, 1_000_000);
        assert_eq!((k.par, w.lieux[k.lieu].proprietaire), (seigneur, m), "{siege}");
        let e = w.evt(Genre::Mort, siege, 10, "Une fièvre".into(), String::new(), &[(Role::Victime, seigneur)], &[]);
        w.mourir(seigneur, "une fièvre".into(), e);
        w.regler_successions();
        w.vie_des_geoles();
        let heritier = w.decideur(m).unwrap();
        assert!(heritier != seigneur && w.vivant(heritier));
        if let Some(k) = w.captif(p) { assert_eq!(k.par, heritier); }
        let depuis = w.personnes[p].evts.iter().filter(|&&x| x > e).any(|&x| w.evts[x].acteurs.contains(&(Role::Evoque, seigneur)));
        assert!(!depuis, "il a échappé à un mort");
    }
}
