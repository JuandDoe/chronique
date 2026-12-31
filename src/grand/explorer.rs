//! Explorer un monde fini dans le navigateur : la carte, mille ans qui défilent, et la page de n'importe qui.
//!
//! Repères : `ouvrir()` sert la page (`web/`) et répond à ses demandes. Rien ne sort de cette machine, et rien n'y change l'histoire : la page ne reçoit que des nombres et des phrases. `servir()` est la table des demandes ; `/2/…` pose les mêmes à l'autre monde (`etsi.rs`), et `/2/2/…` à celui qu'on a refait depuis l'autre.

use super::ames::Date;
use super::chercher::Index;
use super::croire::Croyance;
use super::ecart::Ecart;
use super::etsi::{self, Autre};
use super::evts::Eid;
use super::fiches::Fiche;
use super::image::serrer;
use super::loupe::Loupe;
use super::mondes::{self, Pile};
use super::naissance::Naissance;
use super::traces::Traces;
use super::vue::{js, liste};
use crate::serveur::{montrer, Adresse, Envoi};
use std::sync::atomic::Ordering::Relaxed;
use std::sync::{Arc, Mutex, OnceLock};

const PAGE: &str = include_str!("web/page.html");
const STYLE: &str = include_str!("web/style.css");
/// Les morceaux de la page, dans l'ordre où ils se lisent.
const SCRIPTS: [&str; 21] = [
    include_str!("web/monde.js"), include_str!("web/terre.js"), include_str!("web/rue.js"), include_str!("web/carte.js"),
    include_str!("web/frise.js"), include_str!("web/fiches.js"), include_str!("web/gens.js"), include_str!("web/hommes.js"),
    include_str!("web/armees.js"), include_str!("web/scene.js"), include_str!("web/marche.js"), include_str!("web/bataille.js"), include_str!("web/nouvelle.js"),
    include_str!("web/etsi.js"), include_str!("web/mondes.js"), include_str!("web/parchemin.js"), include_str!("web/croire.js"), include_str!("web/couve.js"),
    include_str!("web/malheur.js"), include_str!("web/film.js"), include_str!("web/page.js"),
];

pub struct Explorateur {
    pub w: Loupe,
    vue: OnceLock<Vec<u8>>,
    fond: OnceLock<Vec<u8>>,
    index: OnceLock<Index>,
    traces: OnceLock<Traces>,
    /// Le film, tout monté (`montage.rs`).
    film: OnceLock<String>,
    affiche: OnceLock<String>,
    /// Le même monde sans un jour, s'il a été demandé (`etsi.rs`).
    autre: Mutex<Option<Arc<Autre>>>,
    /// Ce qu'un lieu croit du monde : le dernier qu'on ait demandé (`croire.rs`).
    croyance: Mutex<Option<Arc<Croyance>>>,
    /// Les mondes autour de celui-ci, en cours d'ouverture (`mondes.rs`).
    pile: Mutex<Option<Arc<Pile>>>,
}

/// Ouvre un port sur cette machine et rend son numéro.
pub fn ouvrir(w: Loupe) -> Option<u16> { servir(Arc::new(Explorateur::new(w))) }
pub fn servir(x: Arc<Explorateur>) -> Option<u16> {
    let y = x.clone();
    // Le plus long se prépare pendant qu'on regarde la carte arriver.
    std::thread::spawn(move || { y.preparer(); y.film(); });
    montrer(move |a| x.repondre(a))
}

/// Ouvre la page avant que le monde existe : on le regarde naître, et la même adresse montre ensuite sa carte.
pub fn naitre(n: Arc<Naissance>) -> Option<u16> {
    montrer(move |a| match (n.fini.get(), a.chemin.trim_matches('/').split('/').next()) {
        (_, Some("naissance")) | (None, _) => n.repondre(a),
        (Some(x), _) => x.repondre(a),
    })
}

fn donnees(v: &[u8]) -> Option<Envoi> { Some(("application/octet-stream", v.to_vec())) }
fn json(s: String) -> Option<Envoi> { Some(("application/json; charset=utf-8", s.into_bytes())) }

