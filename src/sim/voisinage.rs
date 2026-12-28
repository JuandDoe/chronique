//! Ce qui se règle entre voisins : un paquet à porter au village d'à côté, une brouille qu'un tiers départage.

use super::*;

impl Monde {
    /// Ce qu'on paie à qui porte un paquet de l jusqu'à v. Une route tenue par des brigands vaut plus cher.
    pub(crate) fn prix_du_port(&self, l: Lid, v: Lid) -> i64 { if self.bande_sur(l, v).is_some() { 9 } else { 5 } }

    /// Ce que q pourrait envoyer, et à qui : au village d'à côté, chez les siens d'abord, sinon chez qui a de quoi payer.
    pub(crate) fn destinataire(&self, q: Pid) -> Option<Pid> {
        let x = &self.personnes[q];
        if !self.adulte(q) || x.maison.is_some() || x.or < 6 { return None; }
        self.lieux[x.lieu].voisins.iter().flat_map(|&v| self.par_lieu[v].iter().copied()).filter(|&y| self.disponible(y) && self.personnes[y].maison.is_none() && self.personnes[y].or >= 5 && self.opinion(q, y) >= 0).max_by_key(|&y| (self.proche(q, y), self.personnes[y].or.min(20), y))
    }

    /// Le paquet de q est arrivé chez y. Rend ce que y a payé.
    pub(crate) fn livrer_un_paquet(&mut self, p: Pid, q: Pid, y: Pid, l: Lid, prix: i64) -> i64 {
        let n = self.payer(Bourse::Personne(y), Bourse::Personne(p), prix);
        let t = self.dire("paquet", Scene { a: Some(p), b: Some(y), l: Some(l), mots: &[("c", tp(q)), ("dc", dp(q)), ("n", if n == 1 { "une pièce d'or".into() } else { format!("{n} pièces d'or") })] });
        let e = self.evt(Genre::Reconciliation, l, 8, format!("Un paquet {} pour {}", dp(q), tp(y)), t, &[(Role::Acteur, p), (Role::Acteur, y), (Role::Evoque, q)], &[]);
        self.retenir(q, p, 14, e, "un paquet arrivé entier".into());
        self.retenir(y, p, 10, e, "un paquet arrivé entier".into());
        n
    }
    /// Le paquet n'arrivera pas : p l'a gardé, ou se l'est fait prendre.
    pub(crate) fn perdre_un_paquet(&mut self, p: Pid, q: Pid, y: Pid, l: Lid, garde: bool) {
        let t = self.dire(if garde { "paquet_garde" } else { "paquet_pris" }, Scene { a: Some(p), b: Some(q), l: Some(l), mots: &[("c", tp(y))] });
        let e = self.evt(Genre::Affront, l, 12, format!("Le paquet {} n'arrive pas", dp(q)), t, &[(Role::Acteur, p), (Role::Victime, q), (Role::Evoque, y)], &[]);
        self.retenir(q, p, if garde { -38 } else { -10 }, e, if garde { "un paquet volé" } else { "un paquet perdu en route" }.into());
        if garde { self.mettre_a_prix(p, e, 5); }
    }

    /// Deux du même village, l'un contre l'autre, et assez fâchés pour chercher un juge : celui qui se plaint, l'autre.
    pub(crate) fn brouilles(&self, l: Lid) -> Vec<(Pid, Pid)> {
        let ici = |p: Pid| self.disponible(p) && self.personnes[p].lieu == l && self.personnes[p].maison.is_none();
        self.par_lieu[l].iter().copied().filter(|&a| ici(a)).filter_map(|a| {
            let s = self.personnes[a].souvenirs.iter().filter(|s| ici(s.cible) && self.poids_actuel(s) <= -20).min_by_key(|s| (self.poids_actuel(s), s.cible))?;
            Some((a, s.cible))
        }).collect()
    }
    /// p donne raison à a contre b : l'un oublie la moitié de sa rancune, l'autre s'en fait une nouvelle.
    pub(crate) fn departager(&mut self, p: Pid, a: Pid, b: Pid, l: Lid) {
        let (s, s2) = (self.pire_contre(a, b), self.pire_contre(b, a));
        let motif = s.as_ref().or(s2.as_ref()).map_or("une vieille histoire".into(), |s| s.motif.clone());
        let causes: Vec<Eid> = s.iter().chain(&s2).map(|s| s.evt).collect::<BTreeSet<_>>().into_iter().collect();
        let t = self.dire("departager", Scene { a: Some(a), b: Some(b), l: Some(l), mots: &[("c", tp(p)), ("m", motif)] });
        let e = self.evt(Genre::Reconciliation, l, 10, format!("{} donne raison à {}", tp(p), tp(a)), t, &[(Role::Acteur, p), (Role::Acteur, a), (Role::Acteur, b)], &causes);
        for s in self.personnes[a].souvenirs.iter_mut().filter(|s| s.cible == b && s.poids < 0) { s.poids /= 2; }
        self.retenir(a, p, 18, e, "une parole juste".into());
        self.retenir(b, p, -20, e, "une parole contre lui".replace("lui", if self.femme(b) { "elle" } else { "lui" }));
    }

