//! Le pouvoir est dans les têtes : un village paie tant qu'il croit que les autres paieront, tait sa colère tant qu'il se croit seul, et l'on ne fait la guerre que faute d'être d'accord sur le vainqueur.
//!
//! Repères : `obeir()` dit si un village paie, `tenue()` ce qu'il croit ; `qui_bougerait()` compte ceux qui se lèveraient, de proche en proche ; `idee()` et `croit_valoir()` disent ce qu'une maison pense de la force d'en face, et de la sienne ; `caser_les_cadets()` ce que deviennent les fils sans terre. Aussi : `src/sim/pouvoir.rs`.

use super::seigneurie::Titre;
use super::*;

/// Ce que coûte de reprendre un village qui ne paie plus.
const PUNIR: i64 = 25;
/// Combien de temps un village peut dire non avant de se chercher un autre maître.
const PATIENCE: i32 = 24;

impl Monde {
    /// Les villages d'une maison, hameaux à part.
    pub(super) fn villages_de(&self, m: Mid) -> Vec<Lid> { self.terres(m).into_iter().filter(|&l| self.lieux[l].hameau.is_none()).collect() }
    pub(super) fn paie(&self, l: Lid) -> bool { self.lieux[l].refus.is_none() }
    pub(super) fn impressionner(&mut self, m: Mid, n: i32) { let p = &mut self.maisons[m].prestige; *p = (*p + n).clamp(-60, 30); }

    // ---------- Obéir ----------

    /// Ce qu'un village croit : les autres paieront-ils encore, si l'on vient les voir ?
    pub(super) fn tenue(&self, l: Lid) -> i32 {
        let m = self.lieux[l].proprietaire;
        let part = |v: &[Lid]| (!v.is_empty()).then(|| v.iter().filter(|&&x| self.paie(x)).count() as i32 * 100 / v.len() as i32);
        let tous = self.villages_de(m);
        let partout = part(&tous).unwrap_or(100);
        let autour: Vec<Lid> = self.lieux[l].voisins.iter().copied().filter(|v| tous.contains(v)).collect();
        let ans = self.lieux[l].ancien.map_or(40, |a| (self.date - self.evts[a.1].date) / 12).min(30);
        25 + part(&autour).unwrap_or(partout) * 30 / 100 + partout * 15 / 100 + ans / 2 + self.maisons[m].prestige - self.lieux[l].colere / 3
    }

    /// Ce qu'il faut croire pour payer : les plus fiers du village donnent le ton.
    fn fierte(&self, l: Lid) -> i32 {
        let mut v: Vec<i32> = self.par_lieu[l].iter().copied().filter(|&p| self.adulte(p) && self.personnes[p].maison.is_none()).map(|p| self.personnes[p].traits.courage).collect();
        v.sort_unstable_by(|a, b| b.cmp(a));
        v.truncate(3);
        32 + v.iter().sum::<i32>() / 12
    }

    fn meneur_d_ici(&self, l: Lid) -> Option<Pid> {
        self.par_lieu[l].iter().copied().filter(|&p| self.personnes[p].maison.is_none() && self.disponible(p)).max_by_key(|&p| (self.personnes[p].traits.courage + self.personnes[p].traits.ambition, p))
    }

