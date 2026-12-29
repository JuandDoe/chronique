//! La foire vue de près : des étals sur la place, des gens de partout, une fosse de sciure, une piste, des doigts agiles. Ce qui s'y passe sans le joueur est dans `sim/foires.rs`.
//!
//! Repères : La foire de l'année (`Foire`, `foire_ici()`) : lutte, course, bourses coupées, cadeaux, ennemis qui se croisent ; les gens venus d'ailleurs pour la journée (`Cohue`). Aussi : `src/sim/foires.rs`, `jeu/src/foire.rs`.

use super::*;
use crate::sim::PRIX;

/// Ceux qui sont venus d'ailleurs, le temps d'une journée. `lisse` : l'heure où quelqu'un s'intéressera à notre bourse.
#[derive(Clone, Debug)]
pub(super) struct Cohue { evt: Eid, gens: Vec<Pid>, lisse: u64 }

/// Un combat dans la sciure. `air` : ce que son corps annonce, et `faux` s'il ment.
#[derive(Clone, Debug)]
pub(super) struct Empoignade { contre: Vec<Pid>, moi: i32, lui: i32, air: u8, faux: bool }

/// Quatre morceaux de piste. `avance` : en longueurs ; `souffle` : ce que le cheval a encore.
#[derive(Clone, Copy, Debug)]
pub(super) struct Galop { contre: Pid, bout: u8, avance: i32, souffle: i32 }

const PISTE: [&str; 4] = ["Tout droit, le long des champs. Le vent dans les dents.", "Le tournant du puits. Des gens de chaque côté, et pas de barrière.", "La ruelle : deux chevaux de front, pas trois.", "La dernière ligne. Vos bottes se touchent."];

impl Bulle {
    /// La foire se tient-elle là où nous sommes, à cette heure ?
    pub fn foire_ouverte(&self) -> bool { self.route.is_none() && (7..20).contains(&self.heure().0) && self.w.foire_ici(self.lieu) }
    /// Venu d'ailleurs, et pas encore reparti.
    pub(super) fn forain(&self, p: Pid) -> bool { self.cohue.as_ref().is_some_and(|c| c.gens.contains(&p)) && self.foire_ouverte() }

    /// Une fois par seconde.
    pub(super) fn tenir_la_foire(&mut self) {
        if !self.tic.is_multiple_of(TICS_PAR_SECONDE) || self.bataille.is_some() { return; }
        if !self.foire_ouverte() { if self.cohue.is_some() && self.route.is_none() { self.cohue = None; (self.lutte, self.galop) = (None, None); } return; }
        let f = self.w.foire.unwrap();
        if self.cohue.as_ref().is_none_or(|c| c.evt != f.evt) { return self.ouvrir_la_foire(f.evt); }
        if self.cohue.as_ref().unwrap().lisse == self.tic / HEURE { self.cohue.as_mut().unwrap().lisse = 0; self.se_faire_lisser(f.evt); }
    }

    fn ouvrir_la_foire(&mut self, evt: Eid) {
        let (w, moi, l) = (&self.w, self.moi, self.lieu);
        let libre = |p: Pid| !self.guide(p) && self.indice(p).is_none() && w.personnes[p].lieu != l && !self.absents.contains_key(&p);
        // Les ennemis d'abord, de si loin qu'ils viennent.
        let mut gens: Vec<Pid> = w.vivants.iter().copied().filter(|&p| w.disponible(p) && !w.malade(p) && w.opinion(p, moi) <= -45 && libre(p)).collect();
        gens.sort_by_key(|&p| (w.opinion(p, moi), p));
        gens.truncate(5);
        let mut autres: Vec<Pid> = w.forains(l).into_iter().filter(|&p| libre(p) && !gens.contains(&p)).collect();
        autres.sort_by_key(|&p| (std::cmp::Reverse(w.opinion(p, moi).abs() / 10 + (w.personnes[p].metier == Metier::Marchand) as i32 * 4 + w.vigueur(p) / 25 + (p as u64 ^ evt as u64).wrapping_mul(2654435761).rem_euclid(9) as i32), p));
        gens.extend(autres.into_iter().take(14));
        for &p in &gens {
            let c = self.au_hasard(self.plan.place);
            self.placer_sur(p, c);
            let i = self.indice(p).unwrap();
            (self.corps[i].fait, self.corps[i].dedans, self.corps[i].cible, self.corps[i].pause) = (Fait::Flane, None, None, 0);
        }
        let lisse = self.alea.entre(10, 17) as u64 + self.tic / JOUR * 24;
        self.cohue = Some(Cohue { evt, gens, lisse });
        self.noter("C'est la foire. Des étals jusqu'au puits, une fosse de sciure, des chevaux qui piaffent, et des visages qu'on ne pensait pas revoir.".into());
    }

