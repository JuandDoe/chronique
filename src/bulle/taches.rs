//! La tâche de chacun des nôtres. On la confie une fois ; elle se fait tous les jours, sous nos yeux ou à la maison.
//!
//! Repères : La tâche de chacun (`Emploi`) : nos compagnons, ceux qui tiennent la maison, les vivres ; les compagnies d'habitants sur les routes. Aussi : `src/sim/compagnies.rs`.

use super::*;

/// Combien d'heures de travail pour que cela donne quelque chose.
const TACHE: u64 = 4 * HEURE;
/// Au-delà, la viande tourne.
const GARDE_MANGER: i64 = 16;
/// Ce que ceux restés à la maison peuvent y entasser de chaque denrée.
const RESERVE: i64 = 12;

type Choix3 = Choses;

/// Qui fait quoi, et ce que cela a donné.
#[derive(Clone, Debug, Default)]
pub struct Maisonnee {
    pub emplois: BTreeMap<Pid, Emploi>,
    /// Ceux qui gardent la maison pendant qu'on court les routes.
    pub restes: Vec<Pid>,
    /// Des repas d'avance.
    pub vivres: i64,
    /// Ce qui nous attend à la maison.
    pub reserve: BTreeMap<Denree, i64>,
    /// Les tics donnés à la tâche en cours.
    peine: BTreeMap<Pid, u64>,
    /// Ceux qu'on a soignés, et quand.
    soignes: BTreeMap<Pid, Date>,
}

fn consigne(e: Emploi) -> &'static str {
    match e { Emploi::Garder => "monter la garde", Emploi::Chasser => "chasser pour vous tous", Emploi::Forger => "travailler à la forge, avec ton fer s'il y en a", Emploi::Soigner => "soigner les vôtres, puis les autres", Emploi::Peiner => "louer ses bras, ou bâtir avec toi" }
}
fn savoir_de(e: Emploi) -> Option<Savoir> { match e { Emploi::Garder => None, Emploi::Chasser => Some(Savoir::Tir), Emploi::Forger => Some(Savoir::Forge), Emploi::Soigner => Some(Savoir::Soins), Emploi::Peiner => Some(Savoir::Champs) } }

impl Bulle {
    // ---------- Confier ----------

    /// Ce qu'on peut dire à l'un des nôtres.
    pub(super) fn parler_des_taches(&self, q: Pid) -> Option<Choix3> {
        let reste = self.maisonnee.restes.contains(&q);
        if !reste && !self.bande.contains(&q) { return None; }
        let mut v = vec![(match self.maisonnee.emplois.get(&q) { Some(e) => format!("changer sa tâche ({})", consigne(*e)), None => "lui confier une tâche".into() }, 0, Offre::Taches(q))];
        if reste && self.bande.len() < self.places() { v.push(("reprendre la route ensemble".into(), 0, Offre::Reprendre(q))); }
        if !reste && self.chez_nous().is_some() { v.push(("lui laisser la maison, le temps que tu reviennes".into(), 0, Offre::Rester(q))); }
        Some(v)
    }

