//! Un siège, d'un côté ou de l'autre des pieux : les échelles, le bélier, la galerie, la petite porte des cuisines. Ce qu'il devient quand personne ne joue est dans `sim/murs.rs`.
//!
//! Repères : Les sièges de manoir pendant une guerre (`Siege`, `Voie`) : échelles, bélier, galerie, poterne, faim ; les pieux sont dans `plan.rs` (`Enceinte`). `siege.rs` reste l'assaut d'un seigneur contre un hameau. Aussi : `src/sim/murs.rs`, `jeu/src/murs.rs`.

use super::*;
use crate::sim::{Champ, Motif, GALERIE};

/// Le temps de traverser le pré, les échelles sur l'épaule.
const COURSE: u64 = 12 * TICS_PAR_SECONDE;
/// Ce qu'une porte encaisse avant de céder.
const PORTE: i32 = 160;

/// Par où l'on entre, et si c'est déjà fait. `coups` : ce que le bélier a donné.
#[derive(Clone, Debug)]
pub(super) struct Breche { voie: Voie, quand: u64, coups: i32, ouverte: bool, trous: Vec<Case> }

impl Bulle {
    fn siege_ici(&self) -> Option<&Siege> { self.w.siege_devant(self.lieu).filter(|_| self.route.is_none()) }
    fn assaut_en_cours(&self) -> Option<&Breche> { self.breche.as_ref().filter(|_| self.bataille.as_ref().is_some_and(|b| b.fini.is_none() && matches!(b.champ.motif, Motif::Siege(_)))) }

    // ---------- Pour l'image ----------

    /// Le bélier : où il est, vers quoi il pointe, et s'il frappe.
    pub fn belier(&self) -> Option<(Case, (i32, i32), bool)> {
        let e = self.plan.enceinte.as_ref()?;
        let (g, v) = (e.porte, e.vers);
        if let Some(b) = self.assaut_en_cours().filter(|b| b.voie == Voie::Belier) { return Some(((g.0 + 3 * v.0, g.1 + 3 * v.1), (-v.0, -v.1), !b.ouverte && self.tic > b.quand + COURSE)); }
        let c = self.siege_ici().filter(|s| s.belier).and(self.plan.premier(Usage::Camp))?;
        let c = self.plan.batiments[c].zone;
        Some(((c.x - 3, c.y + 1), (-v.0, -v.1), false))
    }
    /// Les échelles posées contre les pieux, et le sens où l'on y monte.
    pub fn echelles(&self) -> Vec<(Case, (i32, i32))> {
        let (Some(b), Some(e)) = (self.assaut_en_cours().filter(|b| b.voie == Voie::Echelles && self.tic > b.quand + COURSE * 2 / 3), self.plan.enceinte.as_ref()) else { return vec![] };
        b.trous.iter().map(|&c| (c, (-e.vers.0, -e.vers.1))).collect()
    }

    // ---------- Devant ----------

    pub(super) fn devant_les_pieux(&mut self, mots: String) {
        let (w, moi) = (&self.w, self.moi);
        let Some(s) = self.siege_ici().cloned() else { return self.noter("Le camp est vide. On a levé les tentes.".into()) };
        let Some(chef) = w.decideur(s.par) else { return };
        if self.mon_camp() == Some(s.contre) || w.personnes[moi].maison == Some(s.contre) || w.opinion(chef, moi) <= -40 || s.camp == Some(1) {
            return self.noter("Des piques se baissent devant toi. « Retourne d'où tu viens, ou reste, mais couché. »".into());
        }
        let mut v: Choses = vec![("dresser les échelles, à l'aube".into(), 0, Offre::Escalade(Voie::Echelles))];
        if s.belier { v.push(("pousser le bélier jusqu'à la porte, à l'aube".into(), 0, Offre::Escalade(Voie::Belier))); } else { v.push(("abattre un chêne, et lui mettre des roues : une journée".into(), 0, Offre::Charpenter)); }
        if s.sape >= GALERIE { v.push(("mettre le feu aux étais, et monter par le trou".into(), 0, Offre::Escalade(Voie::Sape))); } else { v.push((format!("creuser sous le mur, une journée ({} pieds sur {})", s.sape * 10, GALERIE * 10), 0, Offre::Creuser)); }
        if self.sifflet != Some(w.date) { v.push(("siffler sous la petite porte, cette nuit, et voir qui répond".into(), 0, Offre::Siffler)); }
        v.push(("attendre une journée qu'ils aient plus faim".into(), 0, Offre::Attendre));
        v.push(("t'en aller".into(), 0, Offre::Redescendre));
        let mots = if !mots.is_empty() { mots } else { format!("La maison {} assiège la maison {}. {}", w.nom_maison(s.par), w.nom_maison(s.contre), self.fumees(&s)) };
        self.proposer(format!("Le camp : {}", w.nom(chef)), mots, v);
    }
    /// Ce qu'on devine de leurs vivres, à la fumée des cuisines.
    fn fumees(&self, s: &Siege) -> String {
        match s.vivres { i32::MIN..=0 => "Plus une fumée au-dessus du manoir. Ils n'ont plus rien à cuire.", 1 | 2 => "Une seule fumée au-dessus du manoir, et maigre.", _ => "Ça sent le rôti, là-dedans. Ils le font exprès." }.into()
    }