    // ---------- Les étals ----------

    pub(super) fn faire_la_foire(&mut self, mots: String) {
        if !self.foire_ouverte() { return self.noter("On plie les étals. Un chien finit une saucisse.".into()); }
        let (w, moi) = (&self.w, self.moi);
        let f = w.foire.unwrap();
        let mut v: Choses = vec![];
        if !f.lutte { v.push(("descendre dans la sciure, et lutter".into(), 2, Offre::Sciure)); }
        if !f.course && w.bete_de(moi, Betail::Cheval).is_some() { v.push(("inscrire ton cheval à la course".into(), 2, Offre::Course)); }
        // On ne trouve pas la même chose tous les ans.
        for k in 0..3u8 {
            if (f.evt as u64 + k as u64).is_multiple_of(3) { continue; }
            v.push(match k {
                0 => ("une thériaque de Venise, noire comme du goudron, qui guérit de tout".into(), 20, Offre::Theriaque),
                1 => ("une cotte de mailles à moitié prix, avec un trou qu'on ne t'explique pas".into(), 40, Offre::Cotte),
                _ => ("quelque chose de joli, venu de loin, à offrir".into(), 8, Offre::Joli),
            });
        }
        v.push(("te promener près d'une bourse bien pleine, un couteau dans la manche".into(), 0, Offre::Couteau));
        v.push(("regarder qui est venu".into(), 0, Offre::Visages));
        v.push(("passer ton chemin".into(), 0, Offre::Etals(false)));
        let mots = if mots.is_empty() { "On crie, on goûte, on marchande. Quelqu'un vend des dents de saint au détail.".into() } else { mots };
        self.proposer("La foire".into(), mots, v);
    }

    pub(super) fn flaner(&mut self, o: Offre) {
        let moi = self.moi;
        let evt = self.w.foire.map_or(0, |f| f.evt);
        match o {
            Offre::Theriaque => {
                if let Some(i) = self.indice(moi) { self.corps[i].sante.guerir(60); self.corps[i].sante.saigne = 0; }
                self.faire_la_foire("Cela a un goût de vipère et de réglisse. Une heure après, tu ne sens plus rien, et c'est bien ce qu'on voulait.".into());
            }
            Offre::Cotte => {
                let Some(i) = self.indice(moi) else { return };
                // Elle a déjà servi, et l'autre n'en est pas revenu.
                if let Some(v) = self.endosser(i, EnSac { quoi: Objet::Armure(Morceau::Torse, Armure::Mailles), etat: 60 }) { self.ranger_use(v); }
                self.faire_la_foire("Le trou est juste sous le cœur. Tu le recoudras.".into());
            }
            Offre::Joli => {
                let w = &self.w;
                let mut v: Vec<Pid> = self.corps.iter().map(|c| c.qui).filter(|&q| q != moi && w.adulte(q) && w.vivant(q) && w.captif(q).is_none()).collect();
                v.sort_by_key(|&q| (std::cmp::Reverse((w.proche(q, moi), w.opinion(moi, q).max(w.opinion(q, moi)))), q));
                let v = v.into_iter().take(6).map(|q| (format!("pour {}", w.nom(q)), 0, Offre::Offrir(q))).collect();
                self.proposer("Quelque chose de joli".into(), "On te l'emballe dans une feuille de chou. C'est pour qui ?".into(), v);
            }
            Offre::Offrir(q) => {
                let x = self.w.rapporter_de_la_foire(moi, q, self.lieu, evt);
                self.parole = Some((q, "« Pour moi ? »".into(), self.tic));
                self.noter(format!("{} : {} le tourne longtemps entre ses doigts.", majuscule(&x), self.w.nom(q)));
            }
            Offre::Visages => {
                let w = &self.w;
                let mut v: Vec<(i32, Pid)> = self.cohue.iter().flat_map(|c| &c.gens).filter(|&&p| self.indice(p).is_some()).map(|&p| (w.opinion(p, moi), p)).collect();
                v.sort_unstable();
                let noms = |v: Vec<Pid>| v.iter().map(|&p| Plume::new(w).texte(&format!("{} {}", crate::sim::tp(p), crate::sim::dl(w.personnes[p].lieu)), false)).collect::<Vec<_>>().join(", ");
                let mal: Vec<Pid> = v.iter().filter(|x| x.0 <= -30).take(4).map(|x| x.1).collect();
                let bien: Vec<Pid> = v.iter().rev().filter(|x| x.0 >= 15).take(4).map(|x| x.1).collect();
                let mut t = format!("Ils sont {} à être venus d'ailleurs.", v.len());
                if !mal.is_empty() { t.push_str(&format!(" Tu baisses la tête devant {}.", noms(mal))); }
                if !bien.is_empty() { t.push_str(&format!(" On te salue de loin : {}.", noms(bien))); }
                self.faire_la_foire(t);
            }
            Offre::Couteau => self.couper_une_bourse(evt),
            Offre::Etals(true) => self.faire_la_foire(String::new()),
            Offre::Sciure => self.descendre_dans_la_sciure(),
            Offre::Empoigner(k) => self.empoigner(k),
            Offre::Course => self.prendre_le_depart(),
            Offre::Rene(k) => self.galoper(k),
            _ => {}
        }
    }

