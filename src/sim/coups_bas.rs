//! Tuer sans qu'on le sache, et mentir pour perdre quelqu'un. La vérité finit parfois par sortir. Les scènes du joueur sont dans `bulle/coups_bas.rs`.

use super::*;

/// Combien de temps on peut encore découvrir ce qui a été caché, en mois.
const MEMOIRE: i32 = 144;

impl Monde {
    // ---------- Une mort sans témoin ----------

    /// Personne n'a rien vu. Le mois prochain, les proches chercheront un nom ; d'ici là, le tueur peut brouiller les pistes.
    pub(super) fn laisser_un_mystere(&mut self, tueur: Pid, victime: Pid, evt: Eid, poison: bool) {
        let mut accident = false;
        if poison && self.alea.pct(35) {
            let t = self.dire("fievre", Scene { a: Some(tueur), b: Some(victime), ..Default::default() });
            self.evts[evt].texte.push_str(&format!(" {t}"));
            accident = true;
        }
        self.mysteres.push(Mystere { victime, tueur, evt, accident, cherche: false, brouille: false });
        if accident || !self.disponible(tueur) { return; }
        let t = self.personnes[tueur].traits;
        if t.ruse > 55 && self.alea.pct(t.ruse / 2) { self.maquiller(tueur, victime); }
        else if t.ruse > 50 && t.honneur < 45 && self.alea.pct(40) {
            if let Some(&x) = self.faux_coupables(tueur, victime).first() { self.faire_accuser(tueur, victime, x, 0); }
        }
    }

    pub(crate) fn mystere(&self, tueur: Pid, victime: Pid) -> Option<&Mystere> { self.mysteres.iter().find(|m| m.tueur == tueur && m.victime == victime) }
    /// Les morts de p dont on ignore encore tout.
    pub(crate) fn morts_cachees(&self, p: Pid) -> Vec<Pid> { self.mysteres.iter().filter(|m| m.tueur == p && !m.accident && !m.brouille).map(|m| m.victime).collect() }

    /// Ceux qu'on croirait volontiers : ils en voulaient au mort, ou le tueur leur en veut.
    pub(crate) fn faux_coupables(&self, p: Pid, v: Pid) -> Vec<Pid> {
        let l = self.personnes[v].lieu;
        let mut c: Vec<(i32, Pid)> = self.par_lieu[l].iter().copied().chain(self.personnes[p].souvenirs.iter().map(|s| s.cible)).chain(self.personnes[v].souvenirs.iter().map(|s| s.cible))
            .filter(|&x| x != p && x != v && self.vivant(x) && self.adulte(x) && self.proche(p, x) < 2 && !self.idx_rumeurs.contains_key(&Sujet::Meurtre { tueur: x, victime: v }))
            .map(|x| (self.opinion(x, v).min(self.opinion(p, x)), x)).filter(|k| k.0 < -12).collect();
        c.sort_unstable();
        c.dedup();
        c.into_iter().map(|k| k.1).collect()
    }

    /// Celui qui voudra savoir : le plus proche du mort, sinon un ami.
    fn qui_cherche(&self, tueur: Pid, v: Pid) -> Option<Pid> {
        self.parente(v).into_iter().filter(|&q| q != tueur && self.adulte(q) && !self.joue(q) && self.proche(q, v) >= 2).max_by_key(|&q| (self.proche(q, v), std::cmp::Reverse(q)))
            .or_else(|| self.ami_de(v, |x| x != tueur && !self.joue(x)))
    }

