//! Élever quelqu'un : ce qu'on lui montre, ce qu'on oublie, le lit vide un matin, et ce que les frères se disent devant le coffre.
//!
//! Ce que le joueur fait des siens est dans `bulle/enfants.rs`.

use super::*;

/// En dessous, on regarde la route. Un enfant part d'assez haut : c'est de son sang qu'il s'agit.
pub(crate) const BOUDE: i32 = 12;

/// Ce qu'un parent fait d'une journée, quand il ne montre pas son métier.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(crate) enum Jour { Poteau, Raconter, Envoyer, Gronder, Absent }

impl Monde {
    /// Ce qu'une journée laisse à un enfant, et ce qu'il en garde.
    pub(crate) fn passer_un_jour(&mut self, p: Pid, c: Pid, j: Jour) -> Eid {
        let l = self.personnes[c].lieu;
        let honte = matches!(self.personnes[p].renom, Some(Renom::Cruel | Renom::Lache | Renom::Parjure));
        let armes = self.personnes[p].traits.armes;
        let t = &mut self.personnes[c].traits;
        let (cle, titre, poids, motif) = match j {
            Jour::Poteau => {
                t.armes = (t.armes + 3 + (armes - t.armes).max(0) / 15).min(armes.max(t.armes));
                t.courage = (t.courage + 2).min(100);
                ("enfance_poteau", "met un bâton dans la main", 9, "un bâton et un poteau")
            }
            Jour::Raconter => {
                (t.courage, t.ambition) = ((t.courage + 2).min(100), (t.ambition + 2).min(100));
                if honte { ("enfance_honte", "ne raconte pas tout", -7, "ce qu'on raconte, et qui est vrai") } else { ("enfance_conte", "raconte sa vie", 11, "des histoires, le soir") }
            }
            Jour::Envoyer => {
                let n = self.payer(Bourse::Lieu(l), Bourse::Personne(p), 2);
                self.pratiquer(c, Savoir::Champs, 250);
                if n == 0 { ("enfance_champs", "envoie travailler, pour rien,", -15, "des mains en sang pour rien") } else { ("enfance_champs", "envoie travailler", -13, "des mains en sang pour deux pièces") }
            }
            Jour::Gronder => {
                (t.honneur, t.ruse) = ((t.honneur + 4).min(100), (t.ruse + 1).min(100));
                ("enfance_dur", "parle durement", -9, "des mots durs")
            }
            Jour::Absent => ("enfance_absent", "n'est pas là pour", -13, "des mois sans personne"),
        };
        let t = self.dire(cle, Scene { a: Some(p), b: Some(c), l: Some(l), ..Default::default() });
        let a = if matches!(j, Jour::Envoyer | Jour::Absent) { tp(c) } else if j == Jour::Poteau { dp(c) } else { format!("à {}", tp(c)) };
        let e = self.evt(Genre::Enfance, l, 6 + self.rang(p) * 2, format!("{} {titre} {a}", tp(p)), t, &[(Role::Evoque, p), (Role::Acteur, c)], &[]);
        self.retenir(c, p, poids, e, motif.into());
        e
    }
    /// Le parent auprès de qui p grandit.
    pub(crate) fn aupres_de(&self, p: Pid) -> Option<Pid> {
        let q = &self.personnes[p];
        let mut v: Vec<Pid> = [q.mere, q.pere].into_iter().flatten().filter(|&x| self.vivant(x)).collect();
        if v.len() == 2 && (self.date / 3 + p as i32) % 2 == 0 { v.reverse(); }
        v.iter().copied().find(|&x| self.personnes[x].lieu == q.lieu).or(v.first().copied())
    }
    /// Celui de ses enfants à qui p laisse tout : celui à qui il l'a promis, sinon l'aîné.
    pub fn prefere(&self, p: Pid) -> Option<Pid> {
        let x = &self.personnes[p];
        let promis = self.testaments.iter().find(|t| t.0 == p).map(|t| t.1).filter(|&c| self.vivant(c) && x.enfants.contains(&c));
        promis.or_else(|| x.enfants.iter().copied().filter(|&c| self.vivant(c)).max_by_key(|&c| self.age(c)))
    }
    /// Ce que p sait le mieux faire de ses mains, s'il en sait assez pour le montrer.
    pub(crate) fn meilleur_savoir(&self, p: Pid) -> Option<Savoir> {
        [Savoir::Forge, Savoir::Soins, Savoir::Champs, Savoir::Discretion, Savoir::Tir].into_iter().max_by_key(|&s| (self.savoir(p, s), std::cmp::Reverse(s as usize))).filter(|&s| self.savoir(p, s) >= 15)
    }

