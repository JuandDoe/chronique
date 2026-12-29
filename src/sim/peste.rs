//! La peste. Elle prend les gens un par un, passe de lit en lit et de village en village, et montre ce que chacun vaut.

use super::*;

/// Ce qu'il reste de forces à qui vient de tomber malade.
pub(crate) const FORCES: i32 = 50;
/// Une peste sur tant, en pour cent, ravage tout le pays.
const GRANDE: i32 = 18;

impl Monde {
    pub fn malade(&self, p: Pid) -> bool { self.malades.iter().any(|m| m.qui == p) }
    pub fn forces_de(&self, p: Pid) -> i32 { self.malades.iter().find(|m| m.qui == p).map_or(100, |m| m.forces) }
    /// La peste est-elle ici, maintenant ? Rend ce qu'on en sait.
    pub fn peste_ici(&self, l: Lid) -> Option<&Fleau> { self.fleaux.iter().find(|f| f.lieu == l && self.date < f.jusque) }
    pub fn barre(&self, l: Lid) -> bool { self.peste_ici(l).is_some_and(|f| f.barre.is_some()) }
    /// Ceux que la chronique laisse au joueur : c'est lui qui les verra malades, ou non.
    fn a_part(&self, p: Pid) -> bool { self.joue(p) || self.suite.contains(&p) }

    pub(super) fn peste(&mut self) {
        let l = self.alea.entre(0, self.lieux.len() as i64 - 1) as usize;
        if self.par_lieu[l].is_empty() || self.peste_ici(l).is_some() { return; }
        let grande = self.alea.pct(GRANDE);
        let t = self.dire(if grande { "grande_peste" } else { "peste" }, Scene { l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Peste, l, if grande { 92 } else { 68 }, format!("La {}peste {}", if grande { "grande " } else { "" }, dl(l)), t, &[], &[]);
        self.atteindre(l, e, e, grande);
    }

    /// Cette peste-là a déjà visité l : ceux qui restent ne la craignent plus.
    fn deja_passee(&self, l: Lid, source: Eid) -> bool {
        let depuis = self.evts[source].date;
        self.evts[source].lieu == l || self.lieux[l].evts.iter().rev().take_while(|&&e| self.evts[e].date >= depuis).any(|&e| self.evts[e].titre.starts_with("La peste gagne"))
    }

    /// Un village de plus. Les deux premiers lits sont déjà pris.
    pub(super) fn atteindre(&mut self, l: Lid, source: Eid, evt: Eid, grande: bool) {
        let jusque = self.date + self.alea.i32(4, 6);
        self.fleaux.push(Fleau { lieu: l, source, evt, jusque, barre: None, grande });
        self.lieux[l].malheur = Some(evt);
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.peut_l_attraper(p, source)).collect();
        for _ in 0..2 { if let Some(p) = self.tirer(&v) { self.tomber_malade(p, l); } }
    }

    fn peut_l_attraper(&self, p: Pid, source: Eid) -> bool { self.vivant(p) && !self.a_part(p) && !self.malade(p) && self.captif(p).is_none() && self.remis.get(&p) != Some(&source) }

    pub(crate) fn tomber_malade(&mut self, p: Pid, l: Lid) {
        let Some(f) = self.fleaux.iter().rev().find(|f| f.lieu == l).copied() else { return };
        if self.malade(p) { return; }
        self.malades.push(Malade { qui: p, evt: f.evt, source: f.source, forces: FORCES, garde: None });
    }

