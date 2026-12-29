//! Laissé pour mort : on rouvre les yeux chez quelqu'un, avec ce qui reste de soi. La chance s'use : chaque morceau perdu en enlève un peu.
//!
//! Repères : Laissé pour mort (`en_rechapper()`) : la chance (`chance_d_en_rechapper()`), et ce qu'elle coûte (`revenir_de_loin()`) : un membre, une dette, un compagnon. Aussi : `src/sim/rescapes.rs`.

use super::*;
use crate::sim::rescapes::Peril;

impl Bulle {
    /// Là où l'on a choisi de mourir, ou là où personne ne viendra nous chercher, rien ne nous rattrape.
    fn sans_recours(&self) -> bool { self.duel_a_mort() || self.bataille.is_some() || self.captif.is_some() || self.assiege() || self.noye.is_some() || self.w.siege_devant(self.lieu).is_some() }

    /// Le joueur aurait dû mourir. Il y laisse un bras, sa bourse ou un compagnon, et la vie continue.
    pub(super) fn en_rechapper(&mut self, peril: Peril) -> bool {
        let moi = self.moi;
        let Some(i) = self.indice(moi) else { return false };
        if self.sans_recours() { return false; }
        let acheve = if self.corps[i].combat.acheve { 20 } else { 0 };
        let chance = self.w.chance_d_en_rechapper(moi) - acheve;
        // Du bord de la route, on nous porte au village le plus proche.
        let sur_la_route = self.route.is_some();
        let l = if sur_la_route { self.plan.sorties.iter().min_by_key(|s| (self.ecart(i, (s.1.0 * CASE, s.1.1 * CASE)), s.0)).map_or(self.lieu, |s| s.0) } else { self.lieu };
        // Celui qui saigne à côté de nous ne nous portera pas.
        let a_terre: Vec<Pid> = (0..self.corps.len()).filter(|&k| self.sonne(k)).map(|k| self.corps[k].qui).collect();
        let Some(q) = self.w.qui_veillerait(moi, l, &a_terre) else { return false };
        if !self.alea.pct(chance) { return false; }

        self.arreter_le_duel();
        let par = self.corps[i].combat.dernier.filter(|&x| peril == Peril::Coups && self.w.vivant(x));
        let causes: Vec<Eid> = par.and_then(|x| self.querelle(x, moi)).map(|n| self.querelles[n].evt).into_iter().collect();
        // Celui qui nous croit mort se sert.
        if let Some(x) = par.filter(|&x| self.indice(x).is_some_and(|k| self.debout(k)) && self.w.personnes[x].traits.avidite > 40) { let or = self.w.personnes[moi].or(); self.w.payer(Bourse::Personne(moi), Bourse::Personne(x), or); }
        let membre = self.ce_qu_on_y_laisse(i, peril);
        for (k, c) in self.corps.iter_mut().enumerate() { if k != i && c.combat.contre == Some(moi) { (c.combat.contre, c.combat.acharne) = (None, false); c.chemin.clear(); } }
        for b in &mut self.betes { b.oublier(moi); }
        self.relever_les_siens();
        self.cesser(i);
        (self.defaite, self.reveil) = (None, false);
        self.froid.remove(&moi);
        if let Some(g) = self.groupe.take() { self.groupe = self.clore(g); }
        self.querelles.retain(|x| !x.a.contains(&moi) && !x.b.contains(&moi));
        if sur_la_route { self.commerce.perdre(); self.etre_emmene(l); }

        let e = self.w.revenir_de_loin(moi, q, l, peril, membre, &causes);
        if let Some(x) = par { self.w.retenir(moi, x, -60, e, "laissé pour mort".into()); }
        let Some(i) = self.indice(moi) else { return true };
        self.corps[i].sante = Sante::neuve().selon(&self.w.personnes[moi].membres, self.w.personnes[moi].balafres).affaiblie();
        let b = self.logis(q);
        (self.corps[i].x, self.corps[i].y) = Self::repere(moi, self.plan.batiments[b].porte);
        self.rassasier();
        self.noter(format!("On t'a cru mort{}. {} t'a gardé{} au chaud, et il y a eu des nuits où l'on parlait bas autour du lit.", self.w.e(moi), self.w.nom(q), self.w.e(moi)));
        if let Some(k) = membre { let m = MEMBRES_PERDABLES[k]; self.noter(format!("On a dû couper. Tu n'as plus de {m}.")); }
        if let Some(d) = self.w.dettes.iter().find(|d| d.evt == e) { let n = d.du; self.noter(format!("Des linges, du bouillon, du bois tout l'hiver : tu dois {} à {}.", pieces(n), self.w.nom(q))); }
        self.perdre_un_compagnon();
        self.dormir(i);
        self.rassasier();
        if self.indice(q).is_some() { self.parole = Some((q, "« Doucement. Tu as tout le temps, maintenant. »".into(), self.tic)); }
        true
    }

    /// Le membre qui ne répondait déjà plus, ou celui que la bête tenait, ou le pied resté dans la neige.
    fn ce_qu_on_y_laisse(&mut self, i: usize, peril: Peril) -> Option<usize> {
        const M: [Membre; 4] = [Membre::BrasG, Membre::BrasD, Membre::JambeG, Membre::JambeD];
        let entier = |b: &Bulle, k: usize| b.w.personnes[b.moi].membres[k] == Moignon::Entier;
        let s = &self.corps[i].sante;
        let pire = (0..4).filter(|&k| entier(self, k) && s.hors_d_usage(M[k])).min_by_key(|&k| s.vie(M[k]));
        if pire.is_some() { return pire; }
        let v: Vec<usize> = match peril { Peril::Froid => vec![2, 3], _ => vec![0, 1, 2, 3] }.into_iter().filter(|&k| entier(self, k)).collect();
        if v.is_empty() || !self.alea.pct(match peril { Peril::Crocs => 60, Peril::Froid => 50, Peril::Coups => 25 }) { return None; }
        Some(v[self.alea.i32(0, v.len() as i32 - 1) as usize])
    }

    /// Certains ne suivent pas deux fois quelqu'un qu'ils ont vu mourir.
    fn perdre_un_compagnon(&mut self) {
        let moi = self.moi;
        let Some(q) = self.bande.iter().copied().min_by_key(|&q| (self.w.opinion(q, moi), q)).filter(|_| self.alea.pct(35)) else { return };
        self.quitter_la_bande(q);
        self.noter(format!("Au réveil, {} n'est plus là. On te dit que ce n'était pas facile à regarder.", self.w.nom(q)));
    }
}