    // ---------- Les bourses ----------

    fn couper_une_bourse(&mut self, evt: Eid) {
        let (moi, l) = (self.moi, self.lieu);
        let w = &self.w;
        let q = self.corps.iter().filter(|c| !self.guide(c.qui) && c.dedans.is_none() && c.sante.sonne == 0 && w.adulte(c.qui) && w.personnes[c.qui].or() >= 4 && w.proche(c.qui, moi) < 2).map(|c| c.qui).max_by_key(|&q| (w.personnes[q].or(), q));
        let Some(q) = q else { return self.faire_la_foire("Des bourses plates, partout. On a déjà tout dépensé.".into()) };
        let chance = (30 + w.savoir(moi, Savoir::Discretion) / 2 + w.personnes[moi].traits.ruse / 4 - w.personnes[q].traits.ruse / 5).clamp(10, 90);
        let ok = self.alea.pct(chance);
        let (e, n) = self.w.couper_une_bourse(moi, q, l, evt, ok);
        self.pratiquer(moi, Savoir::Discretion, 90);
        if ok { return self.faire_la_foire(format!("Un coup de lame, un poids dans ta manche : {}. {} rit encore à la même plaisanterie.", pieces(n), self.w.nom(q))); }
        self.noter(format!("Une main se referme sur ton poignet. {} ne rit plus. « Au voleur ! »", self.w.nom(q)));
        self.commettre(e, 6);
        self.donner_l_alarme(e);
    }
    /// Nous aussi, nous avons une bourse.
    fn se_faire_lisser(&mut self, evt: Eid) {
        let (moi, l) = (self.moi, self.lieu);
        let w = &self.w;
        if w.personnes[moi].or() < 5 || self.captif.is_some() || self.a_terre(moi) || self.indice(moi).is_none_or(|i| self.corps[i].dedans.is_some()) { return; }
        let p = self.corps.iter().map(|c| c.qui).filter(|&p| w.disponible(p) && !self.guide(p) && w.personnes[p].maison.is_none() && w.personnes[p].traits.honneur < 50 && w.proche(p, moi) < 2).max_by_key(|&p| (w.personnes[p].traits.ruse, p));
        let Some(p) = p.filter(|&p| w.personnes[p].traits.ruse > 45) else { return };
        let ok = !self.alea.pct((20 + w.savoir(moi, Savoir::Discretion) / 2 + w.personnes[moi].traits.ruse / 4).min(85));
        let (_, n) = self.w.couper_une_bourse(p, moi, l, evt, ok);
        if ok { return self.noter(format!("Quelqu'un te bouscule, et s'excuse. Quand tu cherches ta bourse, il y manque {}.", pieces(n))); }
        self.noter(format!("Des doigts dans ton sac. Tu attrapes un poignet ; au bout du poignet, il y a {}.", self.w.nom(p)));
        if let Some(j) = self.indice(p) { self.fuir(j); }
    }

    // ---------- La sciure ----------

    fn descendre_dans_la_sciure(&mut self) {
        let (w, moi) = (&self.w, self.moi);
        let mut v: Vec<Pid> = self.corps.iter().enumerate().filter(|(i, c)| c.qui != moi && !self.guide(c.qui) && self.tranquille(*i) && w.disponible(c.qui) && w.age(c.qui) < 50 && !c.sante.mal_en_point()).map(|(_, c)| c.qui).collect();
        v.sort_by_key(|&q| (std::cmp::Reverse(w.vigueur(q)), q));
        v.truncate(3);
        if v.is_empty() { return self.faire_la_foire("Personne d'autre ne veut se salir. On te rend tes pièces en soupirant.".into()); }
        // Le plus fort attend en dernier.
        v.reverse();
        let (air, faux) = self.lire_son_corps(v[0]);
        self.lutte = Some(Empoignade { contre: v, moi: 0, lui: 0, air, faux });
        self.se_faire_face("On ôte ses bottes, on crache dans ses mains.".into());
    }
    /// Un corps parle avant de bouger. Les malins lui font dire n'importe quoi.
    fn lire_son_corps(&mut self, q: Pid) -> (u8, bool) { let ruse = self.w.personnes[q].traits.ruse; (self.alea.i32(0, 2) as u8, self.alea.pct(ruse / 4)) }