    pub(super) fn organiser(&mut self, o: Offre) {
        // On a pu se quitter pendant qu'on parlait.
        let parti = match o { Offre::Taches(q) | Offre::Confier(q, _) => !self.bande.contains(&q) && !self.maisonnee.restes.contains(&q), Offre::Rester(q) => !self.bande.contains(&q) || self.chez_nous().is_none(), Offre::Reprendre(q) => !self.maisonnee.restes.contains(&q), _ => false };
        if parti { return; }
        match o {
            Offre::Taches(q) => {
                let actuel = self.maisonnee.emplois.get(&q).copied();
                let mut v: Choix3 = Emploi::TOUS.into_iter().filter(|&e| Some(e) != actuel).map(|e| (savoir_de(e).map_or(consigne(e).to_string(), |s| format!("{} ({} {})", consigne(e), s.nom(), self.w.savoir(q, s))), 0, Offre::Confier(q, Some(e)))).collect();
                if actuel.is_some() { v.push((if self.maisonnee.restes.contains(&q) { "ne rien faire de spécial" } else { "marcher à tes côtés, rien d'autre" }.into(), 0, Offre::Confier(q, None))); }
                self.proposer(self.w.nom(q), "« Dis-moi ce qu'il y a à faire. Je m'y mets, et je m'y tiens. »".into(), v);
            }
            Offre::Confier(q, e) => {
                self.maisonnee.peine.remove(&q);
                match e { Some(e) => { self.maisonnee.emplois.insert(q, e); } None => { self.maisonnee.emplois.remove(&q); } }
                self.poster_a_la_maison(q);
                self.parole = Some((q, match e {
                    Some(Emploi::Garder) => "« Dors. Moi, j'écoute. »", Some(Emploi::Chasser) => "« Ne m'attendez pas pour allumer le feu. »", Some(Emploi::Forger) => "« Tant qu'il y a du fer et du charbon. »",
                    Some(Emploi::Soigner) => "« Montrez-moi vos mains, tous. »", Some(Emploi::Peiner) => "« Mes bras sont faits pour ça. »", None => "« Comme avant, alors. »",
                }.into(), self.tic));
            }
            Offre::Rester(q) => {
                self.bande.retain(|&p| p != q);
                self.tiennent.retain(|&p| p != q);
                self.repas.remove(&q);
                if self.mene == q { self.mene = self.moi; }
                self.maisonnee.restes.push(q);
                self.poster_a_la_maison(q);
                if let Some(i) = self.indice(q) { self.corps[i].cible = None; }
                self.parole = Some((q, "« Le feu sera allumé quand tu reviendras. »".into(), self.tic));
            }
            Offre::Reprendre(q) => {
                self.poster_garde(q, false);
                self.maisonnee.restes.retain(|&p| p != q);
                self.bande.push(q);
                self.repas.insert(q, self.tic);
                if let Some(i) = self.indice(q) { self.cesser(i); (self.corps[i].pause, self.corps[i].dedans) = (0, None); }
                self.parole = Some((q, "« Enfin. Je commençais à parler aux poules. »".into(), self.tic));
            }
            Offre::Vider => {
                for (d, n) in std::mem::take(&mut self.maisonnee.reserve) {
                    let pris = n.min(self.portage() - self.commerce.charge()).max(0);
                    if pris > 0 { *self.commerce.cargaison.entry(d).or_insert(0) += pris; }
                    if n > pris { self.maisonnee.reserve.insert(d, n - pris); }
                }
                self.noter(if self.maisonnee.reserve.is_empty() { "Tu charges tout." } else { "Tu charges ce que tu peux porter. Le reste attendra." }.into());
            }
            _ => {}
        }
    }

    /// Chez soi, dans un hameau, celui qui monte la garde la monte sur la route, avec les autres.
    fn poster_a_la_maison(&mut self, q: Pid) {
        let garde = self.maisonnee.restes.contains(&q) && self.maisonnee.emplois.get(&q) == Some(&Emploi::Garder);
        self.poster_garde(q, garde);
    }
    fn poster_garde(&mut self, q: Pid, garde: bool) {
        let Some(l) = self.mon_hameau() else { return };
        let Some(h) = self.w.lieux[l].tenure.as_mut() else { return };
        h.gardes.retain(|&p| p != q);
        if garde { h.gardes.push(q); }
    }

    pub(super) fn oublier_sa_tache(&mut self, q: Pid) { self.maisonnee.emplois.remove(&q); self.maisonnee.peine.remove(&q); }

    /// La réserve, telle qu'on la voit en entrant chez soi.
    pub(super) fn choix_de_la_reserve(&self) -> Option<(String, i64, Offre)> {
        let r = &self.maisonnee.reserve;
        (!r.is_empty()).then(|| (format!("charger ce que les tiens ont mis de côté ({})", r.iter().map(|(d, n)| format!("{n} {}", d.nom())).collect::<Vec<_>>().join(", ")), 0, Offre::Vider))
    }

    // ---------- Sous nos yeux ----------

