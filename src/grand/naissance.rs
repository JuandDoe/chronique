//! La naissance d'un monde, regardée pendant qu'elle se fait : la terre sort de l'eau, l'eau la creuse, des bateaux arrivent, et les siècles passent aussi vite que la machine les calcule.
//!
//! Repères : `Naissance::faire()` fait le monde, ou le reprend. Le carnet est tenu à deux : celle qui fait y note (`ebaucher()`, `habiller()`, `noter()`), la page (`repondre()`, `web/naissance.js`) et le terminal (`ecran()`) y lisent, chacun à son pas. Regarder ne change rien : sans témoin, le même monde naît.
//! Un témoin qui prend du retard le rattrape : il lit les ébauches une à une, puis les années par bonds.

use super::annales::Marche;
use super::ames::DEBARQUEMENT;
use super::dits::{clair, milliers};
use super::evts::{Eid, Genre, NULLE_PART};
use super::explorer::Explorateur;
use super::garder::Carnet;
use super::image::serrer;
use super::loupe::Loupe;
use super::relief::Ebauche;
use super::vue::{js, liste, Paquet, TEINTES};
use super::{carte::Carte, Taille, Terre, PAS};
use crate::serveur::{Adresse, Envoi};
use std::collections::BTreeMap;
use std::sync::{Arc, Mutex, OnceLock};
use std::time::{Duration, Instant};

const PAGE: &str = include_str!("web/naissance.html");
const SCRIPT: &str = include_str!("web/naissance.js");
/// On note une année sur cinq, ou une toutes les demi-secondes quand chacune est longue.
const ANS: i32 = 5;
const ATTENTE: Duration = Duration::from_millis(500);
/// Au bout de combien de temps on garde le monde sur le disque, même s'il n'est pas fini.
const CHEMIN: Duration = Duration::from_secs(60);
/// À partir de combien de morts un malheur se voit d'ici, et de combien d'hommes une armée.
const ECLAT: u32 = 60;
const TROUPE: u32 = 1500;
/// Une phrase vaut d'être dite au passage à partir de ce poids, et l'on n'en dit pas plus de deux par relevé.
const DIT: u8 = 44;
/// La largeur, en points, de l'image des pays.
const FIN: usize = 512;
/// Personne ne tient cette case.
const VIDE: u8 = 255;

/// L'état du monde un premier de l'an.
pub struct Annee { pub an: i32, pub vivants: usize, dits: Vec<(i32, u8, String)>, vifs: Vec<(u16, u16, u32)>, pays: Vec<u8>, corps: Vec<u8> }

pub struct Naissance {
    taille: Taille,
    graine: u64,
    jusque: i32,
    /// Le pas initial de celui qui regardera le monde : mois du monde par seconde réelle.
    rythme: f32,
    terres: Mutex<Vec<Arc<Ebauche>>>,
    /// La carte finie : sa couleur au kilomètre, sa hauteur, et de quoi l'envoyer.
    peau: OnceLock<Peau>,
    annees: Mutex<Vec<Arc<Annee>>>,
    main: Mutex<Main>,
    /// Le monde fini, prêt à être exploré.
    pub fini: OnceLock<Arc<Explorateur>>,
}
struct Peau { l: usize, h: usize, rvb: Vec<u8>, corps: Vec<u8> }
/// Ce que retient celle qui note, d'une fois sur l'autre.
struct Main { dernier: Instant, an: i32, evts: usize, touches: usize, marches: usize, teintes: BTreeMap<u16, u8> }

/// Réduit une image de `l` sur `h` : chaque point est la moyenne de ceux qu'il couvre. `n` nombres par point.
fn reduire(v: &[f32], l: usize, h: usize, n: usize, k: usize) -> Vec<f32> {
    if k == 1 { return v.to_vec(); }
    let (a, b) = (l / k, h / k);
    super::des::grille(a * n, b, |x, y| { let (x, c) = (x / n, x % n); let mut s = 0.0; for j in 0..k { for i in 0..k { s += v[((y * k + j) * l + x * k + i) * n + c]; } } s / (k * k) as f32 })
}
/// Une hauteur en un nombre court : au quart de mètre, de quatre kilomètres sous la mer à douze au-dessus.
fn court(z: f32) -> u16 { ((z + 4096.0) * 4.0).clamp(0.0, 65_535.0) as u16 }

