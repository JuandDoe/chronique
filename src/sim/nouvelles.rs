//! Ce qui arrive quelque part met des mois à se savoir ailleurs. Une nouvelle va de village en village, s'arrête devant la neige et la peste, change en route, et fait agir ceux qui l'entendent.

use super::*;

/// Ce qu'on se répète d'un village à l'autre, et combien de temps.
const POIDS: i32 = 40;
const FRAICHE: Date = 36;
/// Au-delà, plus personne n'en fait une nouvelle.
const OUBLI: Date = 60;

/// Un complot, un don caché : cela ne se crie pas au bord d'un puits.
pub fn public(g: Genre) -> bool {
    !matches!(g, Genre::Complot | Genre::Chantage | Genre::Eveil | Genre::Magie | Genre::Rumeur | Genre::Amour | Genre::Masque | Genre::Guilde | Genre::Projet | Genre::Enquete | Genre::Renom | Genre::Naissance)
}

impl Monde {
    /// Ce qu'on sait dans ce village des affaires des autres, le plus récent d'abord.
    pub fn nouvelles_ici(&self, l: Lid) -> Vec<(&Nouvelle, &Recue)> {
        let mut v: Vec<(&Nouvelle, &Recue)> = self.nouvelles.iter().filter(|n| self.evts[n.evt].lieu != l).filter_map(|n| Some((n, n.recues.get(&l)?))).collect();
        v.sort_by_key(|(n, r)| std::cmp::Reverse((r.date, n.evt)));
        v
    }
    /// L'a-t-on appris ici ? Ce qui est arrivé sur place se sait tout de suite.
    pub fn sait_on(&self, l: Lid, e: Eid) -> bool { self.evts[e].lieu == l || self.nouvelles.iter().any(|n| n.evt == e && n.recues.contains_key(&l)) }

    /// La nouvelle telle qu'on la dit : le titre, avec ce qu'on y a ajouté ou le nom qu'on a pris pour un autre.
    pub fn telle_qu_on_la_dit(&self, e: Eid, d: Dite) -> String {
        let t = &self.evts[e].titre;
        match d {
            Dite::Vraie => t.clone(),
            Dite::Enflee => format!("{t}, {}", match self.evts[e].genre {
                Genre::Bataille | Genre::Guerre | Genre::Siege => "et des morts à ne plus savoir où les mettre", Genre::Peste | Genre::Famine => "et plus une maison debout", Genre::Revolte => "et tout le pays derrière",
                Genre::Feu | Genre::Mer | Genre::Fleuve => "et il ne reste rien, pas une pierre", _ => "et ce n'est que le début, à ce qu'on dit",
            }),
            Dite::Autre(x) => match self.auteur_public(e) { Some(p) => ["p", "f", "dp", "df"].iter().fold(t.clone(), |t, k| t.replace(&format!("{{{k}:{p}}}"), &format!("{{{k}:{x}}}"))), None => t.clone() },
        }
    }
    /// Celui dont le nom est dans le titre.
    fn auteur_public(&self, e: Eid) -> Option<Pid> {
        let x = &self.evts[e];
        x.acteurs.iter().find(|a| a.0 == Role::Acteur).map(|a| a.1).filter(|&p| ["p", "dp"].iter().any(|k| x.titre.contains(&format!("{{{k}:{p}}}"))))
    }

    pub(super) fn vie_des_nouvelles(&mut self) {
        let date = self.date;
        for e in self.evts_annonces..self.evts.len() {
            let x = &self.evts[e];
            // Une famine, même petite, fait lever la tête aux voisins.
            if x.poids >= if x.genre == Genre::Famine { 30 } else { POIDS } && public(x.genre) { self.nouvelles.push(Nouvelle { evt: e, recues: Default::default(), aidee: false }); }
        }
        self.evts_annonces = self.evts.len();
        self.nouvelles.retain(|n| date - self.evts[n.evt].date < OUBLI);
        for k in 0..self.nouvelles.len() {
            self.des_sur("vie_des_nouvelles", self.nouvelles[k].evt);
            let e = self.nouvelles[k].evt;
            if date - self.evts[e].date >= FRAICHE || self.evts[e].date == date { continue; }
            // Ceux qui savaient déjà au début du mois parlent ; les autres écoutent.
            let source = (self.evts[e].lieu, Dite::Vraie);
            let savent: Vec<(Lid, Dite)> = [source].into_iter().chain(self.nouvelles[k].recues.iter().filter(|r| r.1.date < date).map(|(&l, r)| (l, r.dite))).collect();
            let elan = 18 + self.evts[e].poids / 3;
            for (de, dite) in savent {
                for v in self.lieux[de].voisins.clone() {
                    if v == source.0 { continue; }
                    let l = self.etape(de, v);
                    for v in [l, v] {
                        if v == de || v == source.0 { continue; }
                        if let Some(r) = self.nouvelles[k].recues.get(&v).copied() { self.redresser(k, v, r, dite); continue; }
                        let chance = if self.route_coupee(de, v).is_some() { elan / 6 } else { elan };
                        if self.par_lieu[v].is_empty() || !self.alea.pct(chance) { continue; }
                        // Celui qui brode a un nom, et l'on s'en souviendra.
                        let dite2 = if dite == Dite::Vraie { self.deformer(e) } else { dite };
                        let par = if dite == Dite::Vraie && dite2 == Dite::Enflee { let qui: Vec<Pid> = self.par_lieu[de].iter().copied().filter(|&p| self.disponible(p) && (self.personnes[p].metier == Metier::Marchand || self.est_menestrel(p))).collect(); self.tirer(&qui) } else { None };
                        let dite = dite2;
                        self.apprendre_la_nouvelle(k, v, Recue { date, de, dite, par, fausse: dite != Dite::Vraie });
                    }
                }
            }
        }
    }