    /// q va-t-il à sa tâche ? Faux s'il doit rester près de nous.
    pub(super) fn vaquer(&mut self, i: usize, q: Pid, rang: usize) -> bool {
        let Some(&e) = self.maisonnee.emplois.get(&q) else { return false };
        let Some(j) = self.indice(self.moi) else { return false };
        let danger = self.visite_hostile() || self.bete_aux_trousses() || self.bataille.is_some() || self.captif.is_some();
        // La nuit, sous un toit, au milieu d'un départ : tout le monde reste ensemble.
        if danger || self.tiennent.contains(&q) || q == self.mene || self.corps[j].dedans.is_some() || self.sonne(j) || self.faim(q) >= 2 || self.corps[i].sante.mal_en_point() || self.on_s_en_va(j) { return false; }
        let h = self.heure().0;
        // On ne tue pas pour laisser pourrir.
        if e == Emploi::Chasser && self.maisonnee.vivres >= GARDE_MANGER { return false; }
        if e != Emploi::Garder && !(6..20).contains(&h) { return false; }
        let but = match e {
            Emploi::Garder => { self.faire_sa_ronde(i, j, rang); return true; }
            Emploi::Chasser => None,
            Emploi::Forger => match self.plan.premier(Usage::Forge) { Some(b) if self.route.is_none() => Some(Cible::Batiment(b)), _ => return false },
            Emploi::Peiner => {
                let (c, n) = (self.plan.champs.len(), self.plan.chantiers.len());
                if self.route.is_some() { return false; }
                // Les murs d'abord, s'il s'en élève.
                if n > 0 { Some(Cible::Chantier(q % n)) } else if c > 0 { Some(Cible::Champ(q % c)) } else { return false }
            }
            Emploi::Soigner => return self.faire_ses_visites(i, q),
        };
        self.corps[i].fait = Fait::Travaille;
        if self.corps[i].chemin.is_empty() && self.corps[i].pause <= self.tic {
            let nouveau = self.corps[i].cible.is_none();
            match but {
                Some(c) if nouveau || matches!(c, Cible::Champ(_) | Cible::Chantier(_)) => self.viser(i, c),
                Some(_) => {}
                None => { let c = self.un_coin_de_bois(i); self.corps[i].cible = Some(Cible::Place); self.diriger(i, c); }
            }
            self.corps[i].pause = if nouveau { 0 } else { self.tic + self.alea.entre(5, 14) as u64 * TICS_PAR_SECONDE };
        }
        let n = self.maisonnee.peine.entry(q).or_insert(0);
        *n += 5;
        if let (Some(Cible::Chantier(k)), true) = (but, n.is_multiple_of(HEURE)) { if self.w.ouvrager(self.lieu, k, 1) { self.remodeler(); let t = format!("{} plante le dernier clou.", self.w.nom(q)); self.noter(t); } }
        if self.maisonnee.peine[&q] >= TACHE { self.maisonnee.peine.insert(q, 0); self.rapporter(q, e, self.lieu); }
        true
    }

    fn on_s_en_va(&self, j: usize) -> bool { self.corps[j].chemin.first().is_some_and(|&c| self.plan.sorties.iter().any(|s| carre(s.1, c) < 36)) }

    /// Le tour du camp, jamais deux fois de suite au même endroit.
    fn faire_sa_ronde(&mut self, i: usize, j: usize, rang: usize) {
        self.corps[i].fait = Fait::Garde;
        if !self.corps[i].chemin.is_empty() || self.corps[i].pause > self.tic { return; }
        let loin = self.ecart(i, self.ou(j)) > 14 * CASE;
        let (c, k) = (self.case(j), ((self.tic / (15 * TICS_PAR_SECONDE)) as usize * 3 + rang * 4) % 8);
        let (dx, dy) = [(7, 0), (5, 5), (0, 7), (-5, 5), (-7, 0), (-5, -5), (0, -7), (5, -5)][k];
        self.corps[i].cible = Some(Cible::Place);
        if let Some(c) = self.plan.praticable((c.0 + dx, c.1 + dy)) { self.diriger(i, c); }
        self.corps[i].pause = if loin { 0 } else { self.tic + 10 * TICS_PAR_SECONDE };
    }

