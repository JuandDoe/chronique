//! Les mondes qu'on peut atteindre d'ici : celui qu'on regarde, ceux qu'on a refaits sans un jour (`etsi.rs`), et les autres dossiers gardés à côté.
//!
//! Repères : `Pile::faire()` trouve tous ces mondes et les ouvre un par un dans un fil à part, pendant que la page dit où il en est ; `empiles()` en fait la liste et `concours()` les classe sur les mêmes chiffres. Rien ne sort de cette machine, et rien n'y change l'histoire : on ne fait que lire. Un seul monde s'ouvre à la fois, en plus du nôtre, et il est lâché aussitôt.

use super::dits::milliers;
use super::evts::Eid;
use super::fiches::{ans, Bloc, Fiche};
use super::garder::Carnet;
use super::loupe::Loupe;
use super::{Taille, Terre};
use std::path::{Path, PathBuf};
use std::sync::{Arc, Mutex};

/// D'où vient un monde qu'on peut atteindre.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Origine { Ici, Refait, Voisin }

/// Les chiffres qui se comparent d'un monde à l'autre.
#[derive(Clone, Default)]
pub struct Chiffres {
    pub vivants: usize,
    pub nes: u64,
    pub lieux: usize,
    pub batailles: usize,
    /// Le plus d'hommes jamais réunis dans une même bataille.
    pub grande_bataille: u32,
    pub guerres: usize,
    pub peuples: usize,
    pub maitres: usize,
    /// La plus grande ville, et combien elle a d'âmes.
    pub ville: (String, usize),
}

/// Un monde autour de celui qu'on regarde.
#[derive(Clone)]
pub struct Monde {
    /// Le nom du dossier, ce qu'on lit dans le classement.
    pub nom: String,
    pub origine: Origine,
    /// Le jour effacé, et la question qu'on posait, pour un monde refait.
    pub sans: Option<(Eid, String)>,
    /// Ce qu'il pèse sur le disque, en octets.
    pub poids: u64,
    pub graine: u64,
    pub taille: Taille,
    pub ans: i32,
    /// Ses chiffres, une fois ouvert ; rien tant qu'on ne l'a pas ouvert.
    pub chiffres: Option<Chiffres>,
    /// Pourquoi il ne s'est pas ouvert, s'il ne s'est pas ouvert.
    pub note: Option<String>,
}

/// Les mondes autour du nôtre, en cours d'ouverture.
pub struct Pile {
    mondes: Mutex<Vec<Monde>>,
    /// Combien il y en a en tout, une fois la liste faite.
    total: usize,
}

fn chiffres(t: &Terre) -> Chiffres {
    Chiffres {
        vivants: t.population(),
        nes: u64::from(t.registre.suivant()).saturating_sub(1),
        lieux: t.lieux.iter().filter(|l| l.vivant()).count(),
        batailles: t.batailles.len(),
        grande_bataille: t.batailles.iter().map(|b| b.camps[0].hommes + b.camps[1].hommes).max().unwrap_or(0),
        guerres: t.guerres.len(),
        peuples: t.peuples.len(),
        maitres: t.souverains().count(),
        ville: t.lieux.iter().max_by_key(|l| l.ames.len()).map_or((String::new(), 0), |l| (l.nom.clone(), l.ames.len())),
    }
}

/// « 1,4 Go », « 605 Mo », « 12 ko ».
fn octets(n: u64) -> String {
    if n >= 1 << 30 { format!("{},{} Go", n >> 30, (n % (1 << 30)) * 10 / (1 << 30)) }
    else if n >= 1 << 20 { format!("{} Mo", n >> 20) }
    else { format!("{} ko", (n >> 10).max(1)) }
}