    pub(super) fn vie_des_voisins(&mut self) {
        for l in 0..self.lieux.len() {
            if self.lieux[l].hameau.is_some() { continue; }
            if self.alea.sur10k(55) {
                let v: Vec<Pid> = self.par_lieu[l].iter().copied().filter(|&p| self.disponible(p) && self.age(p) < 55 && self.personnes[p].maison.is_none() && self.personnes[p].or < 8 && !matches!(self.personnes[p].metier, Metier::Pretre | Metier::Chevalier)).collect();
                if let Some(p) = self.tirer(&v) { self.porter_pour_un_autre(p, l); }
            }
            if self.alea.sur10k(40) {
                let v = self.brouilles(l);
                if v.is_empty() { continue; }
                let (a, b) = *self.alea.choix(&v);
                // Celui que le village écoute, et qui n'est d'aucun des deux côtés.
                let juge = self.par_lieu[l].iter().copied().filter(|&p| p != a && p != b && self.disponible(p) && self.proche(p, a) < 2 && self.proche(p, b) < 2 && self.opinion(p, b) > -20).max_by_key(|&p| (self.personnes[p].traits.honneur + self.age(p) / 2, p));
                if let Some(p) = juge { if self.opinion(p, a) >= self.opinion(p, b) { self.departager(p, a, b, l); } else { self.departager(p, b, a, l); } }
            }
        }
    }
    fn porter_pour_un_autre(&mut self, p: Pid, l: Lid) {
        let v: Vec<(Pid, Pid)> = self.par_lieu[l].iter().copied().filter(|&q| q != p && self.disponible(q) && self.opinion(q, p) > -10).filter_map(|q| Some((q, self.destinataire(q)?))).filter(|x| x.1 != p).collect();
        if v.is_empty() { return; }
        let (q, y) = *self.alea.choix(&v);
        let la = self.personnes[y].lieu;
        if self.personnes[p].traits.honneur < 32 && self.alea.pct(60) { self.perdre_un_paquet(p, q, y, l, true); }
        else if self.bande_sur(l, la).is_some() && self.alea.pct(45) { self.perdre_un_paquet(p, q, y, l, false); }
        else { let n = self.prix_du_port(l, la); self.livrer_un_paquet(p, q, y, la, n); }
    }

    /// Là où arrive un inconnu à qui l'on ne dit pas où aller : parmi les villages peuplés, celui où l'air est le plus lourd.
    pub fn lieu_d_arrivee(&self) -> Lid {
        let plein = self.par_lieu.iter().map(|v| v.len()).max().unwrap_or(0);
        (0..self.lieux.len()).filter(|&l| self.lieux[l].hameau.is_none() && self.par_lieu[l].len() * 10 >= plein * 6).max_by_key(|&l| (self.tension(l), self.par_lieu[l].len(), l)).unwrap_or(0)
    }
    fn tension(&self, l: Lid) -> i32 {
        let ici = |p: Pid| self.personnes[p].lieu == l;
        let x = &self.lieux[l];
        x.colere / 2 + 25 * self.en_guerre(x.proprietaire) as i32
            + 5 * self.brouilles(l).len().min(6) as i32
            + 5 * self.dettes.iter().filter(|d| ici(d.de.qui)).count().min(4) as i32
            + 15 * self.enquetes.iter().filter(|k| k.nomme.is_none() && ici(k.victime)).count().min(2) as i32
            + 10 * x.voisins.iter().filter(|&&v| self.bande_sur(l, v).is_some()).count() as i32
    }
}