impl Naissance {
    pub fn new(graine: u64, taille: Taille, jusque: i32, rythme: f32) -> Naissance {
        Naissance { taille, graine, jusque, rythme, terres: Mutex::default(), peau: OnceLock::new(), annees: Mutex::default(), main: Mutex::new(Main { dernier: Instant::now(), an: 0, evts: 0, touches: 0, marches: 0, teintes: BTreeMap::new() }), fini: OnceLock::new() }
    }

    /// Fait le monde, ou le reprend là où il s'est arrêté, et le garde dans ce dossier. Au retour, il est prêt à être exploré.
    pub fn faire(&self, c: &Carnet) -> std::io::Result<()> {
        let verrou = c.reserver()?;
        let mut t = if c.est_un_monde() {
            let t = Terre::rouvrir(c)?;
            // Le monde de ce dossier n'est pas forcément celui qu'on demande : on ne prolonge pas l'un en croyant faire l'autre.
            if (t.graine, t.taille) != (self.graine, self.taille) { return Err(std::io::Error::other(format!("ce dossier contient déjà un autre monde, le {} n° {}", t.taille.nom(), t.graine))); }
            // Ne pas rejouer le passé dans la première image, surtout les marches de milliers d'armées.
            let mut m = self.main.lock().unwrap();
            (m.evts, m.touches, m.marches) = (t.evts.len(), t.annales.touches.len(), t.annales.marches.len());
            t
        } else {
            let carte = Carte::dresser_devant(self.graine, self.taille, Some(&mut |e| self.ebaucher(e)));
            self.habiller(&carte);
            let mut t = Terre::sur(carte, self.graine, Some(&c.vies()))?;
            t.rythme = self.rythme;
            t.garder(c)?;
            t
        };
        if self.peau.get().is_none() { self.habiller(&t.carte); }
        self.noter(&t);
        // En chemin, on garde : une coupure ne coûte jamais plus que quelques minutes. Et cela ne prend jamais plus d'un douzième du temps.
        let (mut dernier, mut prix) = (Instant::now(), Duration::ZERO);
        while t.an() <= self.jusque {
            t.passer_un_an();
            self.noter(&t);
            if t.an() > self.jusque || dernier.elapsed() > CHEMIN.max(prix * 12) { let d = Instant::now(); t.garder(c)?; (prix, dernier) = (d.elapsed(), Instant::now()); }
        }
        drop(verrou);
        self.montrer(t);
        Ok(())
    }
    /// Le monde est fini : on en fait la carte.
    pub fn montrer(&self, t: Terre) {
        let x = Arc::new(Explorateur::new(Loupe::new(t)));
        x.preparer();
        let y = x.clone();
        std::thread::spawn(move || { y.film(); });
        let _ = self.fini.set(x);
    }

    // ---------- Noter ----------