    /// Sous les arbres, loin des toits.
    fn un_coin_de_bois(&mut self, i: usize) -> Case {
        let ici = self.case(i);
        for _ in 0..12 {
            let c = (self.alea.i32(8, COTE - 9), self.alea.i32(8, COTE - 9));
            if self.plan.sol(c) == Sol::Arbre && carre(c, CENTRE) > 400 && carre(c, ici) < 3600 { if let Some(c) = self.plan.praticable(c) { return c; } }
        }
        ici
    }

    /// Celui qui perd ses forces, ici ou dans son lit. Faux si tout le monde va bien.
    fn faire_ses_visites(&mut self, i: usize, q: Pid) -> bool {
        let malade = |b: &Bulle, c: &Corps| c.qui != q && (c.sante.mal_en_point() || b.w.malade(c.qui) || b.guide(c.qui) && !c.sante.intacte()) && !c.en_combat() && c.sante.sonne == 0 && !b.hostile(c.qui) && b.w.opinion(c.qui, q) > -30;
        let ici = self.ou(i);
        let v = (0..self.corps.len()).filter(|&k| malade(self, &self.corps[k])).min_by_key(|&k| (!self.guide(self.corps[k].qui), self.ecart(k, ici) / (10 * CASE), k));
        let Some(k) = v else { return false };
        let (p, c, chez) = (self.corps[k].qui, self.case(k), self.corps[k].dedans);
        self.corps[i].fait = Fait::Travaille;
        self.corps[i].cible = Some(Cible::Place);
        let la = match chez { Some(b) => self.plan.batiments[b].porte, None => c };
        if carre(self.case(i), la) > 4 { if self.corps[i].chemin.is_empty() || self.tic.is_multiple_of(20) { self.diriger(i, la); } return true; }
        self.corps[i].chemin.clear();
        let ou = self.ou(k);
        self.tourner(i, ou);
        let n = self.maisonnee.peine.entry(q).or_insert(0);
        *n += 5;
        if *n < HEURE { return true; }
        *n = 0;
        let soin = 6 + self.w.savoir(q, Savoir::Soins) / 6;
        let sante = &mut self.corps[k].sante;
        (sante.saigne, _) = (0, sante.guerir(soin));
        let gueri = sante.intacte();
        self.pratiquer(q, Savoir::Soins, 40);
        if self.w.malade(p) {
            self.w.veiller(q, p, 2);
            if self.alea.pct(3) { let t = format!("{} porte la main à son cou, et ne dit rien. Il est trop tard pour reculer.", self.w.nom(q)); self.attraper(q, &t); }
            if self.w.forces_de(p) >= 100 { self.w.sortir_du_lit(p); let t = format!("{} s'est levé{}. {} n'avait pas quitté le lit.", self.w.nom(p), self.w.e(p), self.w.nom(q)); self.noter(t); }
            return true;
        }
        let nom = self.w.nom(q);
        if p == self.moi { if gueri { self.noter(format!("{nom} t'a remis sur pied.")); } return true; }
        // Un malade, une gratitude : on ne la compte qu'une fois par saison.
        let date = self.w.date;
        if self.maisonnee.soignes.insert(p, date).is_some_and(|d| date - d < 3) { return true; }
        self.w.secourir(q, p, None);
        if !self.guide(p) { let e = self.w.evts.len() - 1; self.w.retenir(p, self.moi, 20, e, "ceux qui te suivent soignent les gens".into()); }
        self.noter(format!("{nom} recoud {}, et n'a rien demandé.", self.w.nom(p)));
        true
    }

    // ---------- Ce que cela donne ----------

