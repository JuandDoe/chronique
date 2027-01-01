//! Ce qui n'aurait pas dû arriver. Une fois par monde, ou deux, et jamais pour rien : une armée qu'on ne retrouve pas, un dragon qui compte son or, un roi en verre, et quelqu'un qu'on a déjà vu.
//!
//! Repères : `folies()` passe chaque mois, `folies_de_l_annee()` en décembre. Chaque chose a une cause, un prix et une fin. Ceux du `Creux` ne sont nulle part, et comptent encore parmi les vivants. `Immortel` garde ce que personne ne sait : c'est la réponse, pas l'indice. Le Verre et les mages sont dans `verre.rs`.

use super::ames::*;
use super::bourses::Bourse;
use super::des::Des;
use super::evts::{Eid, Evt, Genre, NULLE_PART, RIEN};
use super::fiefs::{Fid, Surnom, Titre, PERSONNE};
use super::guerre::Homme;
use super::noms;
use super::registre::Fin;
use super::verre::Verre;
use super::Terre;

/// Des morts qui reviennent se battre chaque année, tant qu'une femme vient en regarder un.
pub struct Hantise { pub evt: Eid, pub bataille: usize, pub lieu: u16, /// Chacune, et celui qu'elle vient voir.
    pub veuves: Vec<(Aid, Aid)>, pub fin: Option<Eid> }

/// Une armée entrée dans le brouillard.
pub struct Creux { pub evt: Eid, pub hommes: Vec<Homme>, pub chef: Aid, pub roi: Aid, /// Celui qui tenait une grande terre et marchait avec eux, et laquelle.
    pub couronne: Option<(Aid, u16)>, pub tete: u16, pub lieu: u16, pub depuis: Date, pub retour: Date, pub rendu: bool }

pub struct Dragon {
    pub case: u32,
    pub evt: Eid,
    /// Quand il sort.
    pub faim: Date,
    /// La coupe, celui qui l'a prise, et le nom de sa famille.
    pub vole: Option<(Eid, Aid, u16)>,
    pub raids: Vec<Eid>,
    pub mort: Option<Eid>,
}

/// Une de ses vies : qui, où, de quand à quand, et si on l'a tué.
pub struct Masque { pub qui: Aid, pub lieu: u16, pub de: Date, pub a: Option<Date>, pub tue: bool }
/// Celui ou celle qui ne meurt pas.
pub struct Immortel { pub femme: bool, pub vies: Vec<Masque>, pub faits: Vec<Eid>, pub prochain: Date }

#[derive(Default)]
pub struct Folie {
    pub hantises: Vec<Hantise>,
    pub creux: Vec<Creux>,
    pub dragon: Option<Dragon>,
    pub verre: Option<Verre>,
    pub immortel: Option<Immortel>,
    /// Les morts qu'on n'annonce pas encore : quand, quelle terre, qui, et pourquoi.
    pub caches: Vec<(Date, u16, Ame, Eid)>,
    pub ville_des_mages: Option<(u16, Eid)>,
    pub oubli: Option<Eid>,
    pub annees: Option<Date>,
    pub fini: Option<Eid>,
}

/// Le sang de celui qui ne meurt pas. Ses enfants portent toujours le don.
pub const AUTRE_CHOSE: u8 = 3;

/// Comment on appelle un village quand personne ne se rappelle son nom.
const SANS_NOM: [&str; 14] = ["Ici", "Chez-Nous", "Sans-Nom", "Le Lieu", "Quelque-Part", "Autrefois", "Où-Donc", "Le Puits", "Comment", "Le Bout", "Encore", "Personne", "Là-Bas", "Le Même"];

impl Terre {
    pub(super) fn folies(&mut self, mois: i32) {
        self.annoncer_les_morts();
        if (3..10).contains(&mois) { self.entrer_dans_le_creux(); }
        self.sortir_du_creux();
        self.dragon();
        // On n'aime pas camper là.
        for h in self.folie.hantises.iter().filter(|h| h.fin.is_none()) { for a in &mut self.armees { if a.ou == h.lieu { a.moral = (a.moral - 12).max(-60); } } }
    }
    pub(super) fn folies_de_l_annee(&mut self) {
        self.hanter();
        self.annees_volees();
        self.rois_de_verre();
        self.juger_un_mort();
        self.ne_pas_mourir();
        self.oublier_tout();
        if self.folie.fini.is_none() && self.population() == 0 { let l = self.lieux.len() - 1; let e = self.arrive(Evt::new(Genre::FinDuMonde).a(l).n(self.registre.morts.min(1 << 30) as i32, 0).car(Some(self.lieux[l].plaie).filter(|&e| e != RIEN))); self.folie.fini = Some(e); }
    }

    // ---------- La charrette de poisson ----------

