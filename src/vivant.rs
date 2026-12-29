//! Le mode vivant : un monde qui avance par pas, dans un dossier tenu à jour et qu'on peut reprendre.
//!
//! On n'enregistre pas le monde, seulement où il en est : le rejouer depuis le début redonne le même.
//! Avant chaque pas, `etat` note le mois quitté et le mois visé. Si le programme est coupé au milieu,
//! les fichiers présents viennent forcément de l'un ou de l'autre : on sait donc quoi finir et quoi effacer.

use crate::export::{graphe, Pages, Plume};
use crate::modele::*;
use crate::observatoire::Observatoire;
use crate::sim;
use std::fs::{self, File, TryLockError};
use std::io;
use std::path::{Path, PathBuf};

pub(crate) const VERSION: &str = env!("CARGO_PKG_VERSION");

/// Un monde créé par cette version aurait-il ici la même histoire ? Seul le dernier chiffre peut différer : 0.9.0 et 0.9.4 vont ensemble, pas 0.9 et 0.10.
pub(crate) fn meme_histoire(version: &str) -> bool { version.rsplit_once('.').map(|x| x.0) == VERSION.rsplit_once('.').map(|x| x.0) }

/// Dossier privé du programme. Obsidian ignore ceux qui commencent par un point.
const PRIVE: &str = ".chronique";

pub struct Vivant {
    pub w: Monde,
    /// Tout ce que la carte a besoin de savoir du passé.
    pub vue: Observatoire,
    pub dossier: PathBuf,
    /// Ce que le programme a écrit et qui est encore sur le disque.
    ecrites: Pages,
    /// Tant qu'il est tenu, aucun autre programme ne peut faire vivre ce dossier.
    _verrou: File,
}

struct Etat {
    version: String,
    graine: u64,
    population: usize,
    mois: i32,
    vise: i32,
    empreinte: u64,
}

impl Etat {
    fn lire(t: &str) -> Option<Etat> {
        let v = |cle: &str| t.lines().find_map(|l| l.strip_prefix(cle)?.strip_prefix('='));
        let e = Etat {
            version: v("version")?.into(), graine: v("graine")?.parse().ok()?, population: v("population")?.parse().ok()?,
            mois: v("mois")?.parse().ok()?, vise: v("vise")?.parse().ok()?, empreinte: v("empreinte")?.parse().ok()?,
        };
        (0 <= e.mois && e.mois <= e.vise).then_some(e)
    }
}

/// Un résumé de tout ce qui s'est passé : si les règles ont changé, il change aussi.
pub fn empreinte(w: &Monde) -> u64 {
    let mut h = 0xcbf2_9ce4_8422_2325u64;
    let mut mele = |t: &[u8]| for &b in t { h = (h ^ b as u64).wrapping_mul(0x100_0000_01b3); };
    for e in &w.evts {
        mele(&e.date.to_le_bytes());
        mele(e.titre.as_bytes());
        mele(e.texte.as_bytes());
    }
    mele(&w.personnes.len().to_le_bytes());
    mele(&w.or_total().to_le_bytes());
    h
}

fn pages(w: &Monde) -> Pages {
    let plume = Plume::new(w);
    let mut p = plume.pages();
    p.insert("En direct.md".into(), plume.en_direct());
    p
}

impl Vivant {
    /// Crée le monde, ou le reprend là où il s'était arrêté.
    pub fn ouvrir(dossier: &Path, graine: u64, population: Option<usize>) -> Result<Vivant, String> {
        let nom = dossier.display();
        let io = |e: io::Error| format!("Impossible d'ouvrir « {nom} » : {e}");
        let prive = dossier.join(PRIVE);
        let fichier = prive.join("etat");
        if !fichier.exists() && dossier.exists() {
            for f in fs::read_dir(dossier).map_err(io)? {
                if f.map_err(io)?.file_name() != PRIVE {
                    return Err(format!("« {nom} » existe déjà et n'est pas un monde vivant. Rien n'a été touché : choisis un autre --sortie."));
                }
            }
        }
        fs::create_dir_all(&prive).map_err(io)?;
        let verrou = File::create(prive.join("verrou")).map_err(io)?;
        match verrou.try_lock() {
            Ok(()) => {}
            Err(TryLockError::WouldBlock) => return Err(format!("« {nom} » vit déjà dans un autre terminal.")),
            Err(TryLockError::Error(e)) => return Err(io(e)),
        }
        let etat = match fs::read_to_string(&fichier) {
            Ok(t) => Some(Etat::lire(&t).ok_or_else(|| format!("« {} » est illisible.", fichier.display()))?),
            Err(e) if e.kind() == io::ErrorKind::NotFound => None,
            Err(e) => return Err(io(e)),
        };
        let neuf = etat.is_none();
        let e = etat.unwrap_or_else(|| Etat { version: VERSION.into(), graine, population: population.unwrap_or(1000), mois: 0, vise: 0, empreinte: 0 });
        let autres_regles = format!("Ce monde a été créé par une autre version du programme ({}, ici {VERSION}) : son histoire ne serait plus la même. Rien n'a été touché. Lance un nouveau monde avec un autre --sortie.", e.version);
        if !meme_histoire(&e.version) { return Err(autres_regles); }
        if e.graine != graine { return Err(format!("« {nom} » contient le monde {}, pas le monde {graine}.", e.graine)); }
        if population.is_some_and(|p| p != e.population) { return Err(format!("« {nom} » a été créé avec --population {}.", e.population)); }

        let mut w = sim::creer(Config { graine, annees: 0, population: e.population });
        let mut vue = Observatoire::new(&w);
        vue.avancer(&mut w, e.mois);
        if !neuf && empreinte(&w) != e.empreinte { return Err(autres_regles); }
        // Avant le premier mois, rien n'est encore écrit.
        let mut ecrites = if e.mois > 0 { pages(&w) } else { Pages::new() };
        if e.vise > e.mois {
            // Coupé en plein pas : seul le disque sait ce qui a été écrit.
            vue.avancer(&mut w, e.vise - e.mois);
            ecrites.append(&mut pages(&w));
            for (chemin, t) in ecrites.iter_mut() { *t = fs::read_to_string(dossier.join(chemin)).unwrap_or_default(); }
        }
        ecrites.retain(|chemin, _| dossier.join(chemin).exists());

        let mut v = Vivant { w, vue, dossier: dossier.into(), ecrites, _verrou: verrou };
        if neuf {
            v.noter(0, 0).map_err(io)?;
            fs::create_dir_all(dossier.join(".obsidian")).map_err(io)?;
            v.poser(".obsidian/graph.json", &graphe()).map_err(io)?;
        }
        if v.w.joues > 0 {
            v.publier().map_err(io)?;
            v.noter(v.w.joues, v.w.joues).map_err(io)?;
        }
        Ok(v)
    }