    /// p l'a dans le sang en arrivant. Personne ne le sait encore.
    pub(crate) fn apporter_la_peste(&mut self, p: Pid, l: Lid, su: bool) -> bool {
        let Some(m) = self.malades.iter().find(|m| m.qui == p).copied() else { return false };
        if self.deja_passee(l, m.source) || self.peste_ici(l).is_some() || self.par_lieu[l].len() < 5 { return false; }
        let t = self.dire(if su { "peste_apportee" } else { "peste_gagne" }, Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Peste, l, 46, format!("La peste gagne {}", tl(l)), t, &if su { vec![(Role::Evoque, p)] } else { vec![] }, &[m.evt]);
        if su { for q in self.par_lieu[l].clone() { if q != p && self.adulte(q) && self.alea.pct(20) && self.proche(q, p) < 2 { self.retenir(q, p, -38, e, "la peste, arrivée dans ses bagages".into()); } } }
        let grande = self.fleaux.iter().any(|f| f.source == m.source && f.grande);
        self.atteindre(l, m.source, e, grande);
        true
    }

    /// Chaque mois : la fièvre avance ou recule, les lits se remplissent, et chacun décide de ce qu'il fait.
    pub(super) fn vie_de_la_peste(&mut self) {
        for f in self.fleaux.clone() {
            if self.date >= f.jusque { continue; }
            self.gagner_du_terrain(f);
            self.decider_du_village(f);
            self.fuir_la_peste(f);
        }
        self.veiller_les_malades();
        self.suivre_les_fievres();
        // Un village en est quitte quand le temps est passé et que plus personne n'y tousse.
        for f in self.fleaux.clone() {
            if self.date < f.jusque { continue; }
            if self.malades.iter().any(|m| !self.a_part(m.qui) && self.personnes[m.qui].lieu == f.lieu) { if let Some(x) = self.fleaux.iter_mut().find(|x| x.evt == f.evt) { x.jusque += 1; } continue; }
            self.fleaux.retain(|x| x.evt != f.evt);
            if self.par_lieu[f.lieu].is_empty() { continue; }
            let t = self.dire("peste_finie", Scene { l: Some(f.lieu), ..Default::default() });
            self.evt(Genre::Peste, f.lieu, 20, format!("La peste quitte {}", tl(f.lieu)), t, &[], &[f.evt]);
            if f.grande && !self.fleaux.iter().any(|x| x.source == f.source) { self.refaire_la_liste(f.source, f.lieu); }
        }
        if self.fleaux.is_empty() && self.malades.is_empty() { self.remis.clear(); }
    }

    /// D'un lit à l'autre dans une maison, d'une porte à l'autre dans la rue, puis par la route.
    fn gagner_du_terrain(&mut self, f: Fleau) {
        let l = f.lieu;
        self.lieux[l].peuple -= self.lieux[l].peuple * if f.grande { self.alea.entre(4, 9) } else { self.alea.entre(1, 5) } / 100;
        let rue = if f.barre.is_some() { 3 } else { 5 } * if f.grande { 3 } else { 1 };
        for p in self.par_lieu[l].clone() {
            if !self.peut_l_attraper(p, f.source) { continue; }
            let chez_lui = self.malades.iter().any(|m| m.qui != p && self.personnes[m.qui].lieu == l && (self.personnes[p].conjoint == Some(m.qui) || self.proche(p, m.qui) == 3));
            if self.alea.pct(rue + if chez_lui { 14 } else { 0 }) { self.tomber_malade(p, l); }
        }
        for v in self.lieux[l].voisins.clone() {
            if self.deja_passee(v, f.source) || self.peste_ici(v).is_some() || self.par_lieu[v].is_empty() || !self.alea.pct(if f.barre.is_some() { 2 } else { 8 } * if f.grande { 5 } else { 1 } * if self.averti(v, f.source) { 3 } else { 4 } / 4) { continue; }
            let t = self.dire("peste_gagne", Scene { l: Some(v), ..Default::default() });
            let e = self.evt(Genre::Peste, v, 46, format!("La peste gagne {}", tl(v)), t, &[], &[f.evt]);
            self.atteindre(v, f.source, e, f.grande);
        }
    }