    /// Une demi-journée de travail finie, là où l'on est.
    fn rapporter(&mut self, q: Pid, e: Emploi, l: Lid) {
        let nom = self.w.nom(q);
        match e {
            Emploi::Chasser => {
                self.pratiquer(q, Savoir::Tir, 45);
                let adresse = self.w.savoir(q, Savoir::Tir) / 2 + if self.jet_de(q) == Jet::Rien { 0 } else { 25 };
                if self.w.lieux[l].gibier < 8 || !self.alea.pct(30 + adresse) { return; }
                self.w.lieux[l].gibier -= 2;
                self.maisonnee.vivres = (self.maisonnee.vivres + self.alea.entre(1, 3)).min(GARDE_MANGER);
                let peau = self.alea.pct(15 + adresse / 2) && self.commerce.charge() < self.portage();
                if peau { *self.commerce.cargaison.entry(Denree::Fourrures).or_insert(0) += 1; }
                self.noter(format!("{nom} rapporte {}. Vous avez {} repas d'avance.", if peau { "un chevreuil, et sa peau" } else { "deux lièvres et des perdrix" }, self.maisonnee.vivres));
                if !self.w.peut_chasser(self.moi, l) && self.route.is_none() && self.alea.pct((6 - self.w.savoir(q, Savoir::Discretion) / 12).max(1)) {
                    self.w.prendre_un_braconnier(self.moi, l);
                    self.noter(format!("Un garde a suivi {nom} depuis les bois, et compte les plumes. C'est toi qu'on vient voir."));
                }
            }
            Emploi::Forger => { let t = self.marteler(q); if let Some(t) = t { self.noter(t); } }
            Emploi::Peiner => {
                self.pratiquer(q, Savoir::Champs, 45);
                if self.plan.chantiers.is_empty() { let n = self.gagner(l, 1); if n > 0 { self.noter(format!("{nom} pose une pièce dans ta main.")); } }
            }
            Emploi::Garder | Emploi::Soigner => {}
        }
    }

    fn gagner(&mut self, l: Lid, n: i64) -> i64 { if self.w.lieux[l].or() > 5 { self.w.payer(Bourse::Lieu(l), Bourse::Personne(self.moi), n) } else { 0 } }

    /// Avec du fer et de quoi faire, une pièce de plus dans le sac. Sinon, une pièce d'or.
    fn marteler(&mut self, q: Pid) -> Option<String> {
        let nom = self.w.nom(q);
        self.pratiquer(q, Savoir::Forge, 60);
        if let Some((o, combien)) = self.ouvrage_au_fer(q) {
            let reste = self.commerce.cargaison[&Denree::Fer] - combien;
            if reste > 0 { self.commerce.cargaison.insert(Denree::Fer, reste); } else { self.commerce.cargaison.remove(&Denree::Fer); }
            self.ranger(o);
            return Some(format!("{nom} a fini : {}. C'est dans ton sac.", o.nom()));
        }
        (self.gagner(self.lieu, 1) > 0).then(|| format!("{nom} a tenu l'enclume une demi-journée, et te donne une pièce."))
    }

    // ---------- Loin de nous ----------

    /// Un mois de plus pour ceux qui tiennent la maison.
    pub(super) fn tenir_la_maison(&mut self) {
        for q in self.maisonnee.restes.clone() {
            let nom = self.w.nom(q);
            let raison = if !self.w.vivant(q) { Some(format!("{nom} est mort{}. Ta maison est vide.", self.w.e(q))) }
                else if self.foyer.is_none_or(|f| f.lieu != self.w.personnes[q].lieu) { Some(format!("{nom} ne garde plus ta maison.")) }
                else if self.w.opinion(q, self.moi) < -25 { Some(format!("{nom} a rendu la clé, et n'a pas dit au revoir.")) } else { None };
            if let Some(t) = raison { self.poster_garde(q, false); self.maisonnee.restes.retain(|&p| p != q); self.oublier_sa_tache(q); self.noter(t); continue; }
            let l = self.w.personnes[q].lieu;
            match self.maisonnee.emplois.get(&q) {
                Some(Emploi::Chasser) => {
                    self.w.pratiquer(q, Savoir::Tir, 60);
                    if self.w.lieux[l].gibier < 8 || !self.alea.pct(35 + self.w.savoir(q, Savoir::Tir) / 2) { continue; }
                    self.w.lieux[l].gibier -= 2;
                    if self.w.lieux[l].hameau.is_some() { self.w.lieux[l].grenier += 1; }
                    let n = self.maisonnee.reserve.entry(Denree::Fourrures).or_insert(0);
                    *n = (*n + 1).min(RESERVE);
                }
                Some(Emploi::Forger) => { self.w.pratiquer(q, Savoir::Forge, 60); self.gagner(l, 2); }
                Some(Emploi::Peiner) => {
                    self.w.pratiquer(q, Savoir::Champs, 60);
                    let chantier = self.w.lieux[l].hameau.as_ref().is_some_and(|h| !h.chantiers.is_empty());
                    if !chantier { self.gagner(l, 1); } else if self.w.ouvrager(l, 0, 6) && self.lieu == l && self.route.is_none() { self.remodeler(); }
                }
                Some(Emploi::Soigner) => {
                    self.w.pratiquer(q, Savoir::Soins, 60);
                    if !self.alea.pct(8) { continue; }
                    let v: Vec<Pid> = self.w.par_lieu[l].iter().copied().filter(|&p| p != q && self.w.adulte(p) && !self.guide(p)).collect();
                    if v.is_empty() { continue; }
                    let p = *self.alea.choix(&v);
                    self.w.secourir(q, p, None);
                    let e = self.w.evts.len() - 1;
                    self.w.retenir(p, self.moi, 20, e, "ta maison lui a ouvert sa porte".into());
                }
                Some(Emploi::Garder) | None => {}
            }
        }
    }

