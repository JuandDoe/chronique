//! Ce que font les gens sans titre : leur métier, leurs champs, leurs bagarres, leurs mauvais coups, leurs grands mots.
//!
//! Tout ce que le jeu permet au joueur, n'importe quel habitant peut le tenter ici.

use super::{rescapes::Peril, *};

const JAMBE_DE_BOIS: i64 = 14;

impl Monde {
    /// Ce que p vaut dans un combat. Un membre perdu compte, du bois ou du fer un peu moins, et les années aussi.
    pub(crate) fn vigueur(&self, p: Pid) -> i32 {
        let q = &self.personnes[p];
        let manque: i32 = q.membres.iter().map(|m| match m { Moignon::Entier => 0, Moignon::Perdu => 18, Moignon::Remplace => 7 }).sum();
        let tir = if q.jet != Jet::Rien { self.savoir(p, Savoir::Tir) / 8 } else { 0 };
        (q.traits.armes + tir + self.tranchant(p) - manque - self.declin(p)).max(1)
    }
    pub(super) fn l_emporte(&mut self, a: Pid, b: Pid, appui: i32) -> bool { self.vigueur(a) + appui + self.alea.i32(0, 60) >= self.vigueur(b) + self.alea.i32(0, 60) }

    pub(super) fn vie_des_petites_gens(&mut self) {
        self.commettre_des_crimes();
        self.se_battre();
        self.se_faire_appareiller();
        self.parler_a_la_foule();
        self.user_du_don();
        match self.date.rem_euclid(12) {
            1 => self.exercer_son_metier(),
            2 => self.devenir_colporteur(),
            4 => self.preter_serment(),
            // Avant la moisson, on compte ce que chacun a de côté.
            7 => self.acheter_des_champs(),
            8 => self.moissonner_ses_champs(),
            _ => {}
        }
    }

    // ---------- Les mauvais coups ----------