    /// Le seigneur barre les routes, ou ouvre ses coffres. Une fois par village.
    fn decider_du_village(&mut self, f: Fleau) {
        let l = f.lieu;
        if f.barre.is_some() || !self.alea.pct(30) { return; }
        let m = self.lieux[l].proprietaire;
        let Some(c) = self.decideur(m).filter(|&c| self.disponible(c) && !self.malade(c)) else { return };
        let k = self.personnes[c].traits;
        if k.compassion > 58 && self.maisons[m].or() > 60 {
            if self.personnes[c].evts.iter().rev().take(12).any(|&e| self.evts[e].causes.contains(&f.evt)) { return; }
            let n = self.payer(Bourse::Maison(m), Bourse::Lieu(l), 25);
            let t = self.dire("peste_secours", Scene { a: Some(c), l: Some(l), mots: &[("n", n.to_string())], ..Default::default() });
            let e = self.evt(Genre::Peste, l, 22, format!("{} ouvre ses coffres {}", tp(c), al(l)), t, &[(Role::Acteur, c)], &[f.evt]);
            for x in self.malades.iter_mut().filter(|x| x.evt == f.evt) { x.forces += 12; }
            for q in self.par_lieu[l].clone() { if q != c && self.adulte(q) && self.alea.pct(25) { self.retenir(q, c, 18, e, "du pain et du bois, l'année de la peste".into()); } }
            self.lieux[l].colere = (self.lieux[l].colere - 10).max(0);
            self.reputer(c, Renom::Juste, 25, e);
        } else if k.compassion < 52 {
            let t = self.dire("peste_barree", Scene { a: Some(c), l: Some(l), ..Default::default() });
            let e = self.evt(Genre::Peste, l, 24, format!("{} fait barrer les routes {}", tp(c), dl(l)), t, &[(Role::Acteur, c)], &[f.evt]);
            if let Some(x) = self.fleaux.iter_mut().find(|x| x.evt == f.evt) { x.barre = Some(e); }
            for x in self.malades.iter().filter(|x| x.evt == f.evt).map(|x| x.qui).collect::<Vec<_>>() { for q in self.parente(x) { if self.proche(q, x) >= 2 && q != c { self.retenir(q, c, -28, e, "les portes clouées, l'année de la peste".into()); } } }
            self.lieux[l].colere = (self.lieux[l].colere + 8).min(100);
        }
    }

