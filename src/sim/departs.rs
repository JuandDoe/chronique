//! Quitter son village : épouser quelqu'un d'à côté, ou partir là où il manque du monde.

use super::*;

/// En dessous, un village a des toits vides, et cela se sait chez les voisins.
const CLAIRSEME: usize = 16;
/// Au-delà, les enfants d'un hameau n'y ont plus de place : ils descendent au village.
const HAMEAU_PLEIN: usize = 11;

impl Monde {
    /// Rien ne retient p ici : ni une charge, ni une bande, ni le joueur.
    pub(super) fn peut_partir(&self, p: Pid) -> bool { self.disponible(p) && self.personnes[p].maison.is_none() && self.hameau_de(p).is_none() && !self.est_garde(p) }

    /// Personne à marier chez soi : on regarde au village d'à côté. Rend celui qui garde sa maison, puis celui qui part.
    pub(super) fn chercher_a_cote(&mut self, p: Pid) -> Option<(Pid, Pid)> {
        if !self.peut_partir(p) || !self.alea.pct(50) { return None; }
        let l = self.personnes[p].lieu;
        let cand: Vec<Pid> = self.lieux[l].voisins.iter().flat_map(|&v| &self.par_lieu[v]).copied().filter(|&q| {
            let y = &self.personnes[q];
            y.sexe != self.personnes[p].sexe && y.conjoint.is_none() && (18..=45).contains(&self.age(q)) && self.peut_partir(q) && self.promis(q).is_none()
                && self.proche(p, q) == 0 && self.opinion(p, q) > -10 && self.opinion(q, p) > -10
        }).collect();
        // On garde l'âge le plus proche ; à égalité, celui qu'on aime le mieux.
        let q = cand.into_iter().min_by_key(|&q| ((self.age(p) - self.age(q)).abs() / 3, -self.opinion(p, q), q))?;
        // Le ménage s'installe là où l'on est le moins nombreux. Un hameau a rarement un lit de trop.
        let monde = |x: Pid| { let l = self.personnes[x].lieu; if self.lieux[l].hameau.is_some() { usize::MAX } else { self.par_lieu[l].len() } };
        Some(if monde(p) <= monde(q) { (p, q) } else { (q, p) })
    }

    /// Une fois l'an : les villages clairsemés attirent des jeunes que rien n'attache ailleurs.
    pub(super) fn repeupler(&mut self) {
        for l in 0..self.lieux.len() {
            self.des("repeupler", l as u64);
            let ici = self.par_lieu[l].len();
            if self.lieux[l].hameau.is_some() || ici >= CLAIRSEME || !self.alea.pct(75) { continue; }
            let libre = |w: &Monde, p: Pid| w.peut_partir(p) && (18..=32).contains(&w.age(p)) && w.personnes[p].conjoint.is_none() && w.personnes[p].terres == 0 && w.promis(p).is_none() && w.tete_de(p).is_none();
            let hameaux: Vec<Lid> = (0..self.lieux.len()).filter(|&k| self.par_lieu[k].len() >= HAMEAU_PLEIN && self.lieux[k].hameau.as_ref().is_some_and(|h| h.entre.0 == l || h.entre.1 == l)).collect();
            let v: Vec<Pid> = self.lieux[l].voisins.iter().filter(|&&v| self.par_lieu[v].len() >= 2 * ici + 6).chain(&hameaux).flat_map(|&v| &self.par_lieu[v]).copied().filter(|&p| libre(self, p)).collect();
            let Some(p) = self.tirer(&v) else { continue };
            let de = self.personnes[p].lieu;
            // Un ami dans le même cas fait la route avec.
            let ami = self.ami_de(p, |q| self.personnes[q].lieu == de && libre(self, q));
            let t = self.dire(if ami.is_some() { "partir_a_deux" } else { "partir" }, Scene { a: Some(p), b: ami, l: Some(l), mots: &[("de", dl(de))] });
            // Une peste ou une famine a pu faire la place.
            let causes: Vec<Eid> = self.lieux[l].malheur.filter(|&e| self.date - self.evts[e].date < 120).into_iter().collect();
            let mut acteurs = vec![(Role::Acteur, p)];
            acteurs.extend(ami.map(|q| (Role::Acteur, q)));
            let e = self.evt(Genre::Fondation, l, 12, format!("{} s'installe {}", tp(p), al(l)), t, &acteurs, &causes);
            for (_, x) in acteurs { self.arriver(x, l, e); }
        }
    }

    /// p change de village, avec ses enfants encore jeunes, et se souviendra d'où il vient.
    pub(super) fn arriver(&mut self, p: Pid, l: Lid, e: Eid) {
        let de = self.personnes[p].lieu;
        self.demenager(p, l);
        if de != l { self.personnes[p].venu = Some((de, e)); }
    }
    /// D'où p est arrivé, si c'est depuis moins de `mois`.
    pub fn arrive_depuis(&self, p: Pid, mois: i32) -> Option<Lid> { self.personnes[p].venu.filter(|v| self.date - self.evts[v.1].date <= mois).map(|v| v.0) }

    /// Le village où l'on voit le moins de visages connus.
    pub(super) fn village_clairseme(&self) -> Lid { (0..self.lieux.len()).filter(|&l| self.lieux[l].hameau.is_none()).min_by_key(|&l| (self.par_lieu[l].len(), l)).unwrap() }
}
