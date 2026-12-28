//! Le même monde en SQLite, pour poser des questions que des dossiers ne savent pas résoudre.

use crate::export::Plume;
use crate::modele::*;
use rusqlite::{params, Connection, Result};
use std::path::Path;

pub fn ecrire(w: &Monde, plume: &Plume, fichier: &Path) -> Result<()> {
    let mut c = Connection::open(fichier)?;
    let t = c.transaction()?;
    t.execute_batch(
        "CREATE TABLE maisons(id INTEGER PRIMARY KEY, nom TEXT, devise TEXT, fondee INT, eteinte INT, chef INT, or_ INT);
         CREATE TABLE lieux(id INTEGER PRIMARY KEY, nom TEXT, terrain TEXT, x INT, y INT, maison INT, habitants INT, grenier INT, or_ INT);
         CREATE TABLE personnes(id INTEGER PRIMARY KEY, nom TEXT, sexe TEXT, naissance INT, mort INT, cause_mort TEXT, pere INT, vrai_pere INT, mere INT, maison INT, lieu INT, metier TEXT,
           ambition INT, honneur INT, courage INT, ruse INT, compassion INT, avidite INT, piete INT, armes INT, genes INT, don TEXT, raison INT, or_ INT);
         CREATE TABLE evenements(id INTEGER PRIMARY KEY, mois INT, an INT, genre TEXT, lieu INT, titre TEXT, texte TEXT, importance INT);
         CREATE TABLE participants(evenement INT, personne INT, role TEXT);
         CREATE TABLE causes(effet INT, cause INT);
         CREATE TABLE souvenirs(personne INT, cible INT, poids INT, evenement INT, herite_de INT, motif TEXT);
         CREATE TABLE rumeurs(id INTEGER PRIMARY KEY, genre TEXT, sujet INT, objet INT, vraie INT, evenement INT, auteur INT);
         CREATE TABLE croyances(personne INT, rumeur INT, source INT, mois INT);
         CREATE INDEX i1 ON participants(personne); CREATE INDEX i2 ON causes(cause); CREATE INDEX i3 ON souvenirs(cible); CREATE INDEX i4 ON croyances(rumeur);",
    )?;
    let i = |x: Option<usize>| x.map(|v| v as i64);
    for (k, m) in w.maisons.iter().enumerate() {
        t.execute("INSERT INTO maisons VALUES(?,?,?,?,?,?,?)", params![k as i64, w.nom_maison(k), m.devise, an(m.fondee), m.eteinte.map(an), i(m.chef), m.or()])?;
    }
    for (k, l) in w.lieux.iter().enumerate() {
        t.execute("INSERT INTO lieux VALUES(?,?,?,?,?,?,?,?,?)", params![k as i64, l.nom, format!("{:?}", l.terrain), l.x, l.y, l.proprietaire as i64, l.peuple, l.grenier, l.or()])?;
    }
    {
        let mut sp = t.prepare("INSERT INTO personnes VALUES(?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?,?)")?;
        let mut ss = t.prepare("INSERT INTO souvenirs VALUES(?,?,?,?,?,?)")?;
        let mut sc = t.prepare("INSERT INTO croyances VALUES(?,?,?,?)")?;
        for (k, p) in w.personnes.iter().enumerate() {
            let a = p.traits;
            sp.execute(params![k as i64, w.nom(k), format!("{:?}", p.sexe), an(p.naissance), p.mort.map(an), plume.texte(&p.cause_mort, false), i(p.pere), i(p.pere_reel), i(p.mere), i(p.maison), p.lieu as i64,
                format!("{:?}", p.metier), a.ambition, a.honneur, a.courage, a.ruse, a.compassion, a.avidite, a.piete, a.armes, p.genes, format!("{:?}", p.don), p.raison, p.or()])?;
            for s in &p.souvenirs { ss.execute(params![k as i64, s.cible as i64, s.poids, s.evt as i64, i(s.herite_de), plume.texte(&s.motif, false)])?; }
            for (&c, v) in &p.croyances { sc.execute(params![k as i64, c as i64, i(v.source), v.date])?; }
        }
        let mut se = t.prepare("INSERT INTO evenements VALUES(?,?,?,?,?,?,?,?)")?;
        let mut sq = t.prepare("INSERT INTO participants VALUES(?,?,?)")?;
        let mut sk = t.prepare("INSERT INTO causes VALUES(?,?)")?;
        for (k, e) in w.evts.iter().enumerate() {
            se.execute(params![k as i64, e.date, an(e.date), format!("{:?}", e.genre), e.lieu as i64, plume.titre(k), plume.texte(&e.texte, false), e.poids])?;
            for (r, p) in &e.acteurs { sq.execute(params![k as i64, *p as i64, format!("{r:?}")])?; }
            for c in &e.causes { sk.execute(params![k as i64, *c as i64])?; }
        }
        let mut sr = t.prepare("INSERT INTO rumeurs VALUES(?,?,?,?,?,?,?)")?;
        for (k, r) in w.rumeurs.iter().enumerate() {
            let (g, a, b) = match r.sujet { Sujet::Meurtre { tueur, victime } => ("Meurtre", tueur, Some(victime)), Sujet::Batard { enfant, pere } => ("Batard", enfant, Some(pere)), Sujet::Mage { qui } => ("Mage", qui, None) };
            sr.execute(params![k as i64, g, a as i64, i(b), r.vraie, r.evt as i64, i(r.auteur)])?;
        }
    }
    t.commit()
}
