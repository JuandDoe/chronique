//! Ce qui change une journée : avec qui l'on aime être, qui l'on vient de perdre, et le mois où l'on est.
//!
//! Repères : Ce qui change la journée de chacun (`Humeur`, relue chaque matin) : avec qui l'on aime être (`compagnie()`), le deuil, le travail du mois. `emploi()` les consulte avant la corvée.

use super::*;

/// Ce qui pèse sur la journée de quelqu'un, relu chaque matin.
#[derive(Clone, Copy, Debug, Default)]
pub(super) struct Humeur {
    /// Celui ou celle qu'on cherche des yeux. Toujours réciproque.
    avec: Option<Pid>,
    /// Il y a combien de mois un proche est mort, dans l'année.
    deuil: Option<i32>,
}

impl Bulle {
    pub(super) fn relire_les_humeurs(&mut self) {
        let w = &self.w;
        let gens: Vec<Pid> = w.par_lieu[self.lieu].iter().copied().filter(|&p| p != self.moi && w.age(p) >= 13).collect();
        let mut couples: Vec<(i32, Pid, Pid)> = vec![];
        for &p in &gens {
            let x = &w.personnes[p];
            // L'amour d'abord, l'ami ensuite ; et l'on peut très bien ne pas chercher son mari.
            let siens = x.amour.into_iter().chain(x.conjoint).chain(x.liens.iter().filter(|k| k.ami).map(|k| k.avec)).chain(w.parents(p).into_iter().flat_map(|m| w.personnes[m].enfants.iter().copied()));
            for q in siens {
                if q <= p || gens.binary_search(&q).is_err() { continue; }
                let n = w.opinion(p, q).min(w.opinion(q, p));
                if n >= 25 { couples.push((n, p, q)); }
            }
        }
        couples.sort_unstable_by(|a, b| b.cmp(a));
        let mut v: BTreeMap<Pid, Humeur> = BTreeMap::new();
        for (_, p, q) in couples {
            if v.contains_key(&p) || v.contains_key(&q) { continue; }
            v.insert(p, Humeur { avec: Some(q), deuil: None });
            v.insert(q, Humeur { avec: Some(p), deuil: None });
        }
        for &p in &gens {
            let x = &w.personnes[p];
            let mort = w.parents(p).into_iter().chain(x.unions.iter().copied()).chain(x.enfants.iter().copied()).filter_map(|q| w.personnes[q].mort).max().map(|d| w.date - d).filter(|&n| n < 12);
            if mort.is_some() { v.entry(p).or_default().deuil = mort; }
        }
        self.humeurs = v;
    }

    pub(super) fn compagnie(&self, p: Pid) -> Option<Pid> { self.humeurs.get(&p).and_then(|h| h.avec).filter(|&q| self.w.vivant(q)) }
    /// Deux qui s'aiment sortent le même soir.
    pub(super) fn meneur(&self, p: Pid) -> Pid { self.compagnie(p).map_or(p, |q| p.min(q)) }

    /// Trois mois sans taverne ni place ; puis, jusqu'au bout de l'an, un midi sur trois devant la chapelle.
    pub(super) fn porter_le_deuil(&self, p: Pid, jour: u64, m: i64) -> Option<(Cible, Fait)> {
        let n = self.humeurs.get(&p)?.deuil?;
        if (720..810).contains(&m) && (n < 3 || (p as u64 + jour).is_multiple_of(3)) { let b = self.plan.premier(Usage::Chapelle)?; return Some((Cible::Seuil(b), Fait::Prie)); }
        (n < 3 && (1080..22 * 60).contains(&m)).then(|| (Cible::Batiment(self.logis(p)), Fait::Mange))
    }

    /// Le mois commande : tout le monde au champ pour la moisson, le bois et les outils en hiver.
    pub(super) fn travail_de_saison(&self, p: Pid, jour: u64, m: i64) -> Option<(Cible, Fait)> {
        if self.plan.champs.is_empty() || self.peste() { return None; }
        let (metier, champ) = (self.w.personnes[p].metier, Cible::Champ((p + jour as usize) % self.plan.champs.len()));
        match self.w.date.rem_euclid(12) {
            // On ne rentre pas manger : quelqu'un apporte le panier.
            6 | 7 if (6 * 60..19 * 60).contains(&m) && self.ciel() == Ciel::Clair && (metier == Metier::Paysan || metier == Metier::Artisan && (p as u64 + jour).is_multiple_of(2)) => Some((champ, if (720..780).contains(&m) { Fait::Flane } else { Fait::Travaille })),
            10 | 11 | 0 | 1 if metier == Metier::Paysan && (8 * 60..720).contains(&m) || metier == Metier::Paysan && self.w.hiver() && (810..1080).contains(&m) => match (p as u64 * 3 + jour) % 4 {
                0 | 1 => Some((Cible::Seuil(self.logis(p)), Fait::Travaille)),
                2 => Some((self.plan.premier(Usage::Atelier).map_or(Cible::Place, Cible::Batiment), Fait::Travaille)),
                _ => None,
            },
            _ => None,
        }
    }