    pub fn ebaucher(&self, e: Ebauche) { self.terres.lock().unwrap().push(Arc::new(e)); }
    /// La terre est finie : on la peint.
    pub fn habiller(&self, c: &Carte) {
        let (l, h) = (c.relief.l, c.relief.h);
        let k = l.div_ceil(1024);
        let rvb: Vec<f32> = c.peindre(false).iter().map(|&x| x as f32).collect();
        let (rvb, z) = (reduire(&rvb, l, h, 3, k).iter().map(|&x| x as u8).collect::<Vec<u8>>(), reduire(&c.relief.z, l, h, 1, k));
        let mut p = Paquet::default();
        p.dire("l", (l / k).to_string());
        p.dire("h", (h / k).to_string());
        p.octets("rvb", rvb.clone());
        p.courts("z", z.iter().map(|&z| court(z)).collect());
        p.dire("volcans", liste(&c.relief.volcans, |v| format!("[{},{}]", v.x, v.y)));
        let _ = self.peau.set(Peau { l: l / k, h: h / k, rvb, corps: serrer(&p.finir()) });
    }
    /// L'année qui vient de passer, si c'est le moment.
    pub fn noter(&self, t: &Terre) {
        let mut m = self.main.lock().unwrap();
        let an = t.an();
        if m.an > 0 && an <= self.jusque && an - m.an < ANS && m.dernier.elapsed() < ATTENTE { return; }
        (m.dernier, m.an) = (Instant::now(), an);
        // Qui tient chaque case, en une image de cinq cents points au plus.
        let c = &t.carte;
        let k = c.l.div_ceil(FIN);
        let (l, h) = (c.l / k, c.h / k);
        let tetes: Vec<u16> = (0..l * h).map(|i| { let q = t.tenu[(i / l * k + k / 2).min(c.h - 1) * c.l + i % l * k + k / 2]; if q == 0 { return NULLE_PART; } t.tete_de(q as usize - 1).map_or(NULLE_PART, |f| f as u16) }).collect();
        colorier(&mut m.teintes, &tetes, l, t);
        let pays: Vec<u8> = tetes.iter().map(|q| m.teintes.get(q).copied().unwrap_or(VIDE)).collect();
        let vifs: Vec<(u16, u16, u32)> = t.lieux.iter().enumerate().filter(|x| !x.1.ames.is_empty()).map(|(k, x)| { let (a, b) = t.point(k); (a as u16, b as u16, x.ames.len() as u32) }).collect();
        // Ce qui est arrivé depuis la dernière fois : où l'on est mort, et par où les armées sont passées.
        let touches = &t.annales.touches[m.touches.min(t.annales.touches.len())..];
        let eclats: Vec<(u16, u16, u32, u8)> = touches.iter().filter(|x| x.morts >= ECLAT && (x.lieu as usize) < t.lieux.len()).map(|x| { let (a, b) = t.point(x.lieu as usize); (a as u16, b as u16, x.morts, couleur(t.evts[x.evt as usize].genre)) }).collect();
        let marches: Vec<&Marche> = t.annales.marches[m.marches.min(t.annales.marches.len())..].iter().filter(|x| x.hommes >= TROUPE).collect();
        let mut dits: Vec<Eid> = (m.evts as Eid..t.evts.len() as Eid).filter(|&e| t.evts[e as usize].poids >= DIT || t.evts[e as usize].genre == Genre::Debarquement).collect();
        dits.sort_by_key(|&e| (std::cmp::Reverse(t.evts[e as usize].poids), e));
        dits.truncate(2);
        dits.sort_unstable();
        let dits: Vec<(i32, u8, String)> = dits.into_iter().map(|e| { let x = &t.evts[e as usize]; (super::ames::an(x.date), x.poids, clair(&t.dire(e))) }).collect();
        (m.evts, m.touches, m.marches) = (t.evts.len(), t.annales.touches.len(), t.annales.marches.len());
        let mut p = Paquet::default();
        p.dire("an", (an - 1).to_string());
        p.dire("vivants", t.population().to_string());
        p.dire("nes", (t.registre.suivant() - 1).to_string());
        p.dire("trones", tetes.iter().filter(|&&q| q != NULLE_PART).collect::<std::collections::BTreeSet<_>>().len().to_string());
        p.dire("dits", liste(&dits, |x| format!("[{},{},{}]", x.0, x.1, js(&x.2))));
        p.dire("l", l.to_string());
        p.dire("h", h.to_string());
        p.octets("pays", pays.clone());
        p.courts("vx", vifs.iter().map(|v| v.0).collect());
        p.courts("vy", vifs.iter().map(|v| v.1).collect());
        p.longs("vn", vifs.iter().map(|v| v.2).collect());
        p.courts("ex", eclats.iter().map(|v| v.0).collect());
        p.courts("ey", eclats.iter().map(|v| v.1).collect());
        p.longs("en", eclats.iter().map(|v| v.2).collect());
        p.octets("eq", eclats.iter().map(|v| v.3).collect());
        let ou: Vec<(i32, i32)> = marches.iter().map(|x| t.point(x.ou as usize)).collect();
        p.courts("mx", ou.iter().map(|v| v.0 as u16).collect());
        p.courts("my", ou.iter().map(|v| v.1 as u16).collect());
        p.longs("mn", marches.iter().map(|x| x.hommes).collect());
        p.longs("me", marches.iter().map(|x| x.evt).collect());
        let a = Annee { an: an - 1, vivants: t.population(), dits, vifs, pays, corps: serrer(&p.finir()) };
        self.annees.lock().unwrap().push(Arc::new(a));
    }

