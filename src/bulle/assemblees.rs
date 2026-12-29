//! Ce qui rassemble un village en plein jour : des noces, un enterrement, un berceau, une dispute, une veillée. Un jour vaut un mois : ce que la chronique vient d'écrire se joue le jour même, avec ceux que cela regarde.
//!
//! La chronique décide de tout ; ici, on y va, et l'on se souvient de qui est venu.
//!
//! Repères : Ce qui rassemble le village dans la journée (`Assemblee`, `Rite`) : noces, adieux, berceau, dispute, veillée. `convoquer()` les tire au matin de ce que le mois vient d'écrire, `attendu()` y envoie chacun, `y_etre()` retient que le joueur est venu.

use super::*;

/// Combien de secondes à côté des autres pour qu'on se souvienne de nous.
const PRESENCE: u32 = 12;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Rite { Noces, Adieux, Berceau, Querelle,
    /// Le soir, quelqu'un raconte ce qui est arrivé ici, et c'est vrai.
    Veillee }

#[derive(Clone, Debug)]
pub struct Assemblee {
    pub quoi: Rite,
    /// Ce qu'on fête, ce qu'on pleure, ou ce qu'on se reproche.
    pub evt: Eid,
    /// Ceux dont c'est le jour.
    pub coeur: Vec<Pid>,
    pub venus: Vec<Pid>,
    /// Là où l'on se retrouve, et sous quel toit s'il fait mauvais.
    pub ou: Case,
    toit: Option<usize>,
    /// En minutes depuis minuit.
    debut: i64,
    fin: i64,
    annoncee: bool,
    vu: u32,
}

impl Bulle {
    /// Ce qui se tient aujourd'hui à cette heure, là où nous sommes.
    pub fn assemblee(&self) -> Option<&Assemblee> {
        let m = (self.tic % JOUR * 1440 / JOUR) as i64;
        self.assemblees.iter().find(|a| (a.debut..a.fin).contains(&m) && self.route.is_none())
    }

    /// Combien y sont déjà, dehors ou sous le bon toit.
    pub fn reunis(&self, a: &Assemblee) -> usize {
        a.coeur.iter().chain(&a.venus).filter(|&&p| self.corps_de(p).is_some_and(|c| match a.toit { Some(b) => self.est_dans(c, b), None => c.dedans.is_none() && (c.x - a.ou.0 * CASE).abs() < 8 * CASE && (c.y - a.ou.1 * CASE).abs() < 8 * CASE })).count()
    }

    /// Au matin : ce que le mois a fait d'ici devient la journée.
    pub(super) fn convoquer(&mut self, avant: Eid) {
        self.assemblees.clear();
        if self.route.is_some() || self.desert() || self.peste() || self.assiege() || self.bataille.is_some() || self.w.foire_ici(self.lieu) || self.ciel() == Ciel::Tempete { return; }
        let ici: Vec<Eid> = (avant..self.w.evts.len()).filter(|&e| self.w.evts[e].lieu == self.lieu).collect();
        for e in ici {
            let x = &self.w.evts[e];
            let acteurs: Vec<Pid> = x.acteurs.iter().map(|a| a.1).collect();
            let quoi = match x.genre {
                Genre::Mariage => Rite::Noces,
                Genre::Naissance => Rite::Berceau,
                Genre::Affront | Genre::Rivalite if x.acteurs.len() == 2 => Rite::Querelle,
                _ if acteurs.iter().any(|&p| self.w.personnes[p].evt_mort == Some(e)) => Rite::Adieux,
                _ => continue,
            };
            self.reunir(quoi, e, &acteurs);
        }
        if !self.assemblees.iter().any(|a| a.quoi == Rite::Querelle) { self.se_disputer(); }
        if (self.tic / JOUR + self.lieu as u64).is_multiple_of(3) { self.veiller_ensemble(); }
    }

