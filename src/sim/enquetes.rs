//! Quelqu'un est mort et personne n'a rien vu. On va de porte en porte : l'un a tout oublié, l'autre protège son frère, un troisième en profite. À la fin il faut un nom.
//! Les habitants enquêtent ainsi, et se trompent. Les scènes du joueur sont dans `bulle/enquetes.rs`, avec les mêmes témoins.

use super::*;

/// Ce qu'il faut entendre contre quelqu'un pour en être sûr.
const SUR: i32 = 5;
/// On ne retrouve plus rien après, en mois.
pub(crate) const FROID: i32 = 24;

impl Monde {
    /// Les morts sans explication de ce lieu, encore assez récentes pour qu'on y cherche quelque chose.
    pub(crate) fn morts_sans_nom(&self, l: Lid) -> Vec<Mystere> {
        self.mysteres.iter().filter(|m| self.personnes[m.victime].lieu == l && self.personnes[m.victime].mort.is_some_and(|d| self.date - d <= FROID)).copied().collect()
    }
    pub(crate) fn enquete_de(&self, k: Pid, v: Pid) -> Option<usize> { self.enquetes.iter().position(|x| x.qui == k && x.victime == v) }

    /// k veut savoir. Rend l'enquête, déjà ouverte ou non.
    pub(crate) fn enqueter(&mut self, k: Pid, m: &Mystere, pourquoi: Eid) -> usize {
        if let Some(i) = self.enquete_de(k, m.victime) { return i; }
        let v = m.victime;
        let l = self.personnes[v].lieu;
        let lien = self.lien(k, v).map_or_else(|| tp(v), |x| x.to_string());
        let t = self.dire("enquete_ouvre", Scene { a: Some(k), b: Some(v), l: Some(l), mots: &[("lien", lien)] });
        let e = self.evt(Genre::Enquete, l, 12 + self.rang(v) * 4, format!("{} veut savoir qui a tué {}", tp(k), tp(v)), t, &[(Role::Acteur, k), (Role::Evoque, v)], &[pourquoi]);
        self.enquetes.push(Enquete { qui: k, victime: v, tueur: m.tueur, mort: self.personnes[v].evt_mort.unwrap_or(m.evt), evt: e, debut: self.date, indices: vec![], nomme: None, brouille: m.brouille });
        self.enquetes.len() - 1
    }

    /// Ceux qui étaient là, et qu'on n'a pas encore entendus.
    pub(crate) fn a_entendre(&self, i: usize) -> Vec<Pid> {
        let x = &self.enquetes[i];
        self.par_lieu[self.personnes[x.victime].lieu].iter().copied().filter(|&q| q != x.qui && !self.joue(q) && self.age(q) >= 12 && !self.a_l_ecart(q) && x.indices.iter().all(|d| d.de != Some(q))).collect()
    }

    /// Ce que q sait vraiment, ce soir-là. Toujours la même chose : on n'invente pas un témoin en reposant la question.
    pub(crate) fn a_vu(&self, i: usize, q: Pid) -> bool {
        let x = &self.enquetes[i];
        let n = (x.mort as u64).wrapping_mul(0x9E37_79B9).wrapping_add(q as u64 * 0x5851_F42D) >> 7;
        q != x.tueur && n % 100 < 24 && self.personnes[q].naissance + 12 * 12 < self.evts[x.mort].date
    }