    /// Le collecteur arrive. On regarde d'abord ce que font les voisins.
    pub(super) fn obeir(&mut self, l: Lid, m: Mid, d: Pid) -> bool {
        if self.maisons[m].siege == l { self.lieux[l].refus = None; return true; }
        let (croit, seuil) = (self.tenue(l), self.fierte(l));
        if let Some((_, e)) = self.lieux[l].refus {
            if croit < seuil + 12 { return false; }
            self.lieux[l].refus = None;
            let t = self.dire("village_rentre", Scene { b: Some(d), l: Some(l), ..Default::default() });
            let e = self.evt(Genre::Cour, l, 16, format!("{} paie de nouveau", tl(l)), t, &[(Role::Evoque, d)], &[e]);
            self.lier_maison(e, m);
            return true;
        }
        if croit >= seuil { return true; }
        let Some(q) = self.meneur_d_ici(l) else { return true };
        // L'exemple d'un voisin, un chef mort, une défaite, un malheur : il y a toujours eu quelque chose avant.
        let voisin = self.lieux[l].voisins.iter().copied().filter(|&v| self.lieux[v].proprietaire == m).filter_map(|v| self.lieux[v].refus.map(|r| (r.1, v))).max();
        let mort = self.maisons[m].chefs.iter().rev().nth(1).and_then(|c| self.personnes[c.0].evt_mort).filter(|&e| self.date - self.evts[e].date < 60);
        let mut causes: Vec<Eid> = voisin.map(|v| v.0).into_iter().chain(mort).chain(self.lieux[l].malheur.filter(|&e| self.date - self.evts[e].date < 48)).collect();
        if causes.is_empty() { causes.extend(self.guerres.iter().rev().filter(|g| g.attaque.contains(&m) || g.defense.contains(&m)).find_map(|g| g.batailles.last().copied()).filter(|&e| self.date - self.evts[e].date < 60)); }
        let mots = voisin.map(|v| ("v", tl(v.1)));
        let t = self.dire(if voisin.is_some() { "village_imite" } else if mort.is_some() { "village_teste" } else { "village_refuse" }, Scene { a: Some(q), b: Some(d), l: Some(l), mots: mots.as_slice() });
        let e = self.evt(Genre::Revolte, l, 34, format!("{} ne paie plus", tl(l)), t, &[(Role::Acteur, q), (Role::Evoque, d)], &causes);
        self.lier_maison(e, m);
        self.retenir(d, q, -30, e, "un collecteur renvoyé les mains vides".into());
        self.lieux[l].refus = Some((self.date, e));
        false
    }

    /// Une fois l'an, chaque maison regarde qui ne paie plus. Laisser faire, c'est le dire à tous les autres.
    pub(super) fn tenir_son_monde(&mut self, m: Mid, d: Pid) {
        let p = self.maisons[m].prestige;
        self.maisons[m].prestige = p - p / 4;
        for l in self.villages_de(m) {
            self.des("tenir_son_monde", l as u64);
            let Some((depuis, refus)) = self.lieux[l].refus else { continue };
            if self.date - depuis < 3 { continue; }
            // On ne punit pas au nom du joueur, et on ne lui prend rien dans son dos : il baisse l'impôt, ou il attend.
            if self.joue(d) { continue; }
            let t = self.personnes[d].traits;
            let (moi, eux) = (self.force(m), (self.lieux[l].peuple / 10) as i32 + 15);
            // Reprendre un village prend une saison. Quand trois disent non la même année, il en reste deux.
            if self.adulte(d) && self.a_le_temps(d) && !self.en_guerre(m) && self.maisons[m].or() >= PUNIR && moi >= eux * 3 / 2 && self.alea.pct(35 + t.courage / 2) {
                let Some(q) = self.meneur_d_ici(l) else { continue };
                let s = self.maisons[m].siege;
                self.payer(Bourse::Maison(m), Bourse::Lieu(s), PUNIR);
                self.prendre(d, 90);
                if moi * (60 + self.alea.i32(0, 80)) > eux * 100 {
                    self.lieux[l].refus = None;
                    self.ecraser(l, q, d, vec![refus]);
                    self.impressionner(m, 10);
                } else {
                    let t = self.dire("reprise_ratee", Scene { a: Some(q), b: Some(d), l: Some(l), ..Default::default() });
                    let e = self.evt(Genre::Revolte, l, 42, format!("{} tient bon", tl(l)), t, &[(Role::Acteur, q), (Role::Evoque, d)], &[refus]);
                    self.lier_maison(e, m);
                    self.lieux[l].refus = Some((depuis, e));
                    self.reputer(q, Renom::Brave, 30, e);
                    self.impressionner(m, -14);
                }
                continue;
            }
            self.impressionner(m, -6);
            if self.date - depuis >= PATIENCE && self.alea.pct(45) { self.changer_de_bord(l, m, d, refus); }
        }
    }

