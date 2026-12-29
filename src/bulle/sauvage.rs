//! Quitter la route : les bois, les marais et les cols, pan après pan. On y perd le nord, on y dort sous une toile, on y trouve ce que personne n'a trouvé.
//!
//! Repères : Hors des routes : le pays découpé en carrés (`Pan`, `nature()`, `merveille()`, calculés sans tirage), les endroits qu'on y trouve (`Trouvaille`), ceux qui s'y perdent (`Perdu`). Dans la bulle, `Bulle.hors`
//! dit où l'on est ; `route` reste remplie avec les deux villages les plus proches, et `en_chemin()` dit si l'on est vraiment sur une route. Aussi : `src/sim/sauvage.rs`, `jeu/src/lointain.rs`.

use super::*;
use crate::sim::sauvage::pan;

/// Où l'on est, hors de tout chemin. `perdu` : on ne le sait plus.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub struct Hors { pub ou: Pan, pub perdu: bool }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Reste { Endroit(Merveille), Mort(Pid) }
/// Ce qui attend là, et qu'on ne voit qu'en s'approchant.
#[derive(Clone, Copy, Debug)]
pub struct Curiosite { pub quoi: Reste, pub x: i32, pub y: i32, vue: bool }

const SENS: [(i32, i32); 4] = [(1, 0), (0, 1), (-1, 0), (0, -1)];

impl Bulle {
    /// La route où l'on marche, si c'en est une.
    pub(super) fn en_chemin(&self) -> Option<(Lid, Lid)> { self.route.filter(|_| self.hors.is_none()) }
    pub fn pays(&self) -> Option<Nature> { self.hors.map(|h| self.w.nature(h.ou)) }
    pub(super) fn nom_du_pays(&self, h: Hors) -> String {
        if h.perdu { return "Quelque part".into(); }
        if let Some(t) = self.w.trouvaille(h.ou) { return t.nom.clone(); }
        match self.w.nature(h.ou) { Nature::Lande => "La lande", Nature::Bois => "Les bois", Nature::Marais => "Le marais", Nature::Col => "Les cols" }.into()
    }
    /// Le bord du plan où se trouve cette case, s'il y en a un.
    fn au_bout((x, y): Case) -> Option<(i32, i32)> { if x <= 1 { Some((-1, 0)) } else if x >= COTE - 2 { Some((1, 0)) } else if y <= 1 { Some((0, -1)) } else if y >= COTE - 2 { Some((0, 1)) } else { None } }

    /// On marche jusqu'au bout de l'herbe, là où il n'y a ni route ni poteau.
    pub(super) fn sortir_du_chemin(&mut self, i: usize, ici: Case, but: Case) {
        if self.captif.is_some() || self.bataille.is_some() || self.duel.is_some() || self.lice.is_some() { return; }
        let Some(d) = Self::au_bout(ici).filter(|&d| Self::au_bout(but) == Some(d)) else { return };
        if let Some(h) = self.hors { return self.poursuivre(i, h, d); }
        let l = |l: Lid| (self.w.lieux[l].x, self.w.lieux[l].y);
        let (x, y) = match self.route { None => l(self.lieu), Some((a, b)) => ((l(a).0 + l(b).0) / 2, (l(a).1 + l(b).1) / 2) };
        let (px, py) = pan(x, y);
        // Le premier coin de pays sans chemin, de ce côté-là.
        let ou = (-5..=5).flat_map(|i| (-5..=5).map(move |j| (i, j))).filter(|&(i, j)| i * d.0 + j * d.1 > 0).map(|(i, j)| ((i, j), (px + i, py + j)))
            .filter(|&(_, p)| self.w.sans_chemin(p) && !self.w.au_bout_du_monde(p)).min_by_key(|&((i, j), _)| (i * i + j * j, i, j)).map(|x| x.1);
        let Some(ou) = ou else { return self.faire_demi_tour(i, d, false) };
        self.s_enfoncer(Hors { ou, perdu: false }, d, ici);
        let t = match self.w.nature(ou) { Nature::Bois => "Tu quittes le chemin. Dix pas, et tu ne le vois plus.",
            Nature::Marais => "Tu quittes le chemin. Le sol bouge un peu, sous les bottes.", Nature::Col => "Tu quittes le chemin. Ça monte, et rien ne dit jusqu'où.",
            Nature::Lande => "Tu quittes le chemin. De l'herbe, du vent, et rien pour s'abriter." };
        self.noter(t.into());
    }
    fn faire_demi_tour(&mut self, i: usize, d: (i32, i32), fin: bool) {
        self.corps[i].chemin.clear();
        let c = self.case(i);
        let c = self.plan.entree((c.0 - 4 * d.0, c.1 - 4 * d.1));
        (self.corps[i].x, self.corps[i].y) = Self::repere(self.moi, c);
        self.noter(if fin { "Plus loin, personne n'a jamais donné de nom à rien. Tu fais demi-tour." } else { "Un ravin, puis des ronces plus hautes que toi. Par là, on ne passe pas." }.into());
    }