    /// Un roi est mort loin de chez lui. Ceux qui le savent se regardent.
    pub(super) fn cacher(&mut self, f: Fid, a: &Ame, lieu: usize, fin: Fin, evt: Option<Eid>) -> bool {
        if self.fiefs[f].titre < Titre::Duc || !self.fiefs[f].souverain() || !matches!(fin, Fin::Maladie | Fin::Vieillesse | Fin::Accident | Fin::Soif) { return false; }
        let km = self.carte.distance(self.lieux[lieu].case as usize, self.lieux[self.fiefs[f].siege as usize].case as usize);
        let mut d = self.cle("poisson").pour(a.etoile);
        if km < 110 || !d.pct(60) { return false; }
        let mois = d.entre(2, 8);
        let e = self.arrive(Evt::new(Genre::Poisson).a(lieu).qui(a.id).trone(f).n(mois, km).car(evt).pese(22 + self.fiefs[f].titre as i32 * 9));
        self.folie.caches.push((self.date + mois, f as u16, *a, e));
        true
    }
    fn annoncer_les_morts(&mut self) {
        let date = self.date;
        let (prets, reste): (Vec<_>, Vec<_>) = std::mem::take(&mut self.folie.caches).into_iter().partition(|c| c.0 <= date);
        self.folie.caches = reste;
        for (_, f, a, e) in prets { self.vacances.push((f as Fid, a, e)); }
        self.pourvoir();
    }

    // ---------- La bataille qui recommence ----------

    fn hanter(&mut self) {
        let date = self.date;
        for k in 0..self.folie.hantises.len() {
            if self.folie.hantises[k].fin.is_some() { continue; }
            let mut v = std::mem::take(&mut self.folie.hantises[k].veuves);
            let (derniere, lui) = v.iter().copied().max_by_key(|&(p, _)| (self.registre.proche(p).map_or(0, |v| v.mort), p)).unwrap_or((0, 0));
            v.retain(|&(p, _)| self.registre.vit(p));
            if v.is_empty() {
                let (l, evt) = (self.folie.hantises[k].lieu as usize, self.folie.hantises[k].evt);
                let age = self.registre.proche(derniere).map_or(0, |v| v.age(date));
                let e = self.arrive(Evt::new(Genre::DerniereVeuve).a(l).qui(derniere).qui(lui).n((date - self.evts[evt as usize].date) / 12, age).car(evt));
                self.folie.hantises[k].fin = Some(e);
            }
            self.folie.hantises[k].veuves = v;
        }
        if self.folie.hantises.iter().any(|h| h.fin.is_none()) || self.folie.hantises.len() as i32 > (self.an() - 100) / 700 { return; }
        let Some(b) = (0..self.batailles.len()).rev().take_while(|&b| self.evts[self.batailles[b].evt as usize].date > date - 24).filter(|&b| self.evts[self.batailles[b].evt as usize].date <= date - 11 && self.batailles[b].morts() > 1100 && !self.batailles[b].camps[0].liste.is_empty()).max_by_key(|&b| (self.batailles[b].morts(), b)) else { return };
        let (evt, lieu) = (self.batailles[b].evt, self.batailles[b].lieu as usize);
        if !self.lieux[lieu].vivant() || !self.cle("hantise").pour(self.cle_evt(evt)).pct(45) { return; }
        let mut veuves: Vec<(Aid, Aid)> = self.batailles[b].camps.iter().flat_map(|c| &c.liste).filter_map(|h| self.registre.proche(h.id).filter(|v| v.evt == evt + 1).map(|v| (v.conjoint, h.id))).filter(|&(q, _)| q != 0 && self.registre.vit(q)).collect();
        veuves.sort_unstable(); veuves.dedup();
        if veuves.len() < 30 { return; }
        let e = self.arrive(Evt::new(Genre::Hantise).a(lieu).n(veuves.len() as i32, self.batailles[b].morts() as i32).car(evt));
        self.folie.hantises.push(Hantise { evt: e, bataille: b, lieu: lieu as u16, veuves, fin: None });
    }

    // ---------- Le creux ----------