    fn se_faire_face(&mut self, avant: String) {
        let Some(p) = self.lutte.clone() else { return };
        let vu = if p.faux { (p.air + 1) % 3 } else { p.air };
        let air = match vu { 0 => "Sa tête rentre dans ses épaules.", 1 => "Son poids passe sur l'arrière.", _ => "Ses yeux descendent vers tes chevilles." };
        let q = p.contre[0];
        self.proposer(format!("Dans la sciure, face à {}", self.w.nom(q)), format!("{avant} {} à {}. {air}", p.moi, p.lui).trim().into(), vec![
            ("charger, l'épaule en avant".into(), 0, Offre::Empoigner(0)),
            ("céder d'un pas, et le laisser tomber tout seul".into(), 0, Offre::Empoigner(1)),
            ("crocheter sa jambe d'appui".into(), 0, Offre::Empoigner(2)),
        ]);
    }
    /// Il charge : on cède. Il attend : on crochète. Il crochète : on charge.
    fn empoigner(&mut self, k: u8) {
        let Some(mut p) = self.lutte.take().filter(|_| self.foire_ouverte()) else { return };
        let (q, moi, l) = (p.contre[0], self.moi, self.lieu);
        if !self.w.vivant(q) || self.indice(q).is_none() { return self.faire_la_foire("Ton adversaire a été appelé ailleurs. La sciure retombe.".into()); }
        let force = self.w.vigueur(moi) - self.w.vigueur(q) + self.alea.i32(-35, 35);
        let bon = (p.air + 1) % 3;
        let mots = if k == bon && force > -60 { p.moi += 1; ["Ses pieds quittent le sol. Pas les tiens.", "Il ne trouve que l'air, et l'air ne le retient pas.", "Sa jambe s'en va. Le reste suit."][k as usize] }
            else if k == p.air { if force > 12 { p.moi += 1; "Vous avez eu la même idée. Tu l'as eue plus fort." } else if force < -12 { p.lui += 1; "Vous avez eu la même idée. La tienne pesait moins lourd." } else { "Vous restez accrochés, front contre front, à souffler comme des bœufs." } }
            else if force > 45 { "Tu glisses, tu te rattrapes. On siffle." } else { p.lui += 1; "Le ciel, puis la sciure, dans cet ordre." };
        let f = self.w.foire.unwrap();
        if p.lui >= 2 {
            if let Some(i) = self.indice(moi) { self.corps[i].sante.meurtrir(6); }
            self.w.foire = Some(Foire { lutte: true, ..f });
            let dernier = *p.contre.last().unwrap();
            // Celui qui nous a battus ira au bout, ou presque.
            let g = if self.w.vigueur(q) + 10 >= self.w.vigueur(dernier) { q } else { dernier };
            self.w.gagner_a_la_lutte(g, moi, l, f.evt);
            return self.faire_la_foire(format!("{mots} Deux fois sur le dos. {} t'aide à te relever, ou fait semblant.", self.w.nom(q)));
        }
        if p.moi >= 2 {
            if p.contre.len() == 1 {
                self.w.foire = Some(Foire { lutte: true, ..f });
                self.w.gagner_a_la_lutte(moi, q, l, f.evt);
                return self.faire_la_foire(format!("{mots} Il n'y a plus personne en face. On te porte jusqu'au puits, et on te compte {}.", pieces(PRIX)));
            }
            p.contre.remove(0);
            (p.moi, p.lui) = (0, 0);
        }
        (p.air, p.faux) = self.lire_son_corps(p.contre[0]);
        self.lutte = Some(p);
        self.se_faire_face(mots.into());
    }

    // ---------- La course ----------