    // ---------- Derrière ----------

    /// Au manoir, quand on y attend un assaut.
    pub(super) fn porte_des_murs(&self) -> Option<(String, i64, Offre)> { self.siege_ici().map(|_| ("monter sur les murs, et regarder dehors".into(), 0, Offre::Murs)) }

    pub(super) fn derriere_les_pieux(&mut self, mots: String) {
        let w = &self.w;
        let Some(s) = self.siege_ici().cloned() else { return self.noter("Des prés, de l'herbe couchée, plus une tente.".into()) };
        if self.mon_camp() == Some(s.par) || s.camp == Some(0) { return self.noter("On te barre l'escalier. « Toi, on t'a vu en bas, avec eux. »".into()); }
        let mut v: Choses = vec![];
        if s.camp != Some(1) { v.push(("rester, et tenir les murs avec eux".into(), 0, Offre::Tenir)); }
        if s.belier { v.push(("sortir cette nuit, avec une torche et de la graisse, brûler le bélier".into(), 0, Offre::Brider)); }
        if self.commerce.cargaison.get(&Denree::Grain).is_some_and(|&n| n > 0) { v.push(("vider un ballot de grain dans leur cuisine".into(), 0, Offre::Partager)); }
        if s.camp == Some(1) { v.push(("attendre une journée, sur le mur".into(), 0, Offre::Attendre)); }
        v.push((format!("descendre aux cuisines, et tirer le verrou de la petite porte : {}", pieces(crate::sim::POTERNE.min(w.maisons[s.par].or()))), 0, Offre::Verrou));
        v.push(("redescendre".into(), 0, Offre::Redescendre));
        let sacs = match s.vivres { i32::MIN..=0 => "Ici, il n'y a plus rien à manger.".into(), 1 => "Il reste un mois de vivres.".into(), n => format!("Il reste {n} mois de vivres.") };
        let mots = if !mots.is_empty() { mots } else { format!("Des tentes jusqu'au verger, aux couleurs de la maison {}. {sacs} {}", w.nom_maison(s.par), if s.belier { "Ils ont un bélier." } else { "Ils taillent des échelles." }) };
        self.proposer("Sur les murs".into(), mots, v);
    }