impl Monde {
    /// Le nôtre, déjà ouvert : on le lit sans rouvrir quoi que ce soit.
    fn ici(w: &Loupe, nom: String, poids: u64) -> Monde {
        Monde { nom, origine: Origine::Ici, sans: None, poids, graine: w.graine, taille: w.taille, ans: w.an(), chiffres: Some(chiffres(&w.t)), note: None }
    }
    /// Un monde qu'on n'a pas encore ouvert : on sait son nom, d'où il vient, et ce qu'il pèse.
    fn en_attente(nom: String, origine: Origine, sans: Option<(Eid, String)>, poids: u64) -> Monde {
        Monde { nom, origine, sans, poids, graine: 0, taille: Taille::Royaume, ans: 0, chiffres: None, note: None }
    }
    /// Qui il est, une fois ouvert.
    fn identite(&self) -> String { format!("graine {}, {}, {}", self.graine, self.taille.nom(), ans(self.ans - 1)) }
    /// Ce qu'on en dit en une ligne, une fois ouvert.
    fn dits(&self) -> String {
        self.chiffres.as_ref().map_or(String::new(), |c| format!(" {} vivants, {} nés en tout.", milliers(c.vivants as i64), milliers(c.nes as i64)))
    }
}

impl Pile {
    /// Trouve les mondes autour de celui de `w` et commence à les ouvrir dans un fil à part.
    pub fn faire(w: &Loupe) -> Option<Arc<Pile>> {
        let (pile, a_ouvrir) = Pile::trouver(w)?;
        let p = pile.clone();
        std::thread::spawn(move || p.ouvrir(a_ouvrir));
        Some(pile)
    }
    /// Les mondes autour du nôtre, et ceux qu'il reste à ouvrir. Sans fil : pour les essais.
    fn trouver(w: &Loupe) -> Option<(Arc<Pile>, Vec<(Monde, PathBuf)>)> {
        let vies = w.registre.chemin()?;            // <dossier>/.monde/vies.chr
        let cache = vies.parent()?;                 // <dossier>/.monde
        let dossier = cache.parent()?;              // <dossier>
        let nom = |d: &Path| Some(d.file_name()?.to_str()?.to_owned());
        // Ce que pèsent l'état et le registre, sans ouvrir le monde.
        let poids = |d: &Path| { let c = Carnet(d.to_path_buf()).cache(); ["etat.chr", "vies.chr"].iter().filter_map(|f| std::fs::metadata(c.join(f)).ok()).map(|m| m.len()).sum() };
        let mondes = vec![Monde::ici(w, nom(dossier)?, poids(dossier))];
        let mut a_ouvrir = vec![];
        // Ceux qu'on a refaits sans un jour, rangés dans .monde/sans-NUMÉRO (`etsi.rs`).
        for d in std::fs::read_dir(cache).ok()?.flatten() {
            let p = d.path();
            let Some(e) = d.file_name().to_str().and_then(|n| n.strip_prefix("sans-")?.parse::<Eid>().ok()) else { continue };
            if !p.is_dir() || e as usize >= w.evts.len() || !w.peut_s_effacer(e) { continue; }
            a_ouvrir.push((Monde::en_attente(nom(&p)?, Origine::Refait, Some((e, w.et_si(e))), poids(&p)), p));
        }
        // Les autres dossiers gardés à côté du nôtre.
        for d in std::fs::read_dir(dossier.parent()?).ok()?.flatten() {
            let p = d.path();
            if p == dossier || !p.is_dir() || !Carnet(p.clone()).est_un_monde() { continue; }
            a_ouvrir.push((Monde::en_attente(nom(&p)?, Origine::Voisin, None, poids(&p)), p));
        }
        // Les refaits d'abord, puis les voisins, chacun par nom : l'ordre ne bouge plus ensuite.
        a_ouvrir.sort_by(|a, b| (a.0.origine == Origine::Voisin, &a.0.nom).cmp(&(b.0.origine == Origine::Voisin, &b.0.nom)));
        let total = mondes.len() + a_ouvrir.len();
        Some((Arc::new(Pile { mondes: Mutex::new(mondes), total }), a_ouvrir))
    }
    /// Ouvre les mondes un par un, et lâche chacun aussitôt : un seul tient en mémoire à la fois, en plus du nôtre.
    fn ouvrir(&self, a_ouvrir: Vec<(Monde, PathBuf)>) {
        for (mut m, p) in a_ouvrir {
            match Terre::rouvrir(&Carnet(p)) {
                Ok(t) => { m.graine = t.graine; m.taille = t.taille; m.ans = t.an(); m.chiffres = Some(chiffres(&t)); }
                Err(e) => m.note = Some(e.to_string()),
            }
            self.mondes.lock().unwrap().push(m);
        }
    }
    pub fn total(&self) -> usize { self.total }
    pub fn pret(&self) -> bool { self.mondes.lock().unwrap().len() >= self.total }
    /// Les mondes trouvés, dans l'ordre où on les a trouvés.
    pub fn liste(&self) -> Vec<Monde> { self.mondes.lock().unwrap().clone() }
    /// Où l'on en est, pour la page.
    pub fn json(&self) -> String {
        let faits = self.mondes.lock().unwrap().len();
        let mot = if faits >= self.total { "pret" } else { "cherche" };
        format!("{{\"mot\":\"{mot}\",\"faits\":{faits},\"total\":{}}}", self.total)
    }
}