    fn prendre_le_depart(&mut self) {
        let (w, moi) = (&self.w, self.moi);
        let q = self.corps.iter().map(|c| c.qui).filter(|&q| q != moi && !self.guide(q) && w.disponible(q) && w.age(q) < 60).max_by_key(|&q| (w.bete_de(q, Betail::Cheval).is_some(), w.personnes[q].traits.ruse, q));
        let Some(contre) = q else { return self.faire_la_foire("Un seul cheval ne fait pas une course.".into()) };
        self.galop = Some(Galop { contre, bout: 0, avance: 0, souffle: 5 });
        self.mener_la_course("Un chiffon tombe.".into());
    }
    fn mener_la_course(&mut self, avant: String) {
        let Some(g) = self.galop else { return };
        let ou = match g.avance { 3.. => "Tu es loin devant.", 1 | 2 => "Tu es devant, d'une tête.", 0 => "Vous êtes botte à botte.", -2 | -1 => "Tu manges sa poussière.", _ => "Tu ne vois plus que des croupes." };
        let souffle = match g.souffle { 4.. => "Ton cheval en veut encore.", 2 | 3 => "Il commence à blanchir au mors.", _ => "Il souffle comme une forge." };
        self.proposer(format!("La course, contre {}", self.w.nom(g.contre)), format!("{avant} {} {ou} {souffle}", PISTE[g.bout as usize]).trim().into(), vec![
            ("le laisser respirer".into(), 0, Offre::Rene(0)),
            ("lui demander tout".into(), 0, Offre::Rene(1)),
            ("couper au plus court".into(), 0, Offre::Rene(2)),
            ("envoyer ta botte dans les côtes d'à côté".into(), 0, Offre::Rene(3)),
        ]);
    }
    fn galoper(&mut self, k: u8) {
        let Some(mut g) = self.galop.take().filter(|_| self.foire_ouverte()) else { return };
        let (moi, l) = (self.moi, self.lieu);
        let f = self.w.foire.unwrap();
        // Lui aussi, il court.
        let lui = 1 + self.alea.pct(35 + self.w.personnes[g.contre].traits.ruse / 4) as i32;
        let (gain, mots): (i32, &str) = match k {
            0 => { g.souffle += 2; (0, "Tu rends la main. Il allonge tout seul.") }
            1 if g.souffle >= 2 => { g.souffle -= 2; if g.bout == 1 && self.alea.pct(35) { return self.vider_les_etriers(f); } (3, "Il s'aplatit, et le monde avec.") }
            1 => (0, "Tu demandes. Il n'y a plus rien."),
            2 if g.bout == 1 || g.bout == 2 => { if self.alea.pct(28) { return self.vider_les_etriers(f); } g.souffle -= 1; (4, "Une charrette, un cri, un saut. Personne n'est mort.") }
            2 => (1, "Il n'y a rien à couper, dans une ligne droite."),
            _ => {
                if self.alea.pct(38) {
                    self.w.foire = Some(Foire { course: true, ..f });
                    let e = self.w.gagner_la_course(g.contre, moi, l, f.evt);
                    self.w.reputer(moi, Renom::Parjure, 18, e);
                    return self.faire_la_foire("Tout le monde a vu ta botte. On te fait descendre, et l'on ne te rend pas tes pièces.".into());
                }
                (3, "Quelque chose craque, et ce n'est pas toi. Personne ne regardait.")
            }
        };
        g.avance += gain - lui;
        g.bout += 1;
        if g.bout < 4 { self.galop = Some(g); return self.mener_la_course(mots.into()); }
        self.w.foire = Some(Foire { course: true, ..f });
        if g.avance >= 0 { self.w.gagner_la_course(moi, g.contre, l, f.evt); self.faire_la_foire(format!("{mots} Une encolure. On hurle un nom, et c'est celui de ton cheval. {} pour toi.", majuscule(&pieces(PRIX)))); }
        else { self.w.gagner_la_course(g.contre, moi, l, f.evt); self.faire_la_foire(format!("{mots} Trop tard. {} lève déjà les bras.", self.w.nom(g.contre))); }
    }
    fn vider_les_etriers(&mut self, f: Foire) {
        let contre = self.corps.iter().map(|c| c.qui).filter(|&q| q != self.moi && !self.guide(q) && self.w.disponible(q)).max_by_key(|&q| (self.w.bete_de(q, Betail::Cheval).is_some(), q));
        if let Some(i) = self.indice(self.moi) { self.corps[i].sante.meurtrir(18); self.corps[i].touche = self.tic; }
        self.w.foire = Some(Foire { course: true, ..f });
        if let Some(q) = contre { self.w.gagner_la_course(q, self.moi, self.lieu, f.evt); }
        self.noter("Le puits, le ciel, le puits. Ton cheval finit la course sans toi, et pas dernier.".into());
    }
}
