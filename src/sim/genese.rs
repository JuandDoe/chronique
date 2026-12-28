//! La création du monde, et l'arrivée du joueur.

use super::*;
use crate::alea::Alea;
use crate::noms;
use std::collections::BTreeMap;

pub fn creer(cfg: Config) -> Monde {
    let alea = Alea::new(cfg.graine);
    let mut w = Monde {
        verbe: Alea::new(cfg.graine ^ 0x7E47E5), dits: Default::default(), nb_maisons: 5,
        cfg, alea, date: AN_DEBUT * 12, joues: 0, personnes: vec![], vivants: vec![], par_lieu: vec![], par_maison: vec![],
        idx_rumeurs: Default::default(), suspects: Default::default(), contestes: Default::default(), familles: vec![],
        maisons: vec![], lieux: vec![], evts: vec![], rumeurs: vec![], mysteres: vec![], enquetes: vec![], cartes: vec![], pactes: vec![], joueur: None, visites: vec![], suite: vec![], tetes: vec![], captifs: vec![], bandes: vec![], compagnies: vec![],
        fleaux: vec![], malades: vec![], remis: Default::default(), meutes: vec![], ruines: vec![], trouvailles: vec![], perdus: vec![],
        reliques: vec![], cottes: Default::default(), revers: Default::default(), facons: vec![], animaux: vec![], masques: vec![], brulis: vec![], etincelles: vec![], dettes: vec![], asiles: vec![], saints: vec![], pelerins: vec![],
        heresies: vec![], contrats: vec![], penuries: vec![], barrage: None, evts_juges: 0, menestrels: vec![], chansons: vec![], ecoles: vec![], fleuve: vec![], passeurs: vec![], peages: vec![], crues: vec![], ennemis: vec![], galeries: vec![], mordus: vec![], voiles: vec![], guildes: vec![], sieges: vec![], foire: None,
        fugues: vec![], friches: vec![], appels: vec![], manoirs: vec![], eclats: vec![], testaments: vec![], a_enterrer: vec![],
        meutes_vues: 0, cours: BTreeMap::new(), nourris: BTreeMap::new(), promesses: vec![], projets: vec![], jures: vec![],
        guerres: vec![], trone: 0, senechal: None, audiences: vec![], litiges: vec![], tournoi: None, palmares: None, or_initial: 0, or_frappe: 0, meteo: 100, evt_meteo: None,
        a_regler: vec![],
    };
    w.lieux_initiaux();
    w.maisons_initiales();
    w.peuple_initial();
    w.premieres_moeurs();
    w.or_initial = w.or_total();
    w
}

/// Complète une liste de noms par combinaisons, sans doublon.
fn completer(noms: &mut Vec<String>, n: usize, debuts: &[&str], fins: &[&str]) {
    let vus: std::collections::HashSet<String> = noms.iter().cloned().collect();
    let suite = fins.iter().enumerate().flat_map(|(i, _)| debuts.iter().enumerate().map(move |(j, d)| format!("{d}{}", fins[(i + j) % fins.len()])));
    let manque = n.saturating_sub(noms.len());
    noms.extend(suite.filter(|x| !vus.contains(x)).take(manque));
    while noms.len() < n { noms.push(format!("{}-le-Neuf {}", noms[noms.len() % 24], noms.len())); }
    if n > 24 { noms.truncate(n.max(24)); }
}

impl Monde {
    /// 24 lieux jusqu'à mille personnes ; au-delà la carte grandit avec la population.
    fn grille(&self) -> (usize, usize) {
        let pop = self.cfg.population;
        if pop <= 1000 { return (6, 4); }
        let n = (pop / 40).clamp(24, 1500) as i32;
        let cols = (1..).find(|c| c * c * 2 >= n * 3).unwrap();
        (cols as usize, (n as usize).div_ceil(cols as usize))
    }