    /// Partir avant que cela frappe à sa porte. Certains laissent quelqu'un derrière eux, d'autres emportent le mal.
    fn fuir_la_peste(&mut self, f: Fleau) {
        let l = f.lieu;
        let v: Vec<Pid> = self.par_lieu[l]
            .iter()
            .copied()
            .filter(|&p| {
                let q = &self.personnes[p];
                self.disponible(p)
                    && !self.malade(p)
                    && q.maison.is_none()
                    && q.serment.is_none()
                    && self.compagnie_de(p).is_none()
                    && !self.est_garde(p)
                    && !matches!(q.metier, Metier::Pretre | Metier::Chevalier)
                    && q.traits.courage < 48
                    && self.lieux[l].maitre() != Some(p)
            })
            .collect();
        for p in v {
            self.des_de("fuir_la_peste", p);
            if !self.vivant(p) || self.personnes[p].lieu != l { continue; }
            // La maladie est déjà dans la maison : c'est là qu'on part, ou qu'on reste pour de bon.
            let chez_lui = self.personnes[p].conjoint.is_some_and(|c| self.personnes[c].lieu == l && self.malade(c));
            if !self.alea.pct(if chez_lui { 30 } else if f.barre.is_some() { 2 } else { 6 }) { continue; }
            let ou: Vec<Lid> = self.lieux[l].voisins.iter().copied().filter(|&v| self.peste_ici(v).is_none() && self.lieux[v].hameau.is_none()).collect();
            if ou.is_empty() { return; }
            let vers = *self.alea.elire(&ou);
            let conjoint = self.personnes[p].conjoint.filter(|&c| self.personnes[c].lieu == l);
            if conjoint.is_some_and(|c| self.a_part(c)) { continue; }
            let laisse = conjoint.filter(|&c| self.malade(c));
            // On ne quitte un lit que si l'on est de ceux qui le quittent.
            if laisse.is_some() && self.personnes[p].traits.compassion > 42 || self.personnes[p].enfants.iter().any(|&e| self.vivant(e) && self.malade(e) && self.age(e) < 16) { continue; }
            let cle = if laisse.is_some() { "peste_abandon" } else { "peste_fuite" };
            let t = self.dire(cle, Scene { a: Some(p), b: laisse, l: Some(l), mots: &[("vers", format!("vers {}", tl(vers)))] });
            let mut acteurs = vec![(Role::Acteur, p)];
            acteurs.extend(laisse.map(|c| (Role::Evoque, c)));
            let e = self.evt(Genre::Peste, l, if laisse.is_some() { 22 } else { 10 }, match laisse { Some(c) => format!("{} fuit la peste et laisse {}", tp(p), tp(c)), None => format!("{} fuit la peste", tp(p)) }, t, &acteurs, &[f.evt]);
            if let Some(c) = laisse {
                self.retenir(c, p, -70, e, "un lit de fièvre, et personne à côté".into());
                for x in self.parente(c) {
                    if x != p && self.proche(x, c) >= 2 {
                        self.retenir(x, p, -40, e, format!("{} laissé{} seul{} avec la fièvre", tp(c), self.e(c), self.e(c)));
                    }
                }
                self.reputer(p, Renom::Lache, 35, e);
            }
            self.demenager(p, vers);
            if let Some(c) = conjoint.filter(|_| laisse.is_none()) { self.demenager(c, vers); }
            if self.alea.pct(16) { self.tomber_malade(p, l); self.apporter_la_peste(p, vers, true); }
        }
    }