    /// q répond à celui qui mène l'enquête i. Ce que cela vaut, il n'y a que la chronique qui le sache.
    pub(crate) fn repondre(&mut self, i: usize, q: Pid) -> Indice {
        let (k, v, x, brouille) = { let x = &self.enquetes[i]; (x.qui, x.victime, x.tueur, x.brouille) };
        let t = self.personnes[q].traits;
        let l = self.personnes[v].lieu;
        let depuis = self.date - self.evts[self.enquetes[i].mort].date;
        let faux = |w: &Monde, p: Pid| w.faux_coupables(p, v).into_iter().find(|&y| y != k && y != x);
        let (contre, dit) = if q == x {
            match faux(self, q).filter(|_| t.ruse > 45) { Some(y) => (Some(y), Dit::Ment), None => (None, Dit::Couvre) }
        } else if self.a_vu(i, q) {
            if self.proche(q, x) == 3 || self.opinion(q, x) > 45 || self.personnes[q].amour == Some(x) { (None, Dit::Couvre) }
            else if self.alea.pct((depuis * 2 + if brouille { 25 } else { 6 }).min(60)) {
                // La nuit, un manteau en vaut un autre.
                let autres: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&y| ![k, q, x, v].contains(&y) && self.adulte(y) && !self.joue(y) && self.femme(y) == self.femme(x) && self.proche(q, y) < 3).collect();
                match self.tirer(&autres) { Some(y) => (Some(y), Dit::Confond), None => (None, Dit::Rien) }
            } else { (Some(x), Dit::Vu) }
        } else if let Some(y) = faux(self, q).filter(|&y| t.honneur < 45 && t.ruse > 45 && self.opinion(q, y) <= -35 && !self.joue(y)) { (Some(y), Dit::Ment) }
        else {
            // Il n'a rien vu, mais il sait qui en voulait au mort.
            let haine: Vec<Pid> = self.par_lieu[l].iter().copied().chain([x]).filter(|&y| y != q && y != k && y != v && self.vivant(y) && self.adulte(y) && self.proche(q, y) < 3 && self.opinion(y, v) <= -30).collect();
            match self.tirer(&haine).filter(|_| self.alea.pct(45)) { Some(y) => (Some(y), Dit::Grief), None => (None, Dit::Rien) }
        };
        let d = Indice { de: Some(q), contre, dit };
        self.enquetes[i].indices.push(d);
        d
    }
    /// Les mots de q. Un menteur, un témoin et celui qui se trompe disent la même phrase.
    pub(crate) fn paroles(&mut self, i: usize, d: Indice) -> String {
        let v = self.enquetes[i].victime;
        let cle = match d.dit { Dit::Vu | Dit::Confond | Dit::Ment => "temoin_nomme", Dit::Grief => "temoin_grief", Dit::Couvre => "temoin_couvre", Dit::Rien => "temoin_rien", Dit::Chose => "enquete_chose" };
        // Ce que l'autre reprochait au mort, s'il l'a jamais dit.
        let motif = d.contre.and_then(|y| self.pire_contre(y, v)).map_or("une vieille affaire".into(), |s| s.motif);
        self.dire(cle, Scene { a: d.de, b: d.contre, mots: &[("v", tp(v)), ("dv", dp(v)), ("m", motif)], ..Default::default() })
    }

    /// Ce qui accable chacun, le plus accablé d'abord.
    pub(crate) fn soupcons(&self, i: usize) -> Vec<(i32, Pid)> {
        let mut v: Vec<(i32, Pid)> = vec![];
        for d in &self.enquetes[i].indices {
            let Some(y) = d.contre.filter(|&y| self.vivant(y)) else { continue };
            let n = if d.dit == Dit::Grief { 2 } else { 3 };
            match v.iter_mut().find(|k| k.1 == y) { Some(k) => k.0 += n, None => v.push((n, y)) }
        }
        v.sort_by_key(|&(n, y)| (std::cmp::Reverse(n), y));
        v
    }

    /// L'enquête a un nom, le bon ou non. Ceux qui l'attendaient s'en chargeront.
    pub(crate) fn accuser_de_meurtre(&mut self, i: usize, y: Pid) -> Eid {
        let x = self.enquetes[i].clone();
        let (k, v, vrai) = (x.qui, x.victime, x.tueur == y);
        let l = self.personnes[v].lieu;
        let sur: Vec<Pid> = x.indices.iter().filter(|d| d.contre == Some(y)).filter_map(|d| d.de).collect();
        let qui = match sur.first() { Some(&q) => format!("{}{}", tp(q), if sur.len() > 1 { " et d'autres l'ont dit" } else { " l'a dit" }), None => "Une chose oubliée par terre l'a dit".into() };
        let t = self.dire("enquete_nomme", Scene { a: Some(k), b: Some(y), l: Some(l), mots: &[("v", tp(v)), ("dv", dp(v)), ("qui", qui)] });
        let mut acteurs = vec![(Role::Acteur, k), (Role::Evoque, y), (Role::Evoque, v)];
        acteurs.extend(sur.iter().filter(|&&q| self.vivant(q)).map(|&q| (Role::Temoin, q)));
        let e = self.evt(Genre::Enquete, l, 24 + self.rang(v).max(self.rang(y)) * 5, format!("{} accuse {} de la mort {}", tp(k), tp(y), dp(v)), format!("{t} {}", if vrai { "C'est juste." } else { "C'est faux." }), &acteurs, &[x.evt]);
        // Le mensonge a un auteur : il pourra un jour lui revenir.
        let menteur = x.indices.iter().find(|d| d.contre == Some(y) && d.dit == Dit::Ment).and_then(|d| d.de);
        let c = self.rumeur(Sujet::Meurtre { tueur: y, victime: v }, vrai, e, menteur, menteur.map_or_else(|| format!("l'enquête {}", dp(k)), |q| format!("inventée par {}", tp(q))));
        self.apprendre(k, c, None);
        (self.enquetes[i].nomme, self.enquetes[i].evt) = (Some(y), e);
        if vrai { self.mysteres.retain(|m| m.victime != v); }
        e
    }

    /// k n'a pas trouvé, et arrête de chercher.
    pub(crate) fn renoncer_a_savoir(&mut self, i: usize) -> Eid {
        let x = self.enquetes.remove(i);
        let l = self.personnes[x.victime].lieu;
        let t = self.dire("enquete_vaine", Scene { a: Some(x.qui), b: Some(x.victime), l: Some(l), ..Default::default() });
        self.evt(Genre::Enquete, l, 8 + self.rang(x.victime) * 3, format!("{} ne saura pas qui a tué {}", tp(x.qui), tp(x.victime)), t, &[(Role::Acteur, x.qui), (Role::Evoque, x.victime)], &[x.evt])
    }

    /// Chaque mois, ceux qui cherchent frappent à deux portes.
    pub(super) fn vie_des_enquetes(&mut self) {
        let mut i = 0;
        while i < self.enquetes.len() {
            let x = self.enquetes[i].clone();
            if !self.vivant(x.qui) || x.nomme.is_some() && !self.on_revient_dessus(i) { self.enquetes.remove(i); continue; }
            if self.joue(x.qui) || x.nomme.is_some() || x.debut == self.date || self.captif(x.qui).is_some() { i += 1; continue; }
            i += 1 - self.chercher(i) as usize;
        }
    }

    /// Un mois de questions. Vrai si l'enquête vient de quitter la liste.
    fn chercher(&mut self, i: usize) -> bool {
        let x = self.enquetes[i].clone();
        let (k, v, l) = (x.qui, x.victime, self.personnes[x.victime].lieu);
        // Le joueur vit là, lui aussi : on ira le voir comme les autres.
        let voisin = self.joueur.is_some_and(|j| j != k && self.vivant(j) && self.personnes[j].lieu == l && x.indices.iter().all(|d| d.de != Some(j)) && self.adulte(j));
        if voisin && !self.visites.iter().any(|a| a.affaire == Affaire::Questionner) && self.alea.pct(60) { self.aller_trouver(k, Affaire::Questionner, x.evt); }
        for _ in 0..2 {
            let gens = self.a_entendre(i);
            let Some(q) = self.tirer(&gens) else { break };
            let d = self.repondre(i, q);
            // À malin, malin et demi : celui-là n'a pas été cru.
            if d.dit == Dit::Ment && self.personnes[k].traits.ruse > self.personnes[q].traits.ruse + self.alea.i32(0, 40) { self.enquetes[i].indices.last_mut().unwrap().contre = None; continue; }
            if matches!(d.dit, Dit::Rien) { continue; }
            let t = self.paroles(i, d);
            let e = self.evt(Genre::Enquete, l, 7, format!("{} interroge {} sur la mort {}", tp(k), tp(q), dp(v)), t, &[(Role::Acteur, k), (Role::Temoin, q), (Role::Evoque, v)], &[self.enquetes[i].evt]);
            if let Some(y) = d.contre { self.evts[e].acteurs.push((Role::Evoque, y)); }
            self.enquetes[i].evt = e;
        }
        let noms = self.soupcons(i);
        let entendus = self.enquetes[i].indices.len();
        // Il lui faut quelqu'un, et tout le monde n'attend pas d'être sûr.
        let presse = entendus >= 8 || self.date - x.debut > 8;
        let choix = noms.first().copied().filter(|&(n, y)| self.proche(k, y) < 3 && (n >= SUR || presse && n >= 3 && self.personnes[k].traits.honneur < 60));
        if let Some((_, y)) = choix {
            let e = self.accuser_de_meurtre(i, y);
            let c = self.idx_rumeurs[&Sujet::Meurtre { tueur: y, victime: v }];
            if self.joue(y) { self.aller_trouver(k, Affaire::Justice, e); }
            else if self.personnes[k].traits.honneur > 40 && self.adulte(y) { self.proces(k, y, c, vec![e]); }
            return false;
        }
        if presse { self.renoncer_a_savoir(i); }
        presse
    }

    /// On a nommé quelqu'un. S'il est mort pour rien, les siens rouvrent parfois l'affaire. Faux quand il n'y a plus rien à attendre.
    fn on_revient_dessus(&mut self, i: usize) -> bool {
        let x = self.enquetes[i].clone();
        let Some(y) = x.nomme else { return true };
        if y == x.tueur || self.date - x.debut > 120 || self.joue(x.qui) { return false; }
        if self.vivant(y) || !self.vivant(x.tueur) || !self.alea.pct(8) { return true; }
        let siens: Vec<Pid> = self.parente(y).into_iter().filter(|&q| self.proche(q, y) == 3 && self.adulte(q) && self.disponible(q) && q != x.tueur && self.personnes[q].traits.ruse > 38).collect();
        let Some(k) = siens.into_iter().max_by_key(|&q| (self.personnes[q].traits.ruse, q)) else { return false };
        if self.enquete_de(k, x.victime).is_some() { return false; }
        let mort = self.personnes[y].evt_mort.unwrap_or(x.evt);
        let l = self.personnes[x.victime].lieu;
        let t = self.dire("enquete_reprise", Scene { a: Some(k), b: Some(y), l: Some(l), mots: &[("v", tp(x.victime)), ("dv", dp(x.victime))] });
        let mut causes = vec![x.evt];
        if mort != x.evt { causes.push(mort); }
        let e = self.evt(Genre::Enquete, l, 26, format!("{} ne croit pas à la faute {}", tp(k), dp(y)), t, &[(Role::Acteur, k), (Role::Evoque, y), (Role::Evoque, x.victime)], &causes);
        self.enquetes.push(Enquete { qui: k, evt: e, debut: self.date, indices: vec![], nomme: None, ..x });
        false
    }
}

