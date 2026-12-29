//! Rien ne voyage tout seul. Une nouvelle, une fièvre, une chanson, une habitude, un prix : tout cela arrive avec quelqu'un qui a marché. Et ce que personne n'a vu, personne ne le raconte.
//!
//! Repères : `Trajet` est un voyage du mois, noté par `placer()` pour qui déménage et par `prendre_la_route()` pour qui va et revient. `vie_des_routes()` fait passer ce qu'ils portent ; `passages` compte l'année. `vie_des_attentes()` : un mort au loin que sa femme attend encore, une succession que personne n'a annoncée, et l'homme qui revient huit ans plus tard. Aussi : `src/sim/nouvelles.rs`, `src/sim/peste.rs`.

use super::*;
use super::temps::ROUTE;

/// Au bout de ce temps, on cesse d'attendre.
const ATTENTE: i32 = 60;
/// Un cheval rentre seul, un valet finit par arriver : une maison n'attend pas toujours.
const SANS_NOUVELLES: i32 = 9;

impl Monde {
    // ---------- Partir et revenir ----------

    /// Le marché, un cousin, une charrette à rendre : un mois comme un autre, quelques-uns vont voir à côté.
    pub(super) fn prendre_la_route(&mut self) {
        let hiver = matches!(self.date.rem_euclid(12), 11 | 0 | 1);
        for p in self.vivants.clone() {
            self.des_de("prendre_la_route", p);
            if !self.disponible(p) || !self.a_le_temps(p) || self.age(p) > 70 || self.malade(p) && self.forces_de(p) < 40 { continue; }
            let q = &self.personnes[p];
            let envie = if q.maison.is_some() { 14 } else { match q.metier { Metier::Marchand => 50, Metier::Chevalier => 20, Metier::Pretre => 14, Metier::Artisan => 10, _ => 7 } };
            if !self.alea.pct(if hiver { envie / 2 } else { envie }) { continue; }
            let l = q.lieu;
            let v: Vec<Lid> = self.lieux[l].voisins.iter().copied().filter(|&v| self.lieux[v].hameau.is_none() || self.lieux[l].hameau.is_some()).collect();
            let Some(vers) = self.elire(&v) else { continue };
            // La neige, une chaîne, des hommes au coin du bois : la plupart font demi-tour.
            if self.route_coupee(l, vers).is_some() && !self.alea.pct(15) { continue; }
            self.prendre(p, ROUTE);
            self.trajets.push(Trajet { qui: p, de: l, a: vers, retour: true });
        }
    }

    /// Ce que les voyageurs du mois ont porté. Dans l'ordre où ils sont partis : on ne raconte que ce qu'on a entendu.
    pub(super) fn vie_des_routes(&mut self) {
        self.prendre_la_route();
        let v = std::mem::take(&mut self.trajets);
        for (i, t) in v.iter().enumerate() {
            self.des("vie_des_routes", self.personnes[t.qui].sceau ^ i as u64);
            for (de, a) in [(t.de, t.a), (t.a, t.de)].into_iter().take(1 + t.retour as usize) {
                *self.passages.entry((de, a)).or_default() += 1;
                self.porter_la_peste(t.qui, de, a);
                self.fredonner(de, a);
                self.dire_les_prix(de, a);
            }
        }
        self.repandre_les_nouvelles(&v);
        self.vie_des_attentes();
    }

    /// On est passé par un village malade. On ne tousse pas encore.
    fn porter_la_peste(&mut self, p: Pid, de: Lid, a: Lid) {
        let Some(f) = self.peste_ici(de).copied() else { return };
        if self.peste_ici(a).is_some() || self.par_lieu[a].is_empty() || self.lieux[a].hameau.is_some() || self.deja_passee(a, f.source) { return; }
        let malade = self.malade(p);
        let n = if malade { 45 } else { 6 } * if f.grande { 7 } else { 1 } * if self.averti(a, f.source) { 3 } else { 4 } / 4;
        if !self.alea.pct(n.min(90)) { return; }
        let su = !self.joue(p) && self.alea.pct(if malade { 75 } else { 35 });
        let t = self.dire(if su { "peste_apportee" } else { "peste_gagne" }, Scene { a: Some(p), l: Some(a), ..Default::default() });
        let e = self.evt(Genre::Peste, a, 46, format!("La peste gagne {}", tl(a)), t, &if su { vec![(Role::Evoque, p)] } else { vec![] }, &[f.evt]);
        if su { for q in self.par_lieu[a].clone() { if q != p && self.adulte(q) && self.alea.pct(20) && self.proche(q, p) < 2 { self.retenir(q, p, -38, e, "la peste, arrivée dans ses bagages".into()); } } }
        self.atteindre(a, f.source, e, f.grande);
    }