    fn lieux_initiaux(&mut self) {
        let (cols, rangs) = self.grille();
        let n = cols * rangs;
        let mut noms: Vec<String> = noms::LIEUX.iter().map(|s| s.to_string()).collect();
        completer(&mut noms, n, noms::DEBUTS, noms::FINS);
        for i in (1..n).rev() {
            let j = self.alea.entre(0, i as i64) as usize;
            noms.swap(i, j);
        }
        for (i, nom) in noms.iter().enumerate() {
            // Une grille déformée.
            let (cx, cy) = (i % cols, i / cols);
            let x = 90 + cx as i32 * 160 + self.alea.i32(-45, 45);
            let y = 90 + cy as i32 * 150 + self.alea.i32(-40, 40);
            let terrain = match (cx, cy) {
                (0, _) => Terrain::Cote,
                (_, 0) if cx > 2 => Terrain::Montagne,
                _ => match self.alea.i32(0, 5) {
                    0 => Terrain::Foret,
                    1 => Terrain::Vallee,
                    2 => Terrain::Montagne,
                    _ => Terrain::Plaine,
                },
            };
            let f = match terrain {
                Terrain::Plaine => self.alea.i32(52, 72),
                Terrain::Vallee => self.alea.i32(58, 78),
                Terrain::Cote => self.alea.i32(46, 62),
                Terrain::Foret => self.alea.i32(42, 58),
                Terrain::Montagne => self.alea.i32(36, 50),
            };
            let peuple = f as i64 * self.alea.entre(14, 20);
            self.par_lieu.push(vec![]);
            self.lieux.push(Lieu {
                nom: nom.to_string(), terrain, x, y, voisins: vec![], proprietaire: 0,
                fertilite: f, fertilite_base: f, peuple, grenier: peuple / 2, gibier: 40, or: peuple / 4,
                mine: false, colere: 10, malheur: None, neige: None, matiere: Remise::neuve(peuple), moeurs: Default::default(), ancien: None, ouvrages: vec![], evts: vec![], hameau: None, tenure: None, visage: Visage::default(),
            });
        }
        for (i, lieu) in self.lieux.iter_mut().enumerate().take(n) {
            let (cx, cy) = (i % cols, i / cols);
            let mut v = vec![];
            if cx > 0 { v.push(i - 1); }
            if cx + 1 < cols { v.push(i + 1); }
            if cy > 0 { v.push(i - cols); }
            if cy + 1 < rangs { v.push(i + cols); }
            lieu.voisins = v;
        }
        let monts: Vec<Lid> = (0..n).filter(|&l| self.lieux[l].terrain == Terrain::Montagne).collect();
        for _ in 0..n / 12 {
            let l = *self.alea.choix(&monts);
            if !std::mem::replace(&mut self.lieux[l].mine, true) { self.galeries.push(Galerie { lieu: l, peril: 5, hargne: 0 }); }
        }
        self.creuser_le_fleuve(cols, rangs);
    }

    pub(super) fn ajouter_maison(&mut self, famille: Fid, siege: Lid, devise: &str) -> Mid {
        let blason = self.blasons_libres(self.maisons.len())[0].0;
        self.maisons.push(Maison {
            famille, siege, devise: devise.into(), blason, taux: None, chef: None, regent: None, or: 0,
            fondee: self.date, eteinte: None, chefs: vec![], evts: vec![], lasse_jusqua: 0,
        });
        self.par_maison.push(vec![]);
        self.maisons.len() - 1
    }

