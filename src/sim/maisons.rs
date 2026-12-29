//! Fonder sa maison : un village, soixante pièces, un drap peint. Puis les pactes, les appels qu'on n'honore pas, et le Haut-Siège au bout. Les scènes du joueur sont dans `bulle/maisons.rs`.

use super::*;

/// Ce qu'il faut verser au coffre pour que des gens se lèvent quand on entre.
pub(crate) const FONDER: i64 = 60;
/// Sans cela dans le coffre, personne ne marche.
pub(crate) const MARCHER: i64 = 60;
const CHAMPS: [&str; 5] = ["d'azur", "de gueules", "de sable", "de sinople", "de pourpre"];
const MEUBLES: [&str; 12] = ["à la tour", "au loup", "aux trois étoiles", "à la corneille", "au chêne", "à la clé", "au cerf", "à la main", "au soleil", "à l'épée", "au pont", "à l'ours"];
const DEVISES: [&str; 12] = ["Hier encore", "Nous étions debout", "Compte les morts", "La porte est ouverte", "Pas un pas", "Ce qui est pris est tenu", "Sans rien devoir", "Le grain d'abord", "Qui frappe ?", "On verra bien", "Même la nuit", "Personne avant nous"];

impl Blason {
    /// Le k-ième des cent vingt qu'on sait peindre.
    fn numero(k: usize) -> Blason { Blason { champ: (k % 5) as u8, meuble: (k / 5 % 12) as u8, or: (k / 60).is_multiple_of(2) } }
    pub fn dit(&self) -> String { format!("{} {} {}", CHAMPS[self.champ as usize], MEUBLES[self.meuble as usize], if self.or { "d'or" } else { "d'argent" }) }
}

impl Monde {
    /// Trois blasons que personne ne porte, et ce qu'on écrirait dessous. Calculés, jamais tirés.
    pub(crate) fn blasons_libres(&self, n: usize) -> Vec<(Blason, &'static str)> {
        let mut x = self.cfg.graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (n as u64 + 1).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        for _ in 0..2 { x = (x ^ (x >> 29)).wrapping_mul(0x94D0_49BB_1331_11EB); }
        let graine = x >> 20;
        let porte = |b: &Blason| self.maisons.iter().any(|m| m.eteinte.is_none() && m.blason == *b);
        let v: Vec<Blason> = (0..120).map(|k| Blason::numero((graine as usize + 47 * k) % 120)).filter(|b| !porte(b)).take(3).collect();
        let v = if v.is_empty() { vec![Blason::numero(graine as usize % 120)] } else { v };
        v.into_iter().enumerate().map(|(k, b)| (b, DEVISES[(graine as usize / 120 + 5 * k) % 12])).collect()
    }

    // ---------- Fonder ----------

    /// Le village d'où p pourrait se dire quelqu'un.
    pub(crate) fn peut_fonder(&self, p: Pid) -> Option<Lid> {
        let q = &self.personnes[p];
        if !self.adulte(p) || q.maison.is_some() || self.maisons.iter().any(|m| m.eteinte.is_none() && m.famille == q.famille) { return None; }
        self.fief_de(p).filter(|&l| self.maisons.iter().all(|m| m.eteinte.is_some() || m.siege != l) && !self.ten(l).emeute)
    }

