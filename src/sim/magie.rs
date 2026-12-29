//! Le don : rare, héréditaire, et jamais gratuit.

use super::*;

impl Monde {
    pub(super) fn eveils(&mut self) {
        for p in self.vivants.clone() {
            self.des_de("eveils", p);
            if self.personnes[p].genes < 2 || self.personnes[p].don != Don::Aucun || !(13..=25).contains(&self.age(p)) || !self.alea.pct(4) { continue; }
            self.personnes[p].don = Don::Cache;
            let l = self.personnes[p].lieu;
            // Le dernier ancêtre connu à l'avoir porté.
            let mut anc = None;
            let mut file = self.parents(p);
            let mut i = 0;
            while i < file.len() && i < 60 {
                if self.personnes[file[i]].don != Don::Aucun { anc = Some(file[i]); break; }
                file.extend(self.parents(file[i]));
                i += 1;
            }
            let signe = self.dire("signe", Scene { a: Some(p), l: Some(self.personnes[p].lieu), ..Default::default() });
            let suite = match anc {
                Some(a) => format!("Le don dormait dans son sang depuis {}.", tp(a)),
                None => "Personne, dans sa famille, n'avait jamais parlé de cela.".into(),
            };
            let mut ac = vec![(Role::Acteur, p)];
            if let Some(a) = anc { ac.push((Role::Evoque, a)); }
            let causes: Vec<Eid> = self.personnes[p].evt_naissance.into_iter().collect();
            let noble = self.personnes[p].maison.is_some();
            let e = self.evt(Genre::Eveil, l, if noble { 44 } else { 26 }, format!("L'éveil {}", dp(p)),
                format!("{} : {signe}. {suite} {} décide de se taire.", tp(p), if self.femme(p) { "Elle" } else { "Il" }), &ac, &causes);
            let c = self.rumeur(Sujet::Mage { qui: p }, true, e, None, "un prodige aperçu".into());
            self.apprendre(p, c, None);
            for q in self.parents(p) { if self.alea.pct(60) { self.apprendre(q, c, Some(p)); } }
            for q in self.par_lieu[l].clone() {
                if self.alea.pct(3) { self.apprendre(q, c, None); }
            }
        }
    }

    pub(super) fn payer_le_prix(&mut self, p: Pid, ans: i32, raison: i32) {
        // Un éclat se fend, et il ne s'est rien passé.
        if self.eclats_de(p) > 0 { return self.donner_des_eclats(p, -1); }
        // L'anneau d'un autre mage prend sa part.
        let raison = if self.relique_de(p, Chose::Anneau).is_some() { raison / 2 } else { raison };
        self.personnes[p].usure += ans;
        self.personnes[p].raison = (self.personnes[p].raison - raison).max(0);
    }

    fn exposer(&mut self, p: Pid, e: Eid, pct: i32) {
        let l = self.evts[e].lieu;
        let Some(&c) = self.idx_rumeurs.get(&Sujet::Mage { qui: p }) else { return };
        for q in self.par_lieu[l].clone() {
            if q != p && self.alea.pct(pct) { self.apprendre(q, c, None); }
        }
    }

    /// Retenir un mourant : un mage proche donne de sa propre vie.
    pub(super) fn tenter_guerison(&mut self, p: Pid) -> bool {
        let l = self.personnes[p].lieu;
        let mage = self.parente(p).into_iter().find(|&q| self.personnes[q].don != Don::Aucun && self.adulte(q)
            && self.personnes[q].lieu == l && self.proche(q, p) >= 2 && self.opinion(q, p) > 20);
        let Some(q) = mage else { return false };
        if !self.alea.pct(65) { return false; }
        self.payer_le_prix(q, 7, 8);
        let causes: Vec<Eid> = self.dernier_evt(q, Genre::Eveil).into_iter().collect();
        let lien = self.lien(q, p).unwrap_or("un proche");
        let txt = self.dire("guerison", Scene { a: Some(q), b: Some(p), mots: &[("lien", lien.into())], ..Default::default() });
        let e = self.evt(Genre::Magie, l, 32 + self.rang(p) * 3, format!("{} retient {}", tp(q), tp(p)),
            txt,
            &[(Role::Acteur, q), (Role::Evoque, p)], &causes);
        self.retenir(p, q, 85, e, "une vie rendue".into());
        self.exposer(q, e, 6);
        true
    }