    /// Ils passent entre deux collines. Le brouillard se lève, et il n'y a personne de l'autre côté.
    fn entrer_dans_le_creux(&mut self) {
        if self.folie.creux.iter().any(|c| !c.rendu) || self.folie.creux.len() as i32 > (self.an() - 100) / 800 { return; }
        let cle = self.cle("creux");
        let Some(k) = (0..self.armees.len()).find(|&k| {
            let a = &self.armees[k];
            // Une vallée comme une autre, avec des hauteurs autour.
            let creux = || self.alentour(self.lieux[a.ou as usize].case as usize, 2).any(|i| self.carte.cases[i].z > 260);
            !a.errante && a.troupe == NULLE_PART && a.siege.is_none() && (260..9000).contains(&a.hommes.len()) && creux() && cle.pour(self.cle_evt(a.evt)).sur(1, 260)
        }) else { return };
        let a = self.congedier(k);
        let mut d = cle.pour2(self.cle_evt(a.evt), 1u64);
        let t = a.tete as Fid;
        let roi = self.fiefs[t].seigneur;
        let e = self.arrive(Evt::new(Genre::Creux).a(a.ou as usize).qui(a.chef).qui(roi).trone(t).n(a.hommes.len() as i32, 0).car(a.evt));
        // Ceux qui tenaient une terre la laissent. On attend un peu, puis quelqu'un d'autre s'assied.
        let maitres: Vec<(Ame, Fid)> = a.hommes.iter().filter(|h| h.ame.rang >= 2).filter_map(|h| self.regne(h.ame.id).map(|f| (h.ame, f))).collect();
        let couronne = maitres.iter().filter(|x| self.fiefs[x.1].titre >= Titre::Comte).max_by_key(|x| (self.fiefs[x.1].titre, self.fiefs[x.1].gens, x.1)).map(|x| (x.0.id, x.1 as u16));
        for (m, f) in maitres { self.fiefs[f].seigneur = 0; self.vacances.push((f, m, e)); }
        self.folie.creux.push(Creux { evt: e, hommes: a.hommes, chef: a.chef, roi, couronne, tete: a.tete, lieu: a.ou, depuis: self.date, retour: self.date + d.entre(96, 184) * 12 + d.entre(0, 11), rendu: false });
        self.pourvoir();
    }
    fn sortir_du_creux(&mut self) {
        let Some(k) = self.folie.creux.iter().position(|c| !c.rendu) else { return };
        let date = self.date;
        let (evt, depuis, retour) = { let c = &self.folie.creux[k]; (c.evt, c.depuis, c.retour) };
        // Elles ont attendu sept ans.
        if date == depuis + 84 {
            let v: Vec<(u16, Aid, Aid)> = self.folie.creux[k].hommes.iter().filter(|h| h.ame.conjoint != 0).map(|h| (h.lieu, h.ame.id, h.ame.conjoint)).collect();
            for (l, lui, elle) in v { if let Some(j) = self.lieux[l as usize].trouver(elle) { let x = &mut self.lieux[l as usize].ames[j]; if x.conjoint == lui { x.conjoint = 0; x.etat = x.etat & !ATTEND | VEUF; x.marque = evt; } } }
        }
        if date < retour { return; }
        let c = &mut self.folie.creux[k];
        c.rendu = true;
        let hommes = std::mem::take(&mut c.hommes);
        let (chef, roi, tete, lieu, ans, couronne) = (c.chef, c.roi, c.tete, c.lieu as usize, date - depuis, c.couronne);
        let (chef, roi) = couronne.map_or((chef, roi), |c| (c.0, c.0));
        let ici = if self.lieux[lieu].vivant() { lieu } else { self.autre_lieu(lieu) };
        let e = self.arrive(Evt::new(Genre::Ressortis).a(ici).qui(chef).qui(roi).trone(tete as Fid).n(hommes.len() as i32, ans / 12).car(evt));
        let (mut petite, mut retour_du_roi) = (None, None);
        for h in hommes {
            let mut a = h.ame;
            // Pour lui, c'est encore le même matin.
            a.ne = (a.ne as i32 + ans).min(date) as u16;
            a.conjoint = 0; a.marque = e;
            let roi = couronne.filter(|c| c.0 == a.id);
            if roi.is_none() { a.rang = a.rang.min(1); }
            a.etat = a.etat & !ATTEND | HORS_DU_TEMPS;
            let chez = h.lieu as usize;
            let chez = if self.lieux[chez].vivant() { chez } else { self.autre_lieu(chez) };
            // Le roi, lui, va voir qui est assis sur sa chaise.
            if let Some((_, f)) = roi { let t = if self.fiefs[f as Fid].vit() { self.fiefs[f as Fid].tete as Fid } else { f as Fid }; if self.fiefs[t].vit() { retour_du_roi = Some((t, a)); let l = self.fiefs[t].siege as usize; self.lieux[l].accueillir(a); continue; } }
            // Quelqu'un, au village, est l'enfant de son enfant.
            if petite.is_none() && a.enfants > 0 && a.age(date) < 45 {
                let p = self.lieux[chez].ames.iter().filter(|x| x.age(date) > 48).find(|x| [x.mere, x.pere].iter().any(|&m| self.registre.proche(m).is_some_and(|v| v.pere == a.id)));
                if let Some(p) = p { petite = Some((chez, a.id, p.id, a.age(date), p.age(date))); }
            }
            self.lieux[chez].accueillir(a);
        }
        self.ranger_les_lieux();
        if let Some((l, p, q, x, y)) = petite { self.arrive(Evt::new(Genre::PetiteFille).a(l).qui(p).qui(q).n(x, y).car(e)); self.connaitre(l, p, e); }
        if let Some((t, a)) = retour_du_roi { self.pretendre(t, a, e); }
    }