    /// p arrange le corps : une chute, une noyade. Rend vrai si l'on y croit.
    pub(crate) fn maquiller(&mut self, p: Pid, v: Pid) -> bool {
        let Some(e) = self.mystere(p, v).map(|m| m.evt) else { return false };
        let ok = self.alea.pct((38 + self.personnes[p].traits.ruse / 3 + self.savoir(p, Savoir::Discretion) / 4).clamp(10, 90));
        let l = self.evts[e].lieu;
        let t = self.dire("maquiller", Scene { a: Some(p), b: Some(v), l: Some(l), ..Default::default() });
        let suite = self.dire(if ok { "maquiller_cru" } else { "maquiller_rate" }, Scene { a: Some(p), b: Some(v), l: Some(l), ..Default::default() });
        let n = self.evt(Genre::Complot, l, 16 + self.rang(v) * 6, format!("L'accident {}", dp(v)), format!("{t} {suite}"), &[(Role::Acteur, p), (Role::Evoque, v)], &[e]);
        if let Some(m) = self.mysteres.iter_mut().find(|m| m.tueur == p && m.victime == v) { (m.accident, m.evt, m.brouille) = (ok, n, true); }
        ok
    }

    /// p fait en sorte que x paie pour la mort de v. Rend vrai si les proches du mort y croient.
    pub(crate) fn faire_accuser(&mut self, p: Pid, v: Pid, x: Pid, preuve: i32) -> bool {
        let (Some(e), Some(k)) = (self.mystere(p, v).map(|m| m.evt), self.qui_cherche(p, v)) else { return false };
        let l = self.evts[e].lieu;
        let ok = k != x && self.proche(k, x) < 3 && self.alea.pct((30 + preuve + self.personnes[p].traits.ruse / 2 - self.personnes[k].traits.ruse / 3 - self.opinion(k, x) / 2).clamp(5, 92));
        let t = self.dire("faux_coupable", Scene { a: Some(p), b: Some(x), l: Some(l), mots: &[("v", tp(v)), ("dv", dp(v))] });
        let suite = self.dire(if ok { "faux_cru" } else { "faux_rate" }, Scene { a: Some(k), b: Some(x), ..Default::default() });
        let rang = self.rang(x).max(self.rang(v));
        let n = self.evt(Genre::Complot, l, 24 + rang * 6, format!("{} fait accuser {}", tp(p), tp(x)), format!("{t} {suite}"), &[(Role::Acteur, p), (Role::Victime, x), (Role::Evoque, v), (Role::Evoque, k)], &[e]);
        if let Some(m) = self.mysteres.iter_mut().find(|m| m.tueur == p && m.victime == v) { (m.evt, m.cherche, m.brouille) = (n, m.cherche || ok, true); }
        if ok {
            let c = self.rumeur(Sujet::Meurtre { tueur: x, victime: v }, false, n, Some(p), format!("inventée par {}", tp(p)));
            self.apprendre(k, c, None);
        }
        ok
    }

    /// q a surpris p les mains sur le corps de v.
    pub(crate) fn etre_vu_avec_le_corps(&mut self, p: Pid, v: Pid, q: Pid) {
        let Some(&c) = self.idx_rumeurs.get(&Sujet::Meurtre { tueur: p, victime: v }) else { return };
        self.apprendre(q, c, None);
        self.mysteres.retain(|m| !(m.tueur == p && m.victime == v));
        let e = self.rumeurs[c].evt;
        if !self.evts[e].acteurs.contains(&(Role::Temoin, q)) { self.evts[e].acteurs.push((Role::Temoin, q)); self.personnes[q].evts.push(e); }
        if self.joue(p) && self.adulte(q) && self.personnes[q].traits.honneur > 45 { self.aller_trouver(q, Affaire::Justice, e); }
    }

    // ---------- Le mensonge ----------

    /// Les morts que q pleure encore, et dont personne n'a prouvé le meurtre.
    pub(crate) fn deuils(&self, q: Pid) -> Vec<Pid> {
        let x = &self.personnes[q];
        let mut v: Vec<Pid> = x.pere.into_iter().chain(x.mere).chain(x.enfants.iter().copied()).chain(x.unions.iter().copied())
            .filter(|&m| self.personnes[m].mort.is_some_and(|d| self.date - d < 60) && !self.suspects.contains_key(&m)).collect();
        v.sort_by_key(|&m| (std::cmp::Reverse(self.personnes[m].mort), m));
        v.dedup();
        v
    }