// ---------- Avec le joueur ----------

impl Monde {
    /// On retourne l'herbe là où le corps était. Une seule fois : ensuite, on ne ferait que piétiner.
    pub(crate) fn relever(&mut self, i: usize) -> Indice {
        let x = self.enquetes[i].clone();
        let t = self.personnes[x.qui].traits;
        let mois = self.date - self.evts[x.mort].date;
        let trouve = self.alea.pct((52 + t.ruse / 3 + self.savoir(x.qui, Savoir::Discretion) / 4 - mois * 3).clamp(5, 95));
        // Ce qu'on trouve a parfois été laissé là exprès.
        let pose = if x.brouille && self.alea.pct(50) { self.faux_coupables(x.tueur, x.victime).into_iter().find(|&y| y != x.qui) } else { None };
        let d = Indice { de: None, contre: trouve.then(|| pose.unwrap_or(x.tueur)), dit: Dit::Chose };
        self.enquetes[i].indices.push(d);
        d
    }

    /// k force q à en dire plus. Vrai si q change de version.
    pub(crate) fn insister(&mut self, i: usize, q: Pid) -> bool {
        let (k, x, evt) = { let e = &self.enquetes[i]; (e.qui, e.tueur, e.evt) };
        let (a, b) = (self.personnes[k].traits, self.personnes[q].traits);
        let Some(n) = self.enquetes[i].indices.iter().position(|d| d.de == Some(q)) else { return false };
        let cache = matches!(self.enquetes[i].indices[n].dit, Dit::Couvre | Dit::Ment) && q != x;
        if cache && self.alea.pct((42 + a.courage / 4 + a.ruse / 4 - b.courage / 3 - b.ruse / 5 + self.opinion(q, k) / 4).clamp(5, 90)) {
            let vu = self.a_vu(i, q);
            self.enquetes[i].indices[n] = Indice { de: Some(q), contre: vu.then_some(x), dit: if vu { Dit::Vu } else { Dit::Rien } };
            return true;
        }
        self.retenir(q, k, -18, evt, "des questions de trop".into());
        false
    }