    /// Un air qu'on a dans la tête en marchant.
    fn fredonner(&mut self, de: Lid, a: Lid) {
        if self.lieux[a].hameau.is_some() || !self.alea.pct(4) { return; }
        let v: Vec<usize> = self.chansons_ici(de).into_iter().filter(|&k| !self.chansons[k].connue.contains(&a)).collect();
        if let Some(k) = self.elire(&v) { self.apprendre_une_chanson(k, a); }
    }

    /// « Chez nous, un champ, c'est vingt. » Le suivant demandera un peu moins.
    fn dire_les_prix(&mut self, de: Lid, a: Lid) {
        if self.lieux[a].hameau.is_some() || self.lieux[de].hameau.is_some() || !self.alea.pct(25) { return; }
        for b in [Bien::Champ, Bien::Lame, Bien::Mule] {
            let (la, ici) = (self.prix(de, b), self.prix(a, b));
            if (la - ici).abs() >= 4 { self.retenir_le_prix(a, b, ici + (la - ici) / 4); }
        }
    }

    /// Le monde qui est venu de là jusqu'ici cette année.
    pub(super) fn venus_de(&self, de: Lid, a: Lid) -> i32 { self.passages.get(&(de, a)).copied().unwrap_or(0) }

    /// Où va quelqu'un qui cherche un toit : là où un passant a vu qu'il y avait de la place.
    pub(super) fn ou_il_y_a_de_la_place(&mut self) -> Lid {
        let v: Vec<Lid> = (0..self.lieux.len()).filter(|&l| self.lieux[l].hameau.is_none()).collect();
        let gens = v.iter().map(|&l| self.par_lieu[l].len()).sum::<usize>() / v.len().max(1);
        let place: Vec<Lid> = v.iter().copied().filter(|&l| self.par_lieu[l].len() <= gens).collect();
        let su: Vec<Lid> = place.iter().copied().filter(|&l| self.lieux[l].voisins.iter().any(|&x| self.venus_de(l, x) > 2)).collect();
        *self.alea.elire(if su.is_empty() { &place } else { &su })
    }

    // ---------- Ceux qu'on attend encore ----------

    /// p est mort loin de chez lui. Qui le dira à sa femme ?
    pub(super) fn laisser_attendre(&mut self, p: Pid, c: Pid, e: Eid) {
        let (la, chez) = (self.evts[e].lieu, self.personnes[c].lieu);
        if la == chez || self.joue(c) || self.joue(p) || self.personnes[c].maison.is_some() { return; }
        // Personne là-bas ne savait son nom.
        let connu = self.par_lieu[la].iter().any(|&x| self.vivant(x) && (self.proche(x, p) > 0 || self.lien_avec(x, p).is_some() || self.personnes[x].souvenirs.iter().any(|s| s.cible == p)));
        if connu || self.alea.pct(45) { self.nouvelles.push(Nouvelle { evt: e, recues: Default::default(), aidee: false }); }
        self.attentes.push(Attente { qui: c, mort: p, evt: e, fini: None });
    }
    pub(crate) fn attend(&self, p: Pid) -> bool { self.attentes.iter().any(|k| k.qui == p && k.fini.is_none()) }