    /// Ceux qui entrent dans les maisons marquées : les leurs d'abord, puis ceux qui n'ont peur de rien.
    fn veiller_les_malades(&mut self) {
        for k in 0..self.malades.len() {
            self.des_de("veiller_les_malades", self.malades[k].qui);
            let m = self.malades[k];
            let (p, l) = (m.qui, self.personnes[m.qui].lieu);
            if self.a_part(p) { continue; }
            let soin = |q: Pid| {
                let x = &self.personnes[q];
                let sien = if x.conjoint == Some(p) || self.proche(p, q) == 3 { 45 } else { 0 };
                let compagnie = self.compagnie_de(q).is_some_and(|c| c.gens.iter().any(|g| g.0 == q && g.1 == Emploi::Soigner));
                let appel = if matches!(x.metier, Metier::Pretre) || compagnie { 30 } else { 0 } + if self.savoir(q, Savoir::Soins) >= 35 { 20 } else { 0 };
                sien + appel + (x.traits.compassion + x.traits.courage) / 2 - 60
            };
            let garde = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && !self.malade(q) && self.opinion(q, p) > -30 && soin(q) > 0).max_by_key(|&q| (soin(q), q));
            let Some(q) = garde else { continue };
            self.malades[k].garde = Some(q);
            self.malades[k].forces += 14 + self.savoir(q, Savoir::Soins) / 4;
            self.pratiquer(q, Savoir::Soins, 60);
            if self.remis.get(&q) != Some(&m.source) && self.alea.pct(6) { self.tomber_malade(q, l); }
        }
    }

    fn suivre_les_fievres(&mut self) {
        for m in self.malades.clone() {
            self.des_de("suivre_les_fievres", m.qui);
            let p = m.qui;
            if !self.vivant(p) { self.malades.retain(|x| x.qui != p); continue; }
            if self.a_part(p) { continue; }
            let grande = self.fleaux.iter().any(|f| f.source == m.source && f.grande);
            let n = m.forces + self.alea.i32(-95, 70) - if grande { 20 } else { 0 };
            if n >= 100 { self.sortir_du_lit(p); continue; }
            if n > 0 { if let Some(x) = self.malades.iter_mut().find(|x| x.qui == p) { x.forces = n; } continue; }
            // Au dernier moment, il reste le don, ou des herbes.
            if self.tenter_guerison(p) || self.adulte(p) && self.soigner_par_les_herbes(p, &[m.evt]) { self.remis.insert(p, m.source); self.malades.retain(|x| x.qui != p); continue; }
            self.mourir_de_la_peste(p);
        }
    }

    /// La fièvre tombe. On se souvient de qui était là.
    pub(crate) fn sortir_du_lit(&mut self, p: Pid) {
        let Some(k) = self.malades.iter().position(|m| m.qui == p) else { return };
        let m = self.malades.remove(k);
        self.remis.insert(p, m.source);
        let Some(q) = m.garde.filter(|&q| self.vivant(q)) else { return };
        let l = self.personnes[p].lieu;
        // Veiller les siens va de soi : on ne le raconte pas à chaque fois.
        let sien = self.proche(p, q) >= 2 || self.personnes[p].conjoint == Some(q);
        if sien && !self.joue(p) && !self.joue(q) && self.alea.pct(65) { return; }
        let t = self.dire("peste_guerie", Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Peste, l, 12 + self.rang(p) * 4, format!("{} sort du lit, grâce à {}", tp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &[m.evt]);
        self.retenir(p, q, 55, e, "des nuits de fièvre, et une main sur le front".into());
        if !sien { self.reputer(q, Renom::Brave, 15, e); }
    }

    pub(crate) fn mourir_de_la_peste(&mut self, p: Pid) {
        let m = self.malades.iter().find(|m| m.qui == p).copied();
        self.malades.retain(|x| x.qui != p);
        let l = self.personnes[p].lieu;
        let garde = m.and_then(|m| m.garde).filter(|&q| self.vivant(q));
        let t = self.dire(if garde.is_some() { "peste_mort_veillee" } else { "peste_mort" }, Scene { a: Some(p), b: garde, l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = m.map(|m| m.evt).into_iter().collect();
        let mut acteurs = vec![(Role::Victime, p)];
        acteurs.extend(garde.map(|q| (Role::Temoin, q)));
        let e = self.evt(Genre::Mort, l, [3, 5, 18, 38, 46][self.rang(p) as usize], format!("La peste emporte {}", tp(p)), t, &acteurs, &causes);
        let cs = self.accorder(p, "emporté par la peste");
        self.mourir(p, cs, e);
    }

    // ---------- Vu de près ----------

    /// q passe des heures au chevet de p.
    pub(crate) fn veiller(&mut self, q: Pid, p: Pid, heures: i32) {
        let soin = heures * (12 + self.savoir(q, Savoir::Soins) / 4) / 5;
        if let Some(m) = self.malades.iter_mut().find(|m| m.qui == p) { m.forces += soin; m.garde = Some(q); }
    }

    /// q pose du pain et de l'eau devant une porte marquée.
    pub(crate) fn laisser_au_seuil(&mut self, q: Pid, chez: &[Pid], l: Lid) {
        let Some(p) = chez.first().copied() else { return };
        let causes: Vec<Eid> = self.malades.iter().find(|m| m.qui == p).map(|m| m.evt).into_iter().collect();
        let t = self.dire("peste_seuil", Scene { a: Some(q), b: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Peste, l, 9, format!("{} laisse du pain chez {}", tp(q), tp(p)), t, &[(Role::Acteur, q), (Role::Evoque, p)], &causes);
        for &p in chez { if let Some(m) = self.malades.iter_mut().find(|m| m.qui == p) { m.forces += 8; } self.retenir(p, q, 18, e, "un pain devant la porte, quand personne ne passait".into()); }
    }
}