    /// On met y devant ce qu'on a entendu. Vrai s'il avoue.
    pub(crate) fn confronter(&mut self, i: usize, y: Pid) -> bool {
        let x = self.enquetes[i].clone();
        let (a, b) = (self.personnes[x.qui].traits, self.personnes[y].traits);
        let n = self.soupcons(i).iter().find(|s| s.1 == y).map_or(0, |s| s.0);
        let avoue = y == x.tueur && self.alea.pct((12 + 10 * n + a.ruse / 3 + b.compassion / 4 - b.ruse / 3 - b.courage / 5).clamp(4, 92));
        self.retenir(y, x.qui, if avoue { -25 } else { -34 }, x.evt, "une accusation, en face".into());
        if avoue { self.enquetes[i].indices.push(Indice { de: Some(y), contre: Some(y), dit: Dit::Vu }); }
        if y == x.tueur && b.courage > 48 && b.honneur < 55 { self.aller_trouver(y, Affaire::Venger, x.evt); }
        avoue
    }
    pub(crate) fn mots_de_l_aveu(&mut self, y: Pid, v: Pid) -> String {
        let m = self.pire_contre(y, v).map_or("une vieille affaire".into(), |s| s.motif);
        self.dire("enquete_avoue", Scene { a: Some(y), b: Some(v), mots: &[("m", m)], ..Default::default() })
    }
    /// Ce qui a mené là, d'une cause à l'autre, le plus proche d'abord.
    pub(crate) fn remonter(&self, e: Eid, n: usize) -> Vec<Eid> {
        let mut v = vec![];
        let mut e = e;
        while v.len() < n { let Some(&c) = self.evts[e].causes.iter().max_by_key(|&&c| (self.evts[c].poids, c)) else { break }; v.push(c); e = c; }
        v
    }