    pub(super) fn tenir_un_siege(&mut self, o: Offre) {
        let moi = self.moi;
        if o == Offre::Redescendre { return; }
        if o == Offre::Murs { return self.derriere_les_pieux(String::new()); }
        let Some(s) = self.siege_ici().cloned() else { return self.noter("Il n'y a plus de siège.".into()) };
        let evt = s.evt;
        let encore = |b: &Bulle| b.w.vivant(moi) && b.captif.is_none() && b.siege_ici().is_some_and(|x| x.evt == evt);
        let camper = |b: &mut Bulle, n: usize| if let Some(x) = b.w.siege_mut(evt) { x.camp = Some(n); };
        match o {
            Offre::Tenir => {
                camper(self, 1);
                let e = self.w.decideur(s.contre);
                if let Some(d) = e { self.w.retenir(d, moi, 12, evt, "être resté quand la porte s'est fermée".into()); }
                self.derriere_les_pieux("On te donne une place sur le mur, entre un cuisinier et un neveu. Quand ils monteront, on criera.".into());
            }
            Offre::Attendre => {
                let dehors = s.camp != Some(1);
                if dehors { camper(self, 0); }
                self.passer_des_heures(24, &mut []);
                self.rassasier();
                if !encore(self) { return self.noter("Au matin, le siège est fini.".into()); }
                let s = self.siege_ici().unwrap().clone();
                if s.assaut.is_some() { return; }
                if dehors { let t = format!("On joue aux dés, on graisse les bottes. {}", self.fumees(&s)); self.devant_les_pieux(t) }
                else { self.derriere_les_pieux(format!("Une journée à regarder des tentes. {}", if s.vivres <= 0 { "On a fait bouillir une selle." } else { "On a compté les sacs, encore." })) }
            }
            Offre::Charpenter => {
                camper(self, 0);
                self.passer_des_heures(24, &mut []);
                self.rassasier();
                if !encore(self) { return self.noter("Le chêne est tombé pour rien : au matin, le siège est fini.".into()); }
                self.w.siege_mut(evt).unwrap().belier = true;
                self.devant_les_pieux("Un chêne, huit roues, une peau de bœuf mouillée par-dessus. Quelqu'un lui a peint des yeux.".into());
            }
            Offre::Creuser => {
                camper(self, 0);
                self.passer_des_heures(24, &mut []);
                self.rassasier();
                if !encore(self) { return self.noter("On te sort de la galerie par les pieds : le siège est fini.".into()); }
                if self.w.creuser_sous_les_murs(evt) { return self.devant_les_pieux("Dix pieds de plus. On entend marcher au-dessus.".into()); }
                if let Some(i) = self.indice(moi) { self.corps[i].sante.meurtrir(22); self.corps[i].touche = self.tic; }
                self.devant_les_pieux("Un craquement, puis plus d'air. On te tire par une cheville. Derrière toi, quelqu'un y est resté, et la galerie avec.".into());
            }
            Offre::Siffler => self.siffler(&s),
            Offre::Partager => {
                let Some(n) = self.commerce.cargaison.get_mut(&Denree::Grain) else { return };
                *n -= 1;
                if *n == 0 { self.commerce.cargaison.remove(&Denree::Grain); }
                self.w.siege_mut(evt).unwrap().vivres += 1;
                if let Some(d) = self.w.decideur(s.contre) { self.w.retenir(d, moi, 18, evt, "du grain, pendant le siège".into()); }
                self.derriere_les_pieux("On verse sans en perdre un grain. Un enfant ramasse quand même par terre, au cas où.".into());
            }
            Offre::Brider => {
                camper(self, 1);
                self.passer_des_heures((25 - self.tic % JOUR / HEURE) % 24, &mut []);
                if !encore(self) || self.siege_ici().is_none_or(|x| !x.belier) { return self.noter("Une heure du matin. Le bélier n'est plus là, et eux non plus, peut-être.".into()); }
                let chance = (28 + self.w.savoir(moi, Savoir::Discretion) / 2 + self.w.vigueur(moi) / 4).clamp(15, 88);
                let ok = self.alea.pct(chance);
                self.w.sortir_brider_le_belier(evt, Some((moi, ok)));
                self.pratiquer(moi, Savoir::Discretion, 200);
                if !ok { if let Some(i) = self.indice(moi) { self.corps[i].sante.meurtrir(26); self.corps[i].touche = self.tic; } }
                self.derriere_les_pieux(if ok { "La graisse prend d'un coup. Tu remontes par la corde, les sourcils en moins, et tout le mur crie ton nom." } else { "Un chien t'a senti avant les hommes. Tu rentres à quatre pattes, avec un manche de pique en travers du dos." }.into());
            }
            Offre::Verrou => {
                camper(self, 0);
                self.w.ouvrir_la_poterne(evt, moi);
                self.monter_a_l_assaut(evt, Voie::Poterne, 0);
            }
            Offre::Escalade(v) => {
                camper(self, 0);
                // On monte avec le jour, quand il éblouit ceux d'en face.
                if !(6..18).contains(&self.heure().0) { self.passer_des_heures((31 - self.tic % JOUR / HEURE) % 24, &mut []); }
                if !encore(self) { return self.noter("À l'aube, il n'y a plus de siège.".into()); }
                self.monter_a_l_assaut(evt, v, 0);
            }
            _ => {}
        }
    }

    /// Il y a toujours quelqu'un qui dort mal. Encore faut-il siffler à la bonne fenêtre.
    fn siffler(&mut self, s: &Siege) {
        let moi = self.moi;
        if let Some(x) = self.w.siege_mut(s.evt) { x.camp = Some(0); }
        self.passer_des_heures((26 - self.tic % JOUR / HEURE) % 24, &mut []);
        self.sifflet = Some(self.w.date);
        let Some(x) = self.siege_ici().filter(|x| x.evt == s.evt).cloned() else { return self.noter("Personne ne répond. Il n'y a plus personne.".into()) };
        let w = &self.w;
        let Some(d) = w.decideur(x.contre) else { return };
        let q = w.assieges(&x).into_iter().filter(|&p| p != d && w.disponible(p)).max_by_key(|&p| (w.personnes[p].traits.avidite - w.opinion(p, d) - w.personnes[p].traits.honneur, p));
        let Some(q) = q else { return self.devant_les_pieux("La petite porte est murée. Il n'y a personne derrière.".into()) };
        let t = w.personnes[q].traits;
        let chance = (8 + (t.avidite - t.honneur) / 3 - w.opinion(q, d) / 3 + w.savoir(moi, Savoir::Discretion) / 4 + if x.vivres <= 0 { 20 } else { 0 }).clamp(4, 75);
        if !self.alea.pct(chance) { return self.devant_les_pieux("Tu siffles trois fois. À la troisième, on te vide un seau dessus.".into()); }
        self.w.ouvrir_la_poterne(x.evt, q);
        self.noter(format!("Une chandelle à la fenêtre du bas. {} tire le verrou, et ne te regarde pas.", self.w.nom(q)));
        self.monter_a_l_assaut(x.evt, Voie::Poterne, 0);
    }