    /// p souffle à q que x a tué v. Rend vrai si q le croit.
    pub(crate) fn mentir(&mut self, p: Pid, q: Pid, x: Pid, v: Pid) -> bool {
        let l = self.personnes[q].lieu;
        let ok = self.proche(q, x) < 3 && self.alea.pct((26 + self.personnes[p].traits.ruse / 2 + self.opinion(q, p) / 3 - self.personnes[q].traits.ruse / 3 - self.opinion(q, x) / 2).clamp(5, 90));
        let causes: Vec<Eid> = self.pire_contre(p, x).map(|s| s.evt).into_iter().chain(self.personnes[v].evt_mort).collect();
        let t = self.dire("mensonge", Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("x", tp(x)), ("dv", dp(v)), ("dx", dp(x))] });
        let suite = self.dire(if ok { "mensonge_cru" } else { "mensonge_rate" }, Scene { a: Some(p), b: Some(q), mots: &[("x", tp(x))], ..Default::default() });
        let e = self.evt(Genre::Complot, l, 20 + self.rang(q).max(self.rang(x)) * 6, format!("{} ment à {}", tp(p), tp(q)), format!("{t} {suite}"), &[(Role::Acteur, p), (Role::Acteur, q), (Role::Evoque, x), (Role::Evoque, v)], &causes);
        if ok {
            let c = self.rumeur(Sujet::Meurtre { tueur: x, victime: v }, false, e, Some(p), format!("inventée par {}", tp(p)));
            self.apprendre(q, c, Some(p));
        } else {
            self.retenir(q, p, -28, e, "un mensonge sur un mort".into());
            if self.opinion(q, x) > -10 { self.retenir(x, p, -45, e, "une calomnie".into()); }
            self.reputer(p, Renom::Parjure, 15, e);
        }
        ok
    }

    /// Un habitant rusé cherche une oreille en deuil pour perdre celui qu'il hait.
    pub(super) fn calomnier(&mut self, p: Pid, x: Pid) -> bool {
        let t = self.personnes[p].traits;
        if t.ruse < 55 || t.honneur > 45 || !self.adulte(x) || !self.alea.pct(6) { return false; }
        let v: Vec<(Pid, Pid)> = self.par_lieu[self.personnes[p].lieu].iter().copied()
            .filter(|&q| q != p && q != x && self.adulte(q) && !self.joue(q) && self.opinion(q, p) > -10 && self.proche(q, x) < 2)
            .filter_map(|q| self.deuils(q).into_iter().find(|&m| m != x && self.proche(m, x) < 3).map(|m| (q, m))).collect();
        if v.is_empty() { return false; }
        let (q, m) = *self.alea.choix(&v);
        self.mentir(p, q, x, m);
        true
    }

    // ---------- Le poison ----------

    /// c meurt de ce que p a versé dans son verre.
    pub(crate) fn empoisonner(&mut self, p: Pid, c: Pid, temoins: &[Pid]) {
        let (l, rang) = (self.personnes[c].lieu, self.rang(c));
        let causes: Vec<Eid> = self.pire_contre(p, c).map(|s| s.evt).into_iter().collect();
        let t = self.dire("poison", Scene { a: Some(p), b: Some(c), l: Some(l), ..Default::default() });
        let suite = self.dire("succes", Scene { a: Some(p), b: Some(c), l: Some(l), ..Default::default() });
        // Celui qui a versé peut être mort avant celui qui a bu.
        let mut acteurs = vec![(if self.vivant(p) { Role::Acteur } else { Role::Evoque }, p), (Role::Victime, c)];
        let temoins: Vec<Pid> = temoins.iter().copied().filter(|&q| self.vivant(q) && q != c).collect();
        acteurs.extend(temoins.iter().map(|&q| (Role::Temoin, q)));
        let e = self.evt(Genre::Meurtre, l, 38 + rang * 11, format!("Meurtre {}", dp(c)), format!("{t} {suite}"), &acteurs, &causes);
        let r = self.rumeur(Sujet::Meurtre { tueur: p, victime: c }, true, e, None, "quelqu'un a vu, ou deviné juste".into());
        self.apprendre(p, r, None);
        for &q in &temoins { self.apprendre(q, r, None); }
        let cs = self.accorder(c, "empoisonné");
        self.mourir(c, cs, e);
        if temoins.is_empty() { self.laisser_un_mystere(p, c, e, true); }
        else if self.joue(p) { self.reputer(p, Renom::Cruel, 50, e); self.aller_trouver(temoins[0], Affaire::Justice, e); }
        self.regler_successions();
    }

    /// c en réchappe, ou n'a jamais bu : on a vu la main de p au-dessus du verre.
    pub(crate) fn rater_le_poison(&mut self, p: Pid, c: Pid, vu: bool) -> Eid {
        let l = self.personnes[c].lieu;
        let causes: Vec<Eid> = self.pire_contre(p, c).map(|s| s.evt).into_iter().collect();
        let t = self.dire(if vu { "poison_vu" } else { "poison_rate" }, Scene { a: Some(p), b: Some(c), l: Some(l), ..Default::default() });
        let e = self.evt(Genre::Complot, l, 24 + self.rang(c) * 8, format!("{} échappe à la mort", tp(c)), t, &[(if self.vivant(p) { Role::Acteur } else { Role::Evoque }, p), (Role::Victime, c)], &causes);
        if vu {
            self.reputer(p, Renom::Cruel, 60, e);
            self.retenir(c, p, -85, e, "du poison dans un verre".into());
            for q in self.parente(c) { if self.proche(q, c) == 3 { self.retenir(q, p, -50, e, format!("la tentative d'assassinat contre {}", tp(c))); } }
        }
        e
    }

    // ---------- La vérité ----------

    /// Chaque mois : les proches cherchent un nom, les vieux secrets remontent, les menteurs se coupent.
    pub(super) fn vie_des_secrets(&mut self) {
        let date = self.date;
        for mut m in std::mem::take(&mut self.mysteres) {
            self.des_de("vie_des_secrets", m.victime);
            let age = date - self.personnes[m.victime].mort.unwrap_or(date);
            if age == 0 { self.mysteres.push(m); continue; }
            if m.accident {
                if age > MEMOIRE { continue; }
                if self.vivant(m.tueur) && self.alea.sur10k(90) { if let Some(k) = self.qui_cherche(m.tueur, m.victime).filter(|&k| self.personnes[k].traits.ruse > 40) { self.ouvrir_les_yeux(k, &m); continue; } }
            } else {
                if !m.cherche { m.cherche = true; if let Some(k) = self.qui_cherche(m.tueur, m.victime) {
                    if let Some(c) = self.chien_sur_la_piste(k, &m).filter(|_| self.alea.pct(60)) { self.remonter_la_piste(k, c, &m); continue; }
                    if self.disponible(k) && self.personnes[k].traits.ruse > 38 && self.alea.pct(60) { self.enqueter(k, &m, m.evt); }
                    else if self.alea.pct(70) { self.soupconner(k, m.victime, m.tueur, m.evt); } } }
                // Le joueur peut encore glisser une preuve, ou suivre une piste, quelque temps après.
                if self.joueur.is_none() || age > enquetes::FROID { continue; }
            }
            self.mysteres.push(m);
        }
        let menteurs: Vec<Cid> = self.rumeurs.iter().enumerate().rev().take_while(|(_, r)| date - r.date < MEMOIRE).filter(|(_, r)| !r.vraie && !r.eventee && r.date < date && r.auteur.is_some_and(|a| self.vivant(a))).map(|(c, _)| c).collect();
        for c in menteurs.into_iter().rev() { self.des_sur("demasquer", self.rumeurs[c].evt); if self.alea.sur10k(70) { self.demasquer(c); } }
        self.regler_successions();
    }

    /// k comprend que ce n'était pas un accident.
    fn ouvrir_les_yeux(&mut self, k: Pid, m: &Mystere) {
        let l = self.personnes[k].lieu;
        let t = self.dire("yeux_ouverts", Scene { a: Some(k), b: Some(m.tueur), l: Some(l), mots: &[("v", tp(m.victime)), ("dv", dp(m.victime))] });
        let e = self.evt(Genre::Revelation, l, 30 + self.rang(m.victime) * 5, format!("La mort {} n'était pas un accident", dp(m.victime)), t, &[(Role::Acteur, k), (Role::Evoque, m.tueur), (Role::Evoque, m.victime)], &[m.evt]);
        self.apprendre_la_verite(k, m.tueur, m.victime, e);
    }
    pub(super) fn apprendre_la_verite(&mut self, k: Pid, tueur: Pid, victime: Pid, e: Eid) {
        if let Some(&c) = self.idx_rumeurs.get(&Sujet::Meurtre { tueur, victime }) {
            self.apprendre(k, c, None);
            // Ce qu'il fera ensuite a cette découverte pour cause.
            let faute = self.rumeurs[c].evt;
            if let Some(s) = self.personnes[k].souvenirs.iter_mut().find(|s| s.cible == tueur && s.evt == faute) { s.evt = e; }
        }
    }

    /// Le mensonge c éclate : ceux qui y croyaient changent de colère.
    fn demasquer(&mut self, c: Cid) {
        let r = self.rumeurs[c].clone();
        let Some(a) = r.auteur else { return };
        let (x, victime) = match r.sujet { Sujet::Meurtre { tueur, victime } => (tueur, Some(victime)), Sujet::Batard { enfant, .. } => (enfant, None), Sujet::Mage { qui } => (qui, None) };
        self.rumeurs[c].eventee = true;
        if let Sujet::Batard { enfant, .. } = r.sujet { self.contestes.remove(&enfant); }
        let l = self.personnes[a].lieu;
        let tard = !self.vivant(x);
        let t = self.dire(if tard { "demasque_tard" } else { "demasque" }, Scene { a: Some(a), b: Some(x), l: Some(l), ..Default::default() });
        let causes: Vec<Eid> = [r.evt].into_iter().chain(self.personnes[x].evt_mort).collect();
        let e = self.evt(Genre::Revelation, l, 28 + self.rang(a).max(self.rang(x)) * 5, format!("Le mensonge {} éclate", dp(a)), t, &[(Role::Acteur, a), (Role::Evoque, x)], &causes);
        self.reputer(a, Renom::Parjure, 45, e);
        let dupes: Vec<Pid> = self.vivants.iter().copied().filter(|&q| self.personnes[q].croyances.contains_key(&c)).collect();
        for &q in &dupes {
            let y = &mut self.personnes[q];
            y.croyances.remove(&c);
            y.recents.retain(|k| k.0 != c);
            for s in y.souvenirs.iter_mut().filter(|s| s.evt == r.evt && s.cible != a) { s.poids /= 5; }
            self.retenir(q, a, -30, e, "un mensonge qu'on a cru".into());
        }
        if tard { for q in self.parente(x) { let k = self.proche(q, x); if k >= 2 { self.retenir(q, a, if k == 3 { -75 } else { -45 }, e, format!("le mensonge qui a perdu {}", tp(x))); } } }
        else { self.retenir(x, a, -65, e, "un mensonge qui aurait pu le perdre".replace("le perdre", if self.femme(x) { "la perdre" } else { "le perdre" })); }
        // Pourquoi mentir, sinon pour se couvrir ?
        if let Some(v) = victime { for q in dupes { if self.proche(q, v) >= 2 { self.apprendre_la_verite(q, a, v, e); } } }
    }
}