    /// Deux voisins qui s'en veulent finissent par se le dire sur la place.
    fn se_disputer(&mut self) {
        let (w, jour) = (&self.w, self.tic / JOUR);
        let la = |p: Pid| p != self.moi && w.adulte(p) && self.libre_ce_jour(p);
        let pire = w.par_lieu[self.lieu].iter().copied().filter(|&p| la(p) && (p as u64 * 13 + jour).is_multiple_of(4))
            .flat_map(|p| w.personnes[p].souvenirs.iter().filter(|s| s.poids < 0 && w.poids_actuel(s) <= -24 && w.vivant(s.cible) && w.personnes[s.cible].lieu == self.lieu).map(move |s| (w.poids_actuel(s), p, s.cible, s.evt)))
            .filter(|x| la(x.2)).min();
        if let Some((_, p, q, e)) = pire { self.reunir(Rite::Querelle, e, &[p, q]); }
    }

    /// Le plus vieux d'ici qui a encore sa tête raconte ce qu'il a vu de plus grave.
    fn veiller_ensemble(&mut self) {
        let w = &self.w;
        let conteur = w.par_lieu[self.lieu].iter().copied().filter(|&p| p != self.moi && w.age(p) >= 40 && w.personnes[p].maison.is_none() && self.libre_ce_jour(p)).max_by_key(|&p| (w.age(p), p));
        let Some(p) = conteur else { return };
        let vu = |x: &Evenement| x.lieu == self.lieu && x.poids >= 22 && x.date >= w.personnes[p].naissance + 8 * 12 && w.date - x.date > 60 && x.titre.len() < 90;
        let mut v: Vec<(i32, Eid)> = w.evts.iter().enumerate().filter(|(_, x)| vu(x)).map(|(e, x)| (x.poids, e)).collect();
        v.sort_unstable_by(|a, b| b.cmp(a));
        // Pas toujours la même histoire : l'une des cinq qui comptent.
        v.truncate(5);
        if v.is_empty() { return; }
        let e = v[(self.tic / JOUR / 3) as usize % v.len()].1;
        self.reunir(Rite::Veillee, e, &[p]);
    }

    fn libre_ce_jour(&self, p: Pid) -> bool { self.habite_ici(p) && self.w.vivant(p) && self.w.age(p) >= 5 && self.w.captif(p).is_none() && !self.guide(p) && !self.w.malade(p) && !self.w.est_garde(p) }

    fn reunir(&mut self, quoi: Rite, evt: Eid, acteurs: &[Pid]) {
        let deja = self.assemblees.iter().filter(|a| a.quoi == quoi).count();
        if deja >= if quoi == Rite::Adieux { 2 } else { 1 } { return; }
        let w = &self.w;
        let vifs: Vec<Pid> = acteurs.iter().copied().filter(|&p| p != self.moi && self.libre_ce_jour(p)).collect();
        // Autour de qui l'on se retrouve, et qui l'on vient voir.
        let (coeur, pour): (Vec<Pid>, Vec<Pid>) = match quoi {
            Rite::Adieux => { let v: Vec<Pid> = acteurs.iter().copied().filter(|&p| w.personnes[p].evt_mort == Some(evt)).collect(); (w.par_lieu[self.lieu].iter().copied().filter(|&p| self.libre_ce_jour(p) && p != self.moi && v.iter().any(|&m| w.proche(p, m) == 3)).collect(), v) }
            Rite::Berceau => { let v: Vec<Pid> = vifs.iter().copied().filter(|&p| w.adulte(p)).collect(); (v.clone(), v) }
            Rite::Veillee => (vifs.clone(), vifs),
            Rite::Noces | Rite::Querelle => { if vifs.len() < 2 { return; } (vifs[..2].to_vec(), vifs[..2].to_vec()) }
        };
        if pour.is_empty() || quoi == Rite::Berceau && coeur.is_empty() { return; }
        let (combien, seuil) = match quoi { Rite::Noces => (24, 6), Rite::Adieux => (20, 12), Rite::Berceau => (8, 20), Rite::Querelle => (7, 200), Rite::Veillee => (13, 200) };
        let jour = self.tic / JOUR;
        let mut venus: Vec<(i32, Pid)> = w.par_lieu[self.lieu].iter().copied().filter(|&p| p != self.moi && !coeur.contains(&p) && self.libre_ce_jour(p)).filter_map(|p| {
            // Une dispute attire ceux qui passent ; le reste, ceux qui tiennent à vous.
            if matches!(quoi, Rite::Querelle | Rite::Veillee) { return (w.age(p) >= 10).then_some(((p as u64 * 29 + jour * 7) as i32 % 97, p)); }
            let n = pour.iter().map(|&q| 30 * w.proche(p, q) + if w.lien_avec(p, q).is_some_and(|k| k.ami) { 40 } else { 0 } + w.opinion(p, q)).max().unwrap_or(0);
            (n >= seuil).then_some((-n, p))
        }).collect();
        venus.sort_unstable();
        let venus: Vec<Pid> = venus.into_iter().take(combien).map(|x| x.1).collect();
        let beau = self.fait_bon();
        let porte = |b: usize| self.plan.batiments[b].porte;
        let (ou, toit) = match quoi {
            Rite::Noces | Rite::Veillee => ((CENTRE.0 + 5, CENTRE.1 + 3), if beau { None } else { self.plan.premier(Usage::Taverne) }),
            Rite::Adieux => (self.plan.premier(Usage::Chapelle).map_or(CENTRE, porte), None),
            Rite::Berceau => (porte(self.logis(coeur[0])), None),
            Rite::Querelle => { if !beau { return; } ((CENTRE.0 - 5, CENTRE.1 + 3), None) }
        };
        let (debut, fin) = match quoi { Rite::Noces => (14 * 60, 22 * 60), Rite::Adieux => (8 * 60 + 90 * deja as i64, 9 * 60 + 30 + 90 * deja as i64), Rite::Berceau => (11 * 60, 12 * 60 + 30), Rite::Querelle => (16 * 60, 17 * 60 + 15), Rite::Veillee => (18 * 60 + 30, 21 * 60 + 30) };
        let ou = self.plan.praticable(ou).unwrap_or(CENTRE);
        self.assemblees.push(Assemblee { quoi, evt, coeur, venus, ou, toit, debut, fin, annoncee: false, vu: 0 });
    }