    /// Un pan de plus, dans la direction où l'on croit aller.
    fn poursuivre(&mut self, i: usize, h: Hors, d: (i32, i32)) {
        let nuit = !(6..20).contains(&self.heure().0);
        let trouble = self.visibilite() < 60;
        let n = self.w.egarement(self.moi, h.ou) + if nuit { 22 } else { 0 } + if trouble { 30 } else { 0 } - if self.explores.contains(&h.ou) { 14 } else { 0 };
        let (mut cap, mut perdu) = (d, h.perdu);
        if self.alea.pct(n) {
            // On tourne sans le savoir : personne ne nous le dira.
            let k = SENS.iter().position(|&s| s == d).unwrap();
            cap = SENS[(k + if self.alea.pct(50) { 1 } else { 3 }) % 4];
            perdu = true;
        } else if perdu && !nuit && !trouble && self.alea.pct(22) {
            perdu = false;
        }
        let vers = (h.ou.0 + cap.0, h.ou.1 + cap.1);
        if self.w.au_bout_du_monde(vers) { return self.faire_demi_tour(i, d, true); }
        let ici = self.case(i);
        if let Some(l) = self.w.lieu_dans(vers) { return self.arriver_par_les_champs(l, d, ici); }
        if let Some((a, b)) = self.w.route_dans(vers) { return self.deboucher(a, b, vers, d, ici); }
        self.s_enfoncer(Hors { ou: vers, perdu }, d, ici);
        self.noter(if h.perdu && !perdu { "Une trouée, et le soleil là où il doit être. Tu sais de nouveau où tu es." } else if perdu { "Tu es passé par ici. Ou par un endroit qui lui ressemble." } else {
            match self.w.nature(vers) { Nature::Bois => "Les arbres se ressemblent.",
                Nature::Marais => "De l'eau noire, des roseaux, et un oiseau qui ne chante qu'une note.", Nature::Col => "Des pierres roulent sous toi, et tombent longtemps.", Nature::Lande => "Rien devant, rien derrière. Le vent a la place." }
        }.replace("passé", if self.w.femme(self.moi) { "passée" } else { "passé" }));
    }

    /// Le bord d'en face, à la même hauteur.
    fn en_face(d: (i32, i32), (x, y): Case) -> Case { match d { (1, 0) => (6, y), (-1, 0) => (COTE - 7, y), (0, 1) => (x, 6), _ => (x, COTE - 7) } }
    fn poser_au_bord(&mut self, avec: Vec<Corps>, c: Case) {
        let c = self.plan.entree(c);
        for mut k in avec {
            if !self.w.vivant(k.qui) { continue; }
            (k.x, k.y) = Self::repere(k.qui, c);
            k.pause = 0;
            let i = self.corps.partition_point(|x| x.qui < k.qui);
            self.corps.insert(i, k);
        }
    }