    /// Deux ans sans maître : quelqu'un d'ici, un cadet sans terre, ou la maison d'à côté.
    fn changer_de_bord(&mut self, l: Lid, m: Mid, d: Pid, refus: Eid) {
        if self.lieux[l].tenure.is_some() { return; }
        let Some(q) = self.meneur_d_ici(l) else { return };
        let t = self.personnes[q].traits;
        if t.ambition > 58 && t.courage > 50 && self.fief_de(q).is_none() && self.alea.pct(40) {
            self.lieux[l].refus = None;
            self.infeoder(q, l, Titre::Pris, vec![refus]);
            return;
        }
        let v = self.lieux[l].voisins.iter().map(|&v| self.lieux[v].proprietaire).filter(|&x| x != m && self.active(x) && !self.en_guerre(x) && self.decideur(x).is_some_and(|c| !self.joue(c))).max_by_key(|&x| (self.maisons[x].prestige, std::cmp::Reverse(x)));
        let Some(v) = v else { return };
        let dv = self.decideur(v).unwrap();
        let txt = self.dire("bascule", Scene { a: Some(q), l: Some(l), mots: &[("m", tm(v)), ("n", tm(m))], ..Default::default() });
        let e = self.evt(Genre::Revolte, l, 52, format!("{} change de maître", tl(l)), txt, &[(Role::Acteur, q), (Role::Evoque, d), (Role::Evoque, dv)], &[refus]);
        self.lier_maison(e, m);
        self.lier_maison(e, v);
        self.ceder(l, v, e);
        self.retenir(d, dv, -58, e, format!("la perte {}", dl(l)));
    }

    // ---------- La colère qu'on tait ----------

