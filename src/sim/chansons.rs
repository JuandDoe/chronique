//! Ceux qui vont de village en village avec une vielle. Ils chantent ce qui est arrivé, en mieux ou en pire, et la chanson dure plus que les gens.

use super::*;

/// Un ménestrel de plus pour tant de personnes suivies.
const RARETE: usize = 170;
/// Ce qu'on donne pour une chanson.
const PRIX: i64 = 12;

impl Monde {
    pub fn est_menestrel(&self, p: Pid) -> bool { self.menestrels.contains(&p) }
    /// Ce qu'on chante dans ce village, la plus récente d'abord.
    pub fn chansons_ici(&self, l: Lid) -> Vec<usize> { (0..self.chansons.len()).rev().filter(|&k| self.chansons[k].oubliee.is_none() && self.chansons[k].connue.contains(&l)).collect() }
    pub(crate) fn prix_d_une_chanson() -> i64 { PRIX }

    pub(super) fn vie_des_chansons(&mut self) {
        let mut v = std::mem::take(&mut self.menestrels);
        v.retain(|&p| self.vivant(p) && (self.disponible(p) || self.captif(p).is_some() || self.suite.contains(&p)) && self.personnes[p].maison.is_none() && self.compagnie_de(p).is_none());
        self.menestrels = v;
        if self.date.rem_euclid(12) == 5 && self.menestrels.len() < self.vivants.len() / RARETE + 1 { self.prendre_la_vielle(); }
        for p in self.menestrels.clone() { self.des_de("menestrels", p); if self.disponible(p) { self.courir_les_tavernes(p); } }
        for k in 0..self.chansons.len() { self.des_sur("chansons", self.chansons[k].evt); self.user_une_chanson(k); }
    }

    fn prendre_la_vielle(&mut self) {
        let v: Vec<Pid> = self.vivants.iter().copied().filter(|&p| {
            let q = &self.personnes[p];
            self.disponible(p) && self.age(p) < 40 && q.maison.is_none() && q.conjoint.is_none() && !self.est_menestrel(p) && self.compagnie_de(p).is_none() && !self.est_garde(p) && !matches!(q.metier, Metier::Pretre | Metier::Chevalier)
                && q.traits.ruse > 48 && q.traits.ambition > 40 && !q.enfants.iter().any(|&e| self.vivant(e) && self.age(e) < 14)
        }).collect();
        let Some(p) = self.tirer(&v) else { return };
        let l = self.personnes[p].lieu;
        let t = self.dire("menestrel", Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evt(Genre::Chanson, l, 14, format!("{} prend une vielle et la route", tp(p)), t, &[(Role::Acteur, p)], &[]);
        self.menestrels.push(p);
    }

    /// Un mois : un autre village, les mêmes chansons, et parfois une nouvelle.
    fn courir_les_tavernes(&mut self, p: Pid) {
        let l = self.personnes[p].lieu;
        if self.alea.pct(30) && !(10..12).contains(&self.date.rem_euclid(12)) {
            let v = self.lieux[l].voisins.clone();
            if let Some(vers) = self.elire(&v) {
                self.placer(p, vers);
                for k in self.chansons_ici(l) { if !self.chansons[k].connue.contains(&vers) && self.alea.pct(if self.chansons[k].auteur == p { 80 } else { 45 }) { self.apprendre_une_chanson(k, vers); } }
            }
        }
        let l = self.personnes[p].lieu;
        if self.lieux[l].or() > 30 { self.payer(Bourse::Lieu(l), Bourse::Personne(p), 1); }
        if self.alea.sur10k(110) && self.trouver_un_client(p, l) { return; }
        if self.alea.sur10k(self.au_temps(Air::Or, 300, 90)) { if let Some((fait, sur)) = self.trouver_un_sujet(l) { let ton = self.ton_de(fait, sur); self.composer(p, sur, fait, ton, None); } }
    }

    // ---------- De quoi l'on chante ----------

    /// Un fait dont on parle encore, et celui qui s'y trouvait. On chante plutôt ce qui s'est passé près d'ici.
    fn trouver_un_sujet(&mut self, l: Lid) -> Option<(Eid, Pid)> {
        let v: Vec<(Eid, Pid)> = (0..self.evts.len()).rev().take_while(|&e| self.date - self.evts[e].date < 72).filter(|&e| {
            let x = &self.evts[e];
            x.poids >= 26 && (x.lieu == l || x.poids >= 44) && matches!(x.genre, Genre::Bataille | Genre::Duel | Genre::Meurtre | Genre::Feu | Genre::Foi | Genre::Revolte | Genre::Trahison | Genre::Mercenaire | Genre::Magie | Genre::Mort) && !self.chansons.iter().any(|c| c.fait == e)
        }).filter_map(|e| self.evts[e].acteurs.first().map(|a| (e, a.1))).filter(|&(_, p)| self.adulte(p) || self.personnes[p].mort.is_some_and(|d| d - self.personnes[p].naissance >= 18 * 12)).take(60).collect();
        if v.is_empty() { None } else { Some(*self.alea.choix(&v)) }
    }
    fn ton_de(&self, fait: Eid, sur: Pid) -> Ton {
        match self.evts[fait].genre { Genre::Meurtre | Genre::Trahison => Ton::Honte, Genre::Mercenaire if self.evts[fait].titre.contains("à sac") || self.evts[fait].titre.contains("change de camp") => Ton::Honte, Genre::Mort => Ton::Larmes, _ if !self.vivant(sur) => Ton::Larmes, _ => Ton::Gloire }
    }
    /// Ce que p a fait de plus marquant, bien ou mal : il n'en faut pas plus pour une chanson.
    pub(crate) fn haut_fait(&self, p: Pid) -> Option<Eid> {
        self.personnes[p].evts.iter().copied().filter(|&e| self.evts[e].poids >= 12 && !matches!(self.evts[e].genre, Genre::Chanson | Genre::Naissance | Genre::Renom) && self.evts[e].acteurs.first().is_some_and(|a| a.1 == p)).max_by_key(|&e| (self.evts[e].poids, e))
    }

    /// Quelqu'un paie : pour sa gloire, ou pour la honte d'un autre.
    fn trouver_un_client(&mut self, p: Pid, l: Lid) -> bool {
        let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.personnes[q].or() >= PRIX + 8 && self.personnes[q].traits.ambition.max(self.personnes[q].traits.ruse) > 58).collect();
        let Some(q) = self.tirer(&v) else { return false };
        let ennemi = self.personnes[q].souvenirs.iter().filter(|s| self.vivant(s.cible) && self.adulte(s.cible) && !self.joue(s.cible) && self.poids_actuel(s) <= -40).max_by_key(|s| (-self.poids_actuel(s), s.evt)).map(|s| s.cible);
        let (sur, ton) = match ennemi { Some(x) if self.personnes[q].traits.honneur < 55 => (x, Ton::Honte), _ => (q, Ton::Gloire) };
        let Some(fait) = self.haut_fait(sur).filter(|&e| !self.chansons.iter().any(|c| c.fait == e && c.ton == ton)) else { return false };
        self.payer(Bourse::Personne(q), Bourse::Personne(p), PRIX);
        self.composer(p, sur, fait, ton, Some(q));
        true
    }