    fn s_enfoncer(&mut self, h: Hors, d: (i32, i32), ici: Case) {
        let (mut avec, suiveurs) = self.quitter();
        // Peu de gens suivent quelqu'un là-dedans.
        let suivi = !suiveurs.is_empty() && self.alea.pct(if self.w.nature(h.ou) == Nature::Lande { 60 } else { 30 });
        self.passer_des_heures(1, &mut avec);
        let autre = (0..self.w.lieux.len()).filter(|&l| l != self.lieu && self.w.lieux[l].hameau.is_none()).min_by_key(|&l| { let (x, y) = crate::sim::sauvage::centre(h.ou); ((self.w.lieux[l].x - x).pow(2) + (self.w.lieux[l].y - y).pow(2), l) }).unwrap();
        self.hors = Some(h);
        self.route = Some((self.lieu, autre));
        self.plan = Plan::sauvage(&self.w, h.ou, self.lieu, autre);
        self.scene += 1;
        if !h.perdu { self.explores.insert(h.ou); }
        self.poser_au_bord(avec, Self::en_face(d, ici));
        self.voir_ce_qui_est_la(h.ou);
        if suivi {
            for p in suiveurs { if self.w.vivant(p) { let s = self.plan.entree(Self::en_face(d, ici)); self.placer_sur(p, (s.0 - 3 * d.0, s.1 - 3 * d.1)); let i = self.indice(p).unwrap(); self.engager(i, self.moi, false); } }
            self.alerte = self.tic;
            return self.noter("Des branches cassent derrière toi. On te suit jusqu'ici.".into());
        }
        if !suiveurs.is_empty() { self.noter("Derrière, on s'arrête à la lisière. On ne te suit pas là-dedans.".into()); }
        self.croiser_dans_les_bois(h.ou, autre);
    }
    fn voir_ce_qui_est_la(&mut self, ou: Pan) {
        self.curiosites.clear();
        let au = |c: Case| (c.0 * CASE + CASE / 2, c.1 * CASE + CASE / 2);
        if let (Some(m), Some(c)) = (self.w.merveille(ou), self.plan.curieux) { let (x, y) = au(c); self.curiosites.push(Curiosite { quoi: Reste::Endroit(m), x, y, vue: false }); }
        if let (Some(p), Some(c)) = (self.w.perdus.iter().find(|p| p.ou == ou && p.trouve.is_none()).map(|p| p.qui), self.plan.restes) { let (x, y) = au(c); self.curiosites.push(Curiosite { quoi: Reste::Mort(p), x, y, vue: false }); }
    }

    fn croiser_dans_les_bois(&mut self, ou: Pan, autre: Lid) {
        let c = self.plan.entree((CENTRE.0 + self.alea.i32(-14, 14), CENTRE.1 + self.alea.i32(-14, 14)));
        let l = if self.alea.pct(50) { self.lieu } else { autre };
        // Quelqu'un d'autre a voulu couper au plus court.
        if self.escorte.is_none() && self.alea.pct(9) {
            if let Some(q) = self.par_ici(l) {
                self.placer_sur(q, c);
                let i = self.indice(q).unwrap();
                (self.corps[i].pause, self.corps[i].fait) = (self.tic + JOUR, Fait::Attend);
                self.egare = Some((self.scene, q));
                return self.noter("Une voix, entre les arbres. Quelqu'un appelle, sans y croire.".into());
            }
        }
        if self.croiser_des_betes(self.lieu, autre, c) { return; }
        match self.alea.entre(0, 99) {
            0..14 if self.w.nature(ou) != Nature::Marais => self.piller(l, Some(c)),
            14..55 => self.croiser_des_cerfs(l, c),
            _ => {}
        }
    }
    fn par_ici(&mut self, l: Lid) -> Option<Pid> {
        let v: Vec<Pid> = self.w.par_lieu[l].iter().copied().filter(|&p| self.w.disponible(p) && self.w.age(p) < 65 && self.w.personnes[p].maison.is_none() && !self.guide(p) && self.indice(p).is_none() && !self.absents.contains_key(&p)).collect();
        (!v.is_empty()).then(|| *self.alea.choix(&v))
    }
    /// À celui qui tourne en rond, on peut montrer le chemin, si on le connaît.
    pub(super) fn parler_du_chemin(&self, q: Pid) -> Option<Choses> {
        if self.egare == Some((self.scene, q)) && self.escorte.is_none() { return Some(vec![(if self.w.femme(q) { "la ramener chez elle" } else { "le ramener chez lui" }.into(), 0, Offre::Guider(q))]); }
        // Au village, il y a ceux qui attendent quelqu'un.
        if self.route.is_some() || !self.w.adulte(q) || self.guide(q) || self.w.opinion(q, self.moi) < -20 { return None; }
        let p = self.w.perdus.iter().find(|p| p.trouve.is_none() && self.w.proche(q, p.qui) >= 2 && !self.pistes.contains(&p.ou))?;
        Some(vec![(format!("demander des nouvelles {}", de(&self.w.nom(p.qui))), 0, Offre::Attendu(p.qui))])
    }