impl Explorateur {
    pub fn new(w: Loupe) -> Explorateur {
        Explorateur { w, vue: OnceLock::new(), fond: OnceLock::new(), index: OnceLock::new(), traces: OnceLock::new(), film: OnceLock::new(), affiche: OnceLock::new(), autre: Mutex::default(), croyance: Mutex::default(), pile: Mutex::default() }
    }
    fn vue(&self) -> &[u8] { self.vue.get_or_init(|| serrer(&self.w.vue())) }
    fn fond(&self) -> &[u8] { self.fond.get_or_init(|| serrer(&self.w.fond(self.traces()))) }
    fn traces(&self) -> &Traces { self.traces.get_or_init(|| Traces::faire(&self.w)) }
    fn index(&self) -> &Index { self.index.get_or_init(|| Index::faire(&self.w)) }
    pub fn film(&self) -> &str { self.film.get_or_init(|| self.w.film().json(&self.w)) }

    /// La page entière, d'un seul morceau.
    fn page(&self) -> String { PAGE.replace("/*STYLE*/", STYLE).replace("/*SCRIPT*/", &SCRIPTS.join("\n")) }

    /// Ce qui se prépare pendant qu'on regarde la carte arriver.
    pub fn preparer(&self) { self.fond(); self.vue(); self.index(); self.w.releve(); }

    pub fn repondre(self: &Arc<Self>, a: &Adresse) -> Option<Envoi> {
        let mots: Vec<&str> = a.chemin.trim_matches('/').split('/').collect();
        // Un monde refait ne vit que le temps du programme : après, son adresse ramène au nôtre.
        self.repondre_a(&mots, a, None).or_else(|| mots.iter().all(|&m| m == "2").then(|| ("text/html; charset=utf-8", b"<meta http-equiv=refresh content=\"0;url=/\">".to_vec())))
    }
    /// `2/…` : la même demande, dans l'autre monde. `parent` : celui dont on a effacé un jour pour faire celui-ci.
    fn repondre_a(self: &Arc<Self>, mots: &[&str], a: &Adresse, parent: Option<(&Autre, &Loupe)>) -> Option<Envoi> {
        let n = mots.get(1).and_then(|x| x.parse::<u32>().ok());
        let mien = self.autre(if mots.first() == Some(&"etsi") { n } else { None });
        let fini = mien.as_ref().and_then(|x| x.fini());
        match mots.first().copied().unwrap_or("") {
            "etsi" if n.is_some() && mien.is_none() => None,
            "etsi" => match (&mien, parent) { (Some(x), _) => json(x.etat(&self.w, a.nombre("g").unwrap_or(0), a.nombre("d").unwrap_or(0), false)), (None, Some((x, w))) => json(x.etat(w, usize::MAX, usize::MAX, true)), _ => None },
            "ecart" => { let (la, q) = fini?; json(etsi::fiche(&self.w, &la.w, q).json()) }
            "onde" => { let (la, q) = fini?; json(etsi::onde(&self.w, &la.w, q)) }
            "2" => { let (la, _) = fini?; la.repondre_a(&mots[1..], a, mien.as_deref().map(|x| (x, &self.w))) }
            _ => self.servir(mots, a, match (fini, parent) { (Some((la, q)), _) => Some((&la.w, q, false)), (None, Some((x, w))) => x.fini().map(|(_, q)| (w, q, true)), _ => None }),
        }
    }
    /// Le même monde sans un jour : celui qu'on a déjà, ou celui qu'on demande. Un nouveau remplace l'ancien.
    fn autre(self: &Arc<Self>, e: Option<Eid>) -> Option<Arc<Autre>> {
        let mut g = self.autre.lock().ok()?;
        if let Some(e) = e.filter(|&e| g.as_ref().is_none_or(|x| x.e != e)) { let x = Autre::lancer(self, e)?; if let Some(x) = g.replace(x) { x.laisse.store(true, Relaxed); } }
        g.clone()
    }
    /// La table des demandes, la même pour les deux mondes. `autre` : ce qu'il faut pour dire ce que chaque chose devient dans l'autre.
    fn servir(&self, mots: &[&str], a: &Adresse, autre: Option<(&Loupe, &Ecart, bool)>) -> Option<Envoi> {
        let quoi = mots.first().copied().unwrap_or("");
        let reste = mots.get(1..).unwrap_or(&[]);
        let n = |k: usize| reste.get(k).and_then(|x| x.parse::<u32>().ok());
        let fiche = |f: Option<Fiche>| f.and_then(|f| json(f.json()));
        match quoi {
            "" => Some(("text/html; charset=utf-8", self.page().into_bytes())),
            "monde" => donnees(self.vue()),
            "affiche.svg" => Some(("image/svg+xml; charset=utf-8", self.affiche.get_or_init(|| self.w.affiche()).as_bytes().to_vec())),
            "fond" => donnees(self.fond()),
            "fiche" => {
                let j = reste.first()?;
                let (lettre, k) = (j.chars().next()?, j.get(1..)?.parse().ok()?);
                let mut f = self.w.fiche(lettre, k)?;
                if let Some((la, q, envers)) = autre { etsi::croiser(&self.w, la, q, envers, lettre, k, &mut f); }
                json(f.json())
            }
            "cousins" => fiche(self.w.cousins(n(0)?, n(1)?)),
            "premiers" => fiche(self.w.d_ou_l_on_vient(n(0)?)),
            "cherche" => json(self.index().chercher(a.option("q")?)),
            "registre" => json(self.registre(a.option("q")?)),
            "plan" => { let l = n(0)? as usize; self.w.lieux.get(l)?; donnees(&serrer(&self.w.plan_en_colonnes(self.traces(), l))) }
            "foyers" => { let l = n(0)? as usize; self.w.lieux.get(l)?; json(self.w.foyers_en_json(l, n(1)? as Date)) }
            "nouvelle" => json(self.nouvelle(n(0)?)?),
            "journee" => donnees(&serrer(&self.w.journee(self.traces(), n(0)?)?)),
            "marche" => donnees(&serrer(&self.w.marche(n(0)?)?)),
            "rangs" => fiche(self.w.rangs(n(0)?)),
            "film" => json(self.film().to_string()),
            "couve" => json(self.w.ce_qui_couve((n(0)? as Date).min(self.w.date - 1)).json()),
            "croire" => donnees(&serrer(&self.w.croyance_en_colonnes(&*self.croyance(n(0)? as usize)?))),
            "croit" => { let q = self.croyance(n(0)? as usize)?; json(self.w.ce_qu_on_croit(&q, (n(1)? as Date).min(self.w.date - 1)).json()) }
            "temoin" => json(js(&self.w.selon(n(0)?, n(1)?, n(2)? as Date)?)),
            "mondes" => json(self.pile()?.json()),
            "empiles" | "concours" => {
                let concours = quoi == "concours";
                match self.pile.lock().ok()?.as_ref() {
                    Some(p) if p.pret() => json(if concours { mondes::concours(p) } else { mondes::empiles(p) }.json()),
                    Some(p) => json(mondes::pas_pret(p.liste().len(), p.total(), concours).json()),
                    None => json(mondes::pas_pret(0, 0, concours).json()),
                }
            }
            _ => None,
        }
    }