    // ---------- La page ----------

    pub fn page() -> String { PAGE.replace("/*SCRIPT*/", SCRIPT) }
    pub fn repondre(&self, a: &Adresse) -> Option<Envoi> {
        let mots: Vec<&str> = a.chemin.trim_matches('/').split('/').collect();
        let n = mots.get(2).and_then(|x| x.parse::<usize>().ok());
        let donnees = |v: Vec<u8>| Some(("application/octet-stream", v));
        match (mots.first().copied()?, mots.get(1).copied().unwrap_or("")) {
            ("", _) => Some(("text/html; charset=utf-8", Naissance::page().into_bytes())),
            ("naissance", "etat") => {
                let (t, an) = (self.terres.lock().ok()?, self.annees.lock().ok()?);
                let (l, h) = self.taille.points();
                let s = format!("{{\"taille\":{},\"graine\":{},\"l\":{l},\"h\":{h},\"debut\":{DEBARQUEMENT},\"jusque\":{},\"terres\":{},\"peau\":{},\"annees\":{},\"pret\":{}}}", js(&self.taille.nom()), js(&self.graine.to_string()), self.jusque, t.len(), self.peau.get().is_some(), an.len(), self.fini.get().is_some());
                Some(("application/json; charset=utf-8", s.into_bytes()))
            }
            ("naissance", "terre") => {
                let e = self.terres.lock().ok()?.get(n?)?.clone();
                let mut p = Paquet::default();
                p.dire("part", format!("{:.3}", e.part)); p.dire("l", e.l.to_string()); p.dire("h", e.h.to_string());
                p.courts("z", e.z.iter().map(|&z| court(z)).collect());
                donnees(serrer(&p.finir()))
            }
            ("naissance", "peau") => donnees(self.peau.get()?.corps.clone()),
            ("naissance", "annee") => { let a = self.annees.lock().ok()?.get(n?)?.clone(); donnees(a.corps.clone()) }
            _ => None,
        }
    }

    /// Le siècle où l'on en est : pour qui ne lit que des lignes.
    pub fn siecle(&self) -> Option<i32> { self.annees.lock().unwrap().last().map(|a| a.an / 100) }

    // ---------- Le terminal ----------