    /// Le joueur donne un nom à k, qui l'attendait. Rend l'accusation, et ce que k peut donner.
    pub(crate) fn livrer_un_nom(&mut self, i: usize, k: Pid, y: Pid) -> (Eid, i64) {
        let (j, v) = (self.enquetes[i].qui, self.enquetes[i].victime);
        let e = self.accuser_de_meurtre(i, y);
        let c = self.idx_rumeurs[&Sujet::Meurtre { tueur: y, victime: v }];
        self.apprendre(k, c, Some(j));
        self.retenir(k, j, 38, e, format!("un nom pour la mort {}", dp(v)));
        let n = self.payer(Bourse::Personne(k), Bourse::Personne(j), (self.personnes[k].or() / 3).min(15));
        if self.personnes[k].traits.honneur > 40 && self.adulte(y) && !self.joue(y) { self.proces(k, y, c, vec![e]); }
        (e, n)
    }

    /// Ce que le joueur répond à k. `contre` : le nom qu'il donne. Rend vrai si k le croit.
    pub(crate) fn repondre_au_voisin(&mut self, i: usize, contre: Option<Pid>) -> bool {
        let x = self.enquetes[i].clone();
        let Some(j) = self.joueur else { return false };
        let doute = self.personnes[x.qui].traits.ruse - self.personnes[j].traits.ruse - self.opinion(x.qui, j) / 3;
        let ment = contre.is_some_and(|y| y != x.tueur) || contre.is_none() && x.tueur == j;
        let croit = !ment || !self.alea.pct((38 + doute).clamp(5, 85));
        // Il n'a pas aimé notre façon de regarder ailleurs.
        let d = if croit { Indice { de: Some(j), contre, dit: if contre.is_none() { Dit::Rien } else if ment { Dit::Ment } else { Dit::Vu } } } else { Indice { de: Some(j), contre: Some(j), dit: Dit::Grief } };
        self.enquetes[i].indices.push(d);
        if !croit { self.retenir(x.qui, j, -14, x.evt, "une réponse qui sonnait faux".into()); }
        croit
    }
    pub(crate) fn avouer(&mut self, i: usize) {
        let k = self.enquetes[i].qui;
        let Some(j) = self.joueur else { return };
        self.enquetes[i].indices.push(Indice { de: Some(j), contre: Some(j), dit: Dit::Vu });
        let e = self.accuser_de_meurtre(i, j);
        self.visites.retain(|v| v.qui != k);
        self.aller_trouver(k, if self.personnes[k].traits.honneur > 50 { Affaire::Justice } else { Affaire::Venger }, e);
    }
}

impl Monde {
    /// v est tué par t, et personne ne l'a vu : de quoi monter une scène.
    pub fn tuer_sans_temoin(&mut self, t: Pid, v: Pid) { self.empoisonner(t, v, &[]); if let Some(m) = self.mysteres.iter_mut().find(|m| m.victime == v) { m.accident = false; } }
}