/// La page qui attend que les mondes s'ouvrent, ou qui propose de commencer. `concours` choisit la page demandée.
pub fn pas_pret(faits: usize, total: usize, concours: bool) -> Fiche {
    let mut f = Fiche::new(if concours { "Concours des mondes" } else { "Les mondes empilés" }, "");
    if total == 0 {
        f.dire("Les mondes autour de celui-ci ne sont pas encore ouverts.");
        f.blocs.push(Bloc::Geste("mondes", concours as u32, "Ouvrir les mondes".into()));
    } else {
        f.dire(format!("On les ouvre un par un : {faits} sur {total}."));
        f.blocs.push(Bloc::Geste("mondes", concours as u32, "Continuer".into()));
    }
    f
}

/// La page des mondes empilés : ceux qu'on a refaits sans un jour, et les dossiers gardés à côté.
pub fn empiles(p: &Pile) -> Fiche {
    let v = p.liste();
    let mut f = Fiche::new("Les mondes empilés", "celui qu'on regarde, ceux qu'on a refaits sans un jour, et les dossiers gardés à côté");
    for m in &v {
        if let Some(note) = &m.note { f.dire(format!("{} ne s'est pas ouvert : {note}", m.nom)); continue; }
        match m.origine {
            Origine::Ici => f.dire(format!("{} — c'est celui-ci : {}.{} Il pèse {}.", m.nom, m.identite(), m.dits(), octets(m.poids))),
            Origine::Refait => {
                let (e, question) = m.sans.as_ref().unwrap();
                f.dire(format!("⟦e{e}|{question}⟧ — {}.{} Il pèse {}, dans .monde/sans-{e}.", m.identite(), m.dits(), octets(m.poids)));
                f.blocs.push(Bloc::Geste("etsi", *e, "Rouvrir ce monde".into()));
            }
            Origine::Voisin => f.dire(format!("{} : {}.{} Il pèse {}. Pour l'ouvrir : chronique explorer {}.", m.nom, m.identite(), m.dits(), octets(m.poids), m.nom)),
        }
    }
    if !v.iter().any(|m| m.origine != Origine::Ici) {
        f.dire("Personne d'autre pour l'instant.");
        f.dire("Sur la page d'un événement, « Et si… » refait le monde sans ce jour-là et le range dans .monde/sans-NUMÉRO. Et la commande chronique creer --graine 2 garde un autre monde à côté de celui-ci.");
    }
    f
}