    /// On sort des arbres au milieu des champs de quelqu'un.
    fn arriver_par_les_champs(&mut self, l: Lid, d: (i32, i32), ici: Case) {
        let (mut avec, _) = self.quitter();
        self.passer_des_heures(1, &mut avec);
        for c in &avec { if self.w.vivant(c.qui) { self.w.placer(c.qui, l); } }
        self.lieu = l;
        self.peupler();
        self.poser_au_bord(avec, Self::en_face(d, ici));
        let t = Plume::new(&self.w).texte(&format!("Une haie, un chien, de la fumée. Te voilà {}, par le mauvais côté.", crate::sim::al(l)), false);
        self.noter(t);
        self.debarquer();
    }
    /// Une ornière, puis deux : c'est une route.
    fn deboucher(&mut self, a: Lid, b: Lid, ou: Pan, d: (i32, i32), ici: Case) {
        let (mut avec, _) = self.quitter();
        self.passer_des_heures(1, &mut avec);
        let (x, y) = crate::sim::sauvage::centre(ou);
        let loin = |l: Lid| (self.w.lieux[l].x - x).pow(2) + (self.w.lieux[l].y - y).pow(2);
        let (de, vers) = if loin(a) <= loin(b) { (a, b) } else { (b, a) };
        let vers = self.w.etape(de, vers);
        for c in &avec { if self.w.vivant(c.qui) { self.w.placer(c.qui, de); } }
        self.lieu = de;
        self.route = Some((de, vers));
        self.plan = Plan::route(&self.w, de, vers);
        self.dresser_le_camp();
        self.scene += 1;
        self.poser_au_bord(avec, Self::en_face(d, ici));
        let t = Plume::new(&self.w).texte(&format!("Une ornière, puis deux. Tu es sur la route qui va {} {}.", crate::sim::dl(de), crate::sim::al(vers)), false);
        self.noter(t);
        self.deviner_la_ruine();
        self.deviner_la_friche();
    }

    // ---------- S'y arrêter ----------

    pub(super) fn choix_des_bois(&self) -> Choses {
        let mut v: Choses = vec![(match self.pays() { Some(Nature::Bois) => "grimper à un arbre, et chercher une fumée", Some(Nature::Col) => "monter jusqu'à la crête, et regarder", _ => "chercher une butte, et regarder autour" }.into(), 0, Offre::Grimper)];
        if self.plan.premier(Usage::Camp).is_none() { v.push(("tendre une toile, et faire un feu".into(), 0, Offre::Bivouac)); }
        match self.pays() {
            Some(Nature::Col) => v.push(("arracher du minerai à une veine".into(), 0, Offre::Veine)),
            Some(Nature::Bois) => v.push(("monter une meule de charbon, et la veiller".into(), 0, Offre::Meule)),
            _ => {}
        }
        v.extend(self.cueillir());
        v
    }
    /// Une fois par seconde : on s'est arrêté devant quelque chose.
    pub(super) fn devant_une_curiosite(&mut self) {
        let Some(h) = self.hors else { return };
        if self.curiosites.is_empty() || self.comptoir.is_some() || self.mene != self.moi { return; }
        let Some(i) = self.indice(self.moi).filter(|&i| self.corps[i].chemin.is_empty() && self.tranquille(i)) else { return };
        if self.menace().is_some() { return; }
        let ici = self.ou(i);
        let Some(k) = self.curiosites.iter().position(|t| (t.x - ici.0).abs().max((t.y - ici.1).abs()) < CASE * 5 / 2) else { for c in &mut self.curiosites { c.vue = false; } return };
        if std::mem::replace(&mut self.curiosites[k].vue, true) { return; }
        match self.curiosites[k].quoi {
            Reste::Mort(p) => {
                let n = self.w.solde(Bourse::Cache(p));
                let mut v = vec![(format!("ramener chez {} ce qu'il en reste, et son nom", if self.w.femme(p) { "elle" } else { "lui" }), 0, Offre::Emporter(p))];
                if n > 0 { v.push(("prendre la bourse, et ne rien dire à personne".into(), 0, Offre::Depouiller(p))); }
                self.proposer("Quelqu'un, il y a longtemps".into(), format!("Des os, des bottes, une bourse. Sur la boucle de la ceinture, un nom : {}.", self.w.nom(p)), v);
            }
            Reste::Endroit(m) => {
                let neuf = self.w.trouver(self.moi, h.ou, &[]).is_some();
                self.explores.insert(h.ou);
                let nom = self.w.trouvaille(h.ou).map_or(String::new(), |t| t.nom.clone());
                let premier = self.w.trouvaille(h.ou).map_or(self.moi, |t| t.par);
                let quoi = match m {
                    Merveille::Source => "De l'eau sort de la pierre, si claire qu'on ne voit que les cailloux.",
                    Merveille::Grotte => "Une fente dans la roche, assez large pour un homme et son feu. Des bêtes sont peintes au plafond.",
                    Merveille::Pierres => "Des pierres debout, en cercle. L'herbe ne pousse pas au milieu.",
                    Merveille::Arbre => "Un chêne plus vieux que le royaume. Dix familles tiendraient dessous.",
                    Merveille::Epave => "Une charrette couchée, une roue en l'air. Les bœufs ne sont plus là. Le marchand non plus.",
                };
                let mots = format!("{quoi} {}", if neuf { format!("Personne n'en a jamais parlé. Tu lui donnes un nom : {nom}.") } else if premier == self.moi { "Tu connais l'endroit.".into() } else { format!("{} l'a trouvé avant toi.", self.w.nom(premier)) });
                let neuf_ici = !self.touches.contains(&h.ou);
                let mut v: Choses = match m {
                    Merveille::Source => vec![("boire, et laver tes plaies".into(), 0, Offre::Boire)],
                    Merveille::Grotte => vec![("dormir au sec, contre la roche".into(), 0, Offre::Dormir)],
                    Merveille::Pierres => vec![("poser la main sur la plus haute".into(), 0, Offre::Paume)],
                    Merveille::Arbre => vec![("monter jusqu'à la dernière branche".into(), 0, Offre::Grimper)],
                    Merveille::Epave => if neuf_ici { vec![("fouiller sous la bâche".into(), 0, Offre::Bache)] } else { vec![] },
                };
                v.push(("t'asseoir un moment".into(), 0, Offre::Souffle));
                self.proposer(nom, mots, v);
            }
        }
    }