    fn croyance(&self, l: usize) -> Option<Arc<Croyance>> {
        self.w.lieux.get(l)?;
        let mut g = self.croyance.lock().ok()?;
        if g.as_ref().is_none_or(|q| q.c != l) { *g = Some(Arc::new(self.w.croire(l))); }
        g.clone()
    }
    /// Les mondes autour de celui-ci : ceux qu'on a déjà, ou ceux qu'on commence à ouvrir.
    fn pile(&self) -> Option<Arc<Pile>> {
        let mut g = self.pile.lock().ok()?;
        if g.is_none() { *g = Some(Pile::faire(&self.w)?); }
        g.clone()
    }
    /// Tous ceux qui se sont appelés ainsi, un par ligne.
    fn registre(&self, q: &str) -> String {
        let (v, tous) = self.w.homonymes(q, 60);
        format!("{{\"tous\":{tous},\"qui\":{}}}", liste(v, |p| format!("[{},{}]", js(&self.w.jp(p)), js(&self.w.portrait(p)))))
    }
    /// Le jour où chaque lieu apprend un événement, en centièmes de jour (moins un : jamais), de qui il le tient, et ce qu'on lit pendant ce temps.
    fn nouvelle(&self, e: Eid) -> Option<String> {
        let x = self.w.evts.get(e as usize)?;
        let (c, v, f) = self.w.la_nouvelle(e)?;
        let jours = liste(c.jours, |j| j.map_or("-1".into(), |j| ((j * 100.0) as i32).to_string()));
        let dits = liste(v, |i| format!("[{:.2},{},{}]", i.jour, i.lieu, js(&i.dit)));
        Some(format!("{{\"evt\":{e},\"lieu\":{},\"date\":{},\"jours\":{jours},\"par\":{},\"dits\":{dits},\"page\":{}}}", x.lieu, x.date, liste(c.par, |p| p.to_string()), f.json()))
    }
}