    /// Une fois sur onze, ce qui repart n'est plus ce qui est arrivé.
    fn deformer(&mut self, e: Eid) -> Dite {
        if !self.alea.pct(9) { return Dite::Vraie; }
        // On retient la famille, et l'on se trompe de prénom.
        if let Some(p) = self.auteur_public(e) {
            let v: Vec<Pid> = self.parente(p).into_iter().filter(|&x| x != p && self.adulte(x) && self.proche(p, x) >= 2 && !self.evts[e].acteurs.iter().any(|a| a.1 == x)).collect();
            if let Some(x) = self.tirer(&v) { return Dite::Autre(x); }
        }
        Dite::Enflee
    }

    /// Un village apprend quelque chose, et quelqu'un en fait quelque chose.
    pub(crate) fn apprendre_la_nouvelle(&mut self, k: usize, l: Lid, r: Recue) {
        let e = self.nouvelles[k].evt;
        self.nouvelles[k].recues.insert(l, r);
        if self.lieux[l].hameau.is_some() { return; }
        self.apprendre_un_deuil(e, l);
        if let Dite::Autre(x) = r.dite { self.accuser_a_tort(e, l, x); }
        match self.evts[e].genre {
            // Ailleurs, des gens comme nous ont dit non. Il faut être déjà fâché pour l'entendre, et cela ne marche pas deux fois de suite.
            Genre::Revolte if self.lieux[l].colere > 35 && !self.deja_remue(e, l) => { let c = &mut self.lieux[l].colere; *c = (*c + if r.dite == Dite::Enflee { 16 } else { 9 }).min(150); }
            Genre::Famine => self.envoyer_du_grain(e, l),
            Genre::Peste => self.fermer_ses_portes(e, l),
            _ => {}
        }
    }

    fn deja_remue(&self, e: Eid, l: Lid) -> bool { self.nouvelles.iter().any(|n| n.evt != e && self.evts[n.evt].genre == Genre::Revolte && n.recues.contains_key(&l)) }
    /// La dernière révolte dont on a entendu parler ici.
    pub(super) fn exemple(&self, l: Lid) -> Option<Eid> {
        self.nouvelles.iter().rev().find(|n| self.evts[n.evt].genre == Genre::Revolte && self.evts[n.evt].lieu != l && n.recues.get(&l).is_some_and(|r| self.date - r.date < 24)).map(|n| n.evt)
    }
    /// Prévenu de cette peste, on ouvre moins vite.
    pub(super) fn averti(&self, l: Lid, source: Eid) -> bool {
        self.nouvelles.iter().any(|n| (n.evt == source || self.evts[n.evt].genre == Genre::Peste && self.evts[n.evt].causes.contains(&source)) && n.recues.contains_key(&l))
    }

    /// Un fils, une sœur d'ici : il ou elle est mort là-bas depuis des mois, et l'on mettait encore son couvert.
    fn apprendre_un_deuil(&mut self, e: Eid, l: Lid) {
        let mois = self.date - self.evts[e].date;
        if mois < 3 { return; }
        let morts: Vec<Pid> = self.evts[e].acteurs.iter().map(|a| a.1).filter(|&p| self.personnes[p].evt_mort.is_some_and(|m| m == e || self.evts[m].causes.contains(&e))).collect();
        for m in morts {
            let Some(p) = self.par_lieu[l].iter().copied().find(|&p| self.adulte(p) && !self.joue(p) && self.proche(p, m) == 3) else { continue };
            let t = self.dire("deuil_appris", Scene { a: Some(p), b: Some(m), l: Some(self.evts[e].lieu), mots: &[("n", mois.to_string())] });
            let x = self.evt(Genre::Rumeur, l, 16, format!("{} apprend la mort {}", tp(p), dp(m)), t, &[(Role::Acteur, p), (Role::Evoque, m)], &[e]);
            self.echos.push(x);
            return;
        }
    }

