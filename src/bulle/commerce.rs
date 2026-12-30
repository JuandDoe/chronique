//! Ce que le joueur transporte, achète et vend. Les prix sont ceux de tout le monde : `sim/commerce.rs`.

use super::*;
use crate::sim::commerce::SAC_DE_GRAIN;
use crate::sim::matiere::BALLOT;
use std::collections::VecDeque;

/// La mule marche dans nos pas, à quelques tics derrière.
const LONGE: usize = 14;

/// Ce qu'on transporte, et ce qu'on a vendu récemment.
#[derive(Clone, Debug, Default)]
pub struct Commerce {
    pub cargaison: BTreeMap<Denree, i64>,
    pub mule: bool,
    /// Ce qu'on a tiré soi-même de la montagne et des bois, en ballots.
    pub minerai: i64,
    pub charbon: i64,
    trace: VecDeque<(i32, i32)>,
    /// Ce qu'on a vendu, moins ce qu'on a acheté, il y a peu.
    ventes: BTreeMap<(Lid, Denree), i64>,
}

impl Commerce {
    pub fn charge(&self) -> i64 { self.cargaison.values().sum::<i64>() + self.minerai + self.charbon }
    /// Où dessiner la mule.
    pub fn ou_est_la_mule(&self) -> Option<(i32, i32)> { self.trace.front().copied().filter(|_| self.mule) }
    pub(super) fn perdre(&mut self) { self.cargaison.clear(); (self.mule, self.minerai, self.charbon) = (false, 0, 0); }
}

impl Bulle {
    /// Sur le dos : quatre ballots chacun, ou presque. Une mule en porte douze.
    pub fn portage(&self) -> i64 { 4 + 3 * self.bande.len() as i64 + if self.commerce.mule { 12 } else { 0 } + if self.w.bete_de(self.moi, Betail::Cheval).is_some() { 5 } else { 0 } }

    pub fn cours(&self, l: Lid, d: Denree) -> i64 { self.w.cours(l, d) }

    pub(super) fn tenir_marche(&mut self, vendre: bool) {
        let l = self.lieu;
        let (charge, place) = (self.commerce.charge(), self.portage());
        let mut mots = format!("Tu portes {charge} ballot{} sur {place}.", if charge > 1 { "s" } else { "" });
        let mut v = vec![];
        if vendre {
            for (&d, &n) in &self.commerce.cargaison { v.push((format!("vendre {} {} : {} le ballot, il t'en reste {n}", d.du(), d.nom(), pieces(self.cours(l, d))), 0, Offre::Ceder(d))); }
            v.push(("voir ce qui s'achète".into(), 0, Offre::Marche(false)));
        } else {
            for d in Denree::TOUTES { if d != Denree::Grain && !self.en_vente(d) { continue; } v.push((format!("acheter {} {}", d.du(), d.nom()), self.cours(l, d) + 1, Offre::Charger(d))); }
            v.extend(self.a_part("voir les bêtes, au bout du champ", Rayonnage::Betes));
            if charge > 0 { v.push(("vendre ce que tu portes".into(), 0, Offre::Marche(true))); }
            // Un bruit de marché, toujours vrai le jour où on le dit.
            let bruit = self.plan.sorties.iter().map(|s| s.0).flat_map(|m| Denree::TOUTES.map(|d| (self.cours(m, d) - self.cours(l, d) - 1, m, d))).max_by_key(|x| (x.0, x.1)).filter(|x| x.0 >= 3);
            if let Some((_, m, d)) = bruit { mots += &Plume::new(&self.w).texte(&format!(" On dit que {} {} manque{} {}.", if d == Denree::Fourrures { "les" } else { "le" }, d.nom(), if d == Denree::Fourrures { "nt" } else { "" }, crate::sim::al(m)), false); }
        }
        let t = format!("Le marché {}", de(&self.w.lieux[l].nom));
        self.proposer(t, mots, v);
        if let Some(c) = &mut self.comptoir { c.marche = true; }
    }
    pub(super) fn betes_a_vendre(&self) -> Choses {
        let mule = (!self.commerce.mule).then(|| ("acheter une mule, qui porte douze ballots".to_string(), self.w.prix(self.lieu, Bien::Mule), Offre::Mule));
        mule.into_iter().chain(self.acheter_une_bete()).collect()
    }
    /// Reste-t-il de cette denrée à vendre ici ?
    pub(super) fn en_vente(&self, d: Denree) -> bool { if d == Denree::Grain { self.w.lieux[self.lieu].grenier >= SAC_DE_GRAIN } else { self.w.lieux[self.lieu].matiere.reserves[d as usize] >= BALLOT } }