    /// p fait une chanson de ce fait. Elle est presque vraie.
    pub(crate) fn composer(&mut self, p: Pid, sur: Pid, fait: Eid, ton: Ton, client: Option<Pid>) -> usize {
        let l = self.personnes[p].lieu;
        let vrai = self.evts[fait].lieu;
        let autre = self.evts[fait].acteurs.iter().map(|a| a.1).find(|&x| x != sur && self.adulte(x));
        let (mut ou, mut ecart) = (vrai, Ecart::Nombre);
        if ton == Ton::Gloire && client.is_none() && self.alea.pct(16) { if let Some(x) = autre { ecart = Ecart::Autre(x); } }
        else if self.alea.pct(35) { ou = self.alea.entre(0, self.lieux.len() as i64 - 1) as usize; if ou != vrai { ecart = Ecart::Lieu(vrai); } }
        // La chanson donne le beau rôle à quelqu'un d'autre.
        let heros = if let Ecart::Autre(x) = ecart { x } else { sur };
        if heros != sur { ecart = Ecart::Autre(sur); }
        let n = ["sept", "neuf", "douze", "vingt", "trente", "cent"][self.alea.entre(0, 5) as usize].to_string();
        let (ct, cc) = match ton { Ton::Gloire => ("titre_gloire", "couplet_gloire"), Ton::Honte => ("titre_honte", "couplet_honte"), Ton::Larmes => ("titre_larmes", "couplet_larmes") };
        let titre = self.dire(ct, Scene { a: Some(heros), l: Some(ou), ..Default::default() });
        let couplets: Vec<String> = (0..2).map(|_| self.dire(cc, Scene { a: Some(heros), l: Some(ou), mots: &[("n", n.clone())], ..Default::default() })).collect();
        let mut t = self.dire(match (client.is_some(), ton) { (false, _) => "chanson_nee", (true, Ton::Honte) => "chanson_salit", _ => "chanson_payee" }, Scene { a: Some(p), b: Some(client.unwrap_or(heros)), l: Some(l), mots: &[("titre", titre.clone()), ("h", tp(heros)), ("dh", dp(heros))] });
        t.push_str(&format!(" {}", match ecart {
            Ecart::Nombre => self.dire("ecart_nombre", Scene::default()),
            Ecart::Lieu(v) => self.dire("ecart_lieu", Scene { a: Some(heros), l: Some(ou), mots: &[("vrai", al(v))], ..Default::default() }),
            Ecart::Autre(x) => self.dire("ecart_autre", Scene { a: Some(heros), b: Some(x), ..Default::default() }),
        }));
        let mut acteurs = vec![(Role::Acteur, p), (Role::Evoque, heros)];
        acteurs.extend(client.filter(|&c| c != heros).map(|c| (Role::Evoque, c)));
        let e = self.evt(Genre::Chanson, l, 22, format!("{} compose « {titre} »", tp(p)), t, &acteurs, &[fait]);
        self.chansons.push(Chanson { sur: heros, fait, ton, titre, couplets, ecart, auteur: p, client, evt: e, connue: vec![], depuis: self.date, oubliee: None });
        let k = self.chansons.len() - 1;
        self.apprendre_une_chanson(k, l);
        if ton == Ton::Honte && self.vivant(heros) {
            self.retenir(heros, p, -36, e, "une chanson qui fait rire".into());
            if let Some(c) = client.filter(|&c| c != heros) { if self.alea.pct(45) { self.retenir(heros, c, -40, e, "une chanson payée".into()); } }
        }
        k
    }

