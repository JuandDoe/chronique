//! Ce que crie un meneur, et ce qu'il a retenu de la dernière fois. Aucun ordre n'est le bon : chacun en bat un autre, et l'on ne sait qu'après.

use super::*;

/// Ce que pèse un ordre qui prend l'autre en défaut, sur la centaine d'une armée.
const PRISE: i32 = 15;

impl Tactique {
    pub const TOUTES: [Tactique; 4] = [Tactique::Charge, Tactique::Ligne, Tactique::Flanc, Tactique::Feinte];
    /// Celui-ci prend-il l'autre en défaut ?
    pub fn bat(self, o: Tactique) -> bool {
        use Tactique::*;
        matches!((self, o), (Ligne, Charge | Feinte) | (Flanc, Ligne) | (Charge, Flanc) | (Feinte, Charge))
    }
    /// Ce qu'on choisit la fois d'après.
    fn parade(self) -> Tactique { use Tactique::*; match self { Charge | Feinte => Ligne, Ligne => Flanc, Flanc => Charge } }
    /// Ce que le récit en dit, quand cet ordre-là a pris l'autre en défaut.
    fn recit(self, o: Tactique) -> &'static str {
        match (self, o) { (Tactique::Ligne, Tactique::Feinte) => "ligne_patiente", (Tactique::Ligne, _) => "ligne_tient", (Tactique::Flanc, _) => "flanc_passe", (Tactique::Charge, _) => "charge_perce", (Tactique::Feinte, _) => "feinte_prend" }
    }
}

/// Ce que les deux meneurs ont décidé, et la défaite dont chacun se souvenait.
#[derive(Clone, Debug)]
pub struct Plans { pub ordres: [Tactique; 2], pub(crate) chefs: [Pid; 2], pub(crate) souvenirs: [Option<Eid>; 2] }

impl Plans {
    /// Ce que le camp k gagne à son ordre.
    pub(crate) fn avantage(&self, k: usize) -> i32 { if self.ordres[k].bat(self.ordres[1 - k]) { PRISE } else { 0 } }
}

impl Monde {
    /// Chaque meneur choisit selon ce qu'il est, sauf s'il a appris quelque chose à ses dépens.
    pub(crate) fn dresser_les_plans(&mut self, chefs: [Pid; 2]) -> Plans {
        let (mut ordres, mut souvenirs) = ([Tactique::Charge; 2], [None; 2]);
        for k in 0..2 {
            let t = self.personnes[chefs[k]].traits;
            if let Some((par, evt)) = self.revers.get(&chefs[k]).copied().filter(|_| self.alea.pct(35 + t.ruse / 2)) { (ordres[k], souvenirs[k]) = (par.parade(), Some(evt)); continue; }
            let envies = [t.courage + 20, t.honneur / 2 + (100 - t.courage) / 2 + t.armes / 3, t.ruse + t.armes / 4, t.ruse * 3 / 4 + (100 - t.honneur) / 4];
            ordres[k] = envies.into_iter().zip(Tactique::TOUTES).map(|(n, o)| (n + self.alea.i32(0, 50), o)).max_by_key(|x| x.0).unwrap().1;
        }
        Plans { ordres, chefs, souvenirs }
    }

    /// Ce que le récit retient des ordres : la défaite qu'on n'avait pas oubliée, puis l'ordre qui a tout décidé. Avec les causes.
    pub(crate) fn raconter_les_plans(&mut self, p: &Plans, vainqueur: usize) -> (String, Vec<Eid>) {
        let (mut t, mut causes) = (String::new(), vec![]);
        for k in 0..2 {
            let Some(e) = p.souvenirs[k] else { continue };
            let l = self.evts[e].lieu;
            t.push_str(&format!(" {}", self.dire("lecon_apprise", Scene { a: Some(p.chefs[k]), l: Some(l), ..Default::default() })));
            causes.push(e);
        }
        if p.avantage(vainqueur) > 0 {
            let cle = p.ordres[vainqueur].recit(p.ordres[1 - vainqueur]);
            t.push_str(&format!(" {}", self.dire(cle, Scene { a: Some(p.chefs[vainqueur]), b: Some(p.chefs[1 - vainqueur]), ..Default::default() })));
        }
        (t, causes)
    }

    /// Le perdant sait maintenant ce qui l'a battu. Le vainqueur croit n'avoir plus rien à apprendre.
    pub(crate) fn retenir_la_lecon(&mut self, p: &Plans, vainqueur: usize, e: Eid) {
        self.revers.remove(&p.chefs[vainqueur]);
        let perdant = p.chefs[1 - vainqueur];
        if p.avantage(vainqueur) > 0 && self.vivant(perdant) { self.revers.insert(perdant, (p.ordres[vainqueur], e)); }
    }

    /// Une bataille vue de près finit : la chronique y ajoute ce que les meneurs ont crié.
    pub(crate) fn finir_les_plans(&mut self, p: &Plans, vainqueur: usize, e: Eid) {
        let (t, causes) = self.raconter_les_plans(p, vainqueur);
        self.evts[e].texte.push_str(&t);
        for c in causes { if c < e && !self.evts[e].causes.contains(&c) { self.evts[e].causes.push(c); } }
        self.evts[e].causes.sort_unstable();
        self.retenir_la_lecon(p, vainqueur, e);
    }

    /// Dans une embuscade, on n'a le temps que d'un mot. Ce que le meneur trouve à crier : tenir un passage étroit, ou passer derrière.
    pub(super) fn crier_aux_siens(&mut self, chef: Pid) -> Option<&'static str> {
        let t = self.personnes[chef].traits;
        if !self.alea.pct((t.ruse.max(t.armes) * 2 / 3).clamp(10, 65)) { return None; }
        Some(if t.ruse > t.armes { "cri_derriere" } else { "cri_passage" })
    }
}
