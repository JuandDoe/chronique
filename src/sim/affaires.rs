//! Ce que la chronique retient des services que le joueur rend, vend ou refuse. Les scènes sont dans `bulle/affaires.rs`.

use super::*;

impl Monde {
    /// p remet à x la lettre de q.
    pub(crate) fn porter_une_lettre(&mut self, p: Pid, q: Pid, x: Pid, l: Lid, cause: Option<Eid>) {
        let t = self.dire("lettre", Scene { a: Some(p), b: Some(x), l: Some(l), mots: &[("c", tp(q)), ("dc", dp(q))] });
        let causes: Vec<Eid> = cause.into_iter().collect();
        let e = self.evt(Genre::Amitie, l, 10, format!("Une lettre {} pour {}", dp(q), tp(x)), t, &[(Role::Acteur, p), (Role::Acteur, x), (Role::Evoque, q)], &causes);
        self.retenir(q, p, 25, e, "une lettre portée".into());
        self.retenir(x, p, 20, e, "une lettre portée".into());
        self.retenir(x, q, 22, e, "une lettre venue de loin".into());
    }

    /// p raconte à x ce que q lui voulait.
    pub(crate) fn trahir_un_projet(&mut self, p: Pid, q: Pid, x: Pid, l: Lid, cause: Option<Eid>) {
        let t = self.dire("trahir_projet", Scene { a: Some(p), b: Some(x), l: Some(l), mots: &[("c", tp(q))] });
        let causes: Vec<Eid> = cause.into_iter().collect();
        let e = self.evt(Genre::Trahison, l, 16, format!("{} prévient {}", tp(p), tp(x)), t, &[(Role::Acteur, p), (Role::Acteur, x), (Role::Evoque, q)], &causes);
        self.retenir(x, p, 30, e, "un avertissement".into());
        self.retenir(x, q, -45, e, "des coups commandés dans l'ombre".into());
        self.retenir(q, p, -60, e, "une confidence trahie".into());
    }