    /// Un mois qu'on laisse passer : les nôtres, eux, ne restent pas assis.
    pub(super) fn passer_un_mois_de_travail(&mut self) {
        for q in self.bande.clone() { if let Some(&e) = self.maisonnee.emplois.get(&q) { if self.w.vivant(q) && (e != Emploi::Forger || self.plan.premier(Usage::Forge).is_some()) { self.rapporter(q, e, self.lieu); } } }
    }

    // ---------- Les vivres, la garde ----------

    /// Avant d'avoir faim, on mange ce qu'on a.
    pub(super) fn entamer_les_vivres(&mut self) {
        for q in self.les_miens() {
            if self.maisonnee.vivres <= 0 { return; }
            if self.tic - self.repas.get(&q).copied().unwrap_or(self.tic) < 20 * HEURE { continue; }
            self.maisonnee.vivres -= 1;
            self.repas.insert(q, self.tic);
            if self.maisonnee.vivres == 0 { self.noter("Tu racles le fond de la marmite. Il ne reste plus de vivres.".into()); }
        }
    }

    /// Le nom de qui veille pour nous : l'un des nôtres, ou un chien.
    pub(super) fn veilleur(&self) -> Option<String> { self.sentinelle().map(|q| self.w.nom(q)).or_else(|| self.chien_de_garde()) }
    /// Celui des nôtres qui veille en ce moment.
    pub fn sentinelle(&self) -> Option<Pid> { self.bande.iter().copied().find(|q| self.maisonnee.emplois.get(q) == Some(&Emploi::Garder) && self.indice(*q).is_some_and(|i| self.tranquille(i) && !self.corps[i].sante.mal_en_point())) }

    /// Ce qu'un corps au travail tient en main, dehors.
    pub fn outil(&self, c: &Corps) -> Option<Arme> {
        if c.fait != Fait::Travaille || c.dedans.is_some() || c.degaine { return None; }
        match (self.maisonnee.emplois.get(&c.qui), c.cible) { (Some(Emploi::Forger), _) | (_, Some(Cible::Chantier(_))) => Some(Arme::Marteau), (_, Some(Cible::Champ(_))) => Some(Arme::Fourche), _ if self.w.personnes[c.qui].metier == Metier::Artisan => Some(Arme::Marteau), _ => None }
    }

    /// Ce que fait l'un des nôtres, pour qui le regarde.
    pub fn occupation(&self, q: Pid) -> Option<&'static str> {
        let e = self.maisonnee.emplois.get(&q)?;
        let c = self.corps_de(q)?;
        (matches!(c.fait, Fait::Travaille | Fait::Garde)).then(|| match e { Emploi::Garder => "Monte la garde", Emploi::Chasser => "Chasse", Emploi::Forger => "Travaille à la forge", Emploi::Soigner => "Soigne", Emploi::Peiner => "Travaille" })
    }
}