    /// Ce que p fait de cette heure, s'il est attendu quelque part.
    pub(super) fn attendu(&self, p: Pid, m: i64) -> Option<(Cible, Fait)> {
        for a in &self.assemblees {
            let (coeur, venu) = (a.coeur.contains(&p), a.venus.contains(&p));
            if !coeur && !venu { continue; }
            // Le soir d'un enterrement, les siens veillent.
            if a.quoi == Rite::Adieux && coeur && (18 * 60..22 * 60).contains(&m) { return Some((Cible::Batiment(self.logis(p)), Fait::Prie)); }
            if !(a.debut..a.fin).contains(&m) { continue; }
            if let Some(b) = a.toit { return Some((Cible::Batiment(b), Fait::Boit)); }
            let tour = (p as i64 * 7 + m / 40) % 3;
            return Some(match a.quoi {
                // On danse, on souffle, on y retourne.
                Rite::Noces => (Cible::Autour(a.ou, if coeur { 2 } else { 5 }), if coeur || tour > 0 { Fait::Joue } else { Fait::Flane }),
                Rite::Adieux => (Cible::Autour(a.ou, if coeur { 2 } else { 4 }), Fait::Prie),
                Rite::Berceau => (Cible::Autour(a.ou, 3), Fait::Flane),
                Rite::Veillee => (Cible::Autour(a.ou, if coeur { 1 } else { 3 }), if coeur { Fait::Attend } else { Fait::Flane }),
                Rite::Querelle => (Cible::Autour(a.ou, if coeur { 1 } else { 4 }), if coeur { Fait::Attend } else { Fait::Flane }),
            });
        }
        None
    }

    /// Une fois par seconde : on annonce, on parle, et l'on remarque qui est là.
    pub(super) fn tenir_l_assemblee(&mut self) {
        if !self.tic.is_multiple_of(TICS_PAR_SECONDE) || self.route.is_some() || self.captif.is_some() || !self.w.vivant(self.moi) { return; }
        let m = (self.tic % JOUR * 1440 / JOUR) as i64;
        let Some(k) = self.assemblees.iter().position(|a| (a.debut..a.fin).contains(&m)) else { return };
        let a = self.assemblees[k].clone();
        if !a.annoncee { self.assemblees[k].annoncee = true; if let Some(t) = self.annonce(&a) { self.noter(t); } }
        let Some(i) = self.indice(self.moi) else { return };
        let ici = self.ou(i);
        let pres = |s: &Self, r: i32| match a.toit { Some(b) => s.est_dans(&s.corps[i], b), None => s.corps[i].dedans.is_none() && (ici.0 - a.ou.0 * CASE).pow(2) + (ici.1 - a.ou.1 * CASE).pow(2) < (r * CASE).pow(2) };
        if !pres(self, 14) { return; }
        if pres(self, 8) && !self.corps[i].degaine { self.assemblees[k].vu += 1; if a.vu + 1 == PRESENCE { self.y_etre(&a); } }
        if self.comptoir.is_none() && self.parole.as_ref().is_none_or(|p| self.tic - p.2 > 7 * TICS_PAR_SECONDE) { self.en_parler_tout_haut(&a); }
    }