    /// p a mis x à terre parce que q le lui avait demandé.
    pub(crate) fn venger_pour(&mut self, p: Pid, q: Pid, x: Pid, l: Lid, causes: &[Eid]) -> Eid {
        let t = self.dire("venger_pour", Scene { a: Some(p), b: Some(x), l: Some(l), mots: &[("c", tp(q))] });
        let e = self.evt(Genre::Affront, l, 18, format!("{} venge {}", tp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Evoque, q), (Role::Evoque, x)], causes);
        self.retenir(x, q, -40, e, "des coups commandés dans l'ombre".into());
        for s in self.personnes[q].souvenirs.iter_mut().filter(|s| s.cible == x && s.poids < 0) { s.poids /= 2; }
        e
    }

    pub(crate) fn confier_au_joueur(&mut self, p: Pid, c: Cid, q: Pid) { self.apprendre(p, c, Some(q)); }

    pub(crate) fn a_paye_son_silence(&self, q: Pid, p: Pid) -> bool { self.personnes[q].souvenirs.iter().any(|s| s.cible == p && self.evts[s.evt].genre == Genre::Chantage) }

    pub(crate) fn monnayer(&mut self, p: Pid, q: Pid, l: Lid, c: Cid) {
        let t = self.dire("monnayer", Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Chantage, l, 18, format!("{} fait chanter {}", tp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &[self.rumeurs[c].evt]);
        self.retenir(q, p, -55, e, "un chantage".into());
    }

    pub(crate) fn deja_accuse(&self, x: Pid, victime: Pid) -> bool {
        self.deja_juge(x, &format!("du meurtre {}", dp(victime)))
    }
    pub(crate) fn deja_juge(&self, x: Pid, faute: &str) -> bool {
        self.personnes[x].evts.iter().any(|&e| self.evts[e].genre == Genre::Proces && self.evts[e].titre.contains(faute))
    }
    /// p dénonce x au seigneur, qui juge aussitôt.
    pub(crate) fn denoncer(&mut self, p: Pid, x: Pid, c: Cid) { self.proces(p, x, c, vec![]); self.regler_successions(); }

    /// p parle à la foule, pour ou contre le maître des lieux.
    pub(crate) fn haranguer(&mut self, p: Pid, l: Lid, attiser: bool) {
        let m = self.lieux[l].proprietaire;
        let causes: Vec<Eid> = self.lieux[l].malheur.into_iter().collect();
        let t = self.dire(if attiser { "attiser" } else { "calmer" }, Scene { a: Some(p), l: Some(l), ..Default::default() });
        let e = self.evt(if attiser { Genre::Complot } else { Genre::Reconciliation }, l, 18, if attiser { format!("{} soulève les esprits {}", tp(p), al(l)) } else { format!("{} calme les esprits {}", tp(p), al(l)) }, t, &[(Role::Acteur, p)], &causes);
        self.lier_maison(e, m);
        self.lieux[l].colere = (self.lieux[l].colere + if attiser { 22 } else { -25 }).clamp(0, 150);
        // Si la révolte éclate, on saura d'où elle vient.
        if attiser { self.lieux[l].malheur = Some(e); }
        if let Some(d) = self.decideur(m) { if attiser { if self.alea.pct(50) { self.retenir(d, p, -35, e, "des mots contre sa maison".into()); } } else { self.retenir(d, p, 20, e, "une révolte évitée".into()); } }
    }

    // ---------- S'établir ----------

    pub(crate) fn s_installer(&mut self, p: Pid, l: Lid) {
        let t = self.dire("s_installer", Scene { a: Some(p), l: Some(l), ..Default::default() });
        self.evt(Genre::Fondation, l, 14, format!("{} s'installe {}", tp(p), al(l)), t, &[(Role::Acteur, p)], &[]);
    }
    /// Une soirée entre deux adultes. Rend vrai si elle s'est bien passée.
    pub(crate) fn passer_la_soiree(&mut self, p: Pid, q: Pid, l: Lid) -> bool {
        let (a, b) = (self.personnes[p].traits, self.personnes[q].traits);
        let ecart = ((a.compassion - b.compassion).abs() + (a.courage - b.courage).abs() + (a.piete - b.piete).abs()) / 6;
        let bien = self.alea.pct(85 - ecart);
        let t = self.dire(if bien { "soiree" } else { "soiree_ratee" }, Scene { a: Some(p), b: Some(q), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Amour, l, 6, format!("Une soirée pour {} et {}", tp(p), tp(q)), t, &[(Role::Acteur, p), (Role::Acteur, q)], &[]);
        self.retenir(q, p, if bien { 14 } else { 2 }, e, "une soirée à parler".into());
        bien
    }
    pub(crate) fn epouser(&mut self, p: Pid, q: Pid) {
        let causes: Vec<Eid> = self.personnes[q].souvenirs.iter().filter(|s| s.cible == p && s.poids > 0).map(|s| s.evt).collect();
        let e = self.celebrer(p, q, None, causes);
        self.evts[e].poids = 20;
        self.retenir(q, p, 25, e, "un oui devant tout le village".into());
    }

    pub(crate) fn servir(&mut self, p: Pid, m: Mid, l: Lid) {
        let t = self.dire("serment", Scene { a: Some(p), l: Some(l), mots: &[("m", tm(m))], ..Default::default() });
        let e = self.evt(Genre::Alliance, l, 12, format!("{} entre au service de {}", tp(p), tm(m)), t, &[(Role::Acteur, p)], &[]);
        self.lier_maison(e, m);
        if let Some(d) = self.decideur(m) { self.retenir(d, p, 12, e, "un serment".into()); }
    }

    pub(crate) fn adouber(&mut self, p: Pid, m: Mid, l: Lid) {
        let causes: Vec<Eid> = self.personnes[p].evts.iter().rev().copied().filter(|&e| matches!(self.evts[e].genre, Genre::Alliance | Genre::Bataille | Genre::Duel)).take(3).collect();
        let t = self.dire("adoube", Scene { a: Some(p), l: Some(l), mots: &[("m", tm(m))], ..Default::default() });
        let e = self.evt(Genre::Anoblissement, l, 34, format!("{} adoubé{}", tp(p), self.e(p)), t, &[(Role::Acteur, p)], &causes);
        self.lier_maison(e, m);
        self.personnes[p].metier = Metier::Chevalier;
        self.reputer(p, Renom::Brave, 30, e);
    }

    /// p part en campagne pour la maison m, avec n compagnons. Rend vrai si sa présence a compté.
    pub(crate) fn combattre(&mut self, p: Pid, m: Mid, n: i32) -> bool {
        let Some(g) = self.guerres.iter().position(|g| !g.finie && (g.attaque.contains(&m) || g.defense.contains(&m))) else { return false };
        let gagne = self.alea.pct(30 + self.personnes[p].traits.armes / 3 + 6 * n);
        let t = self.dire(if gagne { "campagne_gagnee" } else { "campagne_perdue" }, Scene { a: Some(p), mots: &[("m", tm(m))], ..Default::default() });
        let mut causes = vec![self.guerres[g].evt];
        causes.extend(self.guerres[g].batailles.last());
        let l = self.maisons[m].siege;
        let e = self.evt(Genre::Bataille, l, if gagne { 30 } else { 22 }, format!("{} se bat pour {}", tp(p), tm(m)), t, &[(Role::Acteur, p)], &causes);
        self.lier_maison(e, m);
        if gagne {
            self.guerres[g].score += if self.guerres[g].attaque.contains(&m) { 1 } else { -1 };
            self.reputer(p, Renom::Brave, 25, e);
            if let Some(d) = self.decideur(m) { self.retenir(d, p, 22, e, "une campagne gagnée".into()); }
        } else if let Some(d) = self.decideur(m) { self.retenir(d, p, 8, e, "une campagne perdue ensemble".into()); }
        gagne
    }
}