    /// Ils montent, et nous sommes sur le mur.
    pub(super) fn attendre_l_escalade(&mut self) {
        if !self.tic.is_multiple_of(TICS_PAR_SECONDE) || self.bataille.is_some() || self.captif.is_some() || self.route.is_some() || !(7..19).contains(&self.heure().0) || self.a_terre(self.moi) { return; }
        let Some((evt, v)) = self.siege_ici().filter(|s| s.camp == Some(1)).and_then(|s| Some((s.evt, s.assaut?.1))) else { return };
        self.w.siege_mut(evt).unwrap().assaut = None;
        self.monter_a_l_assaut(evt, v, 1);
    }

    // ---------- L'assaut ----------

    fn monter_a_l_assaut(&mut self, evt: Eid, voie: Voie, mien: usize) {
        let siens = self.les_miens();
        let Some(champ) = self.w.former_l_assaut(evt, voie, &siens, mien) else { return self.noter("Personne n'a la tête à se battre, ce matin. Ni en haut, ni en bas.".into()) };
        if let Some(d) = self.w.decideur(champ.maisons[1 - mien]) { self.w.retenir(d, self.moi, -25, champ.evt, "un assaut".into()); }
        let n = [champ.camps[0].len(), champ.camps[1].len()];
        self.deployer(champ, siens.clone());
        let trous = self.plan.enceinte.as_ref().map_or(vec![], |e| self.plan.pans(e, voie));
        self.breche = Some(Breche { voie, quand: self.tic, coups: 0, ouverte: false, trous });
        self.garnir_les_murs(&siens);
        self.noter(match (mien, voie) {
            (1, Voie::Belier) => format!("Ils sont {}, et le bélier roule. Quelqu'un te passe une pierre, sans un mot.", n[0]),
            (1, Voie::Sape) => format!("Le sol tremble. Ils sont {} dans le pré, et ils regardent le mur, pas toi.", n[0]),
            (1, _) => format!("« Échelles ! » Ils sont {} à courir dans le pré.", n[0]),
            (_, Voie::Poterne) => format!("La petite porte est ouverte. Ils sont {} là-dedans, la moitié sans bottes.", n[1]),
            (_, Voie::Belier) => "Huit roues qui grincent. Il faut des bras derrière, et un bouclier au-dessus de la tête.".into(),
            (_, Voie::Sape) => "On met le feu aux étais. Tout le monde regarde le mur.".into(),
            (_, Voie::Echelles) => format!("Les échelles sur l'épaule. Ils sont {} en haut, et ils ont eu le temps de monter des pierres.", n[1]),
        });
    }

    /// La porte se ferme. Les uns dedans, les autres dans le pré.
    fn garnir_les_murs(&mut self, siens: &[Pid]) {
        let Some(e) = self.plan.enceinte.clone() else { return };
        self.plan.barrer(&e);
        self.scene += 1;
        let camps = self.bataille.as_ref().unwrap().champ.camps.clone();
        let (g, v) = (e.porte, e.vers);
        let (dedans, dehors) = self.plan.de_part_et_d_autre(&e);
        for (n, cases) in [(0, dehors), (1, dedans)] {
            for (k, &p) in camps[n].iter().enumerate() {
                let c = cases.get(k).or(cases.last()).copied().unwrap_or(g);
                self.placer_sur(p, c);
                let i = self.indice(p).unwrap();
                self.cesser(i);
                let x = &mut self.corps[i];
                (x.fait, x.dedans, x.pause, x.cible) = (Fait::Attend, None, 0, None);
                x.cap = if n == 0 { (-v.0, -v.1) } else { v };
                x.chemin.clear();
                if !siens.contains(&p) { x.degaine = true; }
            }
        }
    }