    fn vie_des_attentes(&mut self) {
        for k in self.attentes.clone() {
            self.des_de("vie_des_attentes", k.qui);
            let (c, m) = (k.qui, k.mort);
            if !self.vivant(c) || self.personnes[c].maison.is_some() || self.date - self.evts[k.evt].date > 30 * 12 { self.attentes.retain(|x| x.mort != m); continue; }
            if self.joue(c) { continue; }
            let (l, ans) = (self.personnes[c].lieu, (self.date - self.evts[k.evt].date) / 12);
            if self.sait_on(l, k.evt) {
                self.attentes.retain(|x| x.mort != m);
                // Le reste du village l'a su le même jour : `nouvelles.rs` l'a peut-être déjà écrit.
                if ans < 2 || self.evts.iter().rev().take_while(|e| e.date == self.date).any(|e| e.titre.starts_with(&format!("{} apprend", tp(c)))) { continue; }
                let t = self.dire("deuil_tardif", Scene { a: Some(c), b: Some(m), l: Some(self.evts[k.evt].lieu), mots: &[("n", ans.to_string())] });
                self.evt(Genre::Rumeur, l, 20, format!("{} apprend enfin la mort {}", tp(c), dp(m)), t, &[(Role::Evoque, c), (Role::Evoque, m)], &[k.evt]);
                continue;
            }
            if k.fini.is_none() {
                if self.date - self.evts[k.evt].date < ATTENTE || !self.alea.pct(6) { continue; }
                let t = self.dire("attente_finie", Scene { a: Some(c), b: Some(m), l: Some(l), mots: &[("n", ans.to_string())] });
                let e = self.evt(Genre::Amour, l, 16, format!("{} n'attend plus {}", tp(c), tp(m)), t, &[(Role::Acteur, c), (Role::Evoque, m)], &[self.dernier_evt(c, Genre::Mariage).unwrap_or(k.evt)]);
                if let Some(x) = self.attentes.iter_mut().find(|x| x.mort == m) { x.fini = Some(e); }
            } else if ans >= 6 && self.alea.sur10k(110) { self.revenir_d_entre_les_morts(k, ans); }
        }
    }

