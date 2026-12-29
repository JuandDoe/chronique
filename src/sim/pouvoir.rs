//! Moissons, impôts, pactes et guerres.

use super::*;
use super::seigneurie::Titre;

/// Celui qui change de camp la veille d'une bataille : pour qui il se battait, et à qui il se vend.
#[derive(Clone, Copy)]
struct Traitre { maison: Mid, trahie: Mid, qui: Pid, chef: Pid, ennemi: Pid, camp: usize }

impl Monde {
    pub(super) fn meteo_annuelle(&mut self) {
        // Les mauvaises années vont souvent par deux.
        let elan = if self.meteo < 82 { -12 } else { 0 };
        self.meteo = self.au_temps(Air::Froid, 97, 101) + elan + (self.alea.i32(-30, 24) + self.alea.i32(-30, 24)) / 2;
        self.evt_meteo = None;
        if self.meteo < 82 {
            let l = self.maisons[self.trone].siege;
            let quoi = *self.alea.choix(&["Un hiver sans fin", "L'année sans pluie", "Les pluies de cendre", "Le printemps gelé"]);
            self.evt_meteo = Some(self.evt(Genre::Famine, l, 24, quoi.into(), "Dans tout le pays, les semailles sont perdues. Les anciens parlent d'un signe.".into(), &[], &[]));
        }
        if self.alea.sur10k(260) { self.peste(); }
    }

    pub(super) fn recoltes(&mut self) {
        let n = self.lieux.len();
        let mut sur_pied = vec![];
        for l in 0..n {
            self.des("recoltes_2", l as u64);
            let meteo = self.meteo + self.alea.i32(-8, 8);
            let hameau = self.moisson_du_hameau(l);
            let (bras, prise) = self.bras_de_la_moisson(l);
            sur_pied.push(prise.filter(|_| bras < 95));
            let x = &mut self.lieux[l];
            x.grenier += if x.hameau.is_some() { hameau } else { x.fertilite as i64 * 205 / 10 * (90 + x.matiere.outils as i64 / 10) / 100 * if x.visage.bourg.is_some() { 114 } else { 100 } / 100 } * meteo as i64 / 100 * bras / 100;
            if x.fertilite < x.fertilite_base { x.fertilite += 3; }
        }
        for (l, prise) in sur_pied.into_iter().enumerate() {
            self.des("recoltes", l as u64);
            // Un hameau désert n'a personne à nourrir.
            if self.lieux[l].hameau.is_some() && self.par_lieu[l].is_empty() { continue; }
            self.vendre_le_surplus(l);
            let besoin = self.lieux[l].peuple;
            self.grain_par_le_fleuve(l, besoin);
            if self.lieux[l].grenier < besoin {
                // On achète d'abord aux voisins qui ont trop.
                for v in self.lieux[l].voisins.clone() {
                    let manque = besoin - self.lieux[l].grenier;
                    let surplus = self.lieux[v].grenier - self.lieux[v].peuple * 5 / 4;
                    let q = manque.min(surplus).min(self.lieux[l].or() * 10);
                    if q <= 0 { continue; }
                    self.payer(Bourse::Lieu(l), Bourse::Lieu(v), q / 10);
                    self.lieux[l].grenier += q;
                    self.lieux[v].grenier -= q;
                }
            }
            let manque = besoin - self.lieux[l].grenier;
            self.lieux[l].grenier = (self.lieux[l].grenier - besoin).clamp(0, besoin * if self.lieux[l].hameau.as_ref().is_some_and(|h| h.compte(Edifice::Grenier) > 0) { 2 } else { 1 });
            // Quelques dizaines de bouches trouvent toujours un peu de gibier et de racines. Un village, non.
            let hameau = self.lieux[l].hameau.is_some();
            if manque > if hameau { (besoin / 2).max(3) } else { besoin / 9 } {
                let mut causes: Vec<Eid> = self.evt_meteo.into_iter().collect();
                if self.lieux[l].fertilite < self.lieux[l].fertilite_base - 4 || self.meteo > 88 { causes.extend(self.lieux[l].malheur); }
                let morts = manque / 3;
                self.lieux[l].peuple -= morts;
                if self.lieux[l].matiere.outils < 70 { causes.extend(self.penurie(l, Denree::Fer)); }
                causes.extend(self.penurie(l, Denree::Sel));
                // Le blé était mûr. Ceux qui savaient le couper étaient à la guerre.
                causes.extend(prise);
                self.lieux[l].colere += 28;
                let txt = self.dire(if hameau { "famine_hameau" } else { "famine" }, Scene { l: Some(l), mots: &[("n", morts.to_string())], ..Default::default() });
                let e = self.evt(Genre::Famine, l, 30 + (manque * 30 / besoin) as i32, format!("Famine {}", al(l)),
                    txt, &[], &causes);
                let m = self.lieux[l].proprietaire;
                self.lier_maison(e, m);
                self.lieux[l].malheur = Some(e);
                for p in self.par_lieu[l].clone() {
                    if self.personnes[p].maison.is_none() && !self.joue(p) && self.personnes[p].or() < 3 && self.alea.pct(9) {
                        let d = self.evt(Genre::Mort, l, 7, format!("{} meurt de faim", tp(p)), format!("{} meurt de faim {}.", tp(p), al(l)), &[(Role::Victime, p)], &[e]);
                        let cs = self.accorder(p, "mort");
                        self.mourir(p, format!("{cs} de faim"), d);
                    }
                }
            } else {
                let plafond = self.plafond(l);
                if self.lieux[l].peuple < plafond { self.lieux[l].peuple += self.lieux[l].peuple / 90 + 1; }
            }
        }
    }