    fn commettre_des_crimes(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("commettre_des_crimes", l as u64);
            if self.lieux[l].hameau.is_some() || !self.alea.sur10k(if self.a_faim(l) { 170 } else { self.au_temps(Air::Or, 110, 70) }) { continue; }
            let v: Vec<Pid> = self.par_lieu[l]
                .iter()
                .copied()
                .filter(|&p| {
                    let q = &self.personnes[p];
                    self.disponible(p)
                        && self.age(p) < 50
                        && q.maison.is_none()
                        && q.or() < 8
                        && q.traits.honneur < 42
                        && q.traits.ruse.max(q.traits.courage) > 50
                        && !matches!(q.metier, Metier::Pretre | Metier::Chevalier)
                })
                .collect();
            let Some(p) = self.tirer(&v) else { continue };
            if self.personnes[p].traits.courage > self.personnes[p].traits.ruse { self.tendre_la_main(p, l); } else { self.forcer_une_porte(p, l); }
        }
    }

    /// La bourse ou la vie. L'autre paie, ou se bat.
    fn tendre_la_main(&mut self, p: Pid, l: Lid) {
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.personnes[q].or() > 1 && self.proche(p, q) < 2 && self.rang(q) < 3).collect();
        let Some(q) = self.tirer(&v) else { return };
        let t = self.personnes[q].traits;
        let garde = self.personnes[q].metier == Metier::Chevalier || self.personnes[q].maison.is_some();
        let resiste = t.courage / 2 + self.vigueur(q) / 2 + if garde { 40 } else { 0 } + self.alea.i32(0, 30) > 34 + self.vigueur(p) / 2 + (self.prix_de_sa_tete(p) / 4) as i32;
        let e = self.detrousser(p, q, l, resiste);
        self.mettre_a_prix(p, e, if resiste { 5 } else { 6 + 4 * self.personnes[q].maison.is_some() as i64 });
        if resiste { let (g, d) = if self.l_emporte(p, q, 0) { (p, q) } else { (q, p) }; self.completer_rixe(e, "rixe_chute", g, d); return self.apres_les_coups(g, d, l, e); }
        let or = self.personnes[q].or();
        self.payer(Bourse::Personne(q), Bourse::Personne(p), or);
    }

    /// Une porte, la nuit.
    fn forcer_une_porte(&mut self, p: Pid, l: Lid) {
        let m = self.lieux[l].proprietaire;
        let manoir = self.maisons[m].siege == l && self.personnes[p].traits.ruse > 65 && self.alea.pct(35);
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.personnes[q].maison.is_none() && self.personnes[q].or() > 1 && self.proche(p, q) < 2).collect();
        let hote = if manoir { None } else { self.tirer(&v) };
        if hote.is_none() && !manoir { return; }
        let dedans: Vec<Pid> = hote.into_iter().chain(hote.and_then(|q| self.personnes[q].conjoint).filter(|&q| q != p && self.adulte(q) && self.personnes[q].lieu == l)).collect();
        let chance = 58 + self.personnes[p].traits.ruse / 4 + self.savoir(p, Savoir::Discretion) / 2 - 3 * dedans.len() as i32 - if manoir { 20 } else { 0 } - dedans.iter().map(|&q| self.chien_de_garde(q)).max().unwrap_or(0);
        self.pratiquer(p, Savoir::Discretion, 160);
        let vu = !self.alea.pct(chance.clamp(10, 95));
        let n = if vu { 0 } else if manoir { let n = self.alea.entre(12, 30); self.payer(Bourse::Maison(m), Bourse::Personne(p), n) } else { dedans.iter().map(|&q| { let or = self.personnes[q].or(); self.payer(Bourse::Personne(q), Bourse::Personne(p), or) }).sum() };
        if !vu && n == 0 { return; }
        let e = self.voler(p, l, if manoir { "au manoir" } else { "dans une maison" }, &dedans, vu);
        if vu {
            self.mettre_a_prix(p, e, 8);
            let gardes = self.par_lieu[l].iter().any(|&q| q != p && self.adulte(q) && self.personnes[q].metier == Metier::Chevalier);
            if gardes && self.alea.pct(35) { self.arreter(p, m, Some(e)); }
        }
    }

    // ---------- Les coups, et ce qu'ils laissent ----------

    fn se_battre(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("se_battre", l as u64);
            if !self.alea.sur10k(self.au_temps(Air::Fer, 95, 65)) { continue; }
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.age(p) < 60 && self.personnes[p].maison.is_none()).collect();
            let fiers: Vec<Pid> = v.iter().copied().filter(|&p| self.personnes[p].traits.courage > 52 && self.personnes[p].traits.compassion < 65).collect();
            let Some(a) = self.tirer(&fiers) else { continue };
            // Celui qu'on aime le moins. À défaut de rancune, il faut avoir beaucoup bu.
            let Some(b) = v.into_iter().filter(|&q| q != a && self.proche(a, q) < 2).min_by_key(|&q| (self.opinion(a, q), q)) else { continue };
            if self.opinion(a, b) > -15 && !self.alea.pct(35) { continue; }
            let e = self.agresser(a, b);
            let (g, d) = if self.l_emporte(a, b, 0) { (a, b) } else { (b, a) };
            // Un mage acculé appelle ce qu'il cache.
            if self.personnes[d].don != Don::Aucun && self.alea.pct(30) {
                self.appeler_le_feu(d, g, l, Some(e));
                let vus = [g];
                self.voir_le_don(d, &vus);
                continue;
            }
            self.completer_rixe(e, "rixe_chute", g, d);
            if self.personnes[g].traits.armes < 100 { self.personnes[g].traits.armes += 1; }
            self.apres_les_coups(g, d, l, e);
            if self.vivant(a) && self.captif(a).is_none() && self.alea.pct(8) { let m = self.lieux[l].proprietaire; if self.lieux[l].hameau.is_none() { self.arreter(a, m, Some(e)); } }
        }
    }

    /// d est à terre, de la main de g. Il en meurt, il y laisse un membre, ou quelqu'un le ramasse.
    pub(super) fn apres_les_coups(&mut self, g: Pid, d: Pid, l: Lid, e: Eid) {
        let n = self.alea.i32(0, 99);
        // Au bord de l'eau, un coup d'épaule suffit.
        let eau = (50..52).contains(&n) && self.port(l).is_some();
        if eau {
            self.completer_rixe(e, "rixe_eau", g, d);
            let brave = self.par_lieu[l].iter().copied().filter(|&q| q != g && q != d && self.disponible(q)).max_by_key(|&q| (self.personnes[q].traits.courage + 20 * self.proche(q, d), q));
            if let Some(q) = brave.filter(|_| self.alea.pct(85)) { return self.repecher(q, d, l, &[e]); }
        }
        if n < 2 || eau {
            if self.en_rechapper(d, l, Peril::Coups, &[e]) { return self.retenir(d, g, -60, e, "laissé pour mort".into()); }
            let temoins: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != g && q != d && self.disponible(q)).take(2).collect();
            let vu = self.alea.pct(70);
            return self.tuer_en_rixe(g, d, e, true, if vu { &temoins } else { &[] });
        }
        if n < 9 { self.estropier(g, d, e); } else if n < 24 { self.marquer(d, (n % 3 > 0 && self.ou_frapper(g, d) != Some(Vise::Tete)) as usize, e); }
        if self.personnes[d].traits.courage > 50 && self.alea.pct(14) { self.jurer(d, g, e); }
        let bon = self.par_lieu[l].iter().copied().filter(|&q| q != g && q != d && self.disponible(q) && self.personnes[q].maison.is_none() && self.opinion(q, d) > -10).max_by_key(|&q| (self.personnes[q].traits.compassion + self.savoir(q, Savoir::Soins) / 2, q));
        let Some(q) = bon.filter(|&q| self.personnes[q].traits.compassion > 55) else { return };
        if n < 40 { self.secourir(q, d, Some(e)); self.pratiquer(q, Savoir::Soins, 90); } else if n < 50 { self.recueillir(q, d, l, Some(e)); let e = self.evts.len() - 1; self.retenir(d, q, 30, e, "une couverture et une soupe".into()); }
    }

    /// Un bras ou une jambe, pour de bon.
    pub(super) fn estropier(&mut self, g: Pid, d: Pid, e: Eid) {
        let v: Vec<usize> = (0..4).filter(|&k| self.personnes[d].membres[k] == Moignon::Entier).collect();
        // Personne ne perd tout.
        if v.len() < 3 { return; }
        // On perd plutôt ce que l'autre visait.
        let visee: Vec<usize> = v.iter().copied().filter(|&k| match self.ou_frapper(g, d) { Some(Vise::Bras) => k < 2, Some(Vise::Jambes) => k >= 2, _ => true }).collect();
        let k = *self.alea.choix(if visee.is_empty() { &v } else { &visee });
        self.mutiler(g, d, e, MEMBRES_PERDABLES[k]);
    }

    /// Du bois pour une jambe, du fer pour un bras, s'il y a un artisan et de quoi le payer.
    fn se_faire_appareiller(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("se_faire_appareiller", p);
            let Some(k) = self.personnes[p].membres.iter().position(|&m| m == Moignon::Perdu) else { continue };
            if !self.disponible(p) || !self.alea.pct(6) { continue; }
            let l = self.personnes[p].lieu;
            let Some(x) = self.par_lieu[l].iter().copied().filter(|&x| x != p && self.disponible(x) && self.personnes[x].metier == Metier::Artisan).max_by_key(|&x| (self.savoir(x, Savoir::Forge), x)) else { continue };
            let bourse = match self.personnes[p].maison { Some(m) => Bourse::Maison(m), None => Bourse::Personne(p) };
            if self.solde(bourse) < JAMBE_DE_BOIS { continue; }
            self.payer(bourse, Bourse::Personne(x), JAMBE_DE_BOIS);
            self.personnes[p].membres[k] = Moignon::Remplace;
            self.pratiquer(x, Savoir::Forge, 200);
            let quoi = if k < 2 { "un bras de fer" } else { "une jambe de bois" };
            let causes: Vec<Eid> = self.personnes[p].souvenirs.iter().rev().find(|s| s.motif.ends_with("perdu") || s.motif.ends_with("perdue")).map(|s| s.evt).into_iter().collect();
            let t = self.dire("prothese", Scene { a: Some(p), b: Some(x), l: Some(l), mots: &[("quoi", quoi.into())] });
            let e = self.evt(Genre::Reconciliation, l, 12 + self.rang(p) * 4, format!("{} se fait tailler {quoi}", tp(p)), t, &[(Role::Acteur, p), (Role::Acteur, x)], &causes);
            self.retenir(p, x, 18, e, "un travail bien fait".into());
        }
    }

    // ---------- Le travail ----------

    /// p apprend en faisant. Plus on en sait, plus c'est lent.
    pub(crate) fn pratiquer(&mut self, p: Pid, s: Savoir, effort: i32) {
        let avant = self.su(p, s);
        if avant < 100 { self.personnes[p].savoirs[s as usize] += effort * (110 - avant) / 100; }
    }

    /// Une année de plus à l'établi, au chevet ou derrière la charrue.
    fn exercer_son_metier(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("exercer_son_metier", p);
            let s = match self.personnes[p].metier { Metier::Artisan => Savoir::Forge, Metier::Pretre => Savoir::Soins, Metier::Paysan => Savoir::Champs, _ => continue };
            if !self.disponible(p) { continue; }
            let avant = self.su(p, s);
            self.pratiquer(p, s, 220);
            let (n, l) = (self.su(p, s), self.personnes[p].lieu);
            // On ne vient de loin que pour qui n'a pas son égal dans les environs.
            let seul = |w: &Monde| std::iter::once(l).chain(w.lieux[l].voisins.iter().copied()).all(|v| w.par_lieu[v].iter().all(|&q| q == p || w.savoir(q, s) < MAITRE));
            if avant < MAITRE && n >= MAITRE && s != Savoir::Champs && seul(self) {
                let t = self.dire(if s == Savoir::Forge { "maitre_forge" } else { "maitre_soins" }, Scene { a: Some(p), l: Some(l), ..Default::default() });
                self.evt(Genre::Renom, l, 14, format!("On vient de loin voir {}", tp(p)), t, &[(Role::Acteur, p)], &[]);
            }
            if s == Savoir::Champs || n < 55 { continue; }
            if self.alea.pct(2) { self.prendre_un_apprenti(p, s, l); }
            if s == Savoir::Forge && self.alea.pct(1) { self.vendre_une_epee(p, l); }
        }
    }

    fn prendre_un_apprenti(&mut self, p: Pid, s: Savoir, l: Lid) {
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.age(q) < 26 && self.personnes[q].maison.is_none() && self.personnes[q].metier == Metier::Paysan && self.personnes[q].or() >= 3 && self.opinion(p, q) >= 0).collect();
        let Some(q) = self.tirer(&v) else { return };
        self.payer(Bourse::Personne(q), Bourse::Personne(p), 6);
        self.personnes[q].metier = if s == Savoir::Forge { Metier::Artisan } else { Metier::Pretre };
        // La base du métier vient avec les années, pas avec le tablier.
        self.personnes[q].savoirs[s as usize] -= 3000;
        let t = self.dire("apprenti", Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Amitie, l, 10, format!("{} entre en apprentissage chez {}", tp(q), tp(p)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &[]);
        self.retenir(q, p, 25, e, "un métier".into());
        self.retenir(p, q, 12, e, "un bon apprenti".into());
    }

    fn vendre_une_epee(&mut self, p: Pid, l: Lid) {
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.personnes[q].or() >= 12 && self.personnes[q].traits.courage > 50).collect();
        let Some(q) = self.tirer(&v) else { return };
        if self.lieux[l].matiere.reserves[Denree::Fer as usize] < 2 * matiere::BALLOT || self.marchander(l, Bien::Lame, q, Bourse::Personne(p)).is_none() { return; }
        if !self.puiser(l, Denree::Fer, 2 * matiere::BALLOT) { return; }
        let a = &mut self.personnes[q].traits.armes;
        *a = (*a + 5).min(100);
        self.pratiquer(p, Savoir::Forge, 340);
        let t = self.dire("epee_forgee", Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        self.evt(Genre::Fondation, l, 10, format!("Une lame pour {}", tp(q)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &[]);
    }

    /// Quelqu'un qui connaît les plantes, au bon moment. Rend vrai si p s'en tire.
    pub(super) fn soigner_par_les_herbes(&mut self, p: Pid, causes: &[Eid]) -> bool {
        let l = self.personnes[p].lieu;
        let Some(q) = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.savoir(q, Savoir::Soins) >= 50 && self.opinion(q, p) > -30).max_by_key(|&q| (self.savoir(q, Savoir::Soins), q)) else { return false };
        if !self.alea.pct(self.savoir(q, Savoir::Soins) / 6) { return false; }
        self.pratiquer(q, Savoir::Soins, 220);
        let t = self.dire("herbes", Scene { a: Some(q), b: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Reconciliation, l, 8 + self.rang(p) * 5, format!("{} remet {} sur pied", tp(q), tp(p)), t, &[(Role::Acteur, q), (Role::Evoque, p)], causes);
        self.retenir(p, q, 40, e, "une fièvre qui n'a pas gagné".into());
        true
    }

    /// Qui a de quoi achète un champ, puis un autre.
    fn acheter_des_champs(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("acheter_des_champs", p);
            let q = &self.personnes[p];
            if q.maison.is_some() || q.or() < 14 || q.terres >= 4 || q.metier == Metier::Chevalier || !self.disponible(p) || !self.alea.pct(if self.a_jure(p, Envie::Champs) { 80 } else { 35 }) { continue; }
            let (l, premier) = (q.lieu, q.terres == 0);
            if self.lieux[l].hameau.is_some() { continue; }
            if self.marchander(l, Bien::Champ, p, Bourse::Lieu(l)).is_none() { continue; }
            self.personnes[p].terres += 1;
            if !premier { continue; }
            let t = self.dire("terre_achetee", Scene { a: Some(p), l: Some(l), ..Default::default() });
            let e = self.evt(Genre::Fondation, l, 10, format!("{} achète un champ", tp(p)), t, &[(Role::Acteur, p)], &[]);
            self.attester(l, Disputable::Champ, p, None, e);
        }
    }
    fn moissonner_ses_champs(&mut self) {
        for p in self.vivants.clone() {
            let (n, l) = (self.personnes[p].terres, self.personnes[p].lieu);
            if n > 0 { self.payer(Bourse::Lieu(l), Bourse::Personne(p), 8 * n * self.meteo.clamp(50, 120) as i64 / 100); }
        }
    }

    // ---------- Les grands mots ----------

    /// Quand un village gronde, il y a toujours quelqu'un pour monter sur un tonneau, et parfois quelqu'un pour l'en faire descendre.
    fn parler_a_la_foule(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("parler_a_la_foule", l as u64);
            if self.lieux[l].colere < 45 || !self.alea.pct(3) { continue; }
            let attiser = self.alea.pct(55);
            let v: Vec<Pid> = self.par_lieu[l]
                .iter()
                .copied()
                .filter(|&p| {
                    let t = self.personnes[p].traits;
                    self.disponible(p)
                        && self.personnes[p].maison.is_none()
                        && if attiser {
                            t.courage > 58 && t.ambition > 45
                        } else {
                            t.compassion > 58 && (self.personnes[p].metier == Metier::Pretre || t.honneur > 58)
                        }
                })
                .collect();
            if let Some(p) = self.tirer(&v) { self.haranguer(p, l, attiser); }
        }
    }

    /// Un jeune homme ou une jeune femme sans titre, et une bannière. Des années plus tard, parfois, une épée sur l'épaule.
    fn preter_serment(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("preter_serment", p);
            if !self.disponible(p) || self.personnes[p].maison.is_some() || self.personnes[p].metier == Metier::Chevalier { continue; }
            let (t, l) = (self.personnes[p].traits, self.personnes[p].lieu);
            if let Some((m, e)) = self.personnes[p].serment {
                if !self.active(m) || self.age(p) > 55 { self.personnes[p].serment = None; continue; }
                let a = &mut self.personnes[p].traits.armes;
                *a = (*a + 2).min(100);
                let brave = self.personnes[p].renom == Some(Renom::Brave) || self.personnes[p].evts.iter().any(|&x| x > e && matches!(self.evts[x].genre, Genre::Bataille | Genre::Duel));
                if self.date - self.evts[e].date >= 36 && t.armes > 50 && self.decideur(m).is_some() && self.alea.pct(if brave { 40 } else { 7 }) { self.adouber(p, m, l); self.personnes[p].serment = None; }
                continue;
            }
            let m = self.lieux[l].proprietaire;
            if self.age(p) > 32 || matches!(self.personnes[p].metier, Metier::Pretre) || t.courage < 60 || t.armes < 48 || self.prix_de_sa_tete(p) > 0 || !self.alea.pct(6) { continue; }
            if self.decideur(m).is_none_or(|d| self.opinion(p, d) < -10) { continue; }
            self.servir(p, m, l);
            self.personnes[p].serment = Some((m, self.evts.len() - 1));
        }
    }

    // ---------- Le don ----------

    /// Un mage peut rendre un bras à quelqu'un qu'il aime, ou apprendre à un autre à ne pas se perdre.
    fn user_du_don(&mut self) {
        for p in self.vivants.clone() {
            if self.personnes[p].don == Don::Aucun || !self.disponible(p) || !self.vivant(p) { continue; }
            let l = self.personnes[p].lieu;
            if self.personnes[p].traits.compassion > 52 && self.personnes[p].raison > 45 && self.alea.pct(6) {
                let blesse = self.par_lieu[l].iter().copied().find(|&q| q != p && self.personnes[q].membres.iter().any(|&m| m != Moignon::Entier) && (self.proche(p, q) >= 2 || self.personnes[p].amour == Some(q) || self.opinion(p, q) > 40));
                if let Some(q) = blesse {
                    let k = self.personnes[q].membres.iter().position(|&m| m != Moignon::Entier).unwrap();
                    self.refermer_les_plaies(p, q, l, Some(MEMBRES_PERDABLES[k]));
                    self.voir_le_don(p, &[q]);
                }
            } else if self.personnes[p].raison < 70 && self.alea.pct(4) {
                let maitre = self.par_lieu[l].iter().copied().find(|&q| q != p && self.personnes[q].don != Don::Aucun && self.disponible(q) && self.personnes[q].raison > 60 && self.opinion(q, p) >= 0);
                if let Some(q) = maitre { self.enseigner_le_don(q, p, l); }
            }
        }
    }

    // ---------- Régler ses comptes par la main d'un autre ----------

    /// p n'a pas le cran d'y aller. Il demande à plus fort que lui, et peut tomber sur quelqu'un d'honnête.
    pub(super) fn louer_des_poings(&mut self, p: Pid, c: Pid, causes: &[Eid]) -> bool {
        let l = self.personnes[c].lieu;
        if self.personnes[p].lieu != l || self.personnes[c].maison.is_some() || !self.disponible(c) || self.personnes[p].or() < 6 { return false; }
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&x| x != p && x != c && self.disponible(x) && self.personnes[x].maison.is_none() && self.vigueur(x) > 50 && self.personnes[x].traits.courage > 50 && self.opinion(x, p) > -10 && self.proche(x, c) < 2).collect();
        let Some(x) = self.tirer(&v) else { return false };
        if self.personnes[x].traits.honneur > 58 || self.opinion(x, c) > 25 { self.trahir_un_projet(x, p, c, l, causes.last().copied()); return true; }
        self.payer(Bourse::Personne(p), Bourse::Personne(x), 6);
        if !self.l_emporte(x, c, 0) { let e = self.agresser(x, c); self.completer_rixe(e, "rixe_chute", c, x); return true; }
        let e = self.venger_pour(x, p, c, l, causes);
        self.apres_les_coups(x, c, l, e);
        true
    }

    /// L'or enterré par un mort attend qu'on se trompe de chemin.
    pub(super) fn trouver_un_tresor(&mut self) {
        if !self.alea.sur10k(120) { return; }
        let Some(m) = (0..self.personnes.len()).rev().find(|&p| !self.vivant(p) && self.personnes[p].cache() > 0 && !self.joue(p) && !self.ruines.iter().any(|r| r.gens[0] == p)) else { return };
        let l = self.personnes[m].lieu;
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.personnes[p].maison.is_none()).collect();
        let Some(p) = self.tirer(&v) else { return };
        let or = self.personnes[m].cache();
        let n = self.payer(Bourse::Cache(m), Bourse::Personne(p), or);
        let causes: Vec<Eid> = self.personnes[m].evts.iter().rev().copied().find(|&e| self.evts[e].titre.contains("prend le maquis")).into_iter().collect();
        let t = self.dire("tresor", Scene { a: Some(p), b: Some(m), l: Some(l), mots: &[("n", n.to_string())] });
        self.evt(Genre::Revelation, l, 18, format!("L'or {}", dp(m)), t, &[(Role::Acteur, p), (Role::Evoque, m)], &causes);
    }
}

const MAITRE: i32 = 75;
