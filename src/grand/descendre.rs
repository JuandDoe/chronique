//! Descendre du continent jusqu'à la rue : exporter un vrai lieu du grand monde, à une date, avec son plan
//! et les vraies familles qui y vivaient — de quoi le rendre ailleurs, dans le jeu demain.
//!
//! Repères : `Loupe::instantane(l, d)` rassemble le plan (`rue.rs`), les foyers et leurs gens (`foyers.rs`,
//! retrouvés dans le registre) ; `Instantane::octets` et `Instantane::lire_octets` le mettent en octets et le
//! relisent, `ecrire_fichier` et `lire_fichier` le font dans un fichier versionné, avec la même mécanique
//! `Garde` que `garder.rs`. Rien n'est inventé : chaque maison
//! vient du plan, chaque personne du registre, avec sa vie entière. Les `Garde` des types de `rue.rs` et de
//! `Vie` sont implémentés ici, pour ce format.

use super::ames::{an, Aid, Date, DEBARQUEMENT};
use super::dits::milliers;
use super::fiches::{ans, combien, enumerer};
use super::garder::Garde;
use super::loupe::Loupe;
use super::registre::Vie;
use super::rue::{Boite, Enceinte, Maison, Plan, Rue, Toit};
use super::traces::Traces;
use super::Taille;
use std::io::Write;
use std::path::Path;

/// La version du format : on n'ajoute qu'à la fin.
const FORME: u32 = 1;
const ENTETE: &[u8] = b"CHRONIQUE-LIEU\n";

/// Quelqu'un du lieu, tel que le registre le sait, et son nom tel qu'on le dit.
#[derive(Clone, PartialEq, Debug)]
pub struct PersonneVu {
    pub id: Aid,
    pub nom: String,
    pub vie: Vie,
    /// Son âge à la date regardée : le brouillard, pour lui, n'a pas duré (`vecu`).
    pub age: i32,
}

/// Une famille et sa porte, et les morts de l'année posés sur cette porte.
#[derive(Clone, PartialEq, Debug)]
pub struct FoyerVu {
    pub porte: u32,
    pub gens: Vec<PersonneVu>,
    pub croix: Vec<PersonneVu>,
}

/// Un lieu du grand monde, à une date, avec tout ce qu'on sait de lui.
#[derive(Clone, PartialEq, Debug)]
pub struct Instantane {
    pub lieu: u32,
    pub nom: String,
    pub date: Date,
    pub graine: u64,
    pub taille: Taille,
    pub plan: Plan,
    pub foyers: Vec<FoyerVu>,
}

garde! {
    Boite { c u a b }
    Maison { boite toit de a date rue ou }
    Rue { points large rang bouches pere ou }
    Enceinte { points date }
    Plan { maisons rues murs plein }
    Vie { mere pere conjoint evt etoile ne mort lieu_ne lieu_mort prenom famille metier etat enfants fin }
    PersonneVu { id nom vie age }
    FoyerVu { porte gens croix }
    Instantane { lieu nom date graine taille plan foyers }
}

impl Garde for Toit {
    fn ecrire(&self, o: &mut Vec<u8>) { o.push(*self as u8); }
    fn lire(r: &mut &[u8]) -> Option<Toit> { Toit::TOUS.get(u8::lire(r)? as usize).copied() }
}

impl Loupe {
    /// Un lieu à une date, avec son plan et les vraies familles qui y vivaient.
    /// La date est bornée entre le débarquement et le dernier jour complet du monde.
    pub fn instantane(&self, traces: &Traces, l: usize, d: Date) -> Option<Instantane> {
        let t = &self.t;
        let lieu = t.lieux.get(l)?;
        let premier = t.evts.first().map_or(DEBARQUEMENT, |e| e.date);
        let d = d.clamp(premier, (t.date - 1).max(premier));
        let vu = |(p, v): &(Aid, Vie)| PersonneVu { id: *p, nom: t.nom_su(*p, v), vie: *v, age: self.vecu(*p, v, d) };
        let foyers = self.foyers(l, d).into_iter().map(|f| FoyerVu {
            porte: f.porte,
            gens: f.gens.iter().map(vu).collect(),
            croix: f.croix.iter().map(vu).collect(),
        }).collect();
        Some(Instantane { lieu: l as u32, nom: lieu.nom.clone(), date: d, graine: t.graine, taille: t.taille, plan: self.plan(traces, l), foyers })
    }
}