    fn annonce(&self, a: &Assemblee) -> Option<String> {
        let w = &self.w;
        let nom = |p: Pid| w.nom(p);
        Some(match a.quoi {
            Rite::Noces => format!("{} {} et {} se marient.", if a.toit.is_some() { "Il fait trop mauvais pour danser dehors : on pousse les tables de la taverne." } else { "On sort les bancs sur la place." }, nom(a.coeur[0]), nom(a.coeur[1])),
            Rite::Adieux => { let v = w.evts[a.evt].acteurs.iter().map(|x| x.1).find(|&p| w.personnes[p].evt_mort == Some(a.evt))?; format!("La cloche. On enterre {}.", nom(v)) }
            Rite::Berceau => format!("On se presse à la porte {} : il y a un enfant de plus.", de(&nom(a.coeur[0]))),
            Rite::Veillee => format!("{}. {} va raconter.", if a.toit.is_some() { "On se serre à la taverne" } else { "On s'assied en rond sur la place" }, nom(a.coeur[0])),
            Rite::Querelle => format!("Des cris sur la place. C'est {} et {}.", nom(a.coeur[0]), nom(a.coeur[1])),
        })
    }

    /// Celui qui parle est là, debout, et n'a rien d'autre à dire que cela.
    fn en_parler_tout_haut(&mut self, a: &Assemblee) {
        let la = |p: &&Pid| self.corps_de(**p).is_some_and(|c| c.dedans.is_none_or(|b| a.toit == Some(b)) && c.chemin.len() < 6 && c.combat.contre.is_none() && !c.occupe()) && self.w.adulte(**p);
        // Dans une dispute, ils parlent chacun à leur tour ; ailleurs, c'est plutôt l'assistance.
        let v: Vec<Pid> = if a.quoi == Rite::Querelle { a.coeur.iter().filter(la).copied().collect() } else { a.venus.iter().chain(&a.coeur).filter(la).copied().collect() };
        if v.is_empty() || a.quoi == Rite::Querelle && v.len() < 2 { return; }
        // Compté depuis le début : une histoire commence par son commencement.
        let n = ((self.tic % JOUR).saturating_sub(a.debut as u64 * JOUR / 1440) / TICS_PAR_SECONDE / 8) as usize;
        let q = v[n % v.len()];
        let (w, prenom) = (&self.w, |p: Pid| self.w.personnes[p].prenom.clone());
        let mort = w.evts[a.evt].acteurs.iter().map(|x| x.1).find(|&p| w.personnes[p].evt_mort == Some(a.evt));
        let t = match (a.quoi, a.coeur.contains(&q)) {
            (Rite::Veillee, _) => {
                let (p, x) = (a.coeur[0], &w.evts[a.evt]);
                let (ans, pl) = ((w.date - x.date) / 12, Plume::new(w));
                let mots = [format!("« C'était il y a {ans} ans. {}. »", pl.titre(a.evt)), format!("« J'avais {} ans. Je n'ai rien dit, à l'époque. »", (x.date - w.personnes[p].naissance) / 12),
                    match x.causes.first() { Some(&c) => format!("« Et tout cela pour quoi ? {}. Voilà pour quoi. »", pl.titre(c)), None => "« On n'a jamais su pourquoi. »".into() }, "« La suite, vous la connaissez. Vous marchez dessus. »".to_string()];
                // Le conteur a la parole ; de temps en temps, quelqu'un l'interrompt.
                if n == 3 && q != p { self.parole = Some((q, ["« Tu l'avais racontée autrement. »", "« Et après ? »", "« Chut. »"][(p + q) % 3].into(), self.tic)); return; }
                // L'histoire finie, chacun se remet à parler à son voisin.
                if let Some(t) = mots.get(n / 4 * 3 + n % 4) { self.parole = Some((p, t.clone(), self.tic)); }
                return;
            }
            (Rite::Noces, true) => ["« Mes pieds. Je ne sens plus mes pieds. »".to_string(), "« Reste. Mange quelque chose. »".into(), "« C'est aujourd'hui, alors. »".into()][n % 3].clone(),
            (Rite::Noces, false) => [format!("« À {} ! À {} ! »", prenom(a.coeur[0]), prenom(a.coeur[1])), "« Je leur donne dix ans. Ou trente. »".into(), "« Qui a mis de l'eau dans le vin ? »".into(),
                "« Moi, j'ai pleuré. C'est la fumée. »".into(), format!("« {} danse comme on bat le blé. »", prenom(a.coeur[n / 5 % 2]))][n % 5].clone(),
            (Rite::Adieux, c) => {
                let Some(m) = mort else { return };
                if c { ["« Il faisait froid, et je n'ai pas rallumé. »".to_string(), format!("« {} aurait trouvé qu'il y a trop de monde. »", prenom(m)), "« Merci d'être là. »".into()][n % 3].clone() }
                else if w.age(m) < 13 { ["« On ne devrait pas faire de si petites boîtes. »", "« Ne dis rien. Il n'y a rien à dire. »"][n % 2].into() }
                else { [format!("« {} me devait un râteau. Qu'il le garde. »", prenom(m)).replace("Qu'il", if w.femme(m) { "Qu'elle" } else { "Qu'il" }), "« Hier encore, on parlait du temps. »".into(),
                    "« La terre est dure, en cette saison. »".into(), format!("« {}. Je dis son nom, c'est tout. »", prenom(m))][n % 4].clone() }
            }
            (Rite::Berceau, true) => ["« Parlez moins fort. »", "« Dix doigts. J'ai compté deux fois. »"][n % 2].into(),
            (Rite::Berceau, false) => ["« Fais voir. Oh. Il est tout plié. »", "« Il a ton nez, le pauvre. »", "« J'ai apporté du bouillon. »"][n % 3].into(),
            (Rite::Querelle, _) => {
                let autre = a.coeur.iter().copied().find(|&x| x != q).unwrap_or(q);
                let motif = w.personnes[q].souvenirs.iter().filter(|s| s.cible == autre && s.poids < 0).min_by_key(|s| w.poids_actuel(s)).map(|s| Plume::new(w).texte(&s.motif, false));
                match (motif, n % 3) { (Some(m), 0 | 1) => format!("« Et {m}, {} ? Tu l'as oublié, ça ? »", prenom(autre)), (_, 2) => "« Répète. Répète-le devant tout le monde. »".into(), _ => "« Je ne vois pas de quoi tu parles. »".into() }
            }
        };
        self.parole = Some((q, t, self.tic));
    }