    pub(crate) fn fonder_sa_maison(&mut self, p: Pid, l: Lid, blason: Blason, devise: &str) -> Mid {
        let Some(t) = self.lieux[l].tenure.take() else { return self.lieux[l].proprietaire };
        let (avant, libre) = (self.lieux[l].proprietaire, t.repousses >= 2);
        let m = self.ajouter_maison(self.personnes[p].famille, l, devise);
        self.maisons[m].blason = blason;
        // Personne ne marche contre un drap qui n'est pas sec.
        self.maisons[m].lasse_jusqua = self.date + 12;
        if !self.manoirs.contains(&l) { self.manoirs.push(l); }
        self.payer(Bourse::Personne(p), Bourse::Maison(m), FONDER);
        let fam = self.personnes[p].famille;
        let mut foyer = vec![p];
        foyer.extend(self.personnes[p].conjoint.filter(|&c| self.personnes[c].maison.is_none()));
        foyer.extend(self.personnes[p].enfants.iter().copied().filter(|&c| { let q = &self.personnes[c]; self.vivant(c) && q.maison.is_none() && q.conjoint.is_none() && q.famille == fam && !self.a_l_ecart(c) }));
        self.litiges.retain(|x| x.lieu != l);
        self.personnes[p].serment = None;
        self.rompre(p);
        for &q in &foyer {
            self.affilier(q, Some(m));
            self.personnes[q].metier = Metier::Noble;
            if !self.joue(q) && !self.suite.contains(&q) { self.placer(q, l); }
        }
        self.maisons[m].chef = Some(p);
        self.maisons[m].chefs.push((p, self.date));
        let texte = self.dire("maison_fondee", Scene { a: Some(p), l: Some(l), mots: &[("m", tm(avant)), ("n", tm(m)), ("x", blason.dit())], ..Default::default() });
        let causes: Vec<Eid> = [t.origine].into_iter().chain(t.insoumis.map(|x| x.1)).collect();
        let e = self.evt(Genre::Anoblissement, l, 70, format!("{} fonde une maison", tp(p)), format!("{texte} Sa devise : « {devise} »."), &[(Role::Acteur, p)], &causes);
        self.lier_maison(e, m);
        self.lier_maison(e, avant);
        self.ceder(l, m, e);
        for g in t.gardes { if self.vivant(g) { self.personnes[g].serment = Some((m, e)); } }
        if let Some(d) = self.decideur(avant) { self.retenir(d, p, if libre { -35 } else { -62 }, e, format!("la perte {}", dl(l))); }
        self.reputer(p, Renom::Brave, 25, e);
        m
    }

    /// Chaque mois : ceux qui ont attendu assez longtemps, et les alliés dont on n'a pas de nouvelles.
    pub(super) fn vie_des_maisons(&mut self) {
        for a in std::mem::take(&mut self.appels) {
            if self.date <= a.quand { self.appels.push(a); } else if !self.guerres[a.guerre].finie { self.laisser_sans_reponse(a); }
        }
        if self.maisons.iter().filter(|m| m.eteinte.is_none()).count() >= self.nb_maisons + 2 { return; }
        for l in 0..self.lieux.len() {
            self.des("vie_des_maisons", l as u64);
            let Some(p) = self.lieux[l].fief().map(|t| t.maitre) else { continue };
            let t = self.personnes[p].traits;
            let libre = self.ten(l).insoumis.is_some();
            if !self.disponible(p) || t.ambition < 50 || self.personnes[p].or() < FONDER || self.peut_fonder(p) != Some(l) { continue; }
            if !self.alea.pct(if libre { 5 } else { 2 }) { continue; }
            let v = self.blasons_libres(self.maisons.len());
            let (b, dv) = *self.alea.choix(&v);
            self.fonder_sa_maison(p, l, b, dv);
            return;
        }
    }

    /// La maison m n'est plus, et il en reste bien assez : la plus proche prend ses terres et son coffre. Faux s'il en faut une neuve.
    pub(super) fn se_partager_les_restes(&mut self, m: Mid, fin: Eid) -> bool {
        if self.maisons.iter().filter(|x| x.eteinte.is_none()).count() < self.nb_maisons { return false; }
        let Some(n) = (0..self.maisons.len()).filter(|&n| self.active(n) && self.decideur(n).is_some() && self.voisines(n, m)).max_by_key(|&n| (self.force(n), n)) else { return false };
        let (d, l) = (self.decideur(n).unwrap(), self.maisons[m].siege);
        let t = self.dire("maison_avalee", Scene { a: Some(d), l: Some(l), mots: &[("m", tm(m)), ("n", tm(n))], ..Default::default() });
        let e = self.evt(Genre::Cour, l, 34, format!("Les {} héritent des {}", tm(n), tm(m)), t, &[(Role::Acteur, d)], &[fin]);
        let or = self.maisons[m].or();
        self.payer(Bourse::Maison(m), Bourse::Maison(n), or);
        for t in self.terres(m) { self.ceder(t, n, e); }
        true
    }