    /// Le mauvais nom est arrivé ici avant le bon.
    fn accuser_a_tort(&mut self, e: Eid, l: Lid, x: Pid) {
        let mal = matches!(self.evts[e].genre, Genre::Meurtre | Genre::Trahison | Genre::Revolte | Genre::Mercenaire | Genre::Feu);
        if !mal || !self.vivant(x) { return; }
        for q in self.par_lieu[l].clone() { if q != x && self.adulte(q) && self.proche(q, x) == 0 && self.alea.pct(30) { self.retenir(q, x, -20, e, "ce qu'on a raconté sur son compte".into()); } }
        // Il vit ici : on se tait quand il entre.
        if self.personnes[x].lieu != l || !self.disponible(x) || self.joue(x) { return; }
        let Some(p) = self.auteur_public(e) else { return };
        let t = self.dire("mauvais_nom", Scene { a: Some(x), b: Some(p), l: Some(l), ..Default::default() });
        let y = self.evt(Genre::Rumeur, l, 20, format!("On prend {} pour {}", tp(x), tp(p)), t, &[(Role::Victime, x), (Role::Evoque, p)], &[e]);
        self.retenir(x, p, -18, y, "ce qu'on a cru de lui à cause de son nom".replace("lui", if self.femme(x) { "elle" } else { "lui" }));
        self.echos.push(y);
    }

    /// Deux versions se rencontrent : tôt ou tard, la vraie l'emporte.
    fn redresser(&mut self, k: usize, l: Lid, r: Recue, dite: Dite) {
        if dite != Dite::Vraie || r.dite == Dite::Vraie || self.date - r.date < 3 || !self.alea.pct(4) { return; }
        let e = self.nouvelles[k].evt;
        self.nouvelles[k].recues.insert(l, Recue { dite: Dite::Vraie, ..r });
        if let Some(p) = r.par { for q in self.par_lieu[l].clone() { if q != p && self.adulte(q) && self.alea.pct(25) { self.retenir(q, p, -12, e, "des histoires à dormir debout".into()); } } }
        if let Dite::Autre(x) = r.dite { for q in self.par_lieu[l].clone() { self.personnes[q].souvenirs.retain(|s| !(s.evt == e && s.cible == x)); } }
    }

    /// Un seigneur qui a du grain et du cœur en envoie.
    fn envoyer_du_grain(&mut self, e: Eid, l: Lid) {
        let vers = self.evts[e].lieu;
        let surplus = self.lieux[l].grenier - self.lieux[l].peuple * 2 / 3;
        let n = (self.lieux[vers].peuple / 4).min(surplus / 2);
        if n < 20 || self.date - self.evts[e].date > 9 || self.route_coupee(l, vers).is_some() || self.nouvelles.iter().any(|x| x.evt == e && x.aidee) { return; }
        let Some(c) = self.decideur(self.lieux[l].proprietaire).filter(|&c| self.disponible(c) && !self.joue(c) && self.personnes[c].traits.compassion > 50) else { return };
        if { let (a, b) = (self.lieux[l].proprietaire, self.lieux[vers].proprietaire); self.guerres.iter().any(|g| !g.finie && (g.attaque.contains(&a) && g.defense.contains(&b) || g.attaque.contains(&b) && g.defense.contains(&a))) } || !self.alea.pct(45) { return; }
        self.lieux[l].grenier -= n;
        self.lieux[vers].grenier += n;
        self.lieux[vers].colere = (self.lieux[vers].colere - 15).max(0);
        let t = self.dire("grain_envoye", Scene { a: Some(c), l: Some(vers), mots: &[("n", n.to_string()), ("de", dl(l))], ..Default::default() });
        let x = self.evt(Genre::Matiere, vers, 24, format!("Du grain {} arrive {}", dl(l), al(vers)), t, &[(Role::Acteur, c)], &[e]);
        for q in self.par_lieu[vers].clone() { if q != c && self.adulte(q) && self.alea.pct(30) { self.retenir(q, c, 18, x, "du grain, l'année où il n'y en avait plus".into()); } }
        self.reputer(c, Renom::Juste, 18, x);
        if let Some(k) = self.nouvelles.iter_mut().find(|x| x.evt == e) { k.aidee = true; }
        self.echos.push(x);
    }

    /// La peste n'est pas encore là. On le sait, et l'on cloue les volets avant.
    fn fermer_ses_portes(&mut self, e: Eid, l: Lid) {
        let ou = self.evts[e].lieu;
        if self.peste_ici(ou).is_none() || self.peste_ici(l).is_some() || !self.lieux[l].voisins.contains(&ou) { return; }
        let t = self.dire("portes_closes", Scene { l: Some(l), mots: &[("ou", al(ou))], ..Default::default() });
        let x = self.evt(Genre::Peste, l, 18, format!("On ferme les portes {}", al(l)), t, &[], &[e]);
        self.echos.push(x);
    }
}