    /// Un homme frappe à la porte, et dit qu'il est lui.
    fn revenir_d_entre_les_morts(&mut self, k: Attente, ans: i32) {
        let (c, m, l) = (k.qui, k.mort, self.personnes[k.qui].lieu);
        let v: Vec<Pid> = self.vivants.iter().copied().filter(|&q| self.peut_partir(q) && !self.joue(q) && self.personnes[q].lieu != l && self.personnes[q].sexe == self.personnes[m].sexe && (self.personnes[q].naissance - self.personnes[m].naissance).abs() < 72
            && self.personnes[q].conjoint.is_none() && self.promis(q).is_none() && self.personnes[q].traits.ruse > 48 && self.proche(q, c) == 0 && self.personnes[q].venu.is_none_or(|x| x.0 != l)).collect();
        let Some(q) = self.tirer(&v) else { return };
        self.attentes.retain(|x| x.mort != m);
        let remarie = self.personnes[c].conjoint;
        let causes: Vec<Eid> = [Some(k.evt), k.fini].into_iter().flatten().collect();
        let t = self.dire("revenant", Scene { a: Some(q), b: Some(c), l: Some(l), mots: &[("mort", tp(m)), ("n", ans.to_string())] });
        let e = self.evt(Genre::Masque, l, 40, format!("Quelqu'un dit être {}", tp(m)), t, &[(Role::Acteur, q), (Role::Victime, c), (Role::Evoque, m)], &causes);
        self.arriver(q, l, e);
        let (tq, tc) = (self.personnes[q].traits, self.personnes[c].traits);
        // Ce dont elle se souvient, et ce qu'elle a envie de croire.
        let croit = tq.ruse / 2 + ans * 2 + tc.compassion / 4 + if remarie.is_some() { -25 } else { 15 } + self.alea.i32(-20, 20) > 45;
        if let Some(h) = remarie.filter(|&h| !self.joue(h)) {
            let s = self.dire(if croit { "revenant_deux" } else { "revenant_chasse" }, Scene { a: Some(c), b: Some(h), l: Some(l), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {s}"));
            self.retenir(h, q, -55, e, "un mort qui a frappé à ma porte".into());
            if croit { self.retenir(c, q, 30, e, "un visage qui ressemblait à l'autre".into()); } else { self.ouvrir_une_audience(q, h, None, 26, "pour s'être fait passer pour un mort", e); }
        } else if croit && remarie.is_none() && self.adulte(c) && self.promis(c).is_none() && self.disponible(c) {
            let s = self.dire("revenant_cru", Scene { a: Some(c), b: Some(q), l: Some(l), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {s}"));
            self.unir(c, q);
            self.retenir(c, q, 40, e, "celui qui est revenu".into());
            self.revenants.push((q, m, e));
        } else {
            let s = self.dire("revenant_refuse", Scene { a: Some(c), b: Some(q), l: Some(l), ..Default::default() });
            self.evts[e].texte.push_str(&format!(" {s}"));
            self.retenir(c, q, -40, e, "un visage volé à un mort".into());
        }
    }

    /// Tôt ou tard, quelqu'un qui a connu l'autre s'assoit en face. Ou bien tout le monde le sait depuis le début.
    pub(super) fn vie_des_revenants(&mut self) {
        self.revenants.retain(|r| self.personnes[r.0].mort.is_none());
        for (q, m, e) in self.revenants.clone() {
            self.des_de("vie_des_revenants", q);
            if self.joue(q) || !self.disponible(q) || !self.alea.sur10k(120) { continue; }
            let l = self.personnes[q].lieu;
            let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&x| x != q && self.disponible(x) && self.proche(x, m) >= 1 && self.age(x) > 24 && self.proche(x, q) == 0).collect();
            let Some(x) = self.tirer(&v) else { continue };
            self.revenants.retain(|r| r.0 != q);
            let c = self.personnes[q].conjoint;
            let garde = c.is_some_and(|c| self.opinion(c, q) > 45);
            let t = self.dire(if garde { "revenant_garde" } else { "revenant_su" }, Scene { a: Some(x), b: Some(q), l: Some(l), mots: &[("mort", tp(m)), ("dmort", dp(m))] });
            let r = self.evt(Genre::Revelation, l, 42, format!("{} n'est pas {}", tp(q), tp(m)), t, &[(Role::Acteur, x), (Role::Victime, q), (Role::Evoque, m)], &[e]);
            self.reputer(q, Renom::Parjure, 40, r);
            if garde { continue; }
            if let Some(c) = c { self.retenir(c, q, -60, r, "des années avec un autre".into()); }
            self.ouvrir_une_audience(q, x, None, 34, "pour s'être fait passer pour un mort", r);
        }
    }

    // ---------- Le chef est mort au loin ----------

    /// Combien de villages à traverser de a à b.
    pub(super) fn etapes(&self, a: Lid, b: Lid) -> i32 {
        let mut vus = vec![false; self.lieux.len()];
        let (mut bord, mut n) = (vec![a], 0);
        vus[a] = true;
        while !bord.is_empty() {
            if bord.contains(&b) { return n; }
            let mut suite = vec![];
            for l in bord { for &v in &self.lieux[l].voisins { if !std::mem::replace(&mut vus[v], true) { suite.push(v); } } }
            (bord, n) = (suite, n + 1);
        }
        n
    }

    /// La maison m sait-elle que son chef est mort ? Tant qu'elle ne le sait pas, celui qui a les clés les garde.
    pub(super) fn maison_prevenue(&mut self, m: Mid, e: Eid) -> bool {
        let (la, siege) = (self.evts[e].lieu, self.maisons[m].siege);
        let ancien = self.maisons[m].chefs.last().map(|c| c.0);
        if la == siege || self.sait_on(siege, e) || ancien.is_none_or(|a| self.joue(a)) || self.membres(m).iter().any(|&p| self.joue(p)) { return true; }
        let depuis = self.date - self.evts[e].date;
        // À la bataille, il y avait du monde : ils rentrent à cheval.
        let temoins = self.evts[e].causes.iter().any(|&c| matches!(self.evts[c].genre, Genre::Bataille | Genre::Siege)) || self.par_lieu[la].iter().any(|&p| self.personnes[p].maison == Some(m));
        let delai = if temoins { self.etapes(la, siege) / 2 } else { SANS_NOUVELLES };
        if depuis >= delai { return true; }
        if self.maisons[m].regent.is_none() {
            let c = ancien.unwrap();
            let Some(g) = self.qui_garde(m, c) else { return true };
            self.maisons[m].regent = Some(g);
            if !self.nouvelles.iter().any(|n| n.evt == e) { self.nouvelles.push(Nouvelle { evt: e, recues: Default::default(), aidee: false }); }
        }
        false
    }
}