    /// Tant que le mur tient, on se jette des pierres et des flèches. Vrai si les lignes ne se touchent pas encore.
    pub(super) fn forcer_les_murs(&mut self, lignes: &[Vec<usize>; 2]) -> bool {
        if self.assaut_en_cours().is_none() { return false; }
        let mut b = self.breche.clone().unwrap();
        let Some(e) = self.plan.enceinte.clone().filter(|_| !b.ouverte) else { return false };
        let (g, t) = (e.porte, self.tic - b.quand);
        let pres = lignes[0].iter().filter(|&&i| carre(self.case(i), g) <= 36).count() as i32;
        if b.voie == Voie::Belier && t > COURSE {
            let avant = b.coups;
            b.coups += 2 + 2 * pres.min(6);
            if avant < PORTE / 2 && b.coups >= PORTE / 2 { self.noter("La barre se fend. On y met des bancs, des lits, une charrette.".into()); }
        }
        let cede = match b.voie { Voie::Poterne => t >= 4 * TICS_PAR_SECONDE, Voie::Belier => b.coups >= PORTE, Voie::Echelles | Voie::Sape => t >= COURSE };
        b.ouverte = cede;
        let (voie, trous) = (b.voie, b.trous.clone());
        self.breche = Some(b);
        if cede {
            for &c in &trous { self.plan.poser(c, Sol::Chemin); }
            self.scene += 1;
            for i in lignes.iter().flatten().copied() { if !self.guide(self.corps[i].qui) { self.cesser(i); } }
            self.noter(match voie {
                Voie::Echelles => "Le premier passe par-dessus les pieux. Le deuxième aussi.",
                Voie::Belier => "La porte tombe d'un bloc, avec ses gonds.",
                Voie::Sape => "Le mur s'assoit dans son trou. Un grand silence, de la poussière, puis tout le monde crie.",
                Voie::Poterne => "Le verrou est tiré.",
            }.into());
            return false;
        }
        for &i in &lignes[0] {
            let p = self.corps[i].qui;
            if self.guide(p) || !self.tranquille(i) { continue; }
            if self.jet_de(p) != Jet::Rien {
                let cible = lignes[1].iter().copied().filter(|&j| self.a_portee(i, self.ou(j))).min_by_key(|&j| (self.ecart(i, self.ou(j)), j));
                if let Some(j) = cible { let q = self.corps[j].qui; self.engager(i, q, false); continue; }
            }
            let but = trous.get(p % trous.len().max(1)).copied().unwrap_or(g);
            let but = (but.0 + e.vers.0 * 2, but.1 + e.vers.1 * 2);
            if voie != Voie::Sape && self.corps[i].chemin.is_empty() && carre(self.case(i), but) > 5 { if let Some(c) = self.plan.praticable(but) { self.corps[i].pause = 0; self.diriger(i, c); } }
        }
        // Tout ce qui pèse plus qu'un chat.
        for &j in &lignes[1] {
            let q = self.corps[j].qui;
            if self.jet_de(q) != Jet::Rien && !self.guide(q) && self.tranquille(j) {
                let cible = lignes[0].iter().copied().filter(|&i| self.a_portee(j, self.ou(i))).min_by_key(|&i| (self.ecart(j, self.ou(i)), i));
                if let Some(i) = cible { let p = self.corps[i].qui; self.engager(j, p, false); continue; }
            }
            if !self.alea.pct(14) { continue; }
            let cibles: Vec<usize> = lignes[0].iter().copied().filter(|&i| self.debout(i) && self.ecart(j, self.ou(i)) < 8 * CASE).collect();
            if cibles.is_empty() { continue; }
            let (i, m, n) = (*self.alea.choix(&cibles), self.membre_au_hasard(), self.alea.i32(5, 13));
            self.blesser(j, i, m, n, false, false);
        }
        true
    }

    /// Ce qu'on se partage quand le mur est tombé, ou quand il a tenu.
    pub(super) fn apres_l_assaut(&mut self, champ: &Champ, gagne: bool) {
        self.breche = None;
        if !gagne { return; }
        let m = champ.maisons[champ.mien];
        let n = self.w.payer(Bourse::Maison(m), Bourse::Personne(self.moi), if champ.mien == 0 { 18 } else { 12 });
        if let Some(d) = self.w.decideur(m) { self.w.retenir(d, self.moi, 26, champ.evt, if champ.mien == 0 { "un mur pris ensemble" } else { "un mur tenu ensemble" }.into()); }
        self.noter(match champ.mien { 0 => format!("On retourne les matelas. On te met {} dans la main, encore chaudes de celle d'un autre.", pieces(n)), _ => format!("Le mur est toujours là. On te donne {}, et la meilleure part de ce qui reste à manger.", pieces(n)) });
    }
}