    /// Par beau temps, on boit devant la taverne, on répare devant l'atelier, on finit la soupe sur le pas de la porte. Il reste toujours quelqu'un à l'intérieur.
    pub(super) fn sortir_sa_chaise(&self, p: Pid, jour: u64, m: i64, cible: Cible, fait: Fait) -> (Cible, Fait) {
        let Cible::Batiment(b) = cible else { return (cible, fait) };
        let porte = self.plan.batiments[b].porte;
        // Les amis restent ensemble, dedans ou dehors.
        if !self.fait_bon() || (self.meneur(p) as u64 * 13 + jour * 5).is_multiple_of(3) { return (cible, fait); }
        match (self.plan.batiments[b].usage, fait) {
            (Usage::Taverne, Fait::Boit) => (Cible::Autour(porte, 3), fait),
            (Usage::Forge | Usage::Atelier, Fait::Travaille) => (Cible::Autour(porte, 2), fait),
            (Usage::Logis, Fait::Mange) if (1080..1230).contains(&m) => (Cible::Seuil(b), Fait::Flane),
            _ => (cible, fait),
        }
    }

    /// Le temps qu'on a pour soi se passe près de quelqu'un.
    pub(super) fn plutot_avec(&self, p: Pid, (cible, fait): (Cible, Fait)) -> (Cible, Fait) {
        match self.compagnie(p) { Some(q) if cible == Cible::Place && fait == Fait::Flane && p > q => (Cible::Avec(q), fait), _ => (cible, fait) }
    }

    /// Un pas derrière, ou là où il va.
    pub(super) fn aux_cotes_de(&mut self, i: usize, q: Pid) -> Case {
        let Some(j) = self.indice(q).filter(|&j| self.corps[j].dedans.is_none()) else { return self.parmi_les_autres(i) };
        let c = self.corps[j].chemin.first().copied().unwrap_or(self.case(j));
        self.au_hasard(Zone { x: c.0 - 1, y: c.1 - 1, l: 3, h: 3 })
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    fn village(mois: i32) -> Bulle {
        let mut w = crate::sim::creer(Config { graine: 6, annees: 60, population: 500 });
        while w.date < 24 || w.date.rem_euclid(12) != mois { w.avancer(1); }
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap();
        Bulle::new(w, l)
    }

    #[test]
    fn deux_amis_passent_la_journee_ensemble() {
        let mut b = village(4);
        let v: Vec<Pid> = b.w.par_lieu[b.lieu].iter().copied().filter(|&p| p != b.moi && b.w.adulte(p) && b.w.personnes[p].maison.is_none()).collect();
        for &p in &v { b.w.personnes[p].souvenirs.clear(); b.w.personnes[p].liens.clear(); b.w.personnes[p].amour = None; }
        let (p, q) = (v[0], *v.iter().find(|&&q| q != v[0] && b.w.proche(v[0], q) == 0).unwrap());
        for (x, y) in [(p, q), (q, p)] { b.w.retenir(x, y, 100, 0, "un essai".into()); b.w.personnes[x].amour = Some(y); }
        b.relire_les_humeurs();
        assert_eq!((b.compagnie(p), b.compagnie(q)), (Some(q), Some(p)));
        assert_eq!(b.meneur(p), b.meneur(q));
        assert_eq!(b.plutot_avec(p.max(q), (Cible::Place, Fait::Flane)).0, Cible::Avec(p.min(q)));
    }

    #[test]
    fn un_deuil_ferme_les_soirees() {
        let mut b = village(4);
        let (p, m) = b.w.par_lieu[b.lieu].iter().copied().filter(|&p| p != b.moi && b.w.adulte(p)).find_map(|p| b.w.parents(p).into_iter().find(|&m| b.w.vivant(m) && m != b.moi).map(|m| (p, m))).unwrap();
        let e = b.w.evt(Genre::Mort, b.lieu, 5, "Mort".into(), String::new(), &[(Role::Victime, m)], &[]);
        b.w.mourir(m, "essai".into(), e);
        b.relire_les_humeurs();
        assert_eq!(b.porter_le_deuil(p, 1, 740).unwrap().1, Fait::Prie);
        assert_eq!(b.porter_le_deuil(p, 1, 1200), Some((Cible::Batiment(b.logis(p)), Fait::Mange)));
        assert_eq!(b.porter_le_deuil(p, 1, 500), None);
    }

    #[test]
    fn la_moisson_vide_le_village() {
        let au_champ = |mois: i32| {
            let b = village(mois);
            let v: Vec<Pid> = b.w.par_lieu[b.lieu].iter().copied().filter(|&p| b.w.adulte(p) && b.w.personnes[p].metier == Metier::Paysan).collect();
            v.iter().filter(|&&p| matches!(b.travail_de_saison(p, 1, 600), Some((Cible::Champ(_), _)))).count() * 100 / v.len().max(1)
        };
        // Sauf s'il pleut : alors on attend.
        assert!([6, 7].iter().any(|&m| au_champ(m) == 100) && au_champ(0) == 0 && au_champ(4) == 0);
    }
}