    /// Ce qu'on voit d'ici à l'image `k`, sur `a` points de large : les ébauches d'abord, puis la dernière année.
    pub fn ecran(&self, k: usize, a: usize) -> Ecran {
        let (l, h) = self.taille.points();
        let b = (a * h / l).next_multiple_of(2);
        let points = |f: &dyn Fn(usize, usize) -> [u8; 3]| -> Vec<[u8; 3]> { (0..a * b).map(|i| f(i % a, i / a)).collect() };
        let e = { let v = self.terres.lock().unwrap(); if k < v.len() || self.peau.get().is_none() { v.get(k.min(v.len().saturating_sub(1))).cloned() } else { None } };
        if let Some(e) = e {
            let z = |x: usize, y: usize| e.z[(y * e.h / b).min(e.h - 1) * e.l + (x * e.l / a).min(e.l - 1)];
            return Ecran { titre: "La terre sort de l'eau.".into(), sous: format!("{} km sur {}", milliers(l as i64), milliers(h as i64)), part: e.part, l: a, image: points(&|x, y| nu(z(x, y), z(x, y) - z(x.saturating_sub(1), y.saturating_sub(1)))), dits: vec![] };
        }
        let Some(p) = self.peau.get() else { return Ecran { titre: "La terre se prépare.".into(), sous: String::new(), part: 0.0, l: a, image: vec![], dits: vec![] } };
        let (ici, dits) = { let v = self.annees.lock().unwrap(); (v.last().cloned(), v.iter().rev().flat_map(|a| a.dits.iter().rev()).take(4).map(|d| format!("{} : {}", d.0, d.2)).collect()) };
        let k = (l / PAS).div_ceil(FIN);
        let (cl, ch) = (l / PAS / k, h / PAS / k);
        let mut image = points(&|x, y| {
            let j = (y * p.h / b).min(p.h - 1) * p.l + (x * p.l / a).min(p.l - 1);
            let c: [u8; 3] = std::array::from_fn(|k| p.rvb[j * 3 + k]);
            let Some(d) = &ici else { return c };
            // Un pays, c'est sa couleur sur la terre ; ailleurs, c'est encore la nuit.
            match d.pays.get((y * ch / b).min(ch - 1) * cl + (x * cl / a).min(cl - 1)) { Some(&q) if q != VIDE => { let t = NUANCES[q as usize % TEINTES]; std::array::from_fn(|k| ((c[k] as u16 * 9 + t[k] as u16 * 11) / 20) as u8) } _ => c.map(|x| (x as u16 * 4 / 5) as u8) }
        });
        let Some(d) = &ici else { return Ecran { titre: "Il n'y a encore personne.".into(), sous: String::new(), part: 0.0, l: a, image, dits } };
        for &(x, y, n) in d.vifs.iter().filter(|v| v.2 >= 900) { image[(y as usize * b / h).min(b - 1) * a + (x as usize * a / l).min(a - 1)] = if n >= 12_000 { [255, 246, 214] } else { [240, 210, 150] }; }
        Ecran { titre: format!("L'an {}", d.an), sous: format!("{} vivants", milliers(d.vivants as i64)), part: d.an as f32 / self.jusque.max(1) as f32, l: a, image, dits }
    }
}

/// Ce que le terminal montre d'un coup : un titre, où l'on en est, une image, et ce qui vient d'arriver.
pub struct Ecran { pub titre: String, pub sous: String, pub part: f32, pub l: usize, pub image: Vec<[u8; 3]>, pub dits: Vec<String> }

/// La terre nue, éclairée du nord-ouest.
fn nu(z: f32, pente: f32) -> [u8; 3] {
    if z <= 0.0 { let k = (1.0 + z / 140.0).clamp(0.0, 1.0); return [20.0 + 44.0 * k, 44.0 + 66.0 * k, 68.0 + 62.0 * k].map(|x| x as u8); }
    let k = (z / 2600.0).clamp(0.0, 1.0);
    let c = [96.0 + 118.0 * k, 98.0 + 104.0 * k, 66.0 + 128.0 * k];
    let o = (1.0 + pente / (70.0 + z * 0.12)).clamp(0.45, 1.5);
    c.map(|x| (x * o).clamp(0.0, 255.0) as u8)
}
/// Les couleurs des pays, celles de la page (`TEINTES` dans `terre.js`).
const NUANCES: [[u8; 3]; TEINTES] = [[196, 82, 74], [221, 141, 62], [226, 193, 74], [147, 184, 80], [78, 165, 108], [63, 169, 162], [82, 150, 207], [92, 107, 201], [145, 99, 198], [192, 98, 179], [212, 107, 134], [164, 113, 77], [117, 153, 143], [198, 173, 124], [134, 169, 220], [169, 189, 102]];