    pub(super) fn vie_des_enfants(&mut self) {
        for f in self.fugues.clone() { self.suivre_une_fugue(f); }
        let testaments = std::mem::take(&mut self.testaments);
        self.testaments = testaments.into_iter().filter(|&(p, c)| (self.vivant(p) || self.joue(p)) && self.vivant(c)).collect();
        for c in self.vivants.clone() {
            self.des_de("vie_des_enfants", c);
            let mois = self.date - self.personnes[c].naissance;
            if !(84..=216).contains(&mois) || !self.vivant(c) || self.joue(c) || self.a_l_ecart(c) || self.malade(c) { continue; }
            let Some(p) = self.aupres_de(c) else { continue };
            if mois == 216 { self.devenir_grand(c, p); continue; }
            if self.personnes[p].lieu != self.personnes[c].lieu || self.fugues.iter().any(|f| f.qui == c) { continue; }
            if mois > 144 && self.opinion(c, p) < BOUDE && self.alea.sur10k(400) { self.fuguer(c, p); continue; }
            if self.joue(p) || self.a_l_ecart(p) || !self.alea.sur10k(17) { continue; }
            let t = self.personnes[p].traits;
            if self.alea.pct((38 + t.compassion / 3 + t.honneur / 6 - t.ambition / 4).clamp(15, 85)) {
                match self.alea.i32(0, 9) {
                    0 | 1 if mois >= 144 && t.armes > self.personnes[c].traits.armes + 5 => { self.passer_un_jour(p, c, Jour::Poteau); }
                    2..=4 => { self.passer_un_jour(p, c, Jour::Raconter); }
                    _ => { self.montrer(p, c); }
                }
            } else if mois >= 120 && self.personnes[p].maison.is_none() && t.avidite > 55 && self.alea.pct(35) { self.passer_un_jour(p, c, Jour::Envoyer); }
            else if self.alea.pct(30) { self.passer_un_jour(p, c, Jour::Gronder); } else { self.manquer(p, c); }
            if mois > 150 && self.alea.pct(12) { self.promettre_l_heritage(p, c); }
        }
    }