    // ---------- Pactes ----------

    /// La maison n signerait-elle avec m, si d le lui demandait ?
    pub(crate) fn signerait(&self, m: Mid, d: Pid, n: Mid) -> bool {
        let Some(c) = self.decideur(n) else { return false };
        let pris = |x: Mid| self.pactes.iter().filter(|p| !p.rompu && (p.a == x || p.b == x)).count() >= 2;
        n != m && self.active(n) && self.adulte(c) && self.pacte(m, n).is_none() && !pris(m) && !pris(n) && !self.en_guerre(n) && ![c, d].iter().any(|&x| self.personnes[x].renom == Some(Renom::Parjure)) && self.opinion(c, d) > 4
    }

    pub(crate) fn jurer_un_pacte(&mut self, m: Mid, n: Mid, suite: String) -> Eid {
        let (d, c) = (self.decideur(m).unwrap(), self.decideur(n).unwrap());
        let mut causes: Vec<Eid> = self.personnes[d].souvenirs.iter().filter(|s| s.cible == c && s.poids > 20).map(|s| s.evt).collect();
        causes.truncate(1);
        let txt = self.dire("pacte", Scene { a: Some(d), b: Some(c), ..Default::default() });
        let e = self.evt(Genre::Alliance, self.maisons[m].siege, 30, format!("Pacte des {} et des {}", tm(m), tm(n)), format!("{txt}{suite}"), &[(Role::Acteur, d), (Role::Acteur, c)], &causes);
        self.pactes.push(Pacte { a: m, b: n, evt: e, rompu: false });
        e
    }

    // ---------- L'appel ----------

    /// Les a avaient juré de défendre les b. Personne n'a sellé de cheval.
    pub(super) fn laisser_sans_reponse(&mut self, a: Appel) {
        let Some(i) = self.pactes.iter().position(|p| !p.rompu && (p.a == a.allie && p.b == a.par || p.a == a.par && p.b == a.allie)) else { return };
        let (Some(da), Some(dc)) = (self.decideur(a.allie), self.decideur(a.par)) else { return };
        self.pactes[i].rompu = true;
        let mut cs = vec![a.evt, self.pactes[i].evt];
        cs.extend(self.pire_contre(da, dc).map(|s| s.evt));
        let txt = self.dire("sans_reponse", Scene { a: Some(da), b: Some(dc), ..Default::default() });
        let t = self.evt(Genre::Trahison, self.maisons[a.allie].siege, 54, format!("Les {} ne viennent pas", tm(a.allie)), txt, &[(Role::Acteur, da), (Role::Victime, dc)], &cs);
        self.reputer(da, Renom::Parjure, 30, t);
        self.reputer(da, Renom::Lache, 45, t);
        for p in self.membres(a.par) { if self.adulte(p) { self.retenir(p, da, -56, t, "un appel resté sans réponse".into()); } }
    }

    /// Le joueur répond, dans un sens ou dans l'autre.
    pub(crate) fn repondre_a_l_appel(&mut self, allie: Mid, vient: bool) {
        let Some(k) = self.appels.iter().position(|a| a.allie == allie) else { return };
        let a = self.appels.remove(k);
        if !vient { return self.laisser_sans_reponse(a); }
        if self.guerres[a.guerre].finie { return; }
        self.guerres[a.guerre].defense.push(allie);
        let (Some(da), Some(dc)) = (self.decideur(allie), self.decideur(a.par)) else { return };
        let causes: Vec<Eid> = [a.evt].into_iter().chain(self.pacte(allie, a.par)).collect();
        let txt = self.dire("appel_tenu", Scene { a: Some(da), b: Some(dc), ..Default::default() });
        let e = self.evt(Genre::Alliance, self.maisons[allie].siege, 34, format!("Les {} viennent", tm(allie)), txt, &[(Role::Acteur, da), (Role::Evoque, dc)], &causes);
        self.lier_maison(e, a.par);
        self.retenir(dc, da, 48, e, "un appel entendu".into());
    }

    // ---------- Ce que le joueur ordonne chez lui ----------

