//! Un siècle ne ressemble pas au suivant. De loin en loin, des années de froid, de guerre, de prêches, de voiles ou de belles foires s'installent pour cinquante ou cent ans, et finissent par porter un nom.
//! Une époque naît de ce qui vient d'arriver, pèse sur les hasards du pays tant qu'elle dure, puis s'use.
//!
//! Repères : `vie_des_epoques()` les fait naître et finir, `au_temps()` change une chance tant qu'elles durent, `jadis()` est ce qu'en disent les vieux.

use super::*;

/// Combien d'années une époque peut durer, et combien il en faut entre deux.
const DUREE: (i32, i32) = (45, 105);
const REPIT: (i32, i32) = (6, 26);

impl Air {
    pub const TOUS: [Air; 5] = [Air::Froid, Air::Fer, Air::Foi, Air::Voiles, Air::Or];
    fn cle(self) -> &'static str { match self { Air::Froid => "epoque_froid", Air::Fer => "epoque_fer", Air::Foi => "epoque_foi", Air::Voiles => "epoque_voiles", Air::Or => "epoque_or" } }
    fn noms(self) -> [&'static str; 4] {
        match self {
            Air::Froid => ["les Longs Hivers", "le Temps gris", "les Années sans été", "la Grande Blancheur"],
            Air::Fer => ["le Temps des lances", "les Années rouges", "la Longue Querelle", "le Temps des veuves"],
            Air::Foi => ["le Temps des cierges", "les Années de cendre", "le Temps des cloches", "les Années à genoux"],
            Air::Voiles => ["le Temps des voiles", "les Années de sel", "le Temps des cornes", "les Années du large"],
            Air::Or => ["les Belles Années", "le Temps des foires", "les Années grasses", "le Temps des marchands"],
        }
    }
    /// Ce qu'on en dit en une ligne, sur les pages et dans la rue.
    pub fn trait_(self) -> &'static str {
        match self {
            Air::Froid => "la neige ferme les routes, le grain manque, les loups descendent",
            Air::Fer => "les maisons se déchirent pour un rien",
            Air::Foi => "on prêche, on marche vers les tombes, on brûle",
            Air::Voiles => "les gens de la mer remontent le fleuve presque chaque été",
            Air::Or => "les foires se suivent, l'or circule, les voleurs aussi",
        }
    }
    /// La même chose, une fois passée.
    pub fn jadis(self) -> &'static str {
        match self {
            Air::Froid => "la neige fermait les routes, le grain manquait, les loups descendaient",
            Air::Fer => "les maisons se déchiraient pour un rien",
            Air::Foi => "on prêchait, on marchait vers les tombes, on brûlait",
            Air::Voiles => "les gens de la mer remontaient le fleuve presque chaque été",
            Air::Or => "les foires se suivaient, l'or circulait, les voleurs aussi",
        }
    }
}

impl Monde {
    /// L'époque où l'on est, s'il y en a une.
    pub fn epoque(&self) -> Option<&Epoque> { self.epoques.last().filter(|x| x.fin.is_none()) }
    /// `oui` si l'on est en ce temps-là, `non` autrement.
    pub(crate) fn au_temps(&self, air: Air, oui: i32, non: i32) -> i32 { if self.epoque().is_some_and(|x| x.air == air) { oui } else { non } }

    pub(super) fn vie_des_epoques(&mut self) {
        if self.date.rem_euclid(12) != 0 { return; }
        if let Some(x) = self.epoque().cloned() { if self.date >= x.jusque { self.tourner_la_page(x); } return; }
        if self.epoques.last().map_or(AN_DEBUT * 12 + 20 * 12, |x| x.jusque) > self.date { return; }
        for air in Air::TOUS {
            self.des("vie_des_epoques", air as u64);
            // On ne revit pas deux fois de suite la même chose.
            if self.epoques.last().is_some_and(|x| x.air == air) { continue; }
            let Some((cause, chance)) = self.ce_qui_vient(air) else { continue };
            if self.alea.sur10k(chance) { return self.entrer_dans(air, cause); }
        }
    }

    /// Ce qui, dans les dernières années, annonce ce temps-là.
    fn ce_qui_vient(&self, air: Air) -> Option<(Eid, i32)> {
        let recents = |ans: i32| self.evts.iter().enumerate().rev().take_while(move |(_, e)| self.date - e.date < ans * 12);
        match air {
            Air::Froid => self.evt_meteo.or_else(|| recents(2).find(|(_, e)| e.genre == Genre::Hiver && e.titre.starts_with("La neige coupe")).map(|x| x.0)).map(|e| (e, 700)),
            Air::Fer => { let v: Vec<Eid> = recents(12).filter(|(_, e)| e.genre == Genre::Bataille).map(|x| x.0).collect(); (v.len() >= 2).then(|| (v[0], 900)) }
            Air::Foi => {
                let peste = self.fleaux.iter().find(|f| f.grande).map(|f| f.evt);
                peste.or_else(|| self.heresies.iter().filter(|h| h.gens.len() > 3).map(|h| h.evt).max()).map(|e| (e, 1100))
            }
            Air::Voiles => recents(4).find(|(_, e)| e.genre == Genre::Mer && e.titre.starts_with("Les gens de la mer")).map(|x| (x.0, 1200)),
            Air::Or => {
                if self.guerres.iter().any(|g| !g.finie) || recents(4).any(|(_, e)| e.genre == Genre::Famine) { return None; }
                recents(3).find(|(_, e)| e.genre == Genre::Foire).map(|x| (x.0, 550))
            }
        }
    }

    fn entrer_dans(&mut self, air: Air, cause: Eid) {
        let libres: Vec<&'static str> = air.noms().into_iter().filter(|n| !self.epoques.iter().any(|x| x.nom == *n)).collect();
        // Après mille ans, les noms resservent, avec un numéro.
        let nom = if libres.is_empty() { let k = self.epoques.iter().filter(|x| x.air == air).count(); format!("{}, pour la {}e fois", air.noms()[k % 4], k / 4 + 1) } else { self.verbe.choix(&libres).to_string() };
        let l = self.maisons[self.trone].siege;
        let t = self.dire(air.cle(), Scene { l: Some(l), mots: &[("nom", nom.clone())], ..Default::default() });
        let evt = self.evt(Genre::Pays, l, 62, crate::export::majuscule(&nom), t, &[], &[cause]);
        let jusque = self.date + self.alea.i32(DUREE.0, DUREE.1) * 12;
        self.epoques.push(Epoque { air, nom, evt, depuis: self.date, jusque, fin: None });
    }

    fn tourner_la_page(&mut self, x: Epoque) {
        let l = self.maisons[self.trone].siege;
        let ans = (self.date - x.depuis) / 12;
        let t = self.dire("epoque_fin", Scene { l: Some(l), mots: &[("nom", x.nom.clone()), ("ans", ans.to_string())], ..Default::default() });
        let fin = self.evt(Genre::Pays, l, 48, format!("On ne dit plus « {} » qu'au passé", x.nom), t, &[], &[x.evt]);
        let repit = self.alea.i32(REPIT.0, REPIT.1) * 12;
        let k = self.epoques.last_mut().unwrap();
        // Une fois finie, `jusque` dit quand une autre peut commencer.
        (k.fin, k.jusque) = (Some((self.date, fin)), self.date + repit);
    }
}