    /// On est resté assez longtemps pour que cela compte.
    fn y_etre(&mut self, a: &Assemblee) {
        let (n, m, t) = match a.quoi {
            Rite::Noces => (10, "sa présence à nos noces", "On te met un gobelet dans la main. On se souviendra que tu étais là."),
            Rite::Adieux => (14, "sa présence, le jour où l'on enterrait l'un des nôtres", "Personne ne te demande qui tu es. On te fait une place."),
            Rite::Berceau => (6, "une visite au berceau", "On te montre l'enfant. Il dort."),
            Rite::Veillee => (5, "une veillée côte à côte", "Quelqu'un te passe la cruche sans se retourner."),
            Rite::Querelle => return,
        };
        for &p in &a.coeur { self.w.retenir(p, self.moi, n, a.evt, m.into()); }
        self.noter(t.into());
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Le plus gros village d'un petit monde, un matin de beau temps, et quatre adultes qui y vivent.
    fn matin() -> (Bulle, Vec<Pid>) {
        for graine in 1.. {
            let mut w = crate::sim::creer(Config { graine, annees: 60, population: 500 });
            w.avancer(18);
            let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap();
            // Ni brigands ni voleurs : c'est du village qu'on parle.
            w.bandes.clear();
            for p in &mut w.personnes { p.traits.honneur = 90; }
            let mut b = Bulle::new(w, l);
            b.assemblees.clear();
            while b.heure().0 != 7 { b.tic(); }
            b.assemblees.clear();
            let v: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&p| p != b.moi && b.w.adulte(p) && b.w.age(p) < 60 && b.w.personnes[p].maison.is_none() && b.libre_ce_jour(p)).collect();
            if b.fait_bon() && !b.peste() && !b.w.foire_ici(l) && v.len() >= 4 { return (b, v); }
        }
        unreachable!()
    }
    /// Arriver ailleurs un soir de pluie avec quelqu'un qu'on attendait à la taverne d'en face.
    #[test]
    fn on_ne_cherche_pas_ici_la_taverne_d_avant() {
        let (mut b, v) = matin();
        while b.heure().0 != 19 { b.tic(); }
        let ailleurs = (0..b.w.lieux.len()).find(|&l| l != b.lieu && b.w.lieux[l].hameau.is_none()).unwrap();
        b.assemblees = vec![Assemblee { quoi: Rite::Veillee, evt: 0, coeur: vec![v[0]], venus: vec![], ou: CENTRE, toit: Some(999), debut: 0, fin: 24 * 60, annoncee: false, vu: 0 }];
        b.w.placer(v[0], ailleurs);
        b.lieu = ailleurs;
        b.peupler();
        for _ in 0..JOUR / 24 { b.tic(); }
        assert!(b.corps_de(v[0]).is_some() && b.assemblees.is_empty());
    }