/// Une ligne du concours : ce qu'on compare, la valeur de chaque monde, et qui gagne. `scores` compte les lignes gagnées.
fn ligne(v: &[&Monde], nom: &str, val: impl Fn(&Chiffres) -> (i64, String), scores: &mut [usize]) -> Vec<String> {
    let vals: Vec<(i64, String)> = v.iter().map(|m| val(m.chiffres.as_ref().unwrap())).collect();
    let max = vals.iter().map(|x| x.0).max().unwrap_or(0);
    let gagnants: Vec<usize> = (0..v.len()).filter(|&k| vals[k].0 == max && max > 0).collect();
    for &k in &gagnants { scores[k] += 1; }
    let gagne = if gagnants.is_empty() || gagnants.len() == v.len() { "—".into() } else { gagnants.iter().map(|&k| v[k].nom.as_str()).collect::<Vec<_>>().join(" et ") };
    let mut l = vec![nom.to_string()];
    l.extend(vals.into_iter().map(|x| x.1));
    l.push(gagne);
    l
}

/// Le concours : tous les mondes ouverts sur les mêmes chiffres, et qui gagne chaque ligne.
pub fn concours(p: &Pile) -> Fiche {
    let tout = p.liste();
    let mut f = Fiche::new("Concours des mondes", "tous les mondes qu'on peut atteindre d'ici, sur les mêmes chiffres");
    for m in tout.iter().filter(|m| m.note.is_some()) { f.dire(format!("{} ne s'est pas ouvert : {}", m.nom, m.note.as_ref().unwrap())); }
    let mut v: Vec<&Monde> = tout.iter().filter(|m| m.chiffres.is_some()).collect();
    if v.len() < 2 { f.dire("Il n'y a qu'un monde pour l'instant : le concours attend les autres."); return f; }
    // Les huit plus peuplés, et le nôtre toujours.
    v.sort_by_key(|m| (m.origine != Origine::Ici, std::cmp::Reverse(m.chiffres.as_ref().unwrap().vivants)));
    let dehors = v.len().saturating_sub(8);
    v.truncate(8);
    if dehors > 0 { f.dire(format!("Les huit plus peuplés entrent dans le tableau ; {dehors} autres attendent dehors.")); }
    let mut scores = vec![0usize; v.len()];
    let mut lignes = vec![];
    lignes.push(ligne(&v, "Vivants", |c| (c.vivants as i64, milliers(c.vivants as i64)), &mut scores));
    lignes.push(ligne(&v, "Nés en tout", |c| (c.nes as i64, milliers(c.nes as i64)), &mut scores));
    lignes.push(ligne(&v, "Lieux debout", |c| (c.lieux as i64, milliers(c.lieux as i64)), &mut scores));
    lignes.push(ligne(&v, "Batailles", |c| (c.batailles as i64, milliers(c.batailles as i64)), &mut scores));
    lignes.push(ligne(&v, "Plus grande bataille", |c| (c.grande_bataille as i64, format!("{} hommes", milliers(c.grande_bataille as i64))), &mut scores));
    lignes.push(ligne(&v, "Guerres", |c| (c.guerres as i64, milliers(c.guerres as i64)), &mut scores));
    lignes.push(ligne(&v, "Peuples", |c| (c.peuples as i64, milliers(c.peuples as i64)), &mut scores));
    lignes.push(ligne(&v, "Maîtres", |c| (c.maitres as i64, milliers(c.maitres as i64)), &mut scores));
    lignes.push(ligne(&v, "Plus grande ville", |c| (c.ville.1 as i64, if c.ville.1 == 0 { "—".into() } else { format!("{} ({})", c.ville.0, milliers(c.ville.1 as i64)) }), &mut scores));
    let nombre = lignes.len();
    let mut dernier = vec!["Lignes gagnées".to_string()];
    dernier.extend(scores.iter().map(|s| s.to_string()));
    dernier.push(String::new());
    lignes.push(dernier);
    let mut entetes = vec![String::new()];
    entetes.extend(v.iter().map(|m| m.nom.clone()));
    entetes.push("Gagne".into());
    f.blocs.push(Bloc::Table(entetes, lignes));
    let max = scores.iter().max().copied().unwrap_or(0);
    let gagnants: Vec<&str> = v.iter().zip(&scores).filter(|(_, s)| **s == max && max > 0).map(|(m, _)| m.nom.as_str()).collect();
    if !gagnants.is_empty() && gagnants.len() < v.len() {
        let qui = gagnants.join(" et ");
        f.fort(if gagnants.len() == 1 { format!("Au total, {qui} remporte le concours : {max} lignes sur {nombre}.") } else { format!("À égalité, {qui} remportent le concours : {max} lignes sur {nombre}.") });
    }
    f
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::Taille;

    /// Un monde de quelques années, gardé dans un dossier.
    fn garde(dossier: &Path, graine: u64, annees: i32) -> Terre {
        let c = Carnet(dossier.to_path_buf());
        std::fs::create_dir_all(c.cache()).unwrap();
        let mut t = Terre::creer(graine, Taille::Royaume, Some(&c.vies())).unwrap();
        for _ in 0..annees { t.passer_un_an(); }
        t.garder(&c).unwrap();
        t
    }

    #[test]
    fn les_mondes_autour_se_trouvent_s_ouvrent_et_se_classent() {
        let d = std::env::temp_dir().join(format!("chronique-mondes-{}", std::process::id()));
        let a = d.join("monde-1-royaume");
        let t = garde(&a, 1, 200);
        // Un voisin, et un dossier qui n'est pas un monde.
        garde(&d.join("monde-2-royaume"), 2, 200);
        std::fs::create_dir_all(d.join("monde-1-royaume-chronique")).unwrap();
        let w = Loupe::new(t);
        // Un monde refait, rangé dans .monde/sans-NUMÉRO comme le fait `etsi.rs`, pour un jour qu'on peut effacer.
        let e = (0..w.evts.len() as Eid).find(|&e| w.peut_s_effacer(e)).unwrap_or_else(|| panic!("aucun jour effaçable parmi {} événements : {:?}", w.evts.len(), w.evts.iter().map(|x| x.genre).collect::<std::collections::BTreeSet<_>>()));
        garde(&a.join(".monde").join(format!("sans-{e}")), 1, 200);
        let (pile, a_ouvrir) = Pile::trouver(&w).unwrap();
        assert_eq!(pile.total(), 3);
        assert_eq!(a_ouvrir.len(), 2, "le voisin et le refait, pas le dossier qui n'est pas un monde");
        pile.ouvrir(a_ouvrir);
        assert!(pile.pret());
        let v = pile.liste();
        assert_eq!(v.len(), 3);
        assert_eq!(v[0].origine, Origine::Ici);
        assert!(v.iter().any(|m| m.origine == Origine::Voisin && m.nom == "monde-2-royaume" && m.chiffres.is_some()));
        let refait = v.iter().find(|m| m.origine == Origine::Refait).unwrap();
        assert_eq!(refait.sans.as_ref().unwrap().0, e);
        assert!(refait.chiffres.is_some() && refait.poids > 0);
        // Les chiffres du nôtre sont ceux du monde ouvert.
        let c = v[0].chiffres.as_ref().unwrap();
        assert_eq!(c.vivants, w.population());
        assert_eq!(c.nes, u64::from(w.registre.suivant()) - 1);
        // Les deux pages se lisent.
        let f = empiles(&pile).json();
        assert!(f.contains("monde-2-royaume") && f.contains(&format!("sans-{e}")) && f.contains("chronique explorer") && f.contains("Rouvrir ce monde"));
        let c = concours(&pile).json();
        assert!(c.contains("\"M\"") && c.contains("Lignes gagnées") && c.contains("Vivants") && c.contains("Gagne"));
        // Sans voisin ni refait, la page dit comment en avoir.
        let d2 = std::env::temp_dir().join(format!("chronique-mondes-seul-{}", std::process::id()));
        let w2 = Loupe::new(garde(&d2.join("monde-3-royaume"), 3, 5));
        let (p2, a2) = Pile::trouver(&w2).unwrap();
        assert_eq!(p2.total(), 1);
        p2.ouvrir(a2);
        assert!(empiles(&p2).json().contains("Personne d'autre"));
        assert!(concours(&p2).json().contains("le concours attend les autres"));
        std::fs::remove_dir_all(&d).unwrap();
        std::fs::remove_dir_all(&d2).unwrap();
    }
}
