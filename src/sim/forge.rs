//! Du minerai à la lame : qui porte du fer, qui l'entretient, ce qui lâche quand on ne l'a pas fait. Une armure met des mois à se faire, et la route coupée au printemps se paie à la bataille d'automne.

use super::*;

/// Ce que coûte une armure complète : la moitié à la commande, le reste quand on vient la chercher.
const FACON: i64 = 76;
/// Le fer qu'il y faut, en dixièmes de ballot.
const FER: i64 = 4 * matiere::BALLOT;
/// Ce que demande un maître pour ressouder une lame qui a un nom.
pub(crate) const REFONTE: i64 = 35;
/// Sous cet état, une sangle ou une lame peut lâcher.
const USE: i32 = 45;

impl Monde {
    /// Ceux qui vont à la guerre avec quelque chose sur le dos.
    fn porte_le_fer(&self, p: Pid) -> bool { let q = &self.personnes[p]; self.disponible(p) && self.age(p) < 62 && (q.metier == Metier::Chevalier || q.metier == Metier::Noble && q.traits.armes > 40) }
    fn sa_bourse(&self, p: Pid) -> Bourse { self.personnes[p].maison.map_or(Bourse::Personne(p), Bourse::Maison) }
    /// Le meilleur forgeron d'un lieu.
    pub(crate) fn forgeron_de(&self, l: Lid, savoir: i32) -> Option<Pid> {
        self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].metier == Metier::Artisan && self.savoir(p, Savoir::Forge) >= savoir).max_by_key(|&p| (self.savoir(p, Savoir::Forge), p))
    }
    /// D'où vient le fer que l'on bat ici : la montagne la plus proche.
    fn mine_de_fer(&self, l: Lid) -> Option<Lid> {
        let d = |v: Lid| (self.lieux[v].x - self.lieux[l].x).pow(2) + (self.lieux[v].y - self.lieux[l].y).pow(2);
        (0..self.lieux.len()).filter(|&v| v != l && self.lieux[v].hameau.is_none() && Denree::de(self.lieux[v].terrain) == Denree::Fer).min_by_key(|&v| (d(v), v))
    }
    /// L'état de ce qu'il porte, sur cent, et si ce sont des mailles.
    pub fn cotte_de(&self, p: Pid) -> Option<&Cotte> { self.cottes.get(&p) }

    pub(super) fn vie_de_la_forge(&mut self) {
        match self.date.rem_euclid(12) { 2 => self.entretenir(), 4 => self.aller_au_minerai(), 6 => self.ressouder(), 10 => self.commander_des_armures(), _ => {} }
        self.battre_le_fer();
    }

    /// Au printemps, on décroche ce qu'on a au mur. Une année l'a mangé un peu ; une guerre, beaucoup.
    fn entretenir(&mut self) {
        let mut cottes = std::mem::take(&mut self.cottes);
        cottes.retain(|&p, _| self.vivant(p) && !self.joue(p));
        self.cottes = cottes;
        for p in self.vivants.clone() {
            self.des_de("entretenir", p);
            if !self.porte_le_fer(p) { continue; }
            let l = self.personnes[p].lieu;
            let use_ = self.alea.i32(6, 14) + if self.personnes[p].maison.is_some_and(|m| self.en_guerre(m)) { 14 } else { 0 };
            let neuve = self.alea.i32(60, 95);
            let mailles = self.personnes[p].metier == Metier::Chevalier && self.alea.pct(50);
            let c = self.cottes.entry(p).or_insert(Cotte { mailles, etat: neuve, de: None, manque: None });
            let avant = c.etat;
            c.etat = (avant - use_).max(0);
            let etat = c.etat;
            let lame = self.relique_de(p, Chose::Lame).filter(|&r| self.reliques[r].brisee.is_none());
            if let Some(r) = lame { self.reliques[r].etat = (self.reliques[r].etat - use_ / 2).max(5); }
            if etat >= 62 && lame.is_none_or(|r| self.reliques[r].etat >= 62) { continue; }
            // Quelques anneaux, une sangle, un coup de meule : il faut un artisan, du fer, et de quoi payer.
            let f = self.forgeron_de(l, 15).filter(|&f| f != p);
            let bourse = self.sa_bourse(p);
            if let Some(f) = f.filter(|_| self.solde(bourse) >= 12 && self.puiser(l, Denree::Fer, 8)) {
                self.payer(bourse, Bourse::Personne(f), 6);
                if let Some(c) = self.cottes.get_mut(&p) { (c.etat, c.manque) = (92, None); }
                if let Some(r) = lame { self.reliques[r].etat = 92; }
                continue;
            }
            let manque = self.penurie(l, Denree::Fer);
            let c = self.cottes.get_mut(&p).unwrap();
            c.manque = manque.or(c.manque);
            let Some(m) = manque.filter(|_| avant >= USE && etat < USE && self.alea.pct(20)) else { continue };
            let t = self.dire("fer_rouille", Scene { a: Some(p), l: Some(l), ..Default::default() });
            self.evt(Genre::Forge, l, 9, format!("Pas de fer pour l'armure {}", dp(p)), t, &[(Role::Acteur, p)], &[m]);
        }
    }

    /// Quand les charrettes ne viennent plus, quelqu'un part avec une pioche, et revient noir de la tête aux pieds.
    fn aller_au_minerai(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("aller_au_minerai", l as u64);
            let Some(m) = self.penurie(l, Denree::Fer) else { continue };
            if !self.alea.pct(12) { continue; }
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.age(p) < 50 && matches!(self.personnes[p].metier, Metier::Paysan | Metier::Artisan) && self.personnes[p].traits.courage > 50).collect();
            let Some(p) = self.tirer(&v) else { continue };
            self.remiser(l, Denree::Fer, 2 * matiere::BALLOT);
            self.pratiquer(p, Savoir::Forge, 400);
            let t = self.dire("fer_cherche", Scene { a: Some(p), l: Some(l), ..Default::default() });
            let e = self.evt(Genre::Forge, l, 13, format!("{} rapporte du fer de la montagne", tp(p)), t, &[(Role::Acteur, p)], &[m]);
            if let Some(f) = self.forgeron_de(l, 15) { self.retenir(f, p, 16, e, "un feu qu'on a pu rallumer".into()); }
        }
    }

    // ---------- Commander, attendre, livrer ----------

    fn commander_des_armures(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("commander_des_armures", p);
            if !self.porte_le_fer(p) || self.age(p) > 50 || self.facons.iter().any(|f| f.pour == p) { continue; }
            if self.cottes.get(&p).is_some_and(|c| c.mailles && c.etat >= USE) || !self.alea.pct(self.au_temps(Air::Fer, 32, 13)) { continue; }
            let (l, bourse) = (self.personnes[p].lieu, self.sa_bourse(p));
            let Some(f) = self.forgeron_de(l, 45).filter(|&f| f != p && self.solde(bourse) >= FACON + 40 && !self.facons.iter().any(|x| x.artisan == f)) else { continue };
            self.payer(bourse, Bourse::Personne(f), FACON / 2);
            let t = self.dire("armure_commandee", Scene { a: Some(p), b: Some(f), l: Some(l), ..Default::default() });
            let causes: Vec<Eid> = self.cottes.get(&p).and_then(|c| c.manque).into_iter().collect();
            let e = self.evt(Genre::Forge, l, 10, format!("{} commande une armure à {}", tp(p), tp(f)), t, &[(Role::Acteur, p), (Role::Acteur, f)], &causes);
            let finit = self.date + self.alea.i32(3, 7);
            self.facons.push(Facon { pour: p, artisan: f, finit, evt: e, retard: None, fer: 0 });
        }
    }

    fn battre_le_fer(&mut self) {
        for mut x in std::mem::take(&mut self.facons) {
            let l = self.personnes[x.artisan].lieu;
            // Celui qu'on joue s'arrangera lui-même avec son client.
            if self.joue(x.artisan) || self.joue(x.pour) { continue; }
            if !self.vivant(x.artisan) {
                if !self.vivant(x.pour) { continue; }
                let mort = self.personnes[x.artisan].evt_mort;
                let t = self.dire("armure_orpheline", Scene { a: Some(x.pour), b: Some(x.artisan), l: Some(l), ..Default::default() });
                self.evt(Genre::Forge, l, 12, format!("Une armure reste sans forgeron {}", al(l)), t, &[(Role::Acteur, x.pour), (Role::Evoque, x.artisan)], &mort.into_iter().chain([x.evt]).collect::<Vec<_>>());
                continue;
            }
            if x.fer < FER {
                if self.puiser(l, Denree::Fer, matiere::BALLOT) { x.fer += matiere::BALLOT; }
                else if let Some(m) = self.penurie(l, Denree::Fer).filter(|_| x.retard.is_none() && self.date + 1 >= x.finit) {
                    let t = self.dire("armure_retard", Scene { a: Some(x.artisan), b: Some(x.pour), l: Some(l), ..Default::default() });
                    let e = self.evt(Genre::Forge, l, 12, format!("L'armure {} attend du fer", dp(x.pour)), t, &[(Role::Acteur, x.artisan), (Role::Evoque, x.pour)], &[x.evt, m]);
                    if let Some(c) = self.cottes.get_mut(&x.pour) { c.manque = Some(e); }
                    x.retard = Some(e);
                }
            }
            if !self.vivant(x.pour) { self.livrer_a_un_autre(&x, l); continue; }
            if self.date < x.finit || x.fer < FER { self.facons.push(x); continue; }
            let (p, f, bourse) = (x.pour, x.artisan, self.sa_bourse(x.pour));
            self.payer(bourse, Bourse::Personne(f), FACON / 2);
            let mut t = self.dire("armure_livree", Scene { a: Some(p), b: Some(f), l: Some(l), ..Default::default() });
            if let Some(v) = self.mine_de_fer(l).filter(|_| self.verbe.pct(60)) { t.push_str(&format!(" Le fer venait {}.", dl(v))); }
            let causes: Vec<Eid> = [x.evt].into_iter().chain(x.retard).collect();
            let e = self.evt(Genre::Forge, l, 14, format!("{} livre une armure à {}", tp(f), tp(p)), t, &[(Role::Acteur, f), (Role::Acteur, p)], &causes);
            self.retenir(p, f, 12, e, "une armure qui tombe juste".into());
            self.cottes.insert(p, Cotte { mailles: true, etat: 100, de: Some((f, e)), manque: None });
        }
    }

    /// Le client est mort avant. Quelqu'un des siens a parfois la même carrure.
    fn livrer_a_un_autre(&mut self, x: &Facon, l: Lid) {
        let mort = self.personnes[x.pour].evt_mort;
        let causes: Vec<Eid> = mort.into_iter().chain([x.evt]).chain(x.retard).collect();
        let v: Vec<Pid> = self.parente(x.pour).into_iter().filter(|&q| self.porte_le_fer(q) && self.proche(q, x.pour) >= 2 && self.cottes.get(&q).is_none_or(|c| !c.mailles || c.etat < 70)).collect();
        let sien = v.first().copied().filter(|_| x.fer >= FER / 2);
        let t = self.dire(if sien.is_some() { "armure_heritee" } else { "armure_sans_maitre" }, Scene { a: Some(sien.unwrap_or(x.artisan)), b: Some(x.pour), l: Some(l), ..Default::default() });
        let titre = match sien { Some(q) => format!("{} porte l'armure {}", tp(q), dp(x.pour)), None => format!("L'armure {} reste au clou", dp(x.pour)) };
        let e = self.evt(Genre::Forge, l, 16, titre, t, &[(Role::Acteur, sien.unwrap_or(x.artisan)), (Role::Evoque, x.pour)], &causes);
        let Some(q) = sien else { return };
        let bourse = self.sa_bourse(q);
        self.payer(bourse, Bourse::Personne(x.artisan), FACON / 2);
        self.cottes.insert(q, Cotte { mailles: true, etat: 100, de: Some((x.artisan, e)), manque: None });
    }

    // ---------- Dans la mêlée ----------

    /// Le coup était bon. Le fer aussi.
    pub(super) fn sauver_par_sa_cotte(&mut self, v: Pid, k: Pid, l: Lid, e: Eid) -> bool {
        if self.joue(v) { return false; }
        let Some((etat, de)) = self.cottes.get(&v).filter(|c| c.mailles && c.etat > 50).map(|c| (c.etat, c.de)) else { return false };
        if !self.alea.pct(etat / 2) { return false; }
        self.cottes.get_mut(&v).unwrap().etat = etat - 35;
        let Some((f, d)) = de else { return true };
        let t = self.dire("armure_sauve", Scene { a: Some(v), b: Some(f), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Forge, l, 18, format!("L'armure {} tient", dp(v)), t, &[(Role::Acteur, v), (Role::Evoque, f), (Role::Evoque, k)], &[e, d]);
        self.retenir(v, f, 30, e, format!("l'armure qui a tenu {}", al(l)));
        true
    }

    /// Une sangle, une boucle, une lame qu'on n'a pas fait revoir. Rend l'événement, si cela lâche.
    pub(super) fn la_sangle_lache(&mut self, v: Pid, l: Lid, e: Eid) -> Option<Eid> {
        if self.joue(v) { return None; }
        if let Some(r) = self.relique_de(v, Chose::Lame).filter(|&r| self.reliques[r].brisee.is_none() && self.reliques[r].etat < USE) {
            if self.alea.pct(5) { return Some(self.briser(r, v, l, e)); }
        }
        let c = self.cottes.get(&v).filter(|c| c.etat < USE)?;
        let causes: Vec<Eid> = [e].into_iter().chain(c.manque).collect();
        if !self.alea.pct(1) { return None; }
        self.cottes.get_mut(&v).unwrap().etat = 0;
        let t = self.dire("sangle_lache", Scene { a: Some(v), l: Some(l), ..Default::default() });
        Some(self.evt(Genre::Forge, l, 14, format!("L'armure {} lâche", dp(v)), t, &[(Role::Victime, v)], &causes))
    }

    pub(crate) fn briser(&mut self, r: usize, v: Pid, l: Lid, e: Eid) -> Eid {
        let causes: Vec<Eid> = [e].into_iter().chain(self.cottes.get(&v).and_then(|c| c.manque)).collect();
        let nom = self.nom_de_relique(r);
        let t = self.dire("lame_brisee", Scene { a: Some(v), l: Some(l), mots: &[("x", nom.clone())], ..Default::default() });
        let e = self.evt(Genre::Relique, l, 26, format!("{} se brise", nom_en_tete(&nom)), t, &[(Role::Acteur, v)], &causes);
        (self.reliques[r].brisee, self.reliques[r].etat) = (Some(e), 0);
        e
    }

    /// Qui peut ressouder une lame qui a un nom, ici ou au village d'à côté.
    pub(crate) fn maitre_pres_de(&self, l: Lid) -> Option<Pid> { std::iter::once(l).chain(self.lieux[l].voisins.iter().copied()).find_map(|v| self.forgeron_de(v, reliques::MAITRE)) }

    fn ressouder(&mut self) {
        for r in 0..self.reliques.len() {
            self.des("ressouder", r as u64);
            let Some(p) = self.reliques[r].main.filter(|&p| self.reliques[r].brisee.is_some() && self.disponible(p)) else { continue };
            let Some(f) = self.maitre_pres_de(self.personnes[p].lieu).filter(|_| self.alea.pct(45)) else { continue };
            let bourse = self.sa_bourse(p);
            if self.solde(bourse) < REFONTE { continue; }
            if f != p { self.payer(bourse, Bourse::Personne(f), REFONTE); }
            self.refaire_la_lame(r, p, f);
        }
    }

    /// Le fer vient de la remise du forgeron. Faux s'il n'y en a pas.
    pub(crate) fn refaire_la_lame(&mut self, r: usize, p: Pid, f: Pid) -> bool {
        let l = self.personnes[f].lieu;
        let Some(casse) = self.reliques[r].brisee.filter(|_| self.puiser(l, Denree::Fer, matiere::BALLOT)) else { return false };
        let nom = self.nom_de_relique(r);
        let t = self.dire("lame_reforgee", Scene { a: Some(p), b: Some(f), l: Some(l), mots: &[("x", nom.clone())] });
        let e = self.evt(Genre::Relique, l, 26, format!("{} est reforgée", nom_en_tete(&nom)), t, &if f == p { vec![(Role::Acteur, p)] } else { vec![(Role::Acteur, f), (Role::Acteur, p)] }, &[casse]);
        let k = &mut self.reliques[r];
        (k.brisee, k.etat, k.reforgee) = (None, 100, Some((f, e)));
        true
    }
}

fn nom_en_tete(s: &str) -> String { let mut c = s.chars(); c.next().map_or(String::new(), |x| x.to_uppercase().collect::<String>() + c.as_str()) }