    // ---------- Le dragon ----------

    fn dragon(&mut self) {
        let date = self.date;
        let mut d = self.cle("dragon").des();
        let Some(g) = &self.folie.dragon else { if self.an() > 260 && d.sur(1, 2600) { self.reveiller_le_dragon(&mut d); } return };
        if g.mort.is_some() { return; }
        let case = g.case as usize;
        if date >= g.faim { self.sortie_du_dragon(case, &mut d); return; }
        // Quelqu'un a très faim, et ne fait pas de bruit.
        if g.vole.is_some() || g.raids.is_empty() || g.faim - date < 24 || self.or_du_dragon < 500 || !d.sur(1, 420) { return; }
        let evt = *g.raids.last().unwrap();
        let Some(l) = self.plus_proche(case, 160) else { return };
        let Some(q) = self.lieux[l].ames.iter().filter(|a| (14..50).contains(&a.age(date)) && a.rang < 2 && !a.a(ATTEND)).max_by_key(|a| (a.trait_(Trait::Ruse) + a.trait_(Trait::Courage), a.id)).copied() else { return };
        if self.interdit(Genre::Coupe, l, q.id) { return; }
        let or = self.payer(Bourse::Tresor, Bourse::Lieu(l as u16), d.entre(20, 90) as i64);
        let e = self.arrive(Evt::new(Genre::Coupe).a(l).qui(q.id).n(or as i32, 0).car(evt));
        self.connaitre(l, q.id, e);
        let g = self.folie.dragon.as_mut().unwrap();
        g.vole = Some((e, q.id, q.famille));
        g.faim = date + d.entre(1, 3);
    }
    fn reveiller_le_dragon(&mut self, d: &mut Des) {
        let Some(v) = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant()).max_by_key(|&l| (self.lieux[l].or, l)) else { return };
        if self.lieux[v].or < 1500 { return; }
        // La plus haute montagne d'où l'on voit la ville la plus riche.
        let Some(case) = self.alentour(self.lieux[v].case as usize, 100).filter(|&i| self.tenu[i] == 0 && self.carte.cases[i].z > 700).max_by_key(|&i| (self.carte.cases[i].z, i)) else { return };
        let Some(l) = self.plus_proche(case, 240) else { return };
        let date = self.date;
        let berger = self.lieux[l].ames.iter().filter(|a| a.metier == Metier::Berger || a.age(date) > 9).nth(d.n(30) as usize).map_or(0, |a| a.id);
        let e = self.arrive(Evt::new(Genre::Dragon).a(l).qui(berger).n(self.carte.cases[case].z as i32, 0));
        self.folie.dragon = Some(Dragon { case: case as u32, evt: e, faim: date + d.entre(5, 40), vole: None, raids: vec![], mort: None });
    }
    /// Il ne prend que l'or. Le reste brûle.
    fn sortie_du_dragon(&mut self, case: usize, d: &mut Des) {
        let date = self.date;
        let g = self.folie.dragon.as_mut().unwrap();
        g.faim = date + d.entre(150, 620);
        let (vole, evt, combien) = (g.vole, g.evt, g.raids.len() as i32);
        // Il cherche quelqu'un. Il ne sait pas combien de temps vivent les hommes.
        let cherche = vole.filter(|_| combien < 2 || d.pct(60)).and_then(|(c, voleur, famille)| {
            (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant() && self.carte.distance(case, self.lieux[l].case as usize) < 520).filter_map(|l| { let mut v = self.lieux[l].ames.iter().filter(|a| a.id == voleur || a.famille == famille); let p = v.next()?; let lui = self.lieux[l].trouver(voleur).is_some(); Some(((lui, v.count(), l), if lui { voleur } else { p.id }, c)) }).max()
        });
        let (l, qui, cause) = match cherche {
            Some(((_, _, l), p, c)) => (l, p, c),
            None => { let Some(l) = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant()).map(|l| { let f = self.lieux[l].fief; let coffre = if f != PERSONNE && self.fiefs[f as Fid].siege as usize == l { self.fiefs[f as Fid].or } else { 0 }; ((self.lieux[l].or + coffre) * 100 / (60 + self.carte.distance(case, self.lieux[l].case as usize) as i64), l) }).max().filter(|x| x.0 > 0).map(|x| x.1) else { return }; (l, 0, evt) }
        };
        let part = d.entre(18, 72);
        let e = self.arrive(Evt::new(Genre::Raid).a(l).qui(qui).car(cause).car(evt));
        let morts = self.emporter(l, part * d.entre(2, 8) / 10 + if qui != 0 { 60 } else { 0 }, Fin::Dragon, e, d);
        let n = self.lieux[l].or * 8 / 10;
        let mut or = self.payer(Bourse::Lieu(l as u16), Bourse::Tresor, n);
        let f = self.lieux[l].fief;
        if f != PERSONNE {
            if self.fiefs[f as Fid].siege as usize == l { let n = self.fiefs[f as Fid].or * 7 / 10; or += self.payer(Bourse::Fief(f), Bourse::Tresor, n); }
            self.fiefs[f as Fid].prestige -= 14;
        }
        self.peser_le_malheur(e, morts, or.min(1 << 30) as i32);
        self.evts[e as usize].poids = self.evts[e as usize].poids.max(34);
        let li = &mut self.lieux[l];
        li.biens = li.biens * (100 - part) / 100; li.grain = li.grain * (100 - part) as i64 / 100; li.murs = li.murs * (140 - part) / 140;
        self.oublier(l, part, e);
        self.fuir_le_pays(l, part / 5, d);
        self.folie.dragon.as_mut().unwrap().raids.push(e);
        // On ne tue un dragon qu'une fois. Il faut quelqu'un qui n'ait pas fermé les yeux.
        let poudre = f != PERSONNE && self.sait(self.peuple_de(f as Fid), super::savoirs::POUDRE);
        if combien < 3 || !d.pct(3 + combien * 2 + poudre as i32 * 14) { return; }
        let Some(q) = self.lieux[l].ames.iter().filter(|a| (15..56).contains(&a.age(date)) && !a.a(ATTEND) && a.trait_(Trait::Courage) > 84).max_by_key(|a| (a.trait_(Trait::Courage), a.id)).map(|a| a.id) else { return };
        let tout = self.or_du_dragon;
        let or = self.payer(Bourse::Tresor, Bourse::Lieu(l as u16), tout);
        let x = self.arrive(Evt::new(Genre::DragonTue).a(l).qui(q).n(or.min(1 << 30) as i32, 0).car(e).car(evt));
        let perdus = d.entre(30, 240) as usize;
        self.evts[x as usize].n[1] = self.faucher(l, perdus, d, |a, t| (16..56).contains(&a.age(t)) && a.id != q && a.rang < 2, Fin::Dragon, Some(x)) as i32;
        self.connaitre(l, q, x);
        self.folie.dragon.as_mut().unwrap().mort = Some(x);
    }

    // ---------- Les années des autres ----------

    /// Un vieux roi, un mage, et un village où personne n'a rien demandé.
    fn annees_volees(&mut self) {
        let (cle, date) = (self.cle("années"), self.date);
        if self.folie.annees.is_some_and(|a| date - a < 230 * 12) { return; }
        for f in 0..self.fiefs.len() {
            let x = &self.fiefs[f];
            if !x.vit() || x.titre < Titre::Comte || x.seigneur == 0 || self.trait_de(x.seigneur, Trait::Compassion) > 34 || self.trait_de(x.seigneur, Trait::Ambition) < 58 || x.lieux.len() < 3 { continue; }
            let Some(roi) = self.ame_de(f).filter(|a| a.age(date) >= 56) else { continue };
            let mut d = cle.pour(self.cle_fief(f));
            if !d.pct(12) { continue; }
            let Some(mage) = self.fiefs[f].lieux.iter().flat_map(|&l| &self.lieux[l as usize].ames).filter(|a| a.a(MAGE) && a.id != roi.id && a.age(date) > 24).min_by_key(|a| (a.trait_(Trait::Compassion), a.id)).map(|a| a.id) else { continue };
            let siege = self.fiefs[f].siege as usize;
            let v: Vec<usize> = self.fiefs[f].lieux.iter().map(|&l| l as usize).filter(|&l| l != siege && self.lieux[l].vivant() && (60..700).contains(&self.lieux[l].ames.len())).collect();
            if v.is_empty() { continue; }
            let Some(l) = self.au_sort(&v, &mut d) else { continue };
            let rend = 360.min(date - roi.ne as i32 - 26 * 12);
            if self.interdit(Genre::AnneesVolees, l, roi.id) { continue; }
            let e = self.arrive(Evt::new(Genre::AnneesVolees).a(l).qui(roi.id).qui(mage).trone(f).n(self.lieux[l].ames.len() as i32, rend / 12).car(self.fiefs[f].evt));
            self.folie.annees = Some(date);
            // Au registre, ils gardent leur vraie naissance : on y lira des enfants morts de vieillesse.
            for a in &mut self.lieux[l].ames { if a.age(date) < 62 { a.ne = (a.ne as i32 - 480).max(1) as u16; } }
            self.lieux[l].plaie = e;
            if let Some(k) = self.lieux[siege].trouver(roi.id) { let a = &mut self.lieux[siege].ames[k]; a.ne = (a.ne as i32 + rend) as u16; }
            self.fiefs[f].prestige -= 25;
            self.fiefs[f].evt = e;
            for w in self.branches[f].clone() { let y = &mut self.fiefs[w as Fid]; y.loyal = (y.loyal - 24).max(0); y.evt = e; }
            let t = self.fiefs[f].tete as Fid;
            let voisins: Vec<Fid> = self.bords.iter().filter_map(|&(_, _, a, b)| if a == t { Some(b) } else if b == t { Some(a) } else { None }).collect();
            for v in voisins.into_iter().take(5) { if v != t { self.attiser(t, v, 40, e); } }
            return;
        }
    }

    // ---------- Des rois qui vont mal ----------

    /// Il a compris ce matin qu'il était en verre.
    fn rois_de_verre(&mut self) {
        let (cle, date) = (self.cle("verre"), self.date);
        for f in 0..self.fiefs.len() {
            let x = &self.fiefs[f];
            if !x.vit() || x.titre < Titre::Duc || x.seigneur == 0 || x.commune || self.trait_de(x.seigneur, Trait::Folie) < 93 { continue; }
            let p = x.seigneur;
            if self.figures.get(&p).is_none_or(|y| y.surnom.is_some()) || self.ame_de(f).is_none_or(|a| a.age(date) < 20) { continue; }
            let mut d = cle.pour(self.etoile(p));
            if !d.pct(16) { continue; }
            let e = self.arrive(Evt::new(Genre::RoiDeVerre).a(self.fiefs[f].siege as usize).qui(p).trone(f).n(0, 0).car(self.fiefs[f].evt).pese(14 + self.fiefs[f].titre as i32 * 8));
            self.figures.get_mut(&p).unwrap().surnom = Some(Surnom::DeVerre);
            let y = &mut self.fiefs[f];
            // D'autres décident, et ne sont pas d'accord.
            (y.regence, y.prestige, y.evt) = (date + d.entre(24, 160), y.prestige - 16, e);
            for w in self.branches[f].clone() { let y = &mut self.fiefs[w as Fid]; y.loyal = (y.loyal - 9).max(0); }
        }
    }

    /// On n'en a pas fini avec lui parce qu'il est mort.
    fn juger_un_mort(&mut self) {
        let (cle, date) = (self.cle("procès"), self.date);
        for f in 0..self.fiefs.len() {
            let x = &self.fiefs[f];
            let (p, mort) = (x.seigneur, x.avant);
            if !x.vit() || x.titre < Titre::Duc || p == 0 || mort == 0 || date - x.depuis > 36 || x.regence > date { continue; }
            let (Some(a), Some(b)) = (self.figures.get(&p), self.figures.get(&mort)) else { continue };
            let haine = self.grief_mutuel(a.maison, b.maison) / 3 + (self.trait_de(p, Trait::Folie) - 60).max(0) + (45 - self.trait_de(p, Trait::Compassion)).max(0) / 2 + if a.maison != b.maison { 14 } else { 0 };
            let Some(quand) = b.mort else { continue };
            let mut d = cle.pour(self.etoile(p));
            if haine < 34 || !d.pct(haine / 9) { continue; }
            let e = self.arrive(Evt::new(Genre::ProcesDuMort).a(x.siege as usize).qui(p).qui(mort).trone(f).n((date - quand) / 12, d.n(5) as i32).car(self.fiefs[f].evt).pese(16 + self.fiefs[f].titre as i32 * 8));
            self.figures.get_mut(&mort).unwrap().surnom = Some(Surnom::Maudit);
            // Ce qu'il avait signé ne vaut plus rien. Ceux qui avaient juré à lui, pas à l'autre, le comprennent très bien.
            self.fiefs[f].prestige -= 10;
            self.fiefs[f].avant = 0;
            self.fiefs[f].evt = e;
            for w in self.branches[f].clone() { let y = &mut self.fiefs[w as Fid]; if d.pct(55) { y.loyal = (y.loyal - 40).max(0); y.evt = e; } }
        }
    }

    // ---------- Celui qui ne meurt pas ----------

    /// Est-il ici ? Personne d'autre ne se le demande.
    pub(super) fn main_ici(&self, l: usize) -> bool { self.folie.immortel.as_ref().and_then(|i| i.vies.last()).is_some_and(|m| m.a.is_none() && m.lieu as usize == l && self.lieux[l].trouver(m.qui).is_some()) }
    pub(super) fn signer(&mut self, e: Eid) { if let Some(i) = self.folie.immortel.as_mut() { i.faits.push(e); } }

    /// Il change de nom, de métier et de pays. Il ne reste jamais assez longtemps pour qu'on compte.
    fn ne_pas_mourir(&mut self) {
        let date = self.date;
        let mut d = self.cle("immortel").des();
        if self.folie.immortel.is_none() {
            // Un monde sur cinq n'en a pas, ou ne le saura jamais.
            if self.date - DEBARQUEMENT < 30 * 12 || !super::des::Cle::new(self.graine, "quelqu'un", 0).des().pct(82) { return; }
            self.folie.immortel = Some(Immortel { femme: d.pct(50), vies: vec![], faits: vec![], prochain: date });
        }
        let i = self.folie.immortel.as_mut().unwrap();
        if let Some(m) = i.vies.last_mut().filter(|m| m.a.is_none()) {
            let (p, de) = (m.qui, m.de);
            if !self.registre.vit(p) { m.a = Some(date); m.tue = true; i.prochain = date + d.entre(5, 50) * 12; return; }
            let Some((ou, a)) = self.trouver(p) else { return };
            if let super::Ou::Lieu(l) = ou {
                self.folie.immortel.as_mut().unwrap().vies.last_mut().unwrap().lieu = l as u16;
                if date - de < (24 + (a.etoile.0 % 17) as i32) * 12 || a.a(ATTEND) || self.regne(p).is_some() { self.pousser(l, &mut d); return; }
                let e = self.arrive(Evt::new(Genre::Disparu).a(l).qui(p).qui(a.conjoint).n((date - de) / 12, a.age(date)));
                self.retirer_les_morts(l, &[p], Fin::Disparu, Some(e));
                let i = self.folie.immortel.as_mut().unwrap();
                i.vies.last_mut().unwrap().a = Some(date);
                i.prochain = date + d.entre(8, 70) * 12;
            }
            return;
        }
        if date < i.prochain { return; }
        let femme = i.femme;
        // Il va où il va se passer quelque chose.
        let cle = self.cle("où aller");
        let mut v: Vec<(i64, usize)> = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant() && self.lieux[l].ames.len() > 60).map(|l| { let x = &self.lieux[l]; (x.ames.len() as i64 / 4 + self.tete_de(l).map_or(0, |t| self.fiefs[t].las as i64 * 30 + if self.fiefs[t].siege as usize == l { 900 } else { 0 }) + cle.pour(self.cle_lieu(l)).n(1500) as i64, l) }).collect();
        v.sort_unstable_by(|a, b| b.cmp(a));
        let Some(&(_, l)) = v.get(d.n(6) as usize).or(v.first()) else { return };
        let style = self.peuples[self.lieux[l].peuple as usize].style;
        let metier = *d.choix(&[Metier::Scribe, Metier::Marchand, Metier::Pretre, Metier::Soldat, Metier::Artisan, Metier::Mendiant, Metier::Forgeron]);
        let mut a = Ame { etoile: Etoile(d.brut() as u32), ne: (date - d.entre(31, 38) * 12) as u16, prenom: noms::donner(style, femme, &mut d), famille: noms::surnommer(style, &mut d), etat: if femme { FEMME } else { 0 }, metier, sang: AUTRE_CHOSE, ..Ame::default() };
        self.registre.naitre(&mut a, l);
        self.lieux[l].accueillir(a);
        self.lieux[l].ranger();
        self.folie.immortel.as_mut().unwrap().vies.push(Masque { qui: a.id, lieu: l as u16, de: date, a: None, tue: false });
    }
    /// Une lettre, et deux hommes qui ne se parlent plus. On ne saura jamais qui l'a écrite.
    fn pousser(&mut self, l: usize, d: &mut Des) {
        let (date, i) = (self.date, self.folie.immortel.as_ref().unwrap());
        if i.faits.last().is_some_and(|&e| date - self.evts[e as usize].date < 45 * 12) || !d.pct(5) { return; }
        let Some(t) = self.tete_de(l) else { return };
        if self.fiefs[t].seigneur == 0 { return; }
        let autre = self.bords.iter().filter_map(|&(_, _, a, b)| if a == t { Some(b) } else if b == t { Some(a) } else { None }).filter(|&v| self.fiefs[v].souverain() && self.fiefs[v].seigneur != 0 && !self.en_guerre(t, v)).max_by_key(|&v| (self.tension(t, v).charge, self.fiefs[v].gens, v));
        let Some(v) = autre else { return };
        if self.interdit(Genre::FausseLettre, l, self.fiefs[v].seigneur) { return; }
        let e = self.arrive(Evt::new(Genre::FausseLettre).a(l).vers(self.fiefs[v].siege as usize).qui(self.fiefs[v].seigneur).qui(self.fiefs[t].seigneur).trone(t).trone(v).pese(12 + self.fiefs[t].titre.max(self.fiefs[v].titre) as i32 * 4));
        self.attiser(t, v, 150, e);
        self.signer(e);
    }

    // ---------- L'oubli ----------

    /// Personne n'en meurt. C'est presque pire.
    fn oublier_tout(&mut self) {
        if self.folie.oubli.is_some() || self.an() < 380 || self.gens < 60_000 { return; }
        let mut d = self.cle("oubli").des();
        if !d.sur(1, 450) { return; }
        let villes: Vec<usize> = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant() && self.lieux[l].ames.len() > 900).collect();
        let Some(l) = self.au_sort(&villes, &mut d) else { return };
        let cle = self.cle("oublier son nom");
        let portee = d.entre(120, 260);
        let ici = self.lieux[l].case as usize;
        let mut touches: Vec<usize> = (0..self.lieux.len()).filter(|&k| self.lieux[k].vivant()).filter(|&k| { let km = self.carte.distance(ici, self.lieux[k].case as usize); k == l || km < portee && cle.pour(self.cle_lieu(k)).pct(92 - km * 60 / portee) }).collect();
        touches.sort_unstable();
        let gens: usize = touches.iter().map(|&k| self.lieux[k].ames.len()).sum();
        let elle = self.lieux[l].ames.iter().filter(|a| a.femme() && a.conjoint != 0 && !a.a(ATTEND)).nth(d.n(200) as usize).map_or((0, 0), |a| (a.id, a.conjoint));
        let e = self.arrive(Evt::new(Genre::Oubli).a(l).qui(elle.0).qui(elle.1).n(touches.len() as i32, gens as i32));
        self.folie.oubli = Some(e);
        let cle = self.cle("oublié");
        for &k in &touches {
            let mut d = cle.pour(self.cle_lieu(k));
            // Un mari, un métier.
            for i in 0..self.lieux[k].ames.len() {
                let a = self.lieux[k].ames[i];
                if a.conjoint != 0 && a.femme() && a.rang < 2 && !a.a(ATTEND) && (a.id == elle.0 || d.pct(26)) { if let Some(j) = self.lieux[k].trouver(a.conjoint) { if self.lieux[k].ames[j].conjoint == a.id { self.lieux[k].ames[i].conjoint = 0; self.lieux[k].ames[j].conjoint = 0; } } }
                if a.rang < 2 && !matches!(a.metier, Metier::Captif | Metier::Mage) && d.pct(38) { self.lieux[k].ames[i].metier = Metier::Paysan; }
            }
            for s in 0..super::savoirs::SAVOIRS.len() { if self.ville_sait(k, s) && !self.lieux[k].livres && d.pct(45) { self.lieux[k].sait &= !(1 << s); } }
            // Le nom de l'endroit.
            if self.lieux[k].ames.len() < 900 && d.pct(9) {
                let n = SANS_NOM.iter().map(|x| x.to_string()).find(|n| !self.noms_pris.contains(n)).unwrap_or_else(|| { let s = self.peuples[self.lieux[k].peuple as usize].style; noms::lieu(s, &mut d) });
                if self.noms_pris.insert(n.clone()) { let avant = std::mem::replace(&mut self.lieux[k].nom, n); self.lieux[k].avant = Some(avant); }
            }
            self.lieux[k].plaie = e;
        }
        // Ce qu'on avait juré, et ce qu'on se reprochait.
        let touche = |k: u16| touches.binary_search(&(k as usize)).is_ok();
        for f in 0..self.fiefs.len() { if self.fiefs[f].vit() && touche(self.fiefs[f].siege) { self.fiefs[f].loyal = 50; self.fiefs[f].las = 0; } }
        let maisons: std::collections::BTreeSet<u16> = self.fiefs.iter().filter(|x| x.vit() && touche(x.siege)).map(|x| x.maison).collect();
        self.griefs.retain(|k, _| !maisons.contains(&k.0) && !maisons.contains(&k.1));
        let mut part = vec![(0usize, 0usize); self.peuples.len()];
        for (k, x) in self.lieux.iter().enumerate() { if x.vivant() { let p = &mut part[x.peuple as usize]; p.1 += 1; p.0 += touche(k as u16) as usize; } }
        self.haines.retain(|k, _| [k.0, k.1].iter().all(|&p| part[p as usize].0 * 3 < part[p as usize].1.max(1)));
        // Deux armées sont face à face, et personne ne sait plus pourquoi.
        for g in self.actives.clone() {
            let w = &self.guerres[g];
            if w.fin.is_some() || w.camps.iter().any(|c| c.is_empty()) || !w.camps.iter().any(|c| touche(self.fiefs[c[0] as Fid].siege)) { continue; }
            self.guerres[g].derniere = e;
            self.faire_la_paix(g, None);
        }
    }
}