    fn maisons_initiales(&mut self) {
        let n = self.lieux.len();
        // Les sièges : une disposition choisie pour la petite carte, le point le plus éloigné des autres pour les grandes.
        let sieges: Vec<Lid> = if n == 24 { vec![1, 4, 8, 12, 22] } else {
            let nb = (n / 7).clamp(5, 90);
            let mut s = vec![n / 2];
            let d2 = |w: &Monde, a: Lid, b: Lid| (w.lieux[a].x - w.lieux[b].x).pow(2) + (w.lieux[a].y - w.lieux[b].y).pow(2);
            while s.len() < nb {
                let l = (0..n).max_by_key(|&l| (s.iter().map(|&x| d2(self, l, x)).min(), l)).unwrap();
                s.push(l);
            }
            s
        };
        self.nb_maisons = sieges.len();
        let mut noms: Vec<String> = noms::MAISONS.iter().map(|x| x.0.to_string()).collect();
        completer(&mut noms, sieges.len(), noms::DEBUTS_MAISONS, noms::FINS_MAISONS);
        let mut dispo: Vec<usize> = (0..noms.len()).collect();
        for &s in &sieges {
            let k = self.alea.entre(0, dispo.len() as i64 - 1) as usize;
            let i = dispo.remove(k);
            let (_, devise) = noms::MAISONS[i % noms::MAISONS.len()];
            self.familles.push(Famille { nom: noms[i].clone(), gens: vec![] });
            let m = self.ajouter_maison(self.familles.len() - 1, s, devise);
            self.lieux[s].proprietaire = m;
            self.lieux[s].colere = 0;
            self.maisons[m].or = self.alea.entre(250, 500);
        }
        // Chaque terre revient au siège le plus proche.
        let mut parts = vec![1; sieges.len()];
        for l in 0..n {
            if sieges.contains(&l) { continue; }
            let (x, y) = (self.lieux[l].x, self.lieux[l].y);
            let m = (0..sieges.len()).min_by_key(|&m| {
                let s = &self.lieux[self.maisons[m].siege];
                (s.x - x).pow(2) + (s.y - y).pow(2) + parts[m] * 16000
            }).unwrap();
            parts[m] += 1;
            self.lieux[l].proprietaire = m;
        }
        for m in 0..self.nb_maisons {
            self.lignee_initiale(m);
        }
        self.trone = (0..self.nb_maisons).max_by_key(|&m| self.terres(m).len()).unwrap();
        let (t, l) = (self.trone, self.maisons[self.trone].siege);
        let c = self.maisons[t].chef.unwrap();
        self.evt(Genre::Fondation, l, 60, format!("Le Haut-Siège échoit aux {}", tm(t)),
            format!("Après la chute des anciens rois, les maisons s'assemblent {}. {} reçoit le Haut-Siège, et avec lui le serment de toutes les autres.", al(l), tp(c)),
            &[(Role::Acteur, c)], &[]);
    }

    fn lignee_initiale(&mut self, m: Mid) {
        let (f, s) = (self.maisons[m].famille, self.maisons[m].siege);
        let age = self.alea.i32(42, 56);
        let chef = self.adulte_neuf(f, Sexe::H, age, s, Metier::Noble, Some(m));
        let fe = self.famille_roturiere();
        let a2 = self.alea.i32(38, 42);
        let mere = self.adulte_neuf(fe, Sexe::F, a2, s, Metier::Noble, Some(m));
        self.unir(chef, mere);
        for i in 0..self.alea.i32(3, 5) {
            let a = (a2 - 19 - i * 3).max(1);
            let e = self.enfant(mere, Some(chef), Some(chef), Some(m), f);
            self.personnes[e].naissance = self.date - a * 12 - self.alea.i32(0, 11);
        }
        // Une branche cadette.
        for _ in 0..2 {
            let a = self.alea.i32(25, 40);
            let sx = if self.alea.pct(60) { Sexe::H } else { Sexe::F };
            let c = self.adulte_neuf(f, sx, a, s, Metier::Noble, Some(m));
            // Même parenté lointaine, sans ancêtre consigné.
            self.personnes[c].genes = self.gene(60);
        }
        self.maisons[m].chef = Some(chef);
        self.maisons[m].chefs.push((chef, self.date));
    }

    fn gene(&mut self, pct: i32) -> u8 {
        // Un éveil suppose deux allèles : les fondateurs n'en portent qu'un au plus.
        self.alea.pct(pct) as u8
    }

    pub(super) fn famille_roturiere(&mut self) -> Fid {
        let nom = *self.alea.choix(noms::FAMILLES);
        self.famille(nom)
    }
    pub(super) fn famille(&mut self, nom: &str) -> Fid {
        if let Some(i) = self.familles.iter().position(|f| f.nom == nom) {
            return i;
        }
        self.familles.push(Famille { nom: nom.into(), gens: vec![] });
        self.familles.len() - 1
    }

    pub(super) fn prenom(&mut self, s: Sexe) -> String {
        self.alea.choix(if s == Sexe::F { noms::FEMMES } else { noms::HOMMES }).to_string()
    }