    /// Une journée où l'on a pris le temps.
    pub(crate) fn montrer(&mut self, p: Pid, c: Pid) -> Eid {
        let l = self.personnes[c].lieu;
        let s = self.meilleur_savoir(p);
        if let Some(s) = s { self.pratiquer(c, s, 900); }
        let x = match s {
            Some(Savoir::Forge) => "tenir un marteau", Some(Savoir::Soins) => "recoudre une plaie",
            Some(Savoir::Champs) => "lire le ciel avant la moisson", Some(Savoir::Tir) => "bander un arc sans trembler",
            Some(Savoir::Discretion) => "marcher sans bruit", None => "siffler avec deux doigts",
        };
        let t = self.dire("enfance_lecon", Scene { a: Some(p), b: Some(c), l: Some(l), mots: &[("x", x.into())] });
        let e = self.evt(Genre::Enfance, l, 7 + self.rang(p) * 2, format!("{} apprend quelque chose à {}", tp(p), tp(c)), t, &[(Role::Acteur, p), (Role::Acteur, c)], &[]);
        self.retenir(c, p, 16, e, format!("comment {x}"));
        e
    }
    /// Une journée où l'on avait promis d'être là.
    fn manquer(&mut self, p: Pid, c: Pid) {
        let l = self.personnes[c].lieu;
        let t = self.dire("enfance_manque", Scene { a: Some(p), b: Some(c), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Enfance, l, 7 + self.rang(p) * 2, format!("{} attend {}", tp(c), tp(p)), t, &[(Role::Acteur, p), (Role::Acteur, c)], &[]);
        let poids = -18 - self.alea.i32(0, 14);
        self.retenir(c, p, poids, e, "une promesse d'enfance".into());
    }
    /// Tout à l'un. Les autres étaient dans la pièce.
    pub(crate) fn promettre_l_heritage(&mut self, p: Pid, c: Pid) -> Option<Eid> {
        let freres: Vec<Pid> = self.personnes[p].enfants.iter().copied().filter(|&q| q != c && self.vivant(q) && self.age(q) >= 6).collect();
        if freres.is_empty() || self.personnes[p].maison.is_some() || self.testaments.contains(&(p, c)) || self.prefere(p) == Some(c) { return None; }
        self.testaments.retain(|t| t.0 != p);
        self.testaments.push((p, c));
        let l = self.personnes[p].lieu;
        let t = self.dire("enfance_promesse", Scene { a: Some(p), b: Some(c), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Enfance, l, 12, format!("{} promet tout à {}", tp(p), tp(c)), t, &[(Role::Acteur, p), (Role::Acteur, c)], &[]);
        self.retenir(c, p, 20, e, "une promesse tenue d'avance".into());
        for q in freres { self.retenir(q, p, -24, e, "une promesse faite à un autre".into()); self.retenir(q, c, -16, e, "être le préféré".into()); }
        Some(e)
    }

    // ---------- Le lit vide ----------

    fn fuguer(&mut self, c: Pid, p: Pid) {
        let l = self.personnes[c].lieu;
        let Some(vers) = (!self.lieux[l].voisins.is_empty()).then(|| *self.alea.elire(&self.lieux[l].voisins.clone())) else { return };
        if self.isole(l) || self.isole(vers) || self.siege_devant(l).is_some() { return; }
        let causes: Vec<Eid> = self.pire_contre(c, p).map(|s| s.evt).into_iter().collect();
        let t = self.dire("enfance_fugue", Scene { a: Some(c), b: Some(p), l: Some(vers), ..Default::default() });
        let e = self.evt(Genre::Enfance, l, 18 + self.rang(p) * 4, format!("Le lit {} est vide", dp(c)), t, &[(Role::Acteur, c), (Role::Evoque, p)], &causes);
        self.placer(c, vers);
        self.fugues.push(Fugue { qui: c, de: l, vers, depuis: self.date, evt: e });
    }
    fn suivre_une_fugue(&mut self, f: Fugue) {
        let c = f.qui;
        // On l'a emmené ailleurs, ou il n'y a plus personne chez qui rentrer.
        if !self.vivant(c) || self.personnes[c].lieu != f.vers || self.a_l_ecart(c) { self.fugues.retain(|x| x.qui != c); return; }
        let Some(p) = self.aupres_de(c).filter(|_| !self.adulte(c)) else { self.fugues.retain(|x| x.qui != c); return };
        if self.date - f.depuis < 2 || self.joue(p) || !self.alea.pct(16) || self.isole(f.vers) { return; }
        let t = self.personnes[p].traits;
        if self.alea.pct(25 + t.compassion / 2) { self.ramener(c, p); } else if self.alea.pct(20) {
            let t = self.dire("enfance_seul", Scene { a: Some(c), b: Some(p), l: Some(f.vers), ..Default::default() });
            let e = self.evt(Genre::Enfance, f.vers, 12, format!("{} ne rentrera pas", tp(c)), t, &[(Role::Acteur, c), (Role::Evoque, p)], &[f.evt]);
            self.retenir(c, p, -26, e, "personne n'est venu".into());
            self.fugues.retain(|x| x.qui != c);
        }
    }
    /// p a fait la route, et n'a rien dit au retour.
    pub(crate) fn ramener(&mut self, c: Pid, p: Pid) -> Option<Eid> {
        let f = *self.fugues.iter().find(|x| x.qui == c)?;
        self.fugues.retain(|x| x.qui != c);
        let chez = if self.joue(p) { f.de } else { self.personnes[p].lieu };
        let t = self.dire("enfance_retour", Scene { a: Some(p), b: Some(c), l: Some(f.vers), ..Default::default() });
        let e = self.evt(Genre::Enfance, f.vers, 14 + self.rang(p) * 3, format!("{} ramène {}", tp(p), tp(c)), t, &[(Role::Acteur, p), (Role::Acteur, c)], &[f.evt]);
        self.placer(c, chez);
        self.retenir(c, p, 34, e, "être venu me chercher".into());
        Some(e)
    }

    /// Dix-huit ans. On prend le tablier, ou on le jette.
    fn devenir_grand(&mut self, c: Pid, p: Pid) {
        self.fugues.retain(|x| x.qui != c);
        let q = &self.personnes[c];
        if q.maison.is_some() || matches!(q.metier, Metier::Noble | Metier::Pretre) { return; }
        let (l, o) = (q.lieu, self.opinion(c, p));
        if o >= BOUDE + 25 {
            if !self.alea.pct(12) { return; }
            if let Some(s) = self.meilleur_savoir(p) { self.pratiquer(c, s, 1200); }
            let t = self.dire("enfance_tablier", Scene { a: Some(c), b: Some(p), l: Some(l), ..Default::default() });
            // Ce qu'on lui a montré petit, et qu'il n'a pas oublié.
            let causes: Vec<Eid> = self.personnes[c].souvenirs.iter().filter(|s| s.cible == p && s.poids > 0 && s.herite_de.is_none()).max_by_key(|s| (s.poids, s.evt)).map(|s| s.evt).into_iter().collect();
            let e = self.evt(Genre::Enfance, l, 10, format!("{} fait comme {}", tp(c), tp(p)), t, &[(Role::Acteur, c), (Role::Evoque, p)], &causes);
            self.retenir(p, c, 14, e, "un tablier repris".into());
        } else if o < BOUDE {
            let causes: Vec<Eid> = self.pire_contre(c, p).map(|s| s.evt).into_iter().collect();
            let m = self.metier_pour(c, l, Some(self.personnes[p].metier));
            self.personnes[c].metier = m;
            let t = self.dire("enfance_refus", Scene { a: Some(c), b: Some(p), l: Some(l), ..Default::default() });
            let e = self.evt(Genre::Enfance, l, 14, format!("{} ne fera pas comme {}", tp(c), tp(p)), t, &[(Role::Acteur, c), (Role::Evoque, p)], &causes);
            self.retenir(p, c, -14, e, "un tablier par terre".into());
        }
    }

    // ---------- Le coffre ----------

    /// h a tout eu. Un autre avait compté sur la moitié.
    pub(super) fn se_disputer_l_heritage(&mut self, p: Pid, h: Pid, or: i64, mort: Eid) {
        if or < 8 || !self.adulte(h) || self.alea.pct(45) || !self.personnes[p].enfants.contains(&h) || self.a_l_ecart(h) { return; }
        let lese = self.personnes[p].enfants.iter().copied().filter(|&c| c != h && self.disponible(c) && self.personnes[c].maison.is_none()).max_by_key(|&c| (self.personnes[c].traits.avidite, c));
        let Some(c) = lese.filter(|&c| self.personnes[c].traits.avidite > 42) else { return };
        let l = self.personnes[p].lieu;
        // Chacun a déjà eu sa part, ou personne n'oserait la demander.
        let us = self.coutume(l, Usance::Heritage);
        if us > 0 && !self.testaments.iter().any(|t| t.0 == p) || us < 0 && self.alea.pct(70) { return; }
        let (th, tc) = (self.personnes[h].traits, self.personnes[c].traits);
        // Le joueur, on lui laisse le temps de se décider : son frère lui en parlera.
        if !self.joue(h) && th.compassion + th.honneur / 2 > 78 && self.alea.pct(70) {
            let n = self.payer(Bourse::Personne(h), Bourse::Personne(c), or / 2);
            let t = self.dire("enfance_partage", Scene { a: Some(h), b: Some(c), l: Some(l), mots: &[("n", mercenaires::or(n))] });
            let e = self.evt(Genre::Enfance, l, 14, format!("{} et {} partagent", tp(h), tp(c)), t, &[(Role::Acteur, h), (Role::Acteur, c)], &[mort]);
            self.retenir(c, h, 26, e, "un partage au milieu".into());
            return;
        }
        let vole = tc.ruse > 55 && tc.honneur < 45 && !self.joue(h) && self.alea.pct(60);
        let n = if vole { self.payer(Bourse::Personne(h), Bourse::Personne(c), or * 2 / 3) } else { or };
        let t = self.dire(if vole { "enfance_vole" } else { "enfance_dispute" }, Scene { a: Some(h), b: Some(c), l: Some(l), mots: &[("n", mercenaires::or(n))] });
        let e = self.evt(Genre::Enfance, l, 20, format!("{} et {} se disputent un héritage", tp(h), tp(c)), t, &[(Role::Acteur, h), (Role::Acteur, c)], &[mort]);
        self.retenir(c, h, if vole { -18 } else { -38 }, e, HERITAGE.into());
        if vole { self.retenir(h, c, -42, e, HERITAGE.into()); }
    }
    /// Il revient sur ce qui s'est dit devant le coffre.
    pub(crate) fn partager_enfin(&mut self, h: Pid, c: Pid, n: i64) -> i64 {
        let causes: Vec<Eid> = self.personnes[c].souvenirs.iter().filter(|s| s.cible == h && s.motif == HERITAGE).map(|s| s.evt).collect();
        let l = self.personnes[c].lieu;
        let n = self.payer(Bourse::Personne(h), Bourse::Personne(c), n);
        let t = self.dire("enfance_partage", Scene { a: Some(h), b: Some(c), l: Some(l), mots: &[("n", mercenaires::or(n))] });
        let e = self.evt(Genre::Enfance, l, 14, format!("{} et {} partagent", tp(h), tp(c)), t, &[(Role::Acteur, h), (Role::Acteur, c)], &causes);
        self.personnes[c].souvenirs.retain(|s| !(s.cible == h && s.motif == HERITAGE));
        self.retenir(c, h, 30, e, "un partage au milieu".into());
        n
    }
}
/// Ce que retient celui qui n'a rien eu.
pub(crate) const HERITAGE: &str = "ce qu'on avait laissé pour deux";