    // ---------- Ce qu'elle fait ----------

    /// Un village de plus la connaît. On y pense autre chose de quelqu'un qu'on n'a jamais vu.
    pub(super) fn apprendre_une_chanson(&mut self, k: usize, l: Lid) {
        self.chansons[k].connue.push(l);
        let c = self.chansons[k].clone();
        // Mort, il laisse son nom à ses enfants.
        let vise = if self.vivant(c.sur) { Some(c.sur) } else { self.personnes[c.sur].enfants.iter().copied().find(|&x| self.vivant(x) && self.adulte(x)) };
        let Some(p) = vise else { return };
        let (n, motif) = match (c.ton, p == c.sur) { (Ton::Gloire, true) => (14, "une chanson sur son compte"), (Ton::Honte, true) => (-16, "une chanson sur son compte"), (Ton::Honte, false) => (-6, "le nom d'une chanson"), _ => (8, "le nom d'une chanson") };
        for q in self.par_lieu[l].clone() { if q != p && self.adulte(q) && self.alea.pct(25) { self.retenir(q, p, n, c.evt, motif.into()); } }
        if c.ton == Ton::Gloire { self.se_monter_la_tete(l, c.evt); }
        if p != c.sur || !matches!(c.connue.len(), 2 | 4 | 7) { return; }
        match c.ton { Ton::Gloire => self.reputer(p, Renom::Brave, 30, c.evt), Ton::Honte => self.reputer(p, if self.evts[c.fait].genre == Genre::Meurtre { Renom::Cruel } else { Renom::Parjure }, 26, c.evt), Ton::Larmes => {} }
        if c.ton == Ton::Honte { self.casser_une_vielle(k, p); }
    }

    /// Celui dont on rit retrouve celui qui fait rire.
    fn casser_une_vielle(&mut self, k: usize, p: Pid) {
        let a = self.chansons[k].auteur;
        if a == p || !self.disponible(p) || !self.disponible(a) || !self.est_menestrel(a) || self.personnes[p].traits.courage < 50 || !self.alea.pct(40) { return; }
        let l = self.personnes[a].lieu;
        let t = self.dire("vielle_cassee", Scene { a: Some(p), b: Some(a), l: Some(l), mots: &[("titre", self.chansons[k].titre.clone())] });
        let e = self.evt(Genre::Chanson, l, 24, format!("On casse la vielle {}", dp(a)), t, &[(Role::Acteur, p), (Role::Victime, a)], &[self.chansons[k].evt]);
        self.retenir(a, p, -44, e, "une vielle cassée".into());
        self.menestrels.retain(|&x| x != a);
    }

    /// Une chanson s'use, ou devient plus vieille que tous ceux qui l'ont entendue.
    fn user_une_chanson(&mut self, k: usize) {
        let c = &self.chansons[k];
        if c.oubliee.is_some() { return; }
        let (age, n) = (self.date - c.depuis, c.connue.len() as i32);
        let mort = self.personnes[c.sur].mort;
        if age % 12 == 0 && age >= 120 && n >= 6 && self.personnes[c.sur].naissance % 5 == 0 && mort.is_some_and(|d| self.date - d >= 240 && self.date - d < 252) {
            let l = c.connue[n as usize - 1];
            let (sur, evt, titre) = (c.sur, c.evt, c.titre.clone());
            let t = self.dire("chanson_survit", Scene { a: Some(sur), l: Some(l), mots: &[("titre", titre.clone()), ("n", (age / 12).to_string())], ..Default::default() });
            self.evt(Genre::Chanson, l, 26, format!("On chante encore « {titre} »"), t, &[(Role::Evoque, sur)], &[evt]);
            return;
        }
        if age >= 96 && self.alea.sur10k((90 - 9 * n).max(8)) { self.chansons[k].oubliee = Some(self.date); }
    }
}