    /// Frapper la terre de l'ennemi. Elle ne distingue pas les innocents.
    pub(super) fn malediction(&mut self, p: Pid, c: Pid, motif: String, causes: Vec<Eid>) -> bool {
        let m = self.suzerain(c);
        let terres = self.terres(m);
        if terres.is_empty() || self.personnes[p].maison == Some(m) { return false; }
        let l = *self.alea.elire(&terres);
        self.gater_la_terre(p, Some(c), l, &format!("{motif} "), causes);
        true
    }

    /// Le sort tombe sur l. Rend l'événement.
    fn gater_la_terre(&mut self, p: Pid, c: Option<Pid>, l: Lid, motif: &str, mut causes: Vec<Eid>) -> Eid {
        let m = self.lieux[l].proprietaire;
        self.payer_le_prix(p, 5, 24);
        self.lieux[l].fertilite = (self.lieux[l].fertilite - 30).max(8);
        self.lieux[l].grenier /= 3;
        causes.extend(self.dernier_evt(p, Genre::Eveil));
        let sort = self.dire("malediction", Scene { a: Some(p), l: Some(l), ..Default::default() });
        let prix = self.dire("prix_magie", Scene { a: Some(p), ..Default::default() });
        let e = self.evt(Genre::Magie, l, 56, format!("La terre maudite {}", dl(l)),
            format!("{motif}{sort} {prix}"),
            &[(Role::Acteur, p)].into_iter().chain(c.map(|c| (Role::Evoque, c))).collect::<Vec<_>>(), &causes);
        self.lier_maison(e, m);
        self.lieux[l].malheur = Some(e);
        self.exposer(p, e, 8);
        self.bruler_la_terre(p, l, 55, e);
        e
    }

    // ---------- Le don dans la bulle ----------

    /// p maudit la terre où il se tient. Parfois, on l'a vu.
    pub(crate) fn maudire(&mut self, p: Pid, l: Lid) {
        let causes: Vec<Eid> = self.decideur(self.lieux[l].proprietaire).and_then(|d| self.pire_contre(p, d)).map(|s| s.evt).into_iter().collect();
        let e = self.gater_la_terre(p, None, l, "", causes);
        if let Some(d) = self.decideur(self.lieux[l].proprietaire) { if self.alea.pct(40) { self.retenir(d, p, -60, e, "une terre maudite".into()); } }
    }

    /// Ceux qui ont vu a se servir du don le savent désormais, et le diront.
    pub(crate) fn voir_le_don(&mut self, a: Pid, temoins: &[Pid]) {
        let Some(e) = self.dernier_evt(a, Genre::Magie) else { return };
        let c = self.rumeur(Sujet::Mage { qui: a }, true, e, None, "un prodige aperçu".into());
        for &q in temoins { self.apprendre(q, c, None); }
        if temoins.len() > 1 { self.personnes[a].don = Don::Connu; }
    }