    fn traits_neufs(&mut self) -> Traits {
        let a = &mut self.alea;
        Traits {
            ambition: a.trait_(), honneur: a.trait_(), courage: a.trait_(), ruse: a.trait_(),
            compassion: a.trait_(), avidite: a.trait_(), piete: a.trait_(), armes: a.trait_(),
        }
    }

    fn nouvelle(&mut self, famille: Fid, sexe: Sexe, naissance: Date, lieu: Lid) -> Pid {
        // Pas deux homonymes à la même table, ni à une génération près.
        let mut prenom = self.prenom(sexe);
        for _ in 0..15 {
            let d = self.date;
            if !self.familles[famille].gens.iter().rev().take(60).any(|&q| { let q = &self.personnes[q]; q.prenom == prenom && q.mort.is_none_or(|m| d - m < 360) }) { break; }
            prenom = self.prenom(sexe);
        }
        let traits = self.traits_neufs();
        self.personnes.push(Personne {
            prenom, famille, sexe, naissance, mort: None, cause_mort: String::new(), evt_mort: None,
            evt_naissance: None, pere: None, pere_reel: None, mere: None, conjoint: None,
            unions: vec![], enfants: vec![], lieu, metier: Metier::Paysan, maison: None, traits, savoirs: [0; 5], membres: [Moignon::Entier; 4], balafres: [false; 2], terres: 0, cache: 0, mule: false, manteau: false, jet: Jet::Rien, serment: None, venu: None,
            genes: 0, don: Don::Aucun, raison: 100, usure: 0, or: 0, souvenirs: vec![],
            croyances: BTreeMap::new(), but: But::Devoir, amour: None, actes: vec![], renom: None, liens: vec![], desseins: vec![], evts: vec![],
            derniere_action: 0, recents: vec![], otage: None,
        });
        let p = self.personnes.len() - 1;
        self.familles[famille].gens.push(p);
        self.vivants.push(p);
        mettre(&mut self.par_lieu[lieu], p);
        p
    }

    pub(super) fn adulte_neuf(&mut self, f: Fid, s: Sexe, age: i32, l: Lid, metier: Metier, maison: Option<Mid>) -> Pid {
        let n = self.date - age * 12 - self.alea.i32(0, 11);
        let p = self.nouvelle(f, s, n, l);
        self.personnes[p].metier = metier;
        self.affilier(p, maison);
        self.personnes[p].genes = self.gene(if maison.is_some() { 60 } else { 25 });
        if metier == Metier::Chevalier {
            self.personnes[p].traits.armes = (self.personnes[p].traits.armes + 25).min(100);
        }
        p
    }

    /// Crée un enfant : traits hérités de la mère et du père véritable.
    pub(super) fn enfant(&mut self, mere: Pid, officiel: Option<Pid>, reel: Option<Pid>, maison: Option<Mid>, famille: Fid) -> Pid {
        let s = if self.alea.pct(50) { Sexe::F } else { Sexe::H };
        let l = self.personnes[mere].lieu;
        let p = self.nouvelle(famille, s, self.date, l);
        let pere = reel.unwrap_or(mere);
        let (a, b, n) = (self.personnes[mere].traits, self.personnes[pere].traits, self.personnes[p].traits);
        let mel = |x: i32, y: i32, z: i32| (x + y + 2 * z) / 4;
        self.personnes[p].traits = Traits {
            ambition: mel(a.ambition, b.ambition, n.ambition), honneur: mel(a.honneur, b.honneur, n.honneur),
            courage: mel(a.courage, b.courage, n.courage), ruse: mel(a.ruse, b.ruse, n.ruse),
            compassion: mel(a.compassion, b.compassion, n.compassion), avidite: mel(a.avidite, b.avidite, n.avidite),
            piete: mel(a.piete, b.piete, n.piete), armes: mel(a.armes, b.armes, n.armes),
        };
        // Mélange par quarts : on ré-étale autour de 50 pour garder des caractères tranchés.
        let t = &mut self.personnes[p].traits;
        for v in [&mut t.ambition, &mut t.honneur, &mut t.courage, &mut t.ruse, &mut t.compassion,
            &mut t.avidite, &mut t.piete, &mut t.armes] {
            *v = (50 + (*v - 50) * 3 / 2).clamp(1, 100);
        }
        let (ga, gb) = (self.personnes[mere].genes, self.personnes[pere].genes);
        let mut g = 0;
        for n in [ga, gb] {
            if n == 2 || (n == 1 && self.alea.pct(50)) { g += 1; }
        }
        let metier = if maison.is_some() { Metier::Noble } else { self.personnes[officiel.unwrap_or(mere)].metier };
        let q = &mut self.personnes[p];
        q.genes = g;
        q.pere = officiel;
        q.pere_reel = reel;
        q.mere = Some(mere);
        q.metier = metier;
        self.affilier(p, maison);
        self.personnes[mere].enfants.push(p);
        if let Some(o) = officiel {
            self.personnes[o].enfants.push(p);
        }
        p
    }