    pub(super) fn vivre_dehors(&mut self, o: Offre) {
        let moi = self.moi;
        match o {
            Offre::Guider(q) => {
                let Some(i) = self.indice(q) else { return };
                self.corps[i].pause = 0;
                self.egare = None;
                let l = self.w.personnes[q].lieu;
                let somme = self.w.personnes[q].or().min(6);
                self.promettre_d_escorter(Escorte { qui: q, de: l, vers: l, somme });
                self.parole = Some((q, format!("« J'ai compté trois fois le même arbre. Chez moi, c'est {}. Je te suis. »", self.w.lieux[l].nom), self.tic));
            }
            Offre::Attendu(p) => {
                let Some(x) = self.w.perdus.iter().find(|x| x.qui == p).copied() else { return };
                self.pistes.insert(x.ou);
                let ((x1, y1), l) = (crate::sim::sauvage::centre(x.ou), &self.w.lieux[self.lieu]);
                let t = format!("« {} est parti{} par là, {}, à travers {}. On n'a jamais su. » Tu fais une croix sur ta carte, au crayon.", self.w.personnes[p].prenom, self.w.e(p), super::cartes::cote(l.x, l.y, x1, y1), self.w.nature(x.ou).nom());
                self.noter(t);
            }
            Offre::Grimper => {
                let Some(h) = self.hors else { return };
                let sur = self.curiosites.iter().any(|c| c.quoi == Reste::Endroit(Merveille::Arbre) && c.vue);
                if !self.laisser_filer_le_temps(HEURE / 4) { return; }
                let n = match self.w.nature(h.ou) { Nature::Col => 85, Nature::Lande => 65, Nature::Bois => 55, Nature::Marais => 35 } * self.visibilite() / 100;
                if !(6..21).contains(&self.heure().0) { return self.noter("Du noir, dans toutes les directions. Il faudra attendre le jour.".into()); }
                if !sur && !self.alea.pct(n) { return self.noter("Des feuilles, du ciel, et d'autres feuilles. Tu redescends avec une manche déchirée.".into()); }
                self.hors = Some(Hors { perdu: false, ..h });
                self.explores.insert(h.ou);
                let (x, y) = crate::sim::sauvage::centre(h.ou);
                let l = (0..self.w.lieux.len()).min_by_key(|&l| ((self.w.lieux[l].x - x).pow(2) + (self.w.lieux[l].y - y).pow(2), l)).unwrap();
                let v = &self.w.lieux[l];
                let ou = super::cartes::cote(x, y, v.x, v.y);
                self.noter(format!("Une fumée, {ou}. {}.", if self.carte.contains_key(&l) { format!("Ce doit être {}", v.nom) } else { "Tu ne sais pas de quel village".into() }));
            }
            Offre::Bivouac => {
                self.plan.camper();
                self.scene += 1;
                for i in 0..self.corps.len() { let c = self.case(i); if !self.plan.sol(c).passe() { if let Some(c) = self.plan.praticable(c) { (self.corps[i].x, self.corps[i].y) = Self::repere(self.corps[i].qui, c); } } self.corps[i].chemin.clear(); }
                self.noter("Une toile, trois piquets, du bois qui veut bien prendre. Pour une nuit, c'est chez toi.".into());
            }
            Offre::Emporter(p) => {
                let Some(k) = self.w.perdus.iter().position(|x| x.qui == p) else { return };
                let n = self.w.ramener_un_mort(moi, k);
                self.curiosites.retain(|c| c.quoi != Reste::Mort(p));
                self.noter(format!("Tu enveloppes les os dans ta couverture. {} rentre à {}, {}.", self.w.nom(p), self.w.lieux[self.w.personnes[p].lieu].nom, if n > 0 { format!("et l'on te laisse sa bourse : {}", pieces(n)) } else { "et quelqu'un pourra fermer la porte".into() }));
            }
            Offre::Depouiller(p) => { let n = self.w.solde(Bourse::Cache(p)); let n = self.w.payer(Bourse::Cache(p), Bourse::Personne(moi), n); self.noter(format!("{}. Les corneilles te regardent partir.", majuscule(&pieces(n)))); }
            Offre::Boire => {
                if !self.laisser_filer_le_temps(HEURE) { return; }
                for p in self.les_miens() {
                    if let Some(i) = self.indice(p) { let s = &mut self.corps[i].sante; s.saigne = 0; s.guerir(25); }
                    if let Some(m) = self.w.malades.iter_mut().find(|m| m.qui == p) { m.forces = (m.forces + 15).min(99); }
                }
                self.noter("Elle est si froide qu'elle fait mal aux dents. Tu te sens lavé jusqu'aux os.".replace("lavé", if self.w.femme(moi) { "lavée" } else { "lavé" }));
            }
            Offre::Paume => {
                let Some(h) = self.hors else { return };
                self.hors = Some(Hors { perdu: false, ..h });
                if self.w.personnes[moi].don != Don::Aucun && self.touches.insert(h.ou) { self.w.donner_des_eclats(moi, 1); return self.noter("La pierre est chaude. Quelque chose s'en détache et tient dans ta main, noir, coupant : un éclat.".into()); }
                self.noter("La pierre est froide, et tournée vers le levant. Ceux qui l'ont dressée savaient où ils étaient. Toi aussi, maintenant.".into());
            }
            Offre::Bache => {
                let Some(h) = self.hors else { return };
                if !self.laisser_filer_le_temps(HEURE / 2) { return; }
                if self.commerce.charge() >= self.portage() { return self.noter("Des ballots entiers, encore ficelés. Et plus une épaule pour les porter.".into()); }
                self.touches.insert(h.ou);
                let d = *self.alea.choix(&Denree::TOUTES);
                let n = self.alea.entre(1, 3).min(self.portage() - self.commerce.charge());
                *self.commerce.cargaison.entry(d).or_insert(0) += n;
                self.noter(format!("Sous la bâche, au sec : {n} ballot{} {}{}.", if n > 1 { "s" } else { "" }, if d.nom().starts_with(['a', 'é', 'h']) { "d'" } else { "de " }, d.nom()));
            }
            Offre::Souffle => { let calme = self.laisser_filer_le_temps(HEURE); if calme { self.noter("Une heure sans que personne n'ait besoin de toi.".into()); } }
            _ => {}
        }
    }
    /// Le temps passe, sauf si quelque chose l'interrompt.
    fn laisser_filer_le_temps(&mut self, tics: u64) -> bool { for _ in 0..tics { self.tic(); if !self.indice(self.moi).is_some_and(|i| self.tranquille(i)) { return false; } } true }
    /// Sous la roche, le vent ne vient pas. Près d'une toile et d'un feu non plus.
    pub(super) fn a_couvert(&self, i: usize) -> bool {
        self.hors.is_some() && (self.curiosites.iter().any(|c| c.quoi == Reste::Endroit(Merveille::Grotte) && self.ecart(i, (c.x, c.y)) < 4 * CASE) || self.plan.premier(Usage::Camp).is_some_and(|b| carre(self.case(i), self.plan.batiments[b].porte) <= 12))
    }
}