    /// a appelle le feu sur b. Deux ans de vie à chaque fois.
    pub(crate) fn appeler_le_feu(&mut self, a: Pid, b: Pid, l: Lid, rixe: Option<Eid>) {
        self.payer_le_prix(a, 2, 9);
        // Dans une même rixe, un seul récit suffit.
        if self.dernier_evt(a, Genre::Magie).is_some_and(|e| self.evts[e].date == self.date && rixe.is_some_and(|r| self.evts[e].causes.contains(&r))) { return; }
        let mut causes: Vec<Eid> = self.dernier_evt(a, Genre::Eveil).into_iter().collect();
        causes.extend(rixe);
        let t = self.dire("feu", Scene { a: Some(a), b: Some(b), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Magie, l, 34 + self.rang(b) * 4, format!("{} appelle le feu sur {}", tp(a), tp(b)), t, &[(Role::Acteur, a), (Role::Evoque, b)], &causes);
        self.retenir(b, a, -45, e, "le feu qui l'a pris".into());
        self.bruler_la_terre(a, l, 9, e);
    }

    /// a referme les plaies de b, ou lui rend un membre.
    pub(crate) fn refermer_les_plaies(&mut self, a: Pid, b: Pid, l: Lid, membre: Option<&str>) {
        if let Some(k) = MEMBRES_PERDABLES.iter().position(|&m| Some(m) == membre) { self.personnes[b].membres[k] = Moignon::Entier; }
        let (ans, raison) = if membre.is_some() { (8, 18) } else { (4, 7) };
        self.payer_le_prix(a, ans, raison);
        let causes: Vec<Eid> = self.dernier_evt(a, Genre::Eveil).into_iter().collect();
        let t = self.dire(if a == b { "plaies_a_soi" } else if membre.is_some() { "membre_rendu" } else { "plaies" }, Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("m", membre.unwrap_or_default().into())] });
        let titre = if a == b { format!("{} se soigne par le don", tp(a)) } else { format!("{} soigne {} par le don", tp(a), tp(b)) };
        let mut ac = vec![(Role::Acteur, a)];
        if a != b { ac.push((Role::Evoque, b)); }
        let e = self.evt(Genre::Magie, l, 28 + self.rang(b) * 3, titre, t, &ac, &causes);
        self.retenir(b, a, if membre.is_some() { 95 } else { 65 }, e, "une main posée sur ses plaies".into());
    }

    /// q apprend à p à ne pas se perdre.
    pub(crate) fn enseigner_le_don(&mut self, q: Pid, p: Pid, l: Lid) {
        let t = self.dire("lecon_du_don", Scene { a: Some(q), b: Some(p), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = self.dernier_evt(p, Genre::Eveil).into_iter().collect();
        let e = self.evt(Genre::Amitie, l, 16, format!("{} apprend à {} à se tenir", tp(q), tp(p)), t, &[(Role::Acteur, q), (Role::Acteur, p)], &causes);
        self.retenir(q, p, 12, e, "un secret partagé".into());
        if let Some(&c) = self.idx_rumeurs.get(&Sujet::Mage { qui: p }) { self.apprendre(q, c, Some(p)); }
        self.personnes[p].raison = (self.personnes[p].raison + 30).min(100);
    }

    /// La raison du joueur cède. Rend celui qui n'y a pas survécu.
    pub(crate) fn nuit_de_folie(&mut self, p: Pid) -> Option<Pid> {
        let avant = self.evts.len();
        if !self.folie(p) { return None; }
        self.regler_successions();
        self.evts[avant..].iter().find(|e| e.genre == Genre::Folie).and_then(|e| e.acteurs.iter().find(|a| a.0 == Role::Victime).map(|a| a.1))
    }

    pub(super) fn folie(&mut self, p: Pid) -> bool {
        let l = self.personnes[p].lieu;
        let pres: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && (self.proche(p, q) > 0 || self.personnes[q].maison.is_some()) && (!self.joue(p) || self.adulte(q))).collect();
        let mut causes: Vec<Eid> = self.dernier_evt(p, Genre::Magie).into_iter().collect();
        causes.extend(self.dernier_evt(p, Genre::Eveil));
        self.personnes[p].raison = 55;
        if pres.is_empty() { return false; }
        let v = self.tirer(&pres).unwrap();
        let lien = self.lien(p, v).map(|x| format!(", {x}")).unwrap_or_default();
        let debut = self.dire("folie", Scene { a: Some(p), ..Default::default() });
        let e = self.evt(Genre::Folie, l, 50 + self.rang(v) * 8, format!("La nuit de folie {}", dp(p)),
            format!("{debut} {}{lien} y meurt.", tp(v)),
            &[(Role::Acteur, p), (Role::Victime, v)], &causes);
        if self.personnes[p].don == Don::Cache { self.personnes[p].don = Don::Connu; }
        self.exposer(p, e, 100);
        self.bruler_la_terre(p, l, 35, e);
        for q in self.parente(v) {
            let w = match self.proche(q, v) { 3 => -70, 2 => -45, _ => continue };
            self.retenir(q, p, w, e, format!("la mort {} dans les flammes", dp(v)));
        }
        let cs = self.accorder(v, "brûlé par un sort");
        self.mourir(v, cs, e);
        true
    }

    /// Un mage dans la bataille : la force gagnée, et le récit de ce qu'elle coûte.
    pub(super) fn magie_de_guerre(&mut self, camp: &[Pid]) -> Option<(Pid, i32)> {
        let q = camp.iter().copied().find(|&q| self.personnes[q].don != Don::Aucun)?;
        if !self.alea.pct(if self.personnes[q].don == Don::Connu { 70 } else { 40 }) { return None; }
        self.payer_le_prix(q, 6, 20);
        self.personnes[q].don = Don::Connu;
        Some((q, 60))
    }
}
