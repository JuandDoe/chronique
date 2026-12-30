//! Explorer un monde fini dans le navigateur : la carte, mille ans qui défilent, et la page de n'importe qui.
//!
//! Repères : `ouvrir()` sert la page (`web/`) et répond à ses demandes. Rien ne sort de cette machine, et rien n'y change l'histoire : la page ne reçoit que des nombres et des phrases. `repondre()` est la table des demandes.

use super::ames::Date;
use super::chercher::Index;
use super::evts::Eid;
use super::fiches::Fiche;
use super::image::serrer;
use super::loupe::Loupe;
use super::traces::Traces;
use super::vue::{js, liste};
use crate::serveur::{montrer, Adresse, Envoi};
use std::sync::{Arc, OnceLock};

const PAGE: &str = include_str!("web/page.html");
const STYLE: &str = include_str!("web/style.css");
/// Les morceaux de la page, dans l'ordre où ils se lisent.
const SCRIPTS: [&str; 13] = [
    include_str!("web/monde.js"), include_str!("web/terre.js"), include_str!("web/rue.js"), include_str!("web/carte.js"),
    include_str!("web/frise.js"), include_str!("web/fiches.js"), include_str!("web/gens.js"), include_str!("web/hommes.js"),
    include_str!("web/armees.js"), include_str!("web/scene.js"), include_str!("web/bataille.js"), include_str!("web/nouvelle.js"),
    include_str!("web/page.js"),
];

pub struct Explorateur {
    pub w: Loupe,
    vue: OnceLock<Vec<u8>>,
    fond: OnceLock<Vec<u8>>,
    index: OnceLock<Index>,
    traces: OnceLock<Traces>,
}

/// Ouvre un port sur cette machine et rend son numéro.
pub fn ouvrir(w: Loupe) -> Option<u16> {
    let x = Arc::new(Explorateur::new(w));
    let y = x.clone();
    // Le plus long se prépare pendant qu'on regarde la carte arriver.
    std::thread::spawn(move || { y.fond(); y.vue(); y.index(); y.w.releve(); });
    montrer(move |a| x.repondre(a))
}

fn donnees(v: &[u8]) -> Option<Envoi> { Some(("application/octet-stream", v.to_vec())) }
fn json(s: String) -> Option<Envoi> { Some(("application/json; charset=utf-8", s.into_bytes())) }

impl Explorateur {
    pub fn new(w: Loupe) -> Explorateur { Explorateur { w, vue: OnceLock::new(), fond: OnceLock::new(), index: OnceLock::new(), traces: OnceLock::new() } }
    fn vue(&self) -> &[u8] { self.vue.get_or_init(|| serrer(&self.w.vue())) }
    fn fond(&self) -> &[u8] { self.fond.get_or_init(|| serrer(&self.w.fond(self.traces()))) }
    fn traces(&self) -> &Traces { self.traces.get_or_init(|| Traces::faire(&self.w)) }
    fn index(&self) -> &Index { self.index.get_or_init(|| Index::faire(&self.w)) }

    /// La page entière, d'un seul morceau.
    fn page(&self) -> String { PAGE.replace("/*STYLE*/", STYLE).replace("/*SCRIPT*/", &SCRIPTS.join("\n")) }

    pub fn repondre(&self, a: &Adresse) -> Option<Envoi> {
        let mut mots = a.chemin.trim_matches('/').split('/');
        let quoi = mots.next().unwrap_or("");
        let reste: Vec<&str> = mots.collect();
        let n = |k: usize| reste.get(k).and_then(|x| x.parse::<u32>().ok());
        let fiche = |f: Option<Fiche>| f.and_then(|f| json(f.json()));
        match quoi {
            "" => Some(("text/html; charset=utf-8", self.page().into_bytes())),
            "monde" => donnees(self.vue()),
            "fond" => donnees(self.fond()),
            "fiche" => { let j = reste.first()?; let mut c = j.chars(); let lettre = c.next()?; fiche(self.w.fiche(lettre, c.as_str().parse().ok()?)) }
            "cousins" => fiche(self.w.cousins(n(0)?, n(1)?)),
            "premiers" => fiche(self.w.d_ou_l_on_vient(n(0)?)),
            "cherche" => json(self.index().chercher(a.option("q")?)),
            "registre" => json(self.registre(a.option("q")?)),
            "plan" => { let l = n(0)? as usize; self.w.lieux.get(l)?; donnees(&serrer(&self.w.plan_en_colonnes(self.traces(), l))) }
            "foyers" => { let l = n(0)? as usize; self.w.lieux.get(l)?; json(self.w.foyers_en_json(l, n(1)? as Date)) }
            "nouvelle" => json(self.nouvelle(n(0)?)?),
            "journee" => donnees(&serrer(&self.w.journee(self.traces(), n(0)?)?)),
            "rangs" => fiche(self.w.rangs(n(0)?)),
            _ => None,
        }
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