    pub(super) fn impots(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("impots", l as u64);
            if self.lieux[l].mine {
                // Chaque forçat en remonte un peu plus.
                let n = 14 + self.forcats(l).len().min(6) as i64;
                self.frapper(l, n);
            }
            let m = self.lieux[l].proprietaire;
            // Celui qui ne paie plus n'a plus à se plaindre des impôts.
            if self.lieux[l].tenure.as_ref().is_some_and(|t| t.insoumis.is_some() && self.lieux[l].hameau.is_some()) { self.lieux[l].colere = (self.lieux[l].colere - 10).max(0); continue; }
            if self.lieux[l].fief().is_some() { self.lever_la_taille(l); continue; }
            let Some(d) = self.decideur(m) else { continue };
            // Un village ne paie que s'il croit que les autres paient.
            if self.lieux[l].hameau.is_none() && !self.obeir(l, m, d) { self.lieux[l].colere = (self.lieux[l].colere - 8).max(0); continue; }
            let taux = self.maisons[m].taux.unwrap_or(if self.joue(d) { seigneurie::JUSTE } else { 10 + self.personnes[d].traits.avidite / 7 });
            self.payer(Bourse::Lieu(l), Bourse::Maison(m), self.lieux[l].or() * taux as i64 / 100);
            let x = &mut self.lieux[l];
            x.colere = (x.colere + (taux - 17) * 3 - 6).clamp(0, 150);
            // Le jour de l'impôt, tout le monde fait la queue, et se regarde.
            if self.lieux[l].hameau.is_none() { self.jour_de_l_impot(l, d); }
        }
        for m in 0..self.maisons.len() {
            if !self.active(m) { continue; }
            if m != self.trone {
                let t = self.maisons[m].or() / 12;
                self.payer(Bourse::Maison(m), Bourse::Maison(self.trone), t);
            }
            // La maison dépense, et l'or retourne au pays.
            let terres: Vec<Lid> = self.terres(m).into_iter().filter(|&l| self.lieux[l].hameau.is_none()).collect();
            let depense = self.maisons[m].or() * 45 / 100;
            // Un seigneur ne dépense rien dans un hameau : il en prend l'impôt, c'est tout.
            for &l in &terres { self.payer(Bourse::Maison(m), Bourse::Lieu(l), depense * 2 / 3 / terres.len() as i64); }
            let mb = self.membres(m);
            for &p in &mb { self.payer(Bourse::Maison(m), Bourse::Personne(p), depense / 3 / mb.len() as i64); }
        }
        for p in self.vivants.clone() {
            let q = &self.personnes[p];
            let (or, l) = (q.or(), q.lieu);
            if q.maison.is_some() { self.payer(Bourse::Personne(p), Bourse::Lieu(l), or / 3); }
            else {
                // Le collecteur insiste chez ceux dont on dit qu'ils s'en sortent bien.
                let gain = match q.metier { Metier::Marchand => 3, Metier::Chevalier => 2, _ => 1 };
                self.payer(Bourse::Personne(p), Bourse::Lieu(l), if or > 30 { or / 3 } else { or / 6 });
                self.payer(Bourse::Lieu(l), Bourse::Personne(p), gain);
            }
        }
    }

    /// Une terre change de maison. Celle qui la perd s'en souviendra.
    pub(super) fn ceder(&mut self, l: Lid, m: Mid, e: Eid) {
        let avant = std::mem::replace(&mut self.lieux[l].proprietaire, m);
        if avant == m { return; }
        self.lieux[l].ancien = Some((avant, e));
        self.lieux[l].refus = None;
        if self.lieux[l].fief().is_some_and(|t| t.insoumis.is_none()) { self.perdre_la_terre(l, "fief_confisque", e); }
        if self.alea.pct(22) { self.laisser_un_fort(avant, l, e); }
        if self.active(avant) && self.maisons[avant].siege == l { self.perdre_son_siege(avant, m, e); }
    }

    fn jour_de_l_impot(&mut self, l: Lid, d: Pid) {
        let debout = self.qui_bougerait(l, d);
        if self.assez_nombreux(l, debout.len()) { self.revolte(l, d, &debout, usize::MAX); }
    }

    /// Le premier s'est levé, les autres ont suivi : `debout`, dans l'ordre.
    pub(super) fn revolte(&mut self, l: Lid, d: Pid, debout: &[Pid], occasion: Eid) {
        let m = self.lieux[l].proprietaire;
        let mut causes: Vec<Eid> = self.lieux[l].malheur.filter(|&e| self.date - self.evts[e].date < 60).into_iter().collect();
        causes.extend(self.evts.get(occasion).map(|_| occasion));
        let q = debout[0];
        let foule = debout.len() as i32 * 100 / self.par_lieu[l].iter().filter(|&&p| self.adulte(p)).count().max(1) as i32;
        let suite = { let v: Vec<String> = debout[1..].iter().take(2).map(|&x| tp(x)).collect(); self.dire("ont_suivi", Scene { a: Some(q), l: Some(l), mots: &[("qui", v.join(" et ")), ("n", debout.len().to_string())], ..Default::default() }) };
        let avant = self.evts.len();
        if let Some(s) = self.pire_contre(q, d) { causes.push(s.evt); }
        causes.extend(self.exemple(l));
        self.lieux[l].colere = 20;
        let siege = self.maisons[m].siege == l;
        let voisin = self.lieux[l].voisins.iter().map(|&v| self.lieux[v].proprietaire).filter(|&x| x != m && self.active(x) && self.decideur(x).is_some()).min_by_key(|&x| (self.terres(x).len(), x));
        let gagne = !siege && foule + self.personnes[q].traits.armes / 3 > 45 + self.personnes[d].traits.courage / 3;
        let t = self.personnes[q].traits;
        if gagne && t.ambition > 55 && t.courage > 50 && self.fief_de(q).is_none() && self.alea.pct(45) {
            self.infeoder(q, l, Titre::Pris, causes);
        } else if let (true, Some(v)) = (gagne, voisin) {
            let dv = self.decideur(v).unwrap();
            let txt = self.dire("bascule", Scene { a: Some(q), l: Some(l), mots: &[("m", tm(v)), ("n", tm(m))], ..Default::default() });
            let e = self.evt(Genre::Revolte, l, 58, format!("{} change de maître", tl(l)),
                format!("Assez d'impôts et de ventres creux. {txt}"),
                &[(Role::Acteur, q), (Role::Evoque, d), (Role::Evoque, dv)], &causes);
            self.ceder(l, v, e);
            self.retenir(d, dv, -58, e, format!("la perte {}", dl(l)));
        } else if self.joue(d) {
            // On ne pend personne au nom du joueur sans le lui demander.
            self.lieux[l].colere = 55;
            let t = self.dire("doleances", Scene { a: Some(q), b: Some(d), l: Some(l), ..Default::default() });
            let e = self.evt(Genre::Revolte, l, 38, format!("On gronde {}", al(l)), t, &[(Role::Acteur, q), (Role::Evoque, d)], &causes);
            self.lier_maison(e, m);
        } else { self.ecraser(l, q, d, causes); self.impressionner(m, 8); }
        if gagne { if let Some(&x) = debout.iter().find(|&&x| self.disponible(x)) { self.bruler_le_coffre(l, x, avant); } self.lieux[l].refus = None; self.impressionner(m, -12); }
        self.evts[avant].texte.push_str(&format!(" {suite}"));
    }

    /// La révolte de q contre d finit mal.
    pub(super) fn ecraser(&mut self, l: Lid, q: Pid, d: Pid, causes: Vec<Eid>) {
        let m = self.lieux[l].proprietaire;
        let mort = self.alea.pct(60);
        let debut = self.dire("revolte", Scene { a: Some(q), b: Some(d), l: Some(l), ..Default::default() });
        let suite = self.dire("reprise", Scene::default());
        let e = self.evt(Genre::Revolte, l, 40, format!("Révolte {}", al(l)),
            format!("{debut} {suite}{}", if mort { format!(" {} est pendu{} à la porte de la ville.", tp(q), self.e(q)) } else { format!(" {} s'enfuit par les toits.", tp(q)) }),
            &[(Role::Acteur, q), (Role::Evoque, d)], &causes);
        self.lier_maison(e, m);
        if mort { self.reputer(d, Renom::Cruel, 35, e); }
        self.retenir(q, d, -60, e, format!("la répression {}", dl(l)));
        if mort {
            for c in self.parente(q) {
                if self.proche(c, q) >= 2 { self.retenir(c, d, -72, e, format!("la pendaison {}", dp(q))); }
            }
            let cs = self.accorder(q, "pendu");
            self.mourir(q, format!("{cs} après une révolte"), e);
        }
    }

    // ---------- Diplomatie ----------

    pub(crate) fn force(&self, m: Mid) -> i32 {
        let sol: i64 = self.terres(m).iter().filter(|&&l| self.paie(l)).map(|&l| self.lieux[l].peuple).sum::<i64>() / 10;
        let chev: i32 = self.membres(m).iter().filter(|&&p| self.adulte(p)).map(|&p| self.personnes[p].traits.armes).sum::<i32>() / 6;
        sol as i32 + chev + (self.maisons[m].or() / 12) as i32
    }

    pub(super) fn voisines(&self, m: Mid, n: Mid) -> bool {
        self.lieux.iter().any(|l| l.proprietaire == m && l.voisins.iter().any(|&v| self.lieux[v].proprietaire == n))
    }

    /// Soi-même, son conjoint ou sa mère descend-il d'un chef de la maison n ?
    fn pretention(&self, d: Pid, n: Mid) -> Option<(Pid, &'static str)> {
        let q = &self.personnes[d];
        [q.conjoint, q.mere].into_iter().flatten()
            .filter(|&x| self.parents(x).iter().any(|a| self.maisons[n].chefs.iter().any(|c| c.0 == *a)))
            .find_map(|x| self.lien(d, x).map(|l| (x, l)))
    }

    pub(super) fn allies(&self, m: Mid) -> Vec<Mid> {
        (0..self.maisons.len()).filter(|&x| x != m && self.active(x) && self.pacte(m, x).is_some()).collect()
    }

    pub(super) fn conseils(&mut self) {
        for m in 0..self.maisons.len() {
            self.des("conseils", m as u64);
            if !self.active(m) { continue; }
            let Some(d) = self.decideur(m) else { continue };
            self.regarder_autour(m, d);
            self.tenir_son_monde(m, d);
            self.des("projets_des_maisons", m as u64);
            if self.en_guerre(m) { continue; }
            if !self.adulte(d) || self.joue(d) { continue; }
            if !self.projet_de_guerre(m, d) { self.projet_de_pacte(m, d); }
        }
    }

    fn projet_de_guerre(&mut self, m: Mid, d: Pid) -> bool {
        let t = self.personnes[d].traits;
        // Plus on est grand, plus il faut de grain, de chevaux et de promesses pour se mettre en route.
        let cout = 30 + 12 * self.villages_de(m).len() as i64;
        if self.maisons[m].or() < cout { return false; }
        let moi = self.croit_valoir(m, d);
        let mut meilleur: Option<(i32, Mid, Vec<Eid>, String, Enjeu)> = None;
        for n in 0..self.maisons.len() {
            if n == m || !self.active(n) || self.en_guerre(n) { continue; }
            if self.nb_maisons > 8 && n != self.trone && !self.voisines(m, n) { continue; }
            let Some(c) = self.decideur(n) else { continue };
            let lui = self.croit_du_camp(m, n);
            // Il a déjà plié devant tout le monde : que lui prendre de plus ?
            if self.personnes[d].souvenirs.iter().any(|s| s.cible == c && s.poids > 0 && self.evts[s.evt].genre == Genre::Paix && self.date - self.evts[s.evt].date < 180) { continue; }
            let mut s = (moi * 40 / lui.max(1) - 40).clamp(-45, 12) + t.ambition / 4 + t.courage / 6 - t.compassion / 5;
            let mut causes = vec![];
            let mut raisons = vec![];
            if let Some(g) = self.pire_grief(d, n) {
                s -= self.poids_actuel(&g) * 2 / 3;
                causes.push(g.evt);
                raisons.push(match g.herite_de.and_then(|h| self.lien(d, h).map(|x| (h, x))) {
                    Some((h, x)) => format!("{} reprend la querelle de {x}, {} : {}", tp(d), tp(h), g.motif),
                    None => format!("{} n'a pas pardonné {}", tp(d), g.motif),
                });
            }
            s -= self.opinion(d, c) / 5;
            if let Some(&l) = self.terres(m).iter().find(|&&l| self.lieux[l].malheur.is_some_and(|e| self.evts[e].genre == Genre::Famine && self.date - self.evts[e].date < 24)) {
                s += 18;
                causes.push(self.lieux[l].malheur.unwrap());
                raisons.push(format!("on a faim {}, et les greniers d'en face sont pleins", al(l)));
            }
            // Le sang donne des droits, ou du moins des prétextes.
            if let Some((x, lien)) = self.pretention(d, n) {
                s += 24;
                causes.extend(self.dernier_evt(x, Genre::Mariage));
                raisons.push(format!("{} fait valoir le sang {}, {lien}, issu{} des {}", tp(d), dp(x), self.e(x), tm(n)));
            }
            if self.otage_chez(m, n).is_some() { s -= 30; }
            // Un lâche attire les loups.
            if self.personnes[c].renom == Some(Renom::Lache) { s += 12; }
            let mut enjeu = None;
            if n == self.trone && t.ambition > 52 {
                s += t.ambition / 3;
                let b = self.maisons[n].chef.and_then(|k| self.personnes[d].croyances.keys().copied().find(|&r| matches!(self.rumeurs[r].sujet, Sujet::Batard { enfant, .. } if enfant == k)));
                if let Some(r) = b {
                    s += 34;
                    causes.push(self.rumeurs[r].evt);
                    raisons.push(format!("{} tient le sang {} pour impur, et le trône pour vacant", tp(d), dp(self.maisons[n].chef.unwrap())));
                }
                enjeu = Some(Enjeu::Trone);
            }
            if self.pacte(m, n).is_some() { s -= 30 + t.honneur / 2; }
            if enjeu.is_none() { enjeu = self.terre_convoitee(m, n).map(Enjeu::Terre); }
            let Some(enjeu) = enjeu else { continue };
            if raisons.is_empty() { raisons.push(String::new()); }
            if meilleur.as_ref().is_none_or(|b| s > b.0) { meilleur = Some((s, n, causes, raisons.join(" ; "), enjeu)); }
        }
        let Some((s, n, causes, raison, enjeu)) = meilleur else { return false };
        // Il y a des temps où l'on marche pour un rien, et d'autres où l'on préfère vendre.
        let humeur = self.au_temps(Air::Fer, 38, 0) - self.au_temps(Air::Or, 14, 0);
        if s + humeur < self.alea.i32(18, 74) { return false; }
        let raison = if raison.is_empty() { self.dire("ambition", Scene { a: Some(d), ..Default::default() }) } else { raison };
        if self.plier(n, m, d, enjeu, causes.clone()) { return true; }
        // Avant de seller, on envoie quelqu'un voir de plus près. Certains reviennent, et l'on ne selle pas.
        let vu = (self.idee(m, n) * 3 + self.force(n)) / 4;
        self.maisons[m].idees.insert(n, (vu, self.date));
        if self.croit_valoir(m, d) * 100 < self.croit_du_camp(m, n) * 95 { return false; }
        let s = self.maisons[m].siege;
        self.payer(Bourse::Maison(m), Bourse::Lieu(s), cout / 2);
        self.declarer(m, n, d, enjeu, causes, raison);
        true
    }

    pub(super) fn declarer(&mut self, m: Mid, n: Mid, d: Pid, enjeu: Enjeu, causes: Vec<Eid>, raison: String) {
        let c = self.decideur(n).unwrap();
        let (l, but) = match enjeu { Enjeu::Trone => (self.maisons[n].siege, "le Haut-Siège".to_string()), Enjeu::Terre(l) => (l, tl(l)) };
        let nom = match enjeu { Enjeu::Trone => format!("guerre du Haut-Siège de {}", an(self.date)), Enjeu::Terre(l) => format!("guerre {} de {}", dl(l), an(self.date)) };
        let txt = self.dire("guerre", Scene { a: Some(d), b: Some(c), mots: &[("m", tm(m)), ("raisonM", crate::export::majuscule(&raison)), ("raison", raison), ("but", but)], ..Default::default() });
        let e = self.evt(Genre::Guerre, l, if enjeu == Enjeu::Trone { 76 } else { 60 }, format!("Les {} marchent contre les {}", tm(m), tm(n)), txt,
            &[(Role::Acteur, d), (Role::Evoque, c)], &causes);
        if let Some(i) = self.pactes.iter().position(|p| !p.rompu && (p.a == m && p.b == n || p.a == n && p.b == m)) {
            self.pactes[i].rompu = true;
            let pe = self.pactes[i].evt;
            let t = self.evt(Genre::Trahison, l, 64, format!("{} rompt le pacte", tp(d)), format!("Les {} et les {} étaient liés par serment. {} n'en tient pas compte.", tm(m), tm(n), tp(d)), &[(Role::Acteur, d), (Role::Victime, c)], &[e, pe]);
            self.reputer(d, Renom::Parjure, 65, t);
            for p in self.membres(n) { if self.adulte(p) { self.retenir(p, d, -70, t, "un serment rompu".into()); } }
        }
        let (mut att, mut def) = (vec![m], vec![n]);
        for (chef, camp, autre) in [(m, 0, n), (n, 1, m)] {
            for a in self.allies(chef) {
                if att.contains(&a) || def.contains(&a) || self.en_guerre(a) || a == autre { continue; }
                let (Some(da), Some(dc)) = (self.decideur(a), self.decideur(chef)) else { continue };
                let v = self.opinion(da, dc) + self.personnes[da].traits.honneur / 2 + self.alea.i32(-15, 25) - if camp == 0 { 12 } else { 0 };
                // Le joueur n'est pas derrière sa porte à attendre : il faut aller le lui dire.
                if self.joue(da) {
                    if camp == 0 { continue; }
                    self.appels.push(Appel { guerre: self.guerres.len(), evt: e, par: chef, allie: a, quand: self.date + 2 });
                    self.aller_trouver(dc, Affaire::Appel, e);
                } else if v > 32 {
                    if camp == 0 { att.push(a) } else { def.push(a) }
                } else if camp == 1 { self.laisser_sans_reponse(Appel { guerre: self.guerres.len(), evt: e, par: chef, allie: a, quand: self.date }); }
            }
        }
        // Contre le trône, les mécontents se comptent.
        if enjeu == Enjeu::Trone {
            let mut ligue = vec![];
            for x in 0..self.maisons.len() {
                if !self.active(x) || att.contains(&x) || def.contains(&x) || self.en_guerre(x) { continue; }
                let Some(dx) = self.decideur(x) else { continue };
                if self.adulte(dx) && !self.joue(dx) && self.opinion(dx, c) < -28 && self.opinion(dx, d) > -30 && self.alea.pct(60) {
                    if let Some(g) = self.pire_contre(dx, c) { if !self.evts[e].causes.contains(&g.evt) && g.evt < e { self.evts[e].causes.push(g.evt); } }
                    att.push(x);
                    ligue.push(x);
                }
            }
            if !ligue.is_empty() {
                let qui = ligue.iter().map(|&x| format!("les {}", tm(x))).collect::<Vec<_>>().join(", ");
                let t = self.dire("ligue", Scene { a: Some(d), mots: &[("qui", qui)], ..Default::default() });
                self.evts[e].texte.push_str(&format!(" {t}"));
                self.evts[e].poids += 6;
            }
        }
        for &x in att.iter().chain(&def) { self.lier_maison(e, x); }
        let forces = (att.iter().map(|&x| self.force(x)).sum(), def.iter().map(|&x| self.force(x)).sum());
        self.guerres.push(Guerre { nom, forces, attaque: att, defense: def, enjeu, debut: self.date, evt: e, score: 0, batailles: vec![], traitres: vec![], finie: false });
    }

    fn projet_de_pacte(&mut self, m: Mid, d: Pid) {
        if self.allies(m).len() >= 2 || !self.alea.pct(22) { return; }
        let fort = (0..self.maisons.len()).filter(|&x| x != m && self.active(x)).max_by_key(|&x| (self.force(x), x));
        let mut cand: Vec<(i32, Mid)> = vec![];
        for n in 0..self.maisons.len() {
            if n == m || !self.active(n) || self.pacte(m, n).is_some() || self.allies(n).len() >= 2 || self.en_guerre(n) { continue; }
            let Some(c) = self.decideur(n) else { continue };
            // On ne signe pas avec un parjure.
            if [c, d].iter().any(|&x| self.personnes[x].renom == Some(Renom::Parjure)) { continue; }
            let s = (self.opinion(d, c) + self.opinion(c, d)) / 2 + if Some(n) == fort { -8 } else { 8 };
            if s > 4 { cand.push((s, n)); }
        }
        let Some(&(_, n)) = cand.iter().max() else { return };
        // On ne signe pas à la place du joueur : on vient lui en parler.
        if self.decideur(n).is_some_and(|c| self.joue(c)) { return self.aller_trouver(d, Affaire::Pacte, 0); }
        let ennemi = fort.filter(|&f| f != n).map(|f| format!(" Chacun pense aux {} sans les nommer.", tm(f))).unwrap_or_default();
        self.jurer_un_pacte(m, n, ennemi);
    }

    // ---------- Guerre ----------

    pub(super) fn campagnes(&mut self) {
        for g in 0..self.guerres.len() {
            self.des_sur("campagnes", self.guerres[g].evt);
            if self.guerres[g].finie { continue; }
            let (a, d) = (self.guerres[g].attaque[0], self.guerres[g].defense[0]);
            if self.decideur(a).is_none() || self.decideur(d).is_none() { continue; }
            // Qui fait campagne n'est pas chez lui.
            let camps: Vec<Mid> = self.guerres[g].attaque.iter().chain(&self.guerres[g].defense).copied().collect();
            for p in self.combattants(&camps) { self.personnes[p].dehors = self.date + 2; self.prendre(p, 12); }
            // La solde retourne aux villages d'où viennent les soldats.
            for m in [a, d] {
                let s = self.maisons[m].siege;
                self.payer(Bourse::Maison(m), Bourse::Lieu(s), 6);
            }
            if (3..=9).contains(&self.date.rem_euclid(12)) && self.alea.pct(24) { self.bataille(g); self.regler_successions(); }
            if self.decideur(a).is_none() || self.decideur(d).is_none() { continue; }
            let w = &self.guerres[g];
            let (score, mois) = (w.score, self.date - w.debut);
            // S'arrêter, ce serait dire qu'il est mort pour rien.
            let deuils = |m: Mid| self.morts_pour_rien(g, m);
            let perdant = if score > 0 { d } else { a };
            let (da, dd) = (self.decideur(a).unwrap(), self.decideur(d).unwrap());
            // Les deux finissent par voir la même chose : l'un des deux ne peut plus gagner.
            let vu = if perdant == d { self.croit_valoir(d, dd) * 100 < self.croit_du_camp(d, a) * 65 } else { self.croit_valoir(a, da) * 100 < self.croit_du_camp(a, d) * 65 };
            let tetu = deuils(perdant);
            if score.abs() >= if tetu > 0 { 5 } else { 3 } || score.abs() >= 2 && vu && tetu == 0 || mois > 34 + 24 * (deuils(a) + deuils(d)).min(4) as i32 { self.paix(g); }
        }
    }

    /// Les enfants, les frères et les conjoints que celui qui mène la maison m a perdus dans cette guerre.
    pub(super) fn morts_pour_rien(&self, g: usize, m: Mid) -> usize {
        let (w, Some(d)) = (&self.guerres[g], self.decideur(m)) else { return 0 };
        let q = &self.personnes[d];
        let freres = self.parents(d).into_iter().flat_map(|x| self.personnes[x].enfants.iter().copied());
        let siens: BTreeSet<Pid> = q.enfants.iter().chain(&q.unions).copied().chain(freres).filter(|&x| x != d).collect();
        siens.into_iter().filter(|&x| self.personnes[x].evt_mort.is_some_and(|e| self.evts[e].causes.iter().any(|c| w.batailles.contains(c)))).count()
    }

    pub(super) fn combattants(&self, camp: &[Mid]) -> Vec<Pid> {
        // Les nobles des maisons engagées, et les chevaliers qui vivent sur leurs terres.
        let mut v: Vec<Pid> = camp.iter().flat_map(|&m| self.par_maison[m].iter().copied()).collect();
        v.extend((0..self.lieux.len()).filter(|&l| camp.contains(&self.lieux[l].proprietaire)).flat_map(|l| self.par_lieu[l].iter().copied()));
        v.sort_unstable();
        v.dedup();
        let mut v: Vec<Pid> = v.into_iter().filter(|&p| {
            let q = &self.personnes[p];
            !self.joue(p) && self.captif(p).is_none() && (18..62).contains(&self.age(p)) && camp.contains(&self.suzerain(p))
                && (q.metier == Metier::Chevalier || q.serment.is_some_and(|s| camp.contains(&s.0)) || q.maison.is_some() && (q.traits.armes > 48 || self.rang(p) >= 3) || q.don == Don::Connu && q.maison.is_some())
        }).collect();
        v.extend(self.lames_louees(camp));
        v.sort_unstable();
        v.dedup();
        v
    }

    fn bataille(&mut self, g: usize) {
        let (mut att, mut def) = (self.guerres[g].attaque.clone(), self.guerres[g].defense.clone());
        let guerre = self.guerres[g].evt;
        let nom = self.guerres[g].nom.clone();
        // Où ? Une terre du défenseur qui touche l'agresseur, ou l'inverse s'il recule.
        let (hote, autre) = if self.guerres[g].score >= 0 { (def[0], &att) } else { (att[0], &def) };
        let mut lieux: Vec<Lid> = self.terres(hote).into_iter().filter(|&l| self.lieux[l].voisins.iter().any(|&v| autre.contains(&self.lieux[v].proprietaire))).collect();
        if lieux.is_empty() { lieux = self.terres(hote); }
        if lieux.is_empty() { self.guerres[g].finie = true; return; }
        let l = *self.alea.elire(&lieux);
        let (da, dd) = (self.decideur(att[0]).unwrap(), self.decideur(def[0]).unwrap());

        let traitre = self.trahir_la_veille(g, [&att, &def], [da, dd]);
        if let Some(Traitre { maison: a, camp, .. }) = traitre {
            self.guerres[g].traitres.push(a);
            if camp == 0 { att.retain(|&x| x != a); def.push(a); } else { def.retain(|&x| x != a); att.push(a); }
        }
        let (ca, cd) = (self.combattants(&att), self.combattants(&def));
        let meneur = |w: &Monde, c: &[Pid], camp: &[Mid], d: Pid| c.iter().copied().filter(|&p| w.personnes[p].maison == Some(camp[0]))
            .max_by_key(|&p| (w.personnes[p].traits.armes + w.personnes[p].traits.courage + if p == d { 25 } else { 0 }, p));
        let (ga, gd) = (meneur(self, &ca, &att, da), meneur(self, &cd, &def, dd));
        let (ma, md) = (self.magie_de_guerre(&ca), self.magie_de_guerre(&cd));
        let mut p = [0i32; 2];
        let plans = self.dresser_les_plans([ga.unwrap_or(da), gd.unwrap_or(dd)]);
        let carte = self.suivre_la_carte(if self.lieux[l].proprietaire == att[0] { def[0] } else { att[0] }, l);
        let guide = |m: Mid| carte.as_ref().filter(|_| self.lieux[l].proprietaire != m).map_or(0, |c| c.0);
        let guides = [guide(att[0]), guide(def[0])];
        for (i, (camp, mg, mag)) in [(&att, ga, ma), (&def, gd, md)].into_iter().enumerate() {
            let f: i32 = camp.iter().map(|&m| self.force(m) * self.armement(m).0 / 100).sum::<i32>() + self.renfort(camp);
            let b = 85 + self.alea.i32(0, 40) + mg.map_or(0, |x| self.personnes[x].traits.armes / 4) + mag.map_or(0, |x| x.1) + if self.lieux[l].proprietaire == camp[0] { if self.emmure(l).is_some() { 28 } else { 18 } } else { 0 } + guides[i] + plans.avantage(i);
            p[i] = f * b / 100;
        }
        let att_gagne = p[0] > p[1];
        let (gc, pc, chef_g, chef_p, mg, mp) = if att_gagne { (&att, &def, da, dd, ga, gd) } else { (&def, &att, dd, da, gd, ga) };
        let (gc, pc) = (gc.clone(), pc.clone());
        let ecart = p[0].max(p[1]) * 100 / p[0].min(p[1]).max(1);

        let mut txt = self.ambiance(l);
        txt.push_str(&match (ga, gd) {
            (Some(x), Some(y)) => self.dire("bataille", Scene { a: Some(x), b: Some(y), l: Some(l), ..Default::default() }),
            (Some(x), None) | (None, Some(x)) => format!("En face {}, une armée sans chef.", dp(x)),
            _ => "Deux armées sans chef se cherchent dans la brume.".into(),
        });
        if let Some((_, t, _)) = &carte { txt = format!("{t} {txt}"); }
        let mut ac: Vec<(Role, Pid)> = mg.into_iter().chain(mp).map(|x| (Role::Acteur, x)).collect();
        let mut causes = vec![guerre];
        causes.extend(self.guerres[g].batailles.last());
        causes.extend(carte.map(|c| c.2));
        for (i, (q, _)) in [ma, md].into_iter().flatten().enumerate() {
            let quoi = if i == 0 { "lève la main et le ciel s'ouvre ; on reconnaîtra des hommes à leurs bagues" } else { "répond, et la terre avale les premiers rangs" };
            txt.push_str(&format!(" {} {quoi}. {} y laisse six ans de vie.", tp(q), if self.femme(q) { "Elle" } else { "Il" }));
            if !ac.iter().any(|a| a.1 == q) { ac.push((Role::Acteur, q)); }
            causes.extend(self.dernier_evt(q, Genre::Eveil));
        }
        if let Some(Traitre { maison: a, qui: x, .. }) = traitre {
            let t = self.dire("defection", Scene { a: Some(x), mots: &[("m", tm(a))], ..Default::default() });
            txt.push_str(&format!(" {t}"));
            if !ac.iter().any(|a| a.1 == x) { ac.push((Role::Acteur, x)); }
        }
        for camp in [&att, &def] {
            let Some(&x) = self.lames_louees(camp).first() else { continue };
            let t = self.dire("lames_en_ligne", Scene { a: Some(x), mots: &[("m", tm(camp[0]))], ..Default::default() });
            txt.push_str(&format!(" {t}"));
            if !ac.iter().any(|a| a.1 == x) { ac.push((Role::Acteur, x)); }
        }
        let (t, souvenirs) = self.raconter_les_plans(&plans, 1 - att_gagne as usize);
        txt.push_str(&t);
        causes.extend(souvenirs);
        for &x in &plans.chefs { if (!t.is_empty() || Some(x) == ga || Some(x) == gd) && !ac.iter().any(|a| a.1 == x) { ac.push((Role::Acteur, x)); } }
        let issue = self.dire(if ecart > 170 { "massacre" } else if ecart > 125 { "nette" } else { "serree" }, Scene::default());
        let champ = self.dire("champ", Scene { mots: &[("m", tm(gc[0]))], ..Default::default() });
        txt.push_str(&format!(" {issue} {champ}"));
        // Avec des faux et des fourches, on perd ce qu'on aurait pu gagner.
        if let Some(k) = self.armement(pc[0]).1 { causes.push(k); let t = self.dire("mal_armes", Scene { mots: &[("m", tm(pc[0]))], ..Default::default() }); txt.push_str(&format!(" {t}")); }
        let roi = [chef_g, chef_p].iter().any(|&x| self.rang(x) == 4);
        let e = self.evt(Genre::Bataille, l, 50 + if roi { 6 } else { 0 } + if ma.is_some() || md.is_some() { 10 } else { 0 }, format!("Bataille {}", dl(l)), txt, &ac, &causes);
        self.evts[e].texte.push_str(&format!(" *({nom})*"));
        self.retenir_la_lecon(&plans, 1 - att_gagne as usize, e);
        for (q, _) in [ma, md].into_iter().flatten() { self.bruler_la_terre(q, l, 30, e); }
        for &m in att.iter().chain(&def) { self.lier_maison(e, m); }
        // Perdre n'est pas une honte. Fuir, si.
        if let Some(x) = mg { self.reputer(x, Renom::Brave, 25, e); }
        if let Some(x) = mp {
            if self.personnes[x].traits.courage < 42 && self.alea.pct(50) {
                let t = self.dire("fuite", Scene { a: Some(x), ..Default::default() });
                self.evts[e].texte.push_str(&format!(" {t}"));
                self.reputer(x, Renom::Lache, 75, e);
            } else { self.reputer(x, Renom::Brave, 10, e); }
        }
        for (q, _) in [ma, md].into_iter().flatten() {
            if let Some(c) = self.idx_rumeurs.get(&Sujet::Mage { qui: q }).copied() {
                for x in ca.iter().chain(&cd) { if *x != q { self.apprendre(*x, c, None); } }
            }
        }
        // Frères d'armes, d'une maison à l'autre.
        let allie = gc.iter().skip(1).find_map(|&m| self.decideur(m)).filter(|&x| traitre.is_none_or(|z| z.qui != x));
        if let (Some(x), Some(y)) = (mg, allie) { if self.alea.pct(50) { self.nouer(x, y, true, "ami_bataille", vec![e]); } }
        // La trahison devient un événement à part : elle aura ses propres suites.
        if let Some(t) = traitre { self.se_vendre(t, gc[0], guerre, l, e); }
        let (cg, cp) = if att_gagne { (ca, cd) } else { (cd, ca) };
        self.compter_les_morts([&cg, &cp], [chef_g, chef_p], ecart, l, e);
        self.ravager(l, e, &gc, &pc);
        self.piller_le_champ(l, e, &gc);
        // Maintenant, chacun sait ce que vaut l'autre.
        for &x in &att { for &y in &def { self.savoir_la_force(x, y); self.savoir_la_force(y, x); } }
        self.impressionner(gc[0], 10);
        self.impressionner(pc[0], -16);
        let w = &mut self.guerres[g];
        w.attaque = att;
        w.defense = def;
        w.batailles.push(e);
        w.score += if att_gagne { 1 } else { -1 } * if ecart > 170 { 2 } else { 1 };
    }

    /// Un allié de second rang change-t-il de camp cette nuit ? Un seul, au plus.
    fn trahir_la_veille(&mut self, g: usize, camps: [&[Mid]; 2], chefs: [Pid; 2]) -> Option<Traitre> {
        let mut traitre = None;
        for camp in 0..2 {
            let (chef, ennemi) = (chefs[camp], chefs[1 - camp]);
            for &a in camps[camp].iter().skip(1) {
                if self.guerres[g].traitres.contains(&a) { continue; }
                let Some(x) = self.decideur(a).filter(|&x| !self.joue(x)) else { continue };
                let t = self.personnes[x].traits;
                let tente = -self.opinion(x, chef) + t.avidite / 3 + t.ruse / 4 - t.honneur * 2 / 3 + self.alea.i32(0, 55);
                if traitre.is_none() && tente > 38 { traitre = Some(Traitre { maison: a, trahie: camps[camp][0], qui: x, chef, ennemi, camp }); }
            }
        }
        traitre
    }

    /// Le traître touche son prix, rompt son pacte, et personne ne l'oublie.
    fn se_vendre(&mut self, t: Traitre, gagnant: Mid, guerre: Eid, l: Lid, e: Eid) {
        let Traitre { maison: a, trahie: ma_, qui: x, chef, ennemi, .. } = t;
        let sm = self.decideur(gagnant).and_then(|z| self.personnes[z].maison).filter(|&z| z != a);
        let prix = sm.map_or(0, |z| self.payer(Bourse::Maison(z), Bourse::Maison(a), 50));
        let mut cs = vec![guerre];
        cs.extend(self.pire_contre(x, chef).map(|s| s.evt));
        if let Some(i) = self.pactes.iter().position(|p| !p.rompu && (p.a == a && p.b == ma_ || p.b == a && p.a == ma_)) {
            self.pactes[i].rompu = true;
            cs.push(self.pactes[i].evt);
        }
        let grief = self.pire_contre(x, chef).map(|s| format!(" Il restait, entre eux, {}.", s.motif)).unwrap_or_default();
        let t = self.dire("trahison", Scene { a: Some(x), b: Some(chef), l: Some(l), mots: &[("c", tp(ennemi)), ("dc", dp(ennemi))] });
        let t = self.evt(Genre::Trahison, l, 74, format!("La trahison {}", dp(x)),
            format!("{t}{}{grief}", if prix > 0 { format!(" Prix convenu : {prix} pièces d'or.") } else { String::new() }),
            &[(Role::Acteur, x), (Role::Victime, chef)], &cs);
        self.evts[e].causes.retain(|&c| c != t);
        for q in self.membres(ma_) { self.retenir(q, x, -84, t, format!("la trahison {}", dl(l))); }
        self.reputer(x, Renom::Parjure, 110, t);
        self.retenir(ennemi, x, 25, t, "un retournement utile".into());
    }

    /// Les vainqueurs d'abord, dans les deux listes. Ceux d'en face tuent, estropient ou font fuir.
    fn compter_les_morts(&mut self, [cg, cp]: [&Vec<Pid>; 2], [chef_g, chef_p]: [Pid; 2], ecart: i32, l: Lid, e: Eid) {
        for (camp, ennemis, chef, chef_e, pct) in [(cp, cg, chef_p, chef_g, if ecart > 170 { 15 } else { 10 }), (cg, cp, chef_g, chef_p, 5)] {
            for &v in camp.iter() {
                self.des_de("compter_les_morts", v);
                if !self.vivant(v) || !self.alea.pct(70) { continue; }
                if self.alea.pct(pct) {
                    if self.sauver_par_son_cheval(v, l, e) { continue; }
                    let ev: Vec<Pid> = ennemis.iter().copied().filter(|&x| self.vivant(x)).collect();
                    let k = if ev.is_empty() { chef_e } else { self.tirer(&ev).unwrap() };
                    if self.sauver_par_sa_cotte(v, k, l, e) { continue; }
                    self.tomber_a_la_bataille(v, k, chef_e, l, e);
                } else if let Some(casse) = self.la_sangle_lache(v, l, e) {
                    // Deux fois sur trois, celui d'en face l'a vu aussi.
                    let ev: Vec<Pid> = ennemis.iter().copied().filter(|&x| self.vivant(x)).collect();
                    if let Some(k) = self.tirer(&ev).filter(|_| self.alea.pct(65)) { self.tomber_a_la_bataille(v, k, chef_e, l, casse); }
                } else if self.alea.pct(4) {
                    // On en revient, mais pas entier.
                    let ev: Vec<Pid> = ennemis.iter().copied().filter(|&x| self.vivant(x)).collect();
                    if let Some(k) = self.tirer(&ev) { self.estropier(k, v, e); if !self.evts[e].acteurs.iter().any(|a| a.1 == v) { self.evts[e].acteurs.push((Role::Evoque, v)); self.personnes[v].evts.push(e); } }
                } else if self.alea.pct(6) {
                    let k = self.alea.i32(0, 1) as usize;
                    self.marquer(v, k, e);
                    if !self.evts[e].acteurs.iter().any(|a| a.1 == v) { self.evts[e].acteurs.push((Role::Evoque, v)); self.personnes[v].evts.push(e); }
                } else if self.rang(v) < 2 && self.personnes[v].traits.courage < 38 && self.alea.pct(9) {
                    self.deserter(v, l, e, chef, camp);
                }
            }
        }
    }

    /// v meurt au combat, de la main de k. Les siens en voudront à k, et un peu à celui qui menait en face.
    pub(super) fn tomber_a_la_bataille(&mut self, v: Pid, k: Pid, ennemi: Pid, l: Lid, e: Eid) {
        let r = self.rang(v);
        let d = self.evt(Genre::Mort, l, [6, 14, 34, 54, 66][r as usize], format!("{} tombe {}", tp(v), al(l)),
            format!("{} meurt à la bataille {}{}.", tp(v), dl(l), if k == v { String::new() } else { format!(", de la main {}", dp(k)) }),
            &[(Role::Victime, v), (Role::Evoque, k)], &[e]);
        for q in self.parente(v) {
            let p_ = match self.proche(q, v) { 3 => -58, 2 => -40, _ => continue };
            self.retenir(q, k, p_, d, format!("la mort {} {}", dp(v), al(l)));
            self.retenir(q, ennemi, p_ * 2 / 3, d, format!("la mort {} {}", dp(v), al(l)));
        }
        let cs = self.accorder(v, "tué à la bataille");
        self.ensanglanter(k, v, d);
        self.mourir(v, format!("{cs} {}", dl(l)), d);
        self.prendre_sa_lame(k, v, l);
    }

    /// Ce qu'une bataille coûte aux terres des deux camps, et à celle où l'on s'est battu.
    pub(super) fn ravager(&mut self, l: Lid, e: Eid, gagnants: &[Mid], perdants: &[Mid]) {
        for (camp, pct) in [(perdants, 6), (gagnants, 3)] {
            for &m in camp { for t in self.terres(m) { self.lieux[t].peuple -= self.lieux[t].peuple * pct / 100; } }
        }
        self.lieux[l].grenier /= 2;
        self.lieux[l].malheur = Some(e);
        self.lieux[l].colere += 12;
    }

    pub(super) fn paix(&mut self, g: usize) {
        self.guerres[g].finie = true;
        let w = &self.guerres[g];
        let (a, d, enjeu, score, nom) = (w.attaque[0], w.defense[0], w.enjeu, w.score, w.nom.clone());
        let mut causes = vec![w.evt];
        causes.extend(w.batailles.last());
        let (ca, cd) = (self.decideur(a).unwrap(), self.decideur(d).unwrap());
        let l = self.maisons[d].siege;
        if score.abs() < 2 {
            self.evt(Genre::Paix, l, 34, "Une paix sans vainqueur".into(), format!("Les coffres sont vides. {} et {} signent, et ne se regardent pas. *({nom})*", tp(ca), tp(cd)), &[(Role::Acteur, ca), (Role::Acteur, cd)], &causes);
            return;
        }
        let (v, p, cv, cp) = if score > 0 { (a, d, ca, cd) } else { (d, a, cd, ca) };
        let tribut = self.payer(Bourse::Maison(p), Bourse::Maison(v), self.maisons[p].or() / 2);
        let mut cedee = None;
        let mut perte = "la défaite".to_string();
        let mut poids = 44;
        let clause = match enjeu {
            Enjeu::Trone if score > 0 => {
                self.trone = a;
                poids = 88;
                perte = "le trône perdu".into();
                format!("Le Haut-Siège passe des {} aux {}", tm(d), tm(a))
            }
            Enjeu::Terre(t) if score > 0 && self.lieux[t].proprietaire == d && (self.maisons[d].siege != t || !self.joue(cd)) => {
                self.lieux[t].colere = 45;
                cedee = Some(t);
                poids = 58;
                perte = format!("la perte {}", dl(t));
                format!("{} passe aux {}", tl(t), tm(a))
            }
            _ => format!("Les {} paient {tribut} pièces d'or et rendent les prisonniers", tm(p)),
        };
        let titre = if poids == 88 { format!("{} prend le Haut-Siège", tp(cv)) } else { format!("Paix dictée par les {}", tm(v)) };
        let e = self.evt(Genre::Paix, l, poids, titre, format!("{clause}. {} s'agenouille devant {}. *({nom})*", tp(cp), tp(cv)), &[(Role::Acteur, cv), (Role::Acteur, cp)], &causes);
        let deuils = self.morts_pour_rien(g, p);
        if self.date - self.guerres[g].debut > 34 && deuils > 0 { let t = self.dire("mort_pour_rien", Scene { a: Some(cp), ..Default::default() }); self.evts[e].texte.push_str(&format!(" {t}")); }
        self.impressionner(v, 10);
        self.impressionner(p, -10);
        if let Some(t) = cedee {
            self.ceder(t, a, e);
            // Les villages d'à côté ont vu passer l'armée, et savent compter.
            self.entrainer(d, a, score.unsigned_abs() as usize - 1, e);
        }
        if self.decideur(p).is_none() { return; }
        if self.alea.pct(65) { self.livrer_otage(p, v, e); } else { self.promesse_de_paix(p, v, e); }
        let w = if poids == 88 { -80 } else { -52 };
        for q in self.membres(p) {
            if self.age(q) >= 6 { self.retenir(q, cv, if q == cp { w } else { w * 2 / 3 }, e, perte.clone()); }
        }
    }

    pub(super) fn bilan(&mut self) {
        // Les souvenirs devenus insignifiants s'effacent.
        for p in self.vivants.clone() {
            let d = self.date;
            self.personnes[p].souvenirs.retain(|s| s.poids.abs() > 12 || d - s.date < 60);
        }
    }
}