    /// Le prix d'un achat est déjà dans la caisse du village.
    pub(super) fn commercer(&mut self, o: Offre, prix: i64) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            Offre::Marche(vendre) => self.tenir_marche(vendre),
            Offre::Charger(d) => {
                let refus = if self.commerce.charge() >= self.portage() { Some("Tu ne peux rien porter de plus.") } else if d == Denree::Grain && self.w.lieux[l].grenier < SAC_DE_GRAIN { Some("Il n'y a plus de grain à vendre ici, à aucun prix.") } else if d != Denree::Grain && !self.w.puiser(l, d, BALLOT) { Some("Le dernier ballot vient de partir.") } else { None };
                if let Some(t) = refus { self.w.payer(Bourse::Lieu(l), Bourse::Personne(moi), prix); self.noter(t.into()); return self.tenir_marche(false); }
                if d == Denree::Grain { self.w.lieux[l].grenier -= SAC_DE_GRAIN; }
                *self.commerce.cargaison.entry(d).or_insert(0) += 1;
                // Racheter ce qu'on vient de vendre, ce n'est rien apporter.
                let n = self.commerce.ventes.entry((l, d)).or_insert(0);
                *n -= 1;
                if *n >= 0 { self.rendre_service(-1); }
                *self.w.cours.entry((l, d)).or_insert(0) -= 1;
                self.tenir_marche(false);
            }
            Offre::Ceder(d) => {
                let faim = self.w.a_faim(l);
                if !self.w.ceder_un_ballot(moi, l, d) { self.noter("Plus personne ici n'a de quoi payer.".into()); self.comptoir = None; return; }
                let n = self.commerce.cargaison.get_mut(&d).map_or(0, |n| { *n -= 1; *n });
                if n <= 0 { self.commerce.cargaison.remove(&d); }
                let n = self.commerce.ventes.entry((l, d)).or_insert(0);
                *n += 1;
                if *n > 0 { self.rendre_service(1); }
                if d == Denree::Grain {
                    // Trois sacs dans l'année à un village qui a faim, et l'on s'en souvient.
                    let vendus = self.commerce.ventes[&(l, d)];
                    if faim && vendus >= 3 && self.w.nourris.get(&l).is_none_or(|&t| self.w.date - t >= 12) {
                        self.w.nourrir(moi, l);
                        self.noter("On décharge tes sacs en silence. Une vieille t'embrasse la main.".into());
                    }
                }
                if self.commerce.cargaison.is_empty() { self.comptoir = None; } else { self.tenir_marche(true); }
            }
            Offre::Mule => { self.w.retenir_le_prix(l, Bien::Mule, prix * 105 / 100); self.commerce.mule = true; self.noter("Elle mord, dit le vendeur. Mais elle marche.".into()); }
            _ => {}
        }
    }

    /// Chaque mois, on oublie un peu ce qu'on a vendu.
    pub(super) fn oublier_les_cours(&mut self) {
        self.commerce.ventes.retain(|_, n| { *n = *n * 2 / 3; *n != 0 });
    }

    pub(super) fn mener_la_mule(&mut self) {
        if !self.commerce.mule { return; }
        let Some(i) = self.indice(self.moi) else { return };
        let ici = self.ou(i);
        let t = &mut self.commerce.trace;
        if t.back().is_some_and(|b| (b.0 - ici.0).abs() + (b.1 - ici.1).abs() > 5 * CASE) { t.clear(); }
        if t.back() != Some(&ici) { t.push_back(ici); }
        while t.len() > LONGE { t.pop_front(); }
    }

    /// a met la main sur ce qu'on transporte. Rend ce qu'il a pris, en toutes lettres.
    pub(super) fn piller_la_cargaison(&mut self) -> Option<String> {
        if self.commerce.cargaison.is_empty() { return None; }
        let n = self.commerce.charge();
        self.commerce.cargaison.clear();
        Some(format!("tes {n} ballot{}", if n > 1 { "s" } else { "" }).replace("tes 1 ballot", "ton ballot"))
    }
}