    pub(crate) fn maison_de(&self, p: Pid) -> Option<Mid> { self.personnes[p].maison.filter(|&m| self.active(m) && self.decideur(m) == Some(p)) }

    /// Contre qui m peut marcher, et pour quoi. Le trône est toujours à portée de voix.
    pub(crate) fn guerres_possibles(&self, m: Mid) -> Vec<(Mid, Enjeu)> {
        if self.en_guerre(m) || self.maisons[m].or() < MARCHER { return vec![]; }
        let mut v = vec![];
        for n in 0..self.maisons.len() {
            if n == m || !self.active(n) || self.decideur(n).is_none() { continue; }
            if n == self.trone { v.push((n, Enjeu::Trone)); }
            if self.voisines(m, n) { if let Some(l) = self.terre_convoitee(m, n) { v.push((n, Enjeu::Terre(l))); } }
        }
        v
    }
    /// Ce que m prendrait aux n : ce qui la touche d'abord, puis ce qui pousse le mieux. Le siège s'il n'y a rien d'autre.
    pub(super) fn terre_convoitee(&self, m: Mid, n: Mid) -> Option<Lid> {
        let mut f: Vec<Lid> = self.terres(n).into_iter().filter(|&l| l != self.maisons[n].siege).collect();
        f.sort_by_key(|&l| (-(self.lieux[l].voisins.iter().filter(|&&v| self.lieux[v].proprietaire == m).count() as i32), -self.lieux[l].fertilite, l));
        f.first().copied()
    }

    /// p dit le mot, et tout le monde se met à courir.
    pub(crate) fn marcher_contre(&mut self, p: Pid, n: Mid, enjeu: Enjeu) {
        let Some(m) = self.maison_de(p) else { return };
        if !self.guerres_possibles(m).contains(&(n, enjeu)) { return; }
        let grief = self.pire_grief(p, n);
        let causes = grief.iter().map(|g| g.evt).collect();
        let raison = match &grief { Some(g) => format!("{} n'a pas pardonné {}", tp(p), g.motif), None => self.dire("ambition", Scene { a: Some(p), ..Default::default() }) };
        self.declarer(m, n, p, enjeu, causes, raison);
    }

    /// p demande la paix. Celui qui la demande l'obtient aux conditions du champ.
    pub(crate) fn demander_la_paix(&mut self, p: Pid) -> bool {
        let Some(m) = self.maison_de(p) else { return false };
        let Some(g) = self.guerres.iter().position(|g| !g.finie && (g.attaque[0] == m || g.defense[0] == m)) else { return false };
        if [self.guerres[g].attaque[0], self.guerres[g].defense[0]].iter().any(|&x| self.decideur(x).is_none()) { return false; }
        // Qui gagne n'a pas envie de s'arrêter.
        let (mien, autre) = if self.guerres[g].attaque[0] == m { (self.guerres[g].score, self.guerres[g].defense[0]) } else { (-self.guerres[g].score, self.guerres[g].attaque[0]) };
        let d = self.decideur(autre).unwrap();
        if mien < 0 && self.personnes[d].traits.compassion < 40 && self.date - self.guerres[g].debut < 6 { return false; }
        self.paix(g);
        true
    }

    /// L'impôt de la maison, choisi par le joueur. Les fiefs gardent le leur.
    pub(crate) fn fixer_l_impot(&mut self, m: Mid, taux: i32) {
        let avant = self.maisons[m].taux.replace(taux).unwrap_or(seigneurie::JUSTE);
        for l in self.terres(m) { if self.lieux[l].tenure.is_none() { let c = &mut self.lieux[l].colere; *c = (*c + if taux < avant { -30 } else if taux > avant { 12 } else { 0 }).max(0); } }
    }

    /// Des lames à louer pour la guerre de m, s'il en reste.
    pub(crate) fn engager_des_lames(&mut self, p: Pid) -> bool {
        let Some(m) = self.maison_de(p) else { return false };
        let Some(e) = self.guerres.iter().find(|g| !g.finie && (g.attaque.contains(&m) || g.defense.contains(&m))).map(|g| g.evt) else { return false };
        let n = self.contrats.len();
        self.chercher_des_lames(m, e);
        self.contrats.len() > n
    }
}