    /// Joue `n` mois, puis met le dossier à jour. Rend le nombre de fichiers touchés.
    pub fn avancer(&mut self, n: i32) -> io::Result<usize> {
        self.noter(self.w.joues, self.w.joues + n)?;
        self.vue.avancer(&mut self.w, n);
        let touches = self.publier()?;
        self.noter(self.w.joues, self.w.joues)?;
        Ok(touches)
    }

    /// Refait `monde.db`. Trop long pour chaque pas : on le fait aux pauses.
    #[cfg(feature = "sqlite")]
    pub fn base(&self) -> Result<(), String> {
        let tmp = self.dossier.join(PRIVE).join("monde.db");
        for f in [tmp.clone(), tmp.with_extension("db-journal")] {
            if f.exists() { fs::remove_file(f).map_err(|e| e.to_string())?; }
        }
        crate::base::ecrire(&self.w, &Plume::new(&self.w), &tmp).map_err(|e| e.to_string())?;
        fs::rename(tmp, self.dossier.join("monde.db")).map_err(|e| e.to_string())
    }

    fn noter(&self, mois: i32, vise: i32) -> io::Result<()> {
        self.poser(&format!("{PRIVE}/etat"), &format!("version={VERSION}\ngraine={}\npopulation={}\nmois={mois}\nvise={vise}\nempreinte={}\n",
            self.w.cfg.graine, self.w.cfg.population, empreinte(&self.w)))
    }

    /// Écrit à côté puis renomme : un lecteur voit l'ancienne page ou la nouvelle, jamais une moitié.
    fn poser(&self, chemin: &str, t: &str) -> io::Result<()> {
        let tmp = self.dossier.join(PRIVE).join("tmp");
        fs::write(&tmp, t)?;
        fs::rename(tmp, self.dossier.join(chemin))
    }

    /// N'écrit que ce qui a changé, et n'efface que ce que le programme avait écrit.
    fn publier(&mut self) -> io::Result<usize> {
        let neuves = pages(&self.w);
        let mut n = 0;
        for (chemin, t) in &neuves {
            let ancienne = self.ecrites.get(chemin);
            if ancienne == Some(t) { continue; }
            let f = self.dossier.join(chemin);
            fs::create_dir_all(f.parent().unwrap())?;
            if ancienne.is_none() && f.exists() { mettre_de_cote(&f)?; }
            self.poser(chemin, t)?;
            n += 1;
        }
        // Les anciennes pages partent en dernier : à tout instant, chaque lien mène quelque part.
        for chemin in self.ecrites.keys().filter(|c| !neuves.contains_key(*c)) {
            let f = self.dossier.join(chemin);
            match fs::remove_file(&f) {
                Err(e) if e.kind() != io::ErrorKind::NotFound => return Err(e),
                _ => {}
            }
            // Échoue si le dossier sert encore : c'est voulu.
            let _ = fs::remove_dir(f.parent().unwrap());
            n += 1;
        }
        self.ecrites = neuves;
        Ok(n)
    }
}

/// Une note du lecteur porte le nom d'une page à écrire : on la garde sous un autre nom.
fn mettre_de_cote(f: &Path) -> io::Result<()> {
    let nom = f.file_stem().unwrap().to_string_lossy();
    let ext = f.extension().unwrap_or_default().to_string_lossy();
    let libre = (1..).map(|i| f.with_file_name(format!("{nom} (note gardée {i}).{ext}"))).find(|p| !p.exists()).unwrap();
    fs::rename(f, libre)
}