    pub(super) fn unir(&mut self, a: Pid, b: Pid) {
        self.personnes[a].conjoint = Some(b);
        self.personnes[b].conjoint = Some(a);
        self.personnes[a].unions.push(b);
        self.personnes[b].unions.push(a);
    }

    pub(super) fn roturier(&mut self, age: i32) -> Pid {
        let l = self.alea.entre(0, self.lieux.len() as i64 - 1) as usize;
        self.roturier_de(l, age)
    }
    pub(super) fn roturier_de(&mut self, mut l: Lid, age: i32) -> Pid {
        // Dans un hameau, on se connaît tous : l'inconnu vient du village d'à côté.
        if let Some(h) = &self.lieux[l].hameau { l = h.entre.0; }
        let siege = self.maisons[self.lieux[l].proprietaire].siege == l;
        let metier = match self.alea.i32(0, 99) {
            0..=19 if siege => Metier::Chevalier,
            0..=7 => Metier::Chevalier,
            8..=17 => Metier::Pretre,
            18..=32 => Metier::Marchand,
            33..=55 => Metier::Artisan,
            _ => Metier::Paysan,
        };
        let f = self.famille_roturiere();
        let s = if self.alea.pct(50) { Sexe::F } else { Sexe::H };
        // Une âme sort de l'anonymat du village.
        self.lieux[l].peuple = (self.lieux[l].peuple - 1).max(1);
        let p = self.adulte_neuf(f, s, age, l, metier, None);
        let don = self.alea.entre(0, 6);
        self.payer(Bourse::Lieu(l), Bourse::Personne(p), don);
        p
    }

    /// Un inconnu arrive dans ce lieu, et le joueur décidera pour lui.
    pub fn incarner(&mut self, l: Lid) -> Pid {
        let age = self.alea.i32(20, 28);
        let p = self.roturier(age);
        self.placer(p, l);
        self.personnes[p].metier = Metier::Paysan;
        // Un inconnu n'a jamais appris à se battre. Cela viendra, à force de coups.
        self.personnes[p].traits.armes = 15;
        self.personnes[p].savoirs[Savoir::Champs as usize] = -3000;
        self.joueur = Some(p);
        self.visites.clear();
        p
    }

    fn peuple_initial(&mut self) {
        let cible = self.cfg.population;
        while self.vivants.len() < cible {
            let age = 18 + self.alea.i32(0, 35);
            let p = self.roturier(age);
            // Une bonne part des adultes sont déjà en ménage, avec enfants.
            if self.alea.pct(45) {
                let (l, mt) = (self.personnes[p].lieu, self.personnes[p].metier);
                let sx = if self.femme(p) { Sexe::H } else { Sexe::F };
                let f = self.famille_roturiere();
                let ac = (age + self.alea.i32(-4, 4)).max(18);
                let c = self.adulte_neuf(f, sx, ac, l, mt, None);
                self.unir(p, c);
                let (pere, mere) = if self.femme(p) { (c, p) } else { (p, c) };
                let am = self.age(mere).min(self.age(pere));
                for i in 0..self.alea.i32(0, 3) {
                    let a = am.min(42) - 18 - i * 3 - 1;
                    if a < 0 { break; }
                    let fam = self.personnes[pere].famille;
                    let e = self.enfant(mere, Some(pere), Some(pere), None, fam);
                    self.personnes[e].naissance = self.date - a * 12 - self.alea.i32(0, 6);
                }
            }
        }
    }
}