impl Instantane {
    /// Les octets exacts de l'instantané, tels que `ecrire_fichier` les écrit : de quoi l'embarquer dans un autre fichier.
    pub fn octets(&self) -> Vec<u8> {
        let mut o = ENTETE.to_vec();
        FORME.ecrire(&mut o);
        self.ecrire(&mut o);
        o
    }
    /// Relit un instantané depuis ses octets. `None` si ce n'en est pas un, ou d'une autre version.
    pub fn lire_octets(o: &[u8]) -> Option<Instantane> {
        let mut r = o.strip_prefix(ENTETE)?;
        if u32::lire(&mut r)? != FORME { return None; }
        let x = Instantane::lire(&mut r)?;
        r.is_empty().then_some(x)
    }
    /// Écrit l'instantané dans un fichier neuf : on refuse d'écraser ce qui existe.
    pub fn ecrire_fichier(&self, chemin: &Path) -> std::io::Result<()> {
        std::fs::File::create_new(chemin)?.write_all(&self.octets())
    }
    /// Relit un instantané. `None` si ce n'en est pas un, ou d'une autre version.
    pub fn lire_fichier(chemin: &Path) -> Option<Instantane> {
        Self::lire_octets(&std::fs::read(chemin).ok()?)
    }
    /// Ce qu'on en dit dans le terminal.
    pub fn resume(&self) -> String {
        let gens: Vec<&PersonneVu> = self.foyers.iter().flat_map(|f| f.gens.iter()).collect();
        let morts: usize = self.foyers.iter().map(|f| f.croix.len()).sum();
        let premiers: Vec<String> = gens.iter().take(3).map(|p| format!("{} ({}, {})", p.nom, ans(p.age), p.vie.metier.nom(p.vie.femme()))).collect();
        format!("{}, {} — graine {}, {} : {} derrière {}, {} dans l'année.\n{} au plan (jusqu'à {} debout à la fois), {}, {}.\nOn y trouve : {}.",
            self.nom, an(self.date), self.graine, self.taille.nom(),
            combien(gens.len() as i64, "personne", "personnes"), combien(self.foyers.len() as i64, "porte", "portes"), combien(morts as i64, "mort", "morts"),
            combien(self.plan.maisons.len() as i64, "maison", "maisons"), milliers(self.plan.plein as i64),
            combien(self.plan.rues.len() as i64, "rue", "rues"), combien(self.plan.murs.len() as i64, "enceinte", "enceintes"),
            enumerer(&premiers))
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};

    #[test]
    fn un_lieu_s_exporte_avec_ses_vraies_familles_et_se_relit_pareil() {
        let mut t = Terre::creer(4, Taille::Royaume, None).unwrap();
        for _ in 0..240 { t.passer_un_an(); }
        let w = Loupe::new(t);
        let traces = Traces::faire(&w.t);
        // Le plus grand lieu vivant, au dernier jour complet.
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].vivant()).max_by_key(|&l| w.lieux[l].ames.len()).unwrap();
        let d = w.date - 1;
        let x = w.instantane(&traces, l, d).unwrap();
        assert_eq!((x.nom.as_str(), x.date, x.lieu as usize), (w.lieux[l].nom.as_str(), d, l));
        // Chaque résident a sa personne. Rien n'est inventé : chaque vie est celle que la loupe sait —
        // le registre brut garde l'état à la naissance ; pour qui vit encore, la loupe y superpose
        // son métier, ses enfants, sa maison.
        let gens: usize = x.foyers.iter().map(|f| f.gens.len()).sum();
        assert_eq!(gens, w.residents(l, d).len());
        assert!(gens > 0 && !x.plan.maisons.is_empty() && !x.plan.rues.is_empty());
        for f in &x.foyers {
            for p in f.gens.iter().chain(&f.croix) {
                assert_eq!(w.vie(p.id), Some(p.vie), "la vie de {} n'est pas celle que la loupe sait", p.nom);
                assert_eq!(p.nom, w.t.nom_su(p.id, &p.vie));
                assert_eq!(p.age, w.vecu(p.id, &p.vie, d));
            }
        }
        // La date se borne au débarquement et au dernier jour ; un lieu inconnu ne s'exporte pas.
        let premier = w.evts.first().unwrap().date;
        assert_eq!(w.instantane(&traces, l, 0).unwrap().date, premier);
        assert_eq!(w.instantane(&traces, l, i32::MAX).unwrap().date, d);
        assert!(w.instantane(&traces, w.lieux.len() + 1, d).is_none());
        // Le fichier se relit pareil, et on refuse d'écraser.
        let chemin = std::env::temp_dir().join(format!("chronique-descendre-{}.chr", std::process::id()));
        let _ = std::fs::remove_file(&chemin);
        x.ecrire_fichier(&chemin).unwrap();
        assert_eq!(Instantane::lire_fichier(&chemin), Some(x.clone()));
        assert!(x.ecrire_fichier(&chemin).is_err(), "on n'écrase pas");
        std::fs::write(&chemin, b"rien a voir").unwrap();
        assert!(Instantane::lire_fichier(&chemin).is_none());
        std::fs::remove_file(&chemin).unwrap();
    }
}