    fn autour(b: &Bulle, k: usize) -> usize {
        let a = &b.assemblees[k];
        b.reunis(a)
    }

    #[test]
    fn un_mariage_un_enterrement_une_dispute_se_voient() {
        let (mut b, v) = matin();
        let l = b.lieu;
        let mort = b.w.personnes.iter().position(|p| p.evt_mort.is_some()).unwrap();
        for &p in &v { for &q in &v[..2] { b.w.retenir(p, q, 30, 0, "un service".into()); } }
        let avant = b.w.evts.len();
        b.w.evt(Genre::Mariage, l, 5, "Mariage".into(), String::new(), &[(Role::Acteur, v[0]), (Role::Acteur, v[1])], &[]);
        let e = b.w.evt(Genre::Mort, l, 5, "Mort".into(), String::new(), &[(Role::Victime, mort)], &[]);
        b.w.personnes[mort].evt_mort = Some(e);
        b.w.evt(Genre::Affront, l, 5, "Affront".into(), String::new(), &[(Role::Acteur, v[2]), (Role::Victime, v[3])], &[]);
        b.convoquer(avant);
        assert!([Rite::Noces, Rite::Querelle].iter().all(|r| b.assemblees.iter().any(|a| a.quoi == *r)));
        let mut foule = vec![0; b.assemblees.len()];
        while b.heure().0 < 21 { b.tic(); for (k, n) in foule.iter_mut().enumerate() { *n = (*n).max(autour(&b, k)); } }
        for (a, n) in b.assemblees.iter().zip(&foule) { if a.quoi != Rite::Adieux { assert!(*n >= 4, "{:?} : {n}", a.quoi); } }
    }

    #[test]
    fn on_se_souvient_de_qui_est_venu() {
        let (mut b, v) = matin();
        let (l, moi, avant) = (b.lieu, b.moi, b.w.evts.len());
        let e = b.w.evt(Genre::Mariage, l, 5, "Mariage".into(), String::new(), &[(Role::Acteur, v[0]), (Role::Acteur, v[1])], &[]);
        b.convoquer(avant);
        while b.heure().0 < 15 { b.tic(); }
        let ou = b.assemblees[0].ou;
        for _ in 0..30 * TICS_PAR_SECONDE { b.placer_sur(moi, ou); b.comptoir = None; b.tic(); }
        assert!(v[..2].iter().all(|&p| b.w.personnes[p].souvenirs.iter().any(|s| s.cible == moi && s.evt == e && s.poids > 0)));
        assert!(b.journal.iter().any(|j| j.1.contains("se marient")) && b.parole.is_some());
    }
}