/// Une couleur par pays, la même toute sa vie : à sa naissance, celle que ses voisins ont le moins.
fn colorier(teintes: &mut BTreeMap<u16, u8>, tetes: &[u16], l: usize, t: &Terre) {
    let mut bords: BTreeMap<u16, [u32; TEINTES]> = BTreeMap::new();
    for (i, &q) in tetes.iter().enumerate() {
        if q == NULLE_PART { continue; }
        let g = if teintes.contains_key(&q) { None } else { Some(bords.entry(q).or_insert([0; TEINTES])) };
        let Some(g) = g else { continue };
        for (x, y) in [(1i32, 0i32), (-1, 0), (0, 1), (0, -1), (3, 0), (-3, 0), (0, 3), (0, -3)] {
            let j = i as i64 + x as i64 + y as i64 * l as i64;
            if j < 0 || j as usize >= tetes.len() || tetes[j as usize] == q { continue; }
            if let Some(&c) = teintes.get(&tetes[j as usize]) { g[c as usize] += 1; }
        }
    }
    let mut libres: BTreeMap<u16, u8> = BTreeMap::new();
    for (q, g) in bords { let d = super::des::brasser(t.graine ^ q as u64) as usize; let k = (0..TEINTES).min_by_key(|&k| (g[k], (k + d) % TEINTES)).unwrap(); libres.insert(q, k as u8); }
    teintes.extend(libres);
}

/// De quoi l'on est mort, vu de loin : le sang (0), la fièvre (1), le feu et la terre (2), l'eau (3), l'étrange (4).
fn couleur(g: Genre) -> u8 {
    match g {
        Genre::Peste | Genre::Danse => 1,
        Genre::Incendie | Genre::Eruption | Genre::Tremblement | Genre::Famine => 2,
        Genre::Vague | Genre::DigueRompue | Genre::LacSouffle => 3,
        Genre::DernierSort => 4,
        _ => 0,
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::RYTHME_DEFAUT;

    /// Un monde fait devant témoins, coupé en route et repris, est à l'octet près celui qui s'est fait seul et d'une traite.
    #[test]
    fn regarder_et_reprendre_ne_changent_rien() {
        let d = std::env::temp_dir().join(format!("chronique-naissance-{}", std::process::id()));
        let (seul, vu) = (Carnet(d.join("seul")), Carnet(d.join("vu")));
        std::fs::create_dir_all(seul.cache()).unwrap();
        let mut t = Terre::creer(7, Taille::Royaume, Some(&seul.vies())).unwrap();
        while t.an() <= 90 { t.passer_un_an(); }
        t.garder(&seul).unwrap();
        assert!(vu.est_libre(), "un dossier qui n'existe pas est libre");
        let verrou = vu.reserver().unwrap();
        assert!(vu.reserver().is_err());
        drop(verrou);
        std::fs::write(vu.vies(), "à conserver").unwrap();
        assert!(Naissance::new(7, Taille::Royaume, 35, RYTHME_DEFAUT).faire(&vu).is_err());
        assert_eq!(std::fs::read_to_string(vu.vies()).unwrap(), "à conserver");
        std::fs::remove_file(vu.vies()).unwrap();
        for jusque in [35, 90] {
            let n = Naissance::new(7, Taille::Royaume, jusque, RYTHME_DEFAUT);
            n.faire(&vu).unwrap();
            let etat = String::from_utf8(n.repondre(&Adresse::lire("/naissance/etat")).unwrap().1).unwrap();
            assert!(etat.contains("\"pret\":true"), "{etat}");
            assert_eq!(n.terres.lock().unwrap().is_empty(), jusque == 90, "on ne resculpte pas une terre qu'on a déjà");
            assert!(n.repondre(&Adresse::lire("/naissance/peau")).is_some() && n.repondre(&Adresse::lire("/naissance/annee/0")).is_some());
            assert_eq!(n.annees.lock().unwrap().last().unwrap().an, jusque);
        }
        assert!(!vu.est_libre(), "un monde gardé n'est pas une place libre");
        assert!(Naissance::new(8, Taille::Royaume, 90, RYTHME_DEFAUT).faire(&vu).is_err(), "on ne prolonge pas un monde en croyant en faire un autre");
        let lire = |c: &Carnet| (std::fs::read(c.etat()).unwrap(), std::fs::read(c.vies()).unwrap());
        assert!(lire(&seul) == lire(&vu), "le même monde, à l'octet près");
        std::fs::remove_dir_all(d).unwrap();
    }
}