    /// Ceux qui bougeraient, si le premier bougeait. Chacun attend que d'autres soient déjà debout : l'un a besoin d'un voisin, l'autre de vingt. Dans l'ordre où ils se lèvent.
    pub(crate) fn qui_bougerait(&self, l: Lid, d: Pid) -> Vec<Pid> {
        let gens: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.personnes[p].maison.is_none() && self.disponible(p) && !self.est_garde(p) && p != d).collect();
        let faim = self.famine_ici(l).is_some();
        let mut v: Vec<(i32, Pid)> = gens.iter().map(|&p| {
            let q = &self.personnes[p];
            let grief = self.lieux[l].colere * 2 / 3 + (-self.opinion(p, d) / 2).clamp(-15, 35) + (q.traits.courage - 50) / 2 + if faim && q.or() < 4 { 12 } else { 0 };
            ((85 - grief).max(0), p)
        }).collect();
        v.sort_unstable();
        let mut debout = vec![];
        for (besoin, p) in v { if besoin as usize * gens.len() <= debout.len() * 100 { debout.push(p) } else { break } }
        debout
    }
    /// Assez de monde pour que cela ne s'arrête plus ?
    pub(super) fn assez_nombreux(&self, l: Lid, n: usize) -> bool { n >= 4 && n * 4 >= self.par_lieu[l].iter().filter(|&&p| self.adulte(p)).count() }

    /// Chaque mois : là où l'on s'est retrouvé nombreux, on a pu compter les visages fermés.
    pub(super) fn colere_des_villages(&mut self) {
        let mut occasions = std::collections::BTreeMap::<Lid, Eid>::new();
        let depuis = std::mem::replace(&mut self.evts_vus, self.evts.len());
        for e in depuis..self.evts.len() {
            let x = &self.evts[e];
            let foule = match x.genre { Genre::Foire | Genre::Foi | Genre::Famine => true, Genre::Mort | Genre::Mariage => x.acteurs.first().is_some_and(|a| self.adulte(a.1) && self.personnes[a.1].maison.is_none()), _ => false };
            if foule && self.lieux[x.lieu].hameau.is_none() && self.lieux[x.lieu].colere >= 25 { occasions.insert(x.lieu, e); }
        }
        for (l, e) in occasions {
            self.des("colere_des_villages", l as u64);
            self.se_compter(l, e);
        }
        self.chercher_les_coupables(depuis);
    }

    /// Une foule, et une colère que chacun croyait être seul à porter.
    pub(super) fn se_compter(&mut self, l: Lid, occasion: Eid) {
        let m = self.lieux[l].proprietaire;
        let fief = self.lieux[l].fief().map(|t| t.maitre);
        let Some(d) = fief.or(self.decideur(m)) else { return };
        let mut debout = self.qui_bougerait(l, d);
        if debout.is_empty() { return; }
        if fief.is_some() { if self.assez_nombreux(l, debout.len()) { self.gronder(l); } return; }
        // Un seigneur qui se méfie paie quelqu'un pour écouter. Sans le premier, les autres rentrent parfois chez eux.
        let t = self.personnes[d].traits;
        if !self.joue(d) && t.ruse > 52 && self.maisons[m].or() >= 12 && self.alea.pct(t.ruse / 2) {
            let q = debout[0];
            let indic = self.par_lieu[l].iter().copied().filter(|&x| x != q && self.disponible(x) && self.personnes[x].maison.is_none() && !debout.contains(&x) && self.proche(x, q) == 0).min_by_key(|&x| (self.personnes[x].traits.honneur, x));
            if let Some(x) = indic {
                self.payer(Bourse::Maison(m), Bourse::Personne(x), 10);
                let texte = self.dire("indic", Scene { a: Some(x), b: Some(q), l: Some(l), ..Default::default() });
                let e = self.evt(Genre::Complot, l, 24, format!("{} donne un nom", tp(x)), texte, &[(Role::Acteur, x), (Role::Victime, q), (Role::Evoque, d)], &[occasion]);
                self.lier_maison(e, m);
                self.retenir(q, x, -60, e, "un nom donné pour dix pièces".into());
                self.arreter(q, m, Some(e));
                debout = self.qui_bougerait(l, d);
            }
        }
        if self.assez_nombreux(l, debout.len()) { return self.revolte(l, d, &debout, occasion); }
        // Il manquait le deuxième.
        let Some(&q) = debout.first() else { return };
        if debout.len() > 1 || !self.alea.pct(15) { return; }
        let texte = self.dire("seul_debout", Scene { a: Some(q), b: Some(d), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Revolte, l, 18, format!("{} se lève seul{}", tp(q), self.e(q)), texte, &[(Role::Acteur, q), (Role::Evoque, d)], &[occasion]);
        for x in self.par_lieu[l].clone() { if x != q && self.adulte(x) && self.opinion(x, d) < 0 { self.retenir(x, q, 14, e, "le jour où personne n'a osé suivre".into()); } }
        if !self.joue(d) && self.alea.pct(35) { self.arreter(q, m, Some(e)); }
    }

    // ---------- L'idée qu'on se fait ----------

    /// Ce que l'on voit d'une maison : ses terres et ses gens. Son coffre, on le devine à la parade.
    fn apparence(&self, n: Mid) -> i32 { (self.force(n) - (self.maisons[n].or() / 24) as i32) * if self.maisons[n].parade > self.date { 135 } else { 105 } / 100 }
    /// Ce que m croit de la force de n, d'après la dernière fois qu'on y est passé. Faute de savoir, on imagine les autres comme soi.
    pub(super) fn idee(&self, m: Mid, n: Mid) -> i32 { self.maisons[m].idees.get(&n).map_or_else(|| self.force(m) * 9 / 10, |i| i.0) }
    pub(super) fn croit_du_camp(&self, m: Mid, n: Mid) -> i32 { self.idee(m, n) + self.allies(n).iter().filter(|&&a| a != m).map(|&a| self.idee(m, a) / 2).sum::<i32>() }
    /// Ce que m croit valoir, alliés compris. L'orgueil compte pour des hommes.
    pub(super) fn croit_valoir(&self, m: Mid, d: Pid) -> i32 {
        let t = self.personnes[d].traits;
        (self.force(m) + self.allies(m).iter().map(|&a| self.force(a) / 2).sum::<i32>()) * (100 + (t.ambition + t.courage - 95) * 2 / 3).clamp(75, 145) / 100
    }
    pub(super) fn savoir_la_force(&mut self, m: Mid, n: Mid) { let x = (self.force(n), self.date); self.maisons[m].idees.insert(n, x); }

    /// Chaque année on passe chez les uns, on entend parler des autres. Les rusés paient pour savoir, ou pour qu'on les croie plus forts.
    pub(super) fn regarder_autour(&mut self, m: Mid, d: Pid) {
        for n in 0..self.maisons.len() {
            if n == m || !self.active(n) { self.maisons[m].idees.remove(&n); continue; }
            let pres = self.voisines(m, n) || self.pacte(m, n).is_some();
            if self.alea.pct(if pres { 35 } else { 12 }) { let x = (self.apparence(n) * (85 + self.alea.i32(0, 30)) / 100, self.date); self.maisons[m].idees.insert(n, x); }
        }
        if self.joue(d) || !self.adulte(d) { return; }
        let (t, s) = (self.personnes[d].traits, self.maisons[m].siege);
        if t.ruse > 55 && self.maisons[m].or() >= 45 && self.alea.pct(16) {
            let cible = (0..self.maisons.len()).filter(|&n| n != m && self.active(n) && self.voisines(m, n) && self.decideur(n).is_some_and(|c| !self.joue(c))).min_by_key(|&n| (self.decideur(n).map_or(0, |c| self.opinion(d, c)), n));
            let Some(n) = cible else { return };
            let gens: Vec<Pid> = self.par_lieu[s].iter().copied().filter(|&x| self.disponible(x) && self.personnes[x].maison.is_none() && self.personnes[x].traits.ruse > 50).collect();
            let Some(x) = self.tirer(&gens) else { return };
            self.payer(Bourse::Maison(m), Bourse::Personne(x), 15);
            self.savoir_la_force(m, n);
            let (vrai, cru) = (self.force(n), self.force(m));
            let texte = self.dire(if vrai < cru { "espion_faible" } else { "espion_fort" }, Scene { a: Some(x), b: Some(d), l: Some(s), mots: &[("n", tm(n))] });
            let e = self.evt(Genre::Complot, s, 20, format!("{} compte les lances des {}", tp(x), tm(n)), texte, &[(Role::Acteur, x), (Role::Acteur, d)], &[]);
            self.lier_maison(e, n);
        } else if (t.ruse > 52 || self.maisons[m].prestige < -12) && self.maisons[m].or() >= 60 && self.maisons[m].parade <= self.date && self.alea.pct(if self.maisons[m].prestige < -12 { 45 } else { 10 }) {
            self.payer(Bourse::Maison(m), Bourse::Lieu(s), 30);
            self.maisons[m].parade = self.date + 24;
            self.impressionner(m, 12);
            let texte = self.dire("parade", Scene { a: Some(d), l: Some(s), mots: &[("m", tm(m))], ..Default::default() });
            let mort = self.maisons[m].chefs.iter().rev().nth(1).and_then(|c| self.personnes[c.0].evt_mort).filter(|&e| self.date - self.evts[e].date < 48);
            let refus = self.villages_de(m).into_iter().filter_map(|l| self.lieux[l].refus).map(|r| r.1).max();
            let e = self.evt(Genre::Cour, s, 26, format!("Les {} défilent {}", tm(m), al(s)), texte, &[(Role::Acteur, d)], &refus.or(mort).into_iter().collect::<Vec<_>>());
            self.lier_maison(e, m);
        }
    }

    /// Les deux sont d'accord sur celui qui perdrait : ce n'est pas la peine de se battre.
    pub(super) fn plier(&mut self, n: Mid, m: Mid, d: Pid, enjeu: Enjeu, causes: Vec<Eid>) -> bool {
        let c = self.decideur(n).unwrap();
        if self.joue(c) || self.croit_valoir(n, c) * 100 >= self.croit_du_camp(n, m) * 74 { return false; }
        let l = match enjeu { Enjeu::Terre(t) if self.maisons[n].siege != t => t, _ => self.maisons[n].siege };
        let terre = l != self.maisons[n].siege;
        let or = self.payer(Bourse::Maison(n), Bourse::Maison(m), self.maisons[n].or() / if terre { 6 } else { 3 });
        let t = self.dire(if terre { "plier_terre" } else { "plier_or" }, Scene { a: Some(c), b: Some(d), l: Some(l), mots: &[("m", tm(m)), ("n", or.to_string())] });
        let e = self.evt(Genre::Paix, l, 50, format!("Les {} plient sans combattre", tm(n)), t, &[(Role::Acteur, c), (Role::Acteur, d)], &causes);
        self.lier_maison(e, m);
        self.lier_maison(e, n);
        if terre { self.ceder(l, m, e); self.entrainer(n, m, 1, e); }
        self.impressionner(n, -14);
        self.impressionner(m, 8);
        self.retenir(d, c, 14, e, "un genou plié sans qu'il ait fallu tirer l'épée".into());
        self.retenir(c, d, -46, e, if terre { format!("la perte {}", dl(l)) } else { "un genou plié devant tout le monde".into() });
        true
    }

    /// Jusqu'à `n` villages de la maison battue passent d'eux-mêmes au plus fort : ceux qui touchent ses terres, et y croient le moins.
    pub(super) fn entrainer(&mut self, battue: Mid, forte: Mid, n: usize, cause: Eid) {
        let mut v: Vec<(i32, Lid)> = self.villages_de(battue).into_iter().filter(|&l| self.maisons[battue].siege != l && self.lieux[l].tenure.is_none() && self.lieux[l].voisins.iter().any(|&v| self.lieux[v].proprietaire == forte))
            .map(|l| (self.tenue(l) - self.fierte(l), l)).filter(|x| x.0 < 22).collect();
        v.sort_unstable();
        for (_, l) in v.into_iter().take(n) {
            let Some(q) = self.meneur_d_ici(l) else { continue };
            let t = self.dire("village_suit", Scene { a: Some(q), l: Some(l), mots: &[("m", tm(forte)), ("n", tm(battue))], ..Default::default() });
            let e = self.evt(Genre::Paix, l, 30, format!("{} se donne aux {}", tl(l), tm(forte)), t, &[(Role::Acteur, q)], &[cause]);
            self.lier_maison(e, battue);
            self.ceder(l, forte, e);
        }
    }

    /// Une maison perd le toit sous lequel elle est née. Elle s'installe ailleurs, si elle a un ailleurs. Sinon, ce n'est plus une maison.
    pub(super) fn perdre_son_siege(&mut self, m: Mid, vainqueur: Mid, e: Eid) {
        if let Some(l) = self.villages_de(m).into_iter().max_by_key(|&l| (self.lieux[l].peuple, l)) {
            self.maisons[m].siege = l;
            if !self.manoirs.contains(&l) { self.manoirs.push(l); }
            if self.lieux[l].tenure.is_some() { self.perdre_la_terre(l, "fief_repris", e); }
            for p in self.membres(m) { if !self.joue(p) && !self.suite.contains(&p) && !self.a_l_ecart(p) && self.personnes[p].otage.is_none() { self.placer(p, l); } }
            return;
        }
        let or = self.maisons[m].or();
        self.payer(Bourse::Maison(m), Bourse::Maison(vainqueur), or);
        for l in self.terres(m) { self.ceder(l, vainqueur, e); }
        let c = self.decideur(vainqueur);
        for p in self.membres(m) {
            if self.personnes[p].otage.take().is_some() { self.placer(p, self.maisons[m].siege); }
            self.rompre(p);
            self.affilier(p, None);
            self.personnes[p].metier = Metier::Chevalier;
            if let Some(c) = c { self.retenir(p, c, -75, e, format!("la chute des {}", tm(m))); }
        }
        // Le reste, la fin du mois s'en charge : le deuil, les pactes, le trône.
        (self.maisons[m].chef, self.maisons[m].regent) = (None, None);
        self.a_regler.retain(|x| x.0 != m);
    }

    // ---------- Les cadets ----------

    /// Une maison qui a eu plus d'enfants que de terres. Les cadets se taillent une part, font un hameau, ou prennent les bois.
    pub(super) fn caser_les_cadets(&mut self) {
        for m in 0..self.maisons.len() {
            self.des("caser_les_cadets", m as u64);
            let (true, Some(d)) = (self.active(m), self.decideur(m)) else { continue };
            let fam = self.maisons[m].famille;
            let premier = self.heritiers(m).first().copied();
            let v: Vec<Pid> = self.membres(m).into_iter().filter(|&p| Some(p) != premier && Some(p) != self.maisons[m].chef && Some(p) != self.maisons[m].regent && self.personnes[p].famille == fam && (20..45).contains(&self.age(p))
                && self.disponible(p) && self.personnes[p].conjoint.is_none() && self.personnes[p].otage.is_none() && self.promis(p).is_none() && !self.reserve(p)).collect();
            let places = 1 + self.villages_de(m).len() / 3;
            if v.len() <= places { continue; }
            let Some(p) = v.iter().copied().max_by_key(|&p| (self.personnes[p].traits.ambition + self.personnes[p].traits.courage, p)) else { continue };
            if !self.alea.pct(45) { continue; }
            let (t, chez) = (self.personnes[p].traits, self.maisons[m].siege);
            // Un village qui ne paie plus personne attend quelqu'un.
            let prise = (0..self.lieux.len()).filter(|&l| self.lieux[l].hameau.is_none() && self.lieux[l].tenure.is_none() && !self.paie(l) && self.maisons.iter().all(|x| x.eteinte.is_some() || x.siege != l)
                && self.decideur(self.lieux[l].proprietaire).is_none_or(|c| !self.joue(c))).min_by_key(|&l| ((self.lieux[l].x - self.lieux[chez].x).pow(2) + (self.lieux[l].y - self.lieux[chez].y).pow(2), l));
            if let (true, Some(l)) = (t.ambition + t.courage > 95, prise) { if self.fonder_une_branche(p, l, m) { continue; } }
            let e0 = self.personnes[p].evt_naissance.into_iter().collect::<Vec<_>>();
            let bois = t.honneur < 45 && t.courage > 45;
            let txt = self.dire(if bois { "cadet_bois" } else { "cadet_part" }, Scene { a: Some(p), b: Some(d), l: Some(chez), mots: &[("m", tm(m)), ("n", v.len().to_string())] });
            let e = self.evt(Genre::Succession, chez, 24, format!("{} quitte les {}", tp(p), tm(m)), txt, &[(Role::Acteur, p), (Role::Evoque, d)], &e0);
            self.lier_maison(e, m);
            self.affilier(p, None);
            self.rompre(p);
            self.personnes[p].metier = Metier::Chevalier;
            self.retenir(p, d, -30, e, "une table où il n'y avait plus de place".into());
            if bois { self.gagner_les_bois(p); }
        }
    }

    /// Un cadet prend un village sans maître, et le nom qui va avec.
    fn fonder_une_branche(&mut self, p: Pid, l: Lid, mere: Mid) -> bool {
        let nom = self.lieux[l].nom.clone();
        let fam = self.famille(&nom);
        if self.maisons.iter().any(|m| m.eteinte.is_none() && m.famille == fam) { return false; }
        let (avant, refus) = (self.lieux[l].proprietaire, self.lieux[l].refus.take().unwrap().1);
        let v = self.blasons_libres(self.maisons.len());
        let (b, dv) = *self.alea.choix(&v);
        self.rompre(p);
        let ancienne = std::mem::replace(&mut self.personnes[p].famille, fam);
        self.familles[ancienne].gens.retain(|&x| x != p);
        self.familles[fam].gens.push(p);
        let m = self.ajouter_maison(fam, l, dv);
        self.maisons[m].blason = b;
        if !self.manoirs.contains(&l) { self.manoirs.push(l); }
        self.affilier(p, Some(m));
        self.placer(p, l);
        self.payer(Bourse::Maison(mere), Bourse::Maison(m), 20);
        self.maisons[m].chef = Some(p);
        self.maisons[m].chefs.push((p, self.date));
        let t = self.dire("branche_cadette", Scene { a: Some(p), l: Some(l), mots: &[("m", tm(mere)), ("n", tm(m)), ("x", b.dit())], ..Default::default() });
        let e = self.evt(Genre::Anoblissement, l, 66, format!("{} fonde une maison", tp(p)), format!("{t} Sa devise : « {dv} »."), &[(Role::Acteur, p)], &[refus]);
        self.lier_maison(e, m);
        self.lier_maison(e, avant);
        self.ceder(l, m, e);
        if let Some(d) = self.decideur(avant) { self.retenir(d, p, -55, e, format!("la perte {}", dl(l))); }
        true
    }

    /// Une maison s'éteint : ses villages vont à qui est à côté. Faux s'il ne reste personne.
    pub(super) fn disperser(&mut self, m: Mid, fin: Eid) -> bool {
        let mut parts = std::collections::BTreeMap::<Mid, Vec<Lid>>::new();
        let vaut = |w: &Monde, n: Mid| n != m && w.active(n) && w.decideur(n).is_some();
        for l in self.terres(m) {
            let n = self.lieux[l].voisins.iter().map(|&v| self.lieux[v].proprietaire).filter(|&n| vaut(self, n)).max_by_key(|&n| (self.maisons[n].prestige, self.villages_de(n).len(), n))
                .or_else(|| (0..self.maisons.len()).filter(|&n| vaut(self, n)).max_by_key(|&n| (self.voisines(n, m), self.force(n), n)));
            let Some(n) = n else { return false };
            parts.entry(n).or_default().push(l);
        }
        let Some((&n, _)) = parts.iter().max_by_key(|x| (x.1.len(), *x.0)) else { return true };
        let (d, l) = (self.decideur(n).unwrap(), self.maisons[m].siege);
        let qui = parts.keys().map(|&x| format!("les {}", tm(x))).collect::<Vec<_>>().join(", ");
        let t = if parts.len() == 1 { self.dire("maison_avalee", Scene { a: Some(d), l: Some(l), mots: &[("m", tm(m)), ("n", tm(n))], ..Default::default() }) } else { self.dire("maison_partagee", Scene { l: Some(l), mots: &[("m", tm(m)), ("qui", qui)], ..Default::default() }) };
        let e = self.evt(Genre::Cour, l, 36, if parts.len() == 1 { format!("Les {} héritent des {}", tm(n), tm(m)) } else { format!("On se partage les terres des {}", tm(m)) }, t, &[(Role::Acteur, d)], &[fin]);
        let or = self.maisons[m].or() / parts.len() as i64;
        for (n, v) in parts {
            self.lier_maison(e, n);
            self.payer(Bourse::Maison(m), Bourse::Maison(n), or);
            for t in v { self.ceder(t, n, e); }
        }
        let reste = self.maisons[m].or();
        self.payer(Bourse::Maison(m), Bourse::Maison(n), reste);
        true
    }
}
