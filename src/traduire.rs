//! Passer du grand monde au petit sans confondre leurs modèles.
//!
//! `Instantane` décrit un lieu du grand moteur ; `Monde` est le monde jouable du petit moteur.
//! Les deux n'ont ni les mêmes identifiants, ni les mêmes dates, ni les mêmes maisons. Ce module
//! construit donc un **monde d'accueil technique** neuf et valide, puis y installe un nombre borné
//! de foyers entiers du lieu exporté. Ce socle et le village d'accueil sont inventés pour rendre le
//! petit moteur utilisable : ils ne sont pas une copie du continent, de son plan ou de sa population.
//! Le plan de la bulle reste dérivé du petit `Monde` par `bulle::plan::Plan::new`.
//!
//! Repères : `traduire()` fait la sélection et l'injection ; `traduire_pour_jouer()` impose en plus
//! le foyer d'une personne désignée par son nom ou son `Aid`. `Traduction` garde la correspondance
//! `Aid ↔ Pid` dans un module dédié ([`crate::correspondance`]), les noms titrés et ce qui n'a pas
//! pu être traduit. Les dates sont décalées sur l'horloge d'accueil, sauf pour les vies marquées
//! par le brouillard, dont l'âge vécu est préservé. Les liens vers des personnes hors sélection
//! sont abandonnés, jamais remplacés par des inconnus. `cfg` décrit seulement la création du socle
//! technique : il ne suffit pas à rouvrir une traduction. Aucun fichier de partie n'est écrit ;
//! le jeu relit l'instantané à chaque ouverture avec `--instantane` et reconstruit ce monde de
//! façon déterministe. La table de correspondance se sauvegarde à part (`ecrire_correspondance`),
//! dans un fichier `.corr` à côté du `.chr` : c'est elle qui permettra, plus tard, de faire
//! remonter les actes du joueur vers le grand registre.

use crate::correspondance::Correspondance;
use crate::grand::ames::{self, Aid, Date as DateGrand, Metier as MetierGrand, Trait, MAGE};
use crate::grand::descendre::{Instantane, PersonneVu};
use crate::grand::fiches::combien;
use crate::grand::noms;
use crate::grand::registre::Fin;
use crate::modele::{an as an_petit, Config, Date as DatePetit, Don, Famille, Lid, Metier as MetierPetit, Monde, Personne, Pid, Sexe, Terrain, Traits};
use crate::modele::mettre;
use crate::sim;
use std::collections::{BTreeMap, BTreeSet};
use std::io::Write;
use std::path::{Path, PathBuf};

/// Nombre de personnes (vivantes et mortes) au-delà duquel on ne traduit pas sans demande explicite.
pub const MAXIMUM_DEFAUT: usize = 120;
/// Limite de sécurité pour ne pas créer une bulle de plusieurs dizaines de milliers de corps.
pub const MAXIMUM_ABSOLU: usize = 2000;
/// Population du monde technique qui entoure le lieu traduit.
const AMES_ACCUEIL: usize = 100;
/// Âge du monde technique : vingt ans pour éprouver ses index et trouver une ombre de témoin.
const ANS_ACCUEIL: i32 = 20;

/// Une personne du grand monde et sa place dans le petit.
#[derive(Clone, PartialEq, Eq, Debug)]
pub struct PersonneTraduit {
    pub aid: Aid,
    pub pid: Pid,
    /// Le nom tel que le grand monde le disait, titres compris.
    pub nom: String,
    /// Vivant à la date de l'instantané, pas nécessairement vivant aujourd'hui dans le registre.
    pub vivant: bool,
    /// La porte du foyer d'origine, conservée comme repère pour le futur rendu.
    pub porte: u32,
}

/// Un petit monde valide et le mode d'emploi de ce qui y a été installé.
pub struct Traduction {
    pub monde: Monde,
    /// Le lieu neuf qui porte le nom du lieu exporté.
    pub lieu: Lid,
    pub personnes: Vec<PersonneTraduit>,
    /// La table bidirectionnelle Aid ↔ Pid, persistante : le fondement du retour vers le grand monde.
    pub correspondance: Correspondance,
    pub foyers: usize,
    pub foyers_ignores: usize,
    pub personnes_ignorees: usize,
    /// Liens parentaux et couples effectivement repris, comptés une fois chacun.
    pub liens_conserves: usize,
    /// Liens non repris : cible hors sélection, lien non réciproque ou loi du petit moteur.
    pub liens_ecartes: usize,
    pub nom_lieu: String,
    pub date_source: DateGrand,
    pub graine_source: u64,
    pub date_accueil: DatePetit,
    pub graine_accueil: u64,
}

impl Traduction {
    pub fn vivants(&self) -> usize { self.personnes.iter().filter(|p| p.vivant).count() }
    pub fn morts(&self) -> usize { self.personnes.len() - self.vivants() }
    /// Les fautes du petit monde, vides si la traduction est acceptable.
    pub fn fautes(&self) -> Vec<String> { self.monde.lois(0) }

    /// Écrit la table de correspondance dans un fichier, à côté de l'instantané.
    /// Le chemin est dérivé du `.chr` : `montfaucon.chr` donne `montfaucon.corr`.
    pub fn ecrire_correspondance(&self, chemin_instantane: &Path) -> std::io::Result<PathBuf> {
        use crate::grand::garder::Garde;
        let chemin = chemin_instantane.with_extension("corr");
        let mut octets = Vec::new();
        self.correspondance.ecrire(&mut octets);
        std::fs::File::create_new(&chemin)?.write_all(&octets)?;
        Ok(chemin)
    }

    /// Relit une table de correspondance depuis son fichier `.corr`.
    pub fn lire_correspondance(chemin_instantane: &Path) -> Option<Correspondance> {
        use crate::grand::garder::Garde;
        let chemin = chemin_instantane.with_extension("corr");
        let octets = std::fs::read(&chemin).ok()?;
        Correspondance::lire(&mut octets.as_slice())
    }
    /// Ce qu'on en dit dans le terminal, sans prétendre que tout le lieu a été traduit.
    pub fn resume(&self) -> String {
        let premiers: Vec<String> = self.personnes.iter().take(4).map(|p| format!("{} ({})", p.nom, if p.vivant { "vivant" } else { "mort" })).collect();
        let lois = self.fautes();
        let traduites = combien(self.personnes.len() as i64, "personne traduite", "personnes traduites");
        let vivantes = combien(self.vivants() as i64, "vivante", "vivantes");
        let morts = combien(self.morts() as i64, "morte", "mortes");
        let foyers = combien(self.foyers as i64, "foyer", "foyers");
        let ignorees = combien(self.personnes_ignorees as i64, "personne laissée de côté", "personnes laissées de côté");
        let foyers_ignores = combien(self.foyers_ignores as i64, "foyer laissé de côté", "foyers laissés de côté");
        let indexes = combien(self.monde.par_lieu[self.lieu].len() as i64, "vivant indexé", "vivants indexés");
        let corresp = combien(self.correspondance.len() as i64, "correspondance Aid ↔ Pid", "correspondances Aid ↔ Pid");
        format!(
            concat!(
                "{} — an {} du grand monde : {} ({}, {}) dans {} ; {} et {}.\n",
                "Monde d'accueil : graine {}, an {}, lieu {} « {} », {}. Liens repris : {}, non repris : {}.\n",
                "Lois du petit monde : {}\nLimites : plan physique, or, maisons nobles et états absents du fichier non traduits.\n",
                "Table de correspondance : {}.\nPremiers noms : {}.",
            ),
            self.nom_lieu, ames::an(self.date_source), traduites, vivantes, morts, foyers, ignorees, foyers_ignores,
            self.graine_accueil, an_petit(self.date_accueil), self.lieu, self.monde.lieux[self.lieu].nom, indexes,
            self.liens_conserves, self.liens_ecartes, if lois.is_empty() { "aucune faute".into() } else { lois.join(" | ") }, corresp, premiers.join(", "),
        )
    }
}

#[derive(Clone, Copy)]
struct ATraduitre<'a> {
    personne: &'a PersonneVu,
    vivant: bool,
    porte: u32,
}

/// Lit un fichier `CHRONIQUE-LIEU` et le traduit. Les erreurs de format et de lois sont explicites.
pub fn lire_et_traduire(chemin: &Path, maximum: usize) -> Result<Traduction, String> {
    let x = Instantane::lire_fichier(chemin).ok_or_else(|| format!("« {} » n'est pas un instantané Chronique lisible.", chemin.display()))?;
    traduire(&x, maximum)
}

/// Lit un instantané et traduit le foyer de la personne demandée, pour jouer sa vie.
pub fn lire_et_traduire_pour_jouer(chemin: &Path, maximum: usize, qui: &str) -> Result<(Traduction, Pid), String> {
    let x = Instantane::lire_fichier(chemin).ok_or_else(|| format!("« {} » n'est pas un instantané Chronique lisible.", chemin.display()))?;
    traduire_pour_jouer(&x, maximum, qui)
}

fn verifier_maximum(maximum: usize) -> Result<(), String> {
    if maximum == 0 || maximum > MAXIMUM_ABSOLU { Err(format!("Le maximum doit être entre 1 et {MAXIMUM_ABSOLU} personnes.")) } else { Ok(()) }
}

/// Traduit au plus `maximum` personnes, en ne coupant jamais un foyer.
///
/// Les foyers sont pris dans l'ordre de leurs portes. Un foyer qui ne rentre pas dans le budget est
/// laissé de côté, et la sélection continue : le résultat est déterministe et borné. Les morts des
/// foyers choisis sont importés comme morts, hors des index de vivants. Les autres états du petit
/// moteur (or, dettes, rumeurs, projets, maisons nobles) restent ceux du monde d'accueil : l'instantané
/// ne les contient pas et il serait faux de les inventer.
pub fn traduire(x: &Instantane, maximum: usize) -> Result<Traduction, String> {
    verifier_maximum(maximum)?;
    traduire_selection(x, maximum, None)
}

/// Traduit une vie jouable désignée par son nom entier ou par `#Aid`, et rend son `Pid`.
/// Son foyer est imposé dans la sélection, puis les autres foyers remplissent le budget comme d'habitude.
pub fn traduire_pour_jouer(x: &Instantane, maximum: usize, qui: &str) -> Result<(Traduction, Pid), String> {
    verifier_maximum(maximum)?;
    let (foyer, aid) = choisir_personne(x, qui)?;
    let a = traduire_selection(x, maximum, Some(foyer))?;
    let pid = a.personnes.iter().find(|p| p.aid == aid).map(|p| p.pid)
        .ok_or_else(|| format!("La personne #{} n'a pas été installée dans le monde traduit.", aid))?;
    verifier_vie_jouable(&a, pid)?;
    Ok((a, pid))
}

fn traduire_selection(x: &Instantane, maximum: usize, impose: Option<usize>) -> Result<Traduction, String> {
    let (choisis, total) = choisir_foyers(x, maximum, impose)?;
    let mut a: Vec<ATraduitre> = vec![];
    for &i in &choisis {
        let f = &x.foyers[i];
        a.extend(f.gens.iter().map(|p| ATraduitre { personne: p, vivant: true, porte: f.porte }));
        a.extend(f.croix.iter().map(|p| ATraduitre { personne: p, vivant: false, porte: f.porte }));
    }
    a.sort_by_key(|p| p.personne.id);
    let mut vus = BTreeMap::new();
    for p in &a {
        if p.personne.id == 0 { return Err("L'instantané contient l'identifiant zéro, réservé à « personne ».".into()); }
        if vus.insert(p.personne.id, ()).is_some() { return Err(format!("L'identifiant {} apparaît deux fois dans la sélection.", p.personne.id)); }
        verifier_dates(p.personne, p.vivant, x.date)?;
    }
    let total_source: usize = x.foyers.iter().map(|f| f.gens.len() + f.croix.len()).sum();
    let (mut w, graine_accueil) = monde_accueil(x)?;
    let vivants_selectionnes = a.iter().filter(|p| p.vivant).count();
    let delta = w.date.checked_sub(x.date).ok_or_else(|| format!("La date de « {} » est trop éloignée de celle du monde d'accueil.", x.nom))?;
    let lieu = ajouter_lieu(&mut w, x, vivants_selectionnes)?;
    let mut pids: BTreeMap<Aid, Pid> = BTreeMap::new();
    let mut sources: BTreeMap<Aid, ATraduitre> = BTreeMap::new();
    let mut familles: BTreeMap<(u16, bool), usize> = BTreeMap::new();
    let mut traduits: Vec<PersonneTraduit> = vec![];
    let mut correspondance = Correspondance::nouvelle(
        x.graine, x.date, x.lieu, graine_accueil, w.date, lieu, x.nom.clone(),
    );

    // Première passe : les identités et les dates. Les Pid suivent les Aid, donc les parents
    // (toujours plus anciens dans le grand registre) sont créés avant leurs enfants.
    for p in &a {
        let v = &p.personne.vie;
        let femme = v.femme();
        let sexe = if femme { Sexe::F } else { Sexe::H };
        // Le nom rendu peut dépendre du sexe : on ne fusionne pas deux familles que le petit
        // moteur devrait afficher différemment. Le nom titré reste dans `PersonneTraduit`.
        let cle = (v.famille, femme);
        let fid = match familles.get(&cle) {
            Some(&f) => f,
            None => {
                let f = w.familles.len();
                w.familles.push(Famille { nom: noms::famille(v.famille, femme), gens: vec![] });
                familles.insert(cle, f);
                f
            }
        };
        let (naissance, mort) = dates_traduites(p.personne, p.vivant, x.date, w.date, delta)?;
        let mut q = Personne::nouvelle(noms::prenom(v.prenom).into(), fid, sexe, naissance, lieu, traits(v.etoile), u64::from(v.etoile));
        q.metier = metier_petit(v.metier);
        q.mort = mort;
        q.cause_mort = if p.vivant { String::new() } else { v.fin.dire(femme).into() };
        q.evt_mort = None;
        q.evt_naissance = None;
        q.pere_reel = None;
        // Les maisons nobles, leurs terres et leurs trésors ne sont pas dans l'instantané :
        // tout importé reste un habitant sans maison noble dans le petit monde.
        q.maison = None;
        let mage = v.metier == MetierGrand::Mage || v.etat & MAGE != 0;
        q.genes = if mage { 2 } else { 0 };
        // Le fichier dit que le don est éveillé, pas qui le connaît : on ne le rend pas public.
        q.don = if mage { Don::Cache } else { Don::Aucun };
        // `raison` n'existe pas dans le grand registre : on la déduit de la folie, sans inventer
        // un événement ou un savoir. Les autres correspondances de traits sont dans `traits()`.
        q.raison = (100 - ames::caractere(v.etoile, Trait::Folie)).clamp(0, 100);
        let pid = w.personnes.len();
        w.personnes.push(q);
        w.familles[fid].gens.push(pid);
        if p.vivant {
            w.vivants.push(pid);
            mettre(&mut w.par_lieu[lieu], pid);
        }
        pids.insert(p.personne.id, pid);
        sources.insert(p.personne.id, *p);
        correspondance.inscrire(p.personne.id, pid)?;
        traduits.push(PersonneTraduit { aid: p.personne.id, pid, nom: p.personne.nom.clone(), vivant: p.vivant, porte: p.porte });
    }

    // Seconde passe : uniquement des liens internes et compatibles avec les lois du petit monde.
    let (mut liens_conserves, mut liens_ecartes) = (0, 0);
    for p in &a {
        let aid = p.personne.id;
        let pid = pids[&aid];
        let v = &p.personne.vie;
        for (parent_aid, mere) in [(v.mere, true), (v.pere, false)] {
            if parent_aid == 0 { continue; }
            let Some(&parent) = pids.get(&parent_aid) else { liens_ecartes += 1; continue };
            if parent_aid >= aid || !parent_valide(&w, pid, parent, mere) {
                liens_ecartes += 1;
                continue;
            }
            if mere { w.personnes[pid].mere = Some(parent); } else { w.personnes[pid].pere = Some(parent); }
            liens_conserves += 1;
        }
    }
    // Un couple est une seule arête, même si le fichier le décrit dans les deux sens. On compte
    // aussi les liens d'un mort ou d'une cible hors sélection parmi les liens écartés.
    let mut couples_vus = BTreeSet::new();
    for p in &a {
        let aid = p.personne.id;
        let autre_aid = p.personne.vie.conjoint;
        if autre_aid == 0 || !couples_vus.insert((aid.min(autre_aid), aid.max(autre_aid))) { continue; }
        let Some(&autre) = pids.get(&autre_aid) else { liens_ecartes += 1; continue };
        let pid = pids[&aid];
        let source_autre = sources[&autre_aid];
        let réciproque = source_autre.personne.vie.conjoint == aid;
        let deja_pris = w.personnes[pid].conjoint.is_some() || w.personnes[autre].conjoint.is_some();
        if !p.vivant || !source_autre.vivant || !réciproque || pid == autre || deja_pris
            || w.personnes[pid].sexe == w.personnes[autre].sexe || w.age(pid) < 18 || w.age(autre) < 18
        {
            liens_ecartes += 1;
            continue;
        }
        w.personnes[pid].conjoint = Some(autre);
        w.personnes[autre].conjoint = Some(pid);
        w.personnes[pid].unions = vec![autre];
        w.personnes[autre].unions = vec![pid];
        liens_conserves += 1;
    }
    // Les enfants ne sont pas une liste dans `Vie`, seulement un compte : on reconstruit la
    // sous-liste interne à partir des liens parentaux effectivement conservés.
    for p in &a {
        let pid = pids[&p.personne.id];
        let parents = [w.personnes[pid].mere, w.personnes[pid].pere];
        for parent in parents.into_iter().flatten() { mettre(&mut w.personnes[parent].enfants, pid); }
    }
    // `cfg.population` reste le paramètre de création du monde technique : `sans_moi` et les
    // sauvegardes s'en servent pour le reconstruire. Les personnes importées vivent dans les index
    // et dans la table de traduction, pas dans une fausse identité de création.
    let fautes = w.lois(0);
    if !fautes.is_empty() { return Err(format!("Le monde traduit enfreint ses lois : {}", fautes.join(" | "))); }
    let date_accueil = w.date;
    Ok(Traduction {
        monde: w,
        lieu,
        personnes: traduits,
        correspondance,
        foyers: choisis.len(),
        foyers_ignores: x.foyers.len() - choisis.len(),
        personnes_ignorees: total_source - total,
        liens_conserves,
        liens_ecartes,
        nom_lieu: x.nom.clone(),
        date_source: x.date,
        graine_source: x.graine,
        date_accueil,
        graine_accueil,
    })
}

/// Retrouve une personne dans tous les foyers, vivants et morts compris, sans la limiter à la sélection traduite.
fn choisir_personne(x: &Instantane, qui: &str) -> Result<(usize, Aid), String> {
    let recherche = qui.trim();
    if recherche.is_empty() { return Err("Le nom de la personne à jouer est vide. Donne son nom entier, ou #Aid.".into()); }
    let id = match recherche.strip_prefix('#') {
        Some(n) => Some(n.parse::<Aid>().map_err(|_| format!("« {recherche} » n'est pas un identifiant : écris # suivi d'un numéro, par exemple #12."))?),
        None => None,
    };
    if id == Some(0) { return Err("L'identifiant #0 est réservé à « personne » : choisis un autre #Aid.".into()); }
    let nom = id.is_none().then(|| recherche.to_lowercase());
    let mut trouves = vec![];
    for (i, f) in x.foyers.iter().enumerate() {
        for (p, vivant) in f.gens.iter().map(|p| (p, true)).chain(f.croix.iter().map(|p| (p, false))) {
            let correspond = id.map_or_else(|| nom.as_ref().is_some_and(|n| p.nom.to_lowercase() == *n), |aid| p.id == aid);
            if correspond { trouves.push((i, p, vivant)); }
        }
    }
    if trouves.len() > 1 {
        let liste = trouves.iter().take(8).map(|(i, p, vivant)| {
            format!("{} (#{}, porte {}, {})", p.nom, p.id, x.foyers[*i].porte, if *vivant { "vivant" } else { "mort" })
        }).collect::<Vec<_>>().join(", ");
        let suite = if trouves.len() > 8 { "…" } else { "" };
        return Err(format!("« {recherche} » désigne {} personnes : {liste}{suite}. Utilise #Aid, par exemple #12, pour lever l'ambiguïté.", trouves.len()));
    }
    let Some(&(i, p, vivant)) = trouves.first() else {
        return Err(if let Some(aid) = id {
            format!("Aucune personne ne porte l'identifiant #{aid} dans cet instantané.")
        } else {
            format!("Aucune personne ne s'appelle « {recherche} » dans cet instantané. Donne le nom entier, ou #Aid, par exemple #12.")
        });
    };
    if !vivant { return Err(format!("{} (#{}) est mort à la date de cet instantané : on ne peut pas jouer sa vie.", p.nom, p.id)); }
    if (0..18).contains(&p.age) { return Err(format!("{} (#{}) n'a que {} ans : on ne peut jouer qu'une personne de 18 ans ou plus.", p.nom, p.id, p.age)); }
    Ok((i, p.id))
}

fn verifier_vie_jouable(a: &Traduction, pid: Pid) -> Result<(), String> {
    let p = a.personnes.iter().find(|p| p.pid == pid).ok_or_else(|| format!("La personne {pid} n'appartient pas à cette traduction."))?;
    if !a.monde.vivant(pid) { return Err(format!("{} (#{}) est mort dans le monde traduit.", p.nom, p.aid)); }
    if !a.monde.adulte(pid) { return Err(format!("{} (#{}) n'a pas 18 ans dans le monde traduit.", p.nom, p.aid)); }
    if !a.monde.vie_libre(pid) {
        return Err(format!("La vie de {} (#{}) n'est pas libre dans le petit monde : en route, malade, tenue par quelqu'un, ou retenue par une autre règle. Choisis une autre personne.", p.nom, p.aid));
    }
    Ok(())
}

fn choisir_foyers(x: &Instantane, maximum: usize, impose: Option<usize>) -> Result<(Vec<usize>, usize), String> {
    let mut ordre: Vec<usize> = (0..x.foyers.len()).collect();
    ordre.sort_by_key(|&i| {
        let f = &x.foyers[i];
        (f.porte, f.gens.first().map_or(0, |p| p.id), i)
    });
    let mut choisis = vec![];
    let mut total = 0;
    if let Some(i) = impose {
        let f = &x.foyers[i];
        let n = f.gens.len() + f.croix.len();
        if n > maximum {
            let conseil = if maximum < MAXIMUM_ABSOLU { format!("Augmente --maximum, sans dépasser {MAXIMUM_ABSOLU}") } else { format!("La limite absolue est {MAXIMUM_ABSOLU} : ce foyer ne peut pas être traduit entier") };
            return Err(format!("Le foyer de la personne choisie compte {n} personnes, morts compris : il ne rentre pas dans le budget de {maximum}. {conseil}."));
        }
        choisis.push(i);
        total = n;
    }
    for i in ordre {
        if impose == Some(i) { continue; }
        let f = &x.foyers[i];
        let n = f.gens.len() + f.croix.len();
        if n == 0 { continue; }
        if total + n <= maximum { choisis.push(i); total += n; }
    }
    if choisis.is_empty() {
        let conseil = if maximum < MAXIMUM_ABSOLU { format!("augmente --maximum, sans dépasser {MAXIMUM_ABSOLU}") } else { format!("la limite absolue est {MAXIMUM_ABSOLU} : exporte un foyer plus petit") };
        return Err(format!("Aucun foyer entier ne rentre dans le budget de {maximum} personnes ; {conseil}."));
    }
    Ok((choisis, total))
}

/// Un monde technique sain ; `ajouter_lieu` garde le nom exporté même en cas d'homonyme.
fn monde_accueil(x: &Instantane) -> Result<(Monde, u64), String> {
    let mut derniere: Vec<String> = vec![];
    for essai in 0..6u64 {
        let graine = x.graine.wrapping_add(0x9E37_79B9_7F4A_7C15).wrapping_add(essai);
        let mut w = sim::creer(Config { graine, annees: 200, population: AMES_ACCUEIL });
        w.avancer(ANS_ACCUEIL * 12 + 3);
        let fautes = w.lois(0);
        let ombre = w.personnes.iter().any(|p| p.mort.is_some() && p.maison.is_none());
        if fautes.is_empty() && ombre { return Ok((w, graine)); }
        derniere = if fautes.is_empty() { vec!["aucune ombre pour ouvrir le monde en spectateur".into()] } else { fautes };
    }
    Err(format!("Impossible de former un monde d'accueil sain pour « {} » : {}", x.nom, derniere.join(" | ")))
}

/// Ajoute un village rattaché à un village existant. Le rattachement est réciproque pour que les
/// routes et les plans restent praticables ; la maison noble propriétaire reste celle de l'ancre.
fn ajouter_lieu(w: &mut Monde, x: &Instantane, vivants: usize) -> Result<Lid, String> {
    let ancre = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).min_by_key(|&l| (w.par_lieu[l].len(), l))
        .ok_or_else(|| "Le monde d'accueil n'a aucun village auquel rattacher le lieu.".to_string())?;
    let (x0, y0, proprietaire) = (w.lieux[ancre].x, w.lieux[ancre].y, w.lieux[ancre].proprietaire);
    // Le nom exporté est sacré. Si le monde technique utilise déjà ce nom, c'est son
    // village à lui qui prend un suffixe, jamais l'inverse.
    if let Some(ancien) = w.lieux.iter().position(|l| l.nom == x.nom) {
        let base = format!("{}-accueil", x.nom);
        let mut nom = base.clone();
        let mut k = 2;
        while w.lieux.iter().any(|l| l.nom == nom) { nom = format!("{base}-{k}"); k += 1; }
        w.lieux[ancien].nom = nom;
    }
    let lieu = w.lieux.len();
    let peuple = (vivants.max(1)) as i64;
    w.par_lieu.push(vec![]);
    w.lieux.push(crate::modele::Lieu::neuf(x.nom.clone(), Terrain::Plaine, (x0 + 120, y0 + 90), 60, peuple, peuple * 20));
    w.lieux[lieu].proprietaire = proprietaire;
    w.lieux[lieu].voisins = vec![ancre];
    w.lieux[ancre].voisins.push(lieu);
    Ok(lieu)
}

/// L'âge brut à la date de référence, avant que le brouillard ne retranche du vécu.
/// Un export légitime a toujours `PersonneVu.age <= age_brut` : `vecu()` ne fait que retrancher.
fn age_brut(p: &PersonneVu, vivant: bool, date: DateGrand) -> i32 {
    let v = &p.vie;
    let reference = if vivant { date } else { v.mort as DateGrand };
    reference.saturating_sub(v.ne as DateGrand).max(0) / 12
}

fn verifier_dates(p: &PersonneVu, vivant: bool, date: DateGrand) -> Result<(), String> {
    let v = &p.vie;
    if p.age < 0 || v.ne as DateGrand > date { return Err(format!("Dates impossibles pour {} (Aid {}).", p.nom, p.id)); }
    let brut = age_brut(p, vivant, date);
    if p.age > brut { return Err(format!("{} a un âge vécu supérieur à son âge brut ({} > {}) : instantané incohérent.", p.nom, p.age, brut)); }
    if vivant {
        if v.mort != 0 && (v.mort as DateGrand) <= date { return Err(format!("{} est dans les vivants alors que sa mort précède la date.", p.nom)); }
    } else if v.mort == 0 || v.fin == Fin::Vivant || (v.mort as DateGrand) > date || (v.mort as DateGrand) < date.saturating_sub(12) {
        return Err(format!("{} est dans les morts sans une mort cohérente avec la date.", p.nom));
    }
    Ok(())
}

fn decaler(date: DateGrand, delta: DatePetit, p: &PersonneVu) -> Result<DatePetit, String> {
    date.checked_add(delta).ok_or_else(|| format!("Dates impossibles après translation pour {} (Aid {}).", p.nom, p.id))
}

/// Décale les dates sans changer les durées. Pour une vie dont `vecu` retranche le brouillard,
/// on repose la naissance sur l'âge vécu, puis les liens incompatibles sont écartés plus loin.
/// Les dates importées restent positives et bornées par l'horloge d'accueil : un fichier forgé
/// ne peut donc pas faire déborder les âges lors des mois simulés ensuite.
fn dates_traduites(p: &PersonneVu, vivant: bool, source: DateGrand, accueil: DatePetit, delta: i32) -> Result<(DatePetit, Option<DatePetit>), String> {
    let v = &p.vie;
    let reference_accueil = if vivant { accueil } else { decaler(v.mort as DateGrand, delta, p)? };
    let brut = age_brut(p, vivant, source);
    let naissance = if p.age == brut {
        decaler(v.ne as DateGrand, delta, p)?
    } else {
        p.age.checked_mul(12).and_then(|age| reference_accueil.checked_sub(age))
            .ok_or_else(|| format!("Dates impossibles après translation pour {} (Aid {}).", p.nom, p.id))?
    };
    let mort = if vivant { None } else { Some(decaler(v.mort as DateGrand, delta, p)?) };
    if reference_accueil < 0 || naissance < 0 || naissance > reference_accueil || mort.is_some_and(|m| m < 0 || naissance > m || m > accueil) {
        return Err(format!("Dates impossibles après translation pour {} (Aid {}).", p.nom, p.id));
    }
    Ok((naissance, mort))
}

fn parent_valide(w: &Monde, enfant: Pid, parent: Pid, mere: bool) -> bool {
    let e = &w.personnes[enfant];
    let p = &w.personnes[parent];
    if parent == enfant || p.sexe != if mere { Sexe::F } else { Sexe::H } { return false; }
    if e.naissance.checked_sub(p.naissance).is_none_or(|ecart| ecart < 17 * 12) { return false; }
    !mere || p.mort.is_none_or(|m| m >= e.naissance)
}

/// Les traits viennent de l'étoile, comme dans le grand monde. L'avidité n'y a pas d'équivalent :
/// elle reste neutre (50), plutôt que d'inventer une histoire à partir d'un autre trait.
fn traits(e: ames::Etoile) -> Traits {
    let c = |t| ames::caractere(e, t);
    Traits {
        ambition: c(Trait::Ambition), honneur: c(Trait::Parole), courage: c(Trait::Courage), ruse: c(Trait::Ruse),
        compassion: c(Trait::Compassion), avidite: 50, piete: c(Trait::Foi), armes: c(Trait::Guerre),
    }
}

/// Table de repli exhaustive : le petit moteur a six métiers, le grand seize.
/// Les choix sans équivalent exact sont assumés ici et documentés dans le wiki.
fn metier_petit(m: MetierGrand) -> MetierPetit {
    match m {
        MetierGrand::Marchand => MetierPetit::Marchand,
        MetierGrand::Pretre => MetierPetit::Pretre,
        MetierGrand::Soldat => MetierPetit::Chevalier,
        MetierGrand::Noble => MetierPetit::Noble,
        MetierGrand::Artisan | MetierGrand::Forgeron | MetierGrand::Macon | MetierGrand::Mineur | MetierGrand::Scribe => MetierPetit::Artisan,
        MetierGrand::Paysan | MetierGrand::Berger | MetierGrand::Pecheur | MetierGrand::Marin | MetierGrand::Mage | MetierGrand::Mendiant | MetierGrand::Captif => MetierPetit::Paysan,
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::bulle::Bulle;
    use crate::grand::descendre::FoyerVu;
    use crate::grand::loupe::Loupe;
    use crate::grand::traces::Traces;
    use crate::grand::{Taille, Terre};
    use crate::vivant::empreinte;

    fn personne(id: Aid, naissance: DateGrand, age: i32, femme: bool) -> PersonneVu {
        let vie = crate::grand::registre::Vie {
            ne: naissance as u16,
            prenom: noms::code(0, femme, id),
            etat: if femme { ames::FEMME } else { 0 },
            metier: MetierGrand::Paysan,
            ..Default::default()
        };
        let nom = format!("{} {}", noms::prenom(vie.prenom), noms::famille(vie.famille, femme));
        PersonneVu { id, nom, vie, age }
    }

    fn personne_morte(id: Aid, naissance: DateGrand, mort: DateGrand, age: i32) -> PersonneVu {
        let mut p = personne(id, naissance, age, false);
        p.vie.mort = mort as u16;
        p.vie.fin = Fin::Maladie;
        p
    }

    fn instantane_avec(gens: Vec<PersonneVu>, croix: Vec<PersonneVu>) -> Instantane {
        Instantane {
            lieu: 0,
            nom: "Bourg-test".into(),
            date: ames::DEBARQUEMENT,
            graine: 4,
            taille: Taille::Royaume,
            plan: Default::default(),
            foyers: vec![FoyerVu { porte: 7, gens, croix }],
        }
    }

    /// Un foyer avec deux parents, leur enfant, un couple et une morte.
    /// La morte désigne le mari sans réciprocité : ce lien doit être écarté, pas silencieusement repris.
    fn scene_liens() -> Instantane {
        let d = ames::DEBARQUEMENT;
        let (mut mere, mut pere) = (personne(1, d - 60 * 12, 60, true), personne(2, d - 60 * 12, 60, false));
        mere.vie.enfants = 1;
        pere.vie.enfants = 1;
        let mut enfant = personne(3, d - 10 * 12, 10, false);
        enfant.vie.mere = 1;
        enfant.vie.pere = 2;
        let mut mari = personne(4, d - 30 * 12, 30, false);
        let mut femme = personne(5, d - 30 * 12, 30, true);
        mari.vie.conjoint = 5;
        femme.vie.conjoint = 4;
        let mut morte = personne_morte(6, d - 30 * 12, d - 1, 29);
        morte.vie.conjoint = 4;
        instantane_avec(vec![mere, pere, enfant, mari, femme], vec![morte])
    }

    fn instantane_reel(annees: usize, date: Option<DateGrand>) -> Instantane {
        let mut t = Terre::creer(4, Taille::Royaume, None).unwrap();
        for _ in 0..annees { t.passer_un_an(); }
        let w = Loupe::new(t);
        let traces = Traces::faire(&w.t);
        let d = date.unwrap_or(w.date - 1);
        let l = (0..w.lieux.len()).max_by_key(|&l| w.residents(l, d).len()).unwrap();
        w.instantane(&traces, l, d).unwrap()
    }

    #[test]
    fn un_instantane_devient_un_monde_valide_et_ouvrable() {
        let x = instantane_reel(60, None);
        let a = traduire(&x, 40).unwrap();
        assert!(a.vivants() > 0 && a.personnes.len() <= 40);
        assert_eq!(a.monde.lieux[a.lieu].nom, x.nom);
        assert_eq!(a.monde.par_lieu[a.lieu].len(), a.vivants());
        assert!(a.fautes().is_empty(), "{}", a.fautes().join("\n"));
        for p in &a.personnes {
            let source = x.foyers.iter().flat_map(|f| f.gens.iter().chain(&f.croix)).find(|q| q.id == p.aid).unwrap();
            assert_eq!(p.nom, source.nom);
            assert_eq!(a.monde.personnes[p.pid].prenom, noms::prenom(source.vie.prenom));
            assert_eq!(a.monde.vivant(p.pid), p.vivant);
            if p.vivant { assert_eq!(a.monde.age(p.pid), source.age, "âge de {}", p.nom); }
            else { assert!(a.monde.personnes[p.pid].mort.is_some()); }
        }
        // Deux traductions du même fichier ont la même histoire et la même table d'identifiants.
        let b = traduire(&x, 40).unwrap();
        assert_eq!(a.personnes, b.personnes);
        assert_eq!(empreinte(&a.monde), empreinte(&b.monde));
        assert_eq!(a.monde.vivants, b.monde.vivants);
        assert_eq!(a.monde.par_lieu, b.monde.par_lieu);
        assert_eq!((a.liens_conserves, a.liens_ecartes), (b.liens_conserves, b.liens_ecartes));
        // Pas de repli sur `Bulle::new` : le monde réel s'ouvre bien en spectateur.
        let mut bulle = Bulle::regarder(a.monde.clone(), a.lieu).expect("le monde traduit doit avoir un témoin");
        assert!(bulle.temoin && bulle.w.joueur.is_none());
        for _ in 0..32 { bulle.tic(); }
        assert!(!bulle.corps.is_empty());
        assert!(traduire(&x, 0).is_err());
        assert!(traduire(&x, MAXIMUM_ABSOLU + 1).is_err());
    }

    #[test]
    fn les_liens_reels_sont_conserves_et_le_temoin_laisse_vivre_le_monde() {
        let x = scene_liens();
        let a = traduire(&x, 6).unwrap();
        assert_eq!((a.personnes.len(), a.vivants(), a.morts()), (6, 5, 1));
        assert_eq!(a.monde.cfg.population, AMES_ACCUEIL);
        assert_eq!((a.liens_conserves, a.liens_ecartes), (3, 1));
        assert!(a.fautes().is_empty(), "{}", a.fautes().join("\n"));
        let pid = |aid| a.personnes.iter().find(|p| p.aid == aid).unwrap().pid;
        let (mere, pere, enfant, mari, femme, morte) = (pid(1), pid(2), pid(3), pid(4), pid(5), pid(6));
        assert_eq!(a.monde.personnes[enfant].mere, Some(mere));
        assert_eq!(a.monde.personnes[enfant].pere, Some(pere));
        assert!(a.monde.personnes[mere].enfants.contains(&enfant));
        assert!(a.monde.personnes[pere].enfants.contains(&enfant));
        assert_eq!(a.monde.personnes[mari].conjoint, Some(femme));
        assert_eq!(a.monde.personnes[femme].conjoint, Some(mari));
        assert_eq!(a.monde.personnes[mari].unions, vec![femme]);
        assert_eq!(a.monde.personnes[femme].unions, vec![mari]);
        assert_eq!(a.monde.personnes[morte].conjoint, None);
        assert!(!a.monde.vivant(morte) && !a.monde.par_lieu[a.lieu].contains(&morte));
        // Le témoin est bien un mort sans corps, et les habitants traduits sont visibles.
        let joues = a.monde.joues;
        let mut bulle = Bulle::regarder(a.monde.clone(), a.lieu).expect("une morte doit pouvoir servir de témoin");
        assert!(bulle.temoin && bulle.w.joueur.is_none());
        assert!(bulle.w.personnes[bulle.moi].mort.is_some());
        assert!(bulle.corps_de(bulle.moi).is_none());
        assert!(bulle.corps.iter().any(|c| a.personnes.iter().any(|p| p.vivant && p.pid == c.qui)));
        // Deux journées de tics franchissent plusieurs changements de mois, pas seulement 32 images.
        for _ in 0..2 * crate::bulle::JOUR { bulle.tic(); }
        assert!(bulle.w.joues > joues);
        assert!(bulle.w.lois(0).is_empty(), "{}", bulle.w.lois(0).join("\n"));
    }

    #[test]
    fn les_liens_asymetriques_et_les_budgets_trop_petits_sont_refuses_proprement() {
        let d = ames::DEBARQUEMENT;
        let mut enfant = personne(1, d - 10 * 12, 10, false);
        let mut parent = personne(2, d - 60 * 12, 60, true);
        enfant.vie.mere = 2; // Un parent ne peut pas avoir un Aid plus grand que son enfant.
        parent.vie.conjoint = 1; // Lien non réciproque, et l'enfant est trop jeune.
        let x = instantane_avec(vec![enfant, parent], vec![]);
        let a = traduire(&x, 2).unwrap();
        assert_eq!((a.liens_conserves, a.liens_ecartes), (0, 2));
        let pid = |aid| a.personnes.iter().find(|p| p.aid == aid).unwrap().pid;
        assert_eq!(a.monde.personnes[pid(1)].mere, None);
        assert_eq!(a.monde.personnes[pid(1)].conjoint, None);
        assert_eq!(a.monde.personnes[pid(2)].conjoint, None);
        assert!(a.fautes().is_empty());

        // Un foyer trop grand ne bloque pas la sélection des foyers suivants qui rentrent.
        let petit = personne(10, d - 30 * 12, 30, false);
        let petit2 = personne(11, d - 30 * 12, 30, true);
        let mut x = instantane_avec(vec![petit, petit2], vec![]);
        x.foyers[0].porte = 1;
        x.foyers.push(FoyerVu { porte: 2, gens: vec![
            personne(12, d - 30 * 12, 30, false), personne(13, d - 30 * 12, 30, false), personne(14, d - 30 * 12, 30, false),
        ], croix: vec![] });
        let a = traduire(&x, 2).unwrap();
        assert_eq!((a.personnes.len(), a.foyers, a.foyers_ignores, a.personnes_ignorees), (2, 1, 1, 3));
        assert!(traduire(&x, 1).err().unwrap().contains("sans dépasser 2000"));
        let trop_grand = instantane_avec((1..=2001).map(|id| personne(id, d - 30 * 12, 30, false)).collect(), vec![]);
        let erreur = traduire(&trop_grand, MAXIMUM_ABSOLU).err().unwrap();
        assert!(erreur.contains("limite absolue") && !erreur.contains("augmente --maximum"));
    }

    #[test]
    fn un_instantane_historique_et_un_homonyme_restent_lisibles() {
        let x = instantane_reel(60, Some(ames::DEBARQUEMENT + 20 * 12));
        // Soixante ans sont simulés, mais l'instantané demandé est bien celui de l'an 21.
        assert_eq!(x.date, ames::DEBARQUEMENT + 20 * 12);
        let a = traduire(&x, 40).unwrap();
        assert_eq!(a.date_source, x.date);
        assert!(a.vivants() > 0);
        assert!(a.fautes().is_empty(), "{}", a.fautes().join("\n"));
        for p in a.personnes.iter().filter(|p| p.vivant) {
            let source = x.foyers.iter().flat_map(|f| &f.gens).find(|q| q.id == p.aid).unwrap();
            assert_eq!(a.monde.age(p.pid), source.age);
        }

        let mut x = scene_liens();
        let (h, _) = monde_accueil(&x).unwrap();
        let nom = h.lieux[0].nom.clone();
        x.nom = nom.clone();
        let a = traduire(&x, 6).unwrap();
        assert_eq!(a.monde.lieux[a.lieu].nom, nom);
        assert_eq!(a.monde.lieux.iter().filter(|l| l.nom == nom).count(), 1);
        assert!(a.monde.lieux.iter().any(|l| l.nom == format!("{nom}-accueil")));
    }

    #[test]
    fn un_fichier_illisible_ou_des_dates_impossibles_ne_panique_pas() {
        let chemin = std::env::temp_dir().join(format!("chronique-traduire-invalide-{}.chr", std::process::id()));
        std::fs::write(&chemin, b"ceci n'est pas un instantane").unwrap();
        assert!(lire_et_traduire(&chemin, 40).is_err());
        let _ = std::fs::remove_file(&chemin);

        let d = ames::DEBARQUEMENT;
        let mut x = instantane_avec(vec![personne(1, d - 30 * 12, 30, false)], vec![]);
        x.foyers[0].gens[0].vie.ne = (d + 12) as u16;
        assert!(traduire(&x, 1).is_err());
        let mut x = instantane_avec(vec![personne(1, d - 30 * 12, 30, false), personne(1, d - 30 * 12, 30, false)], vec![]);
        x.foyers[0].porte = 9;
        assert!(traduire(&x, 2).is_err());

        // Ces âges forgeaient autrefois un débordement i32, voire une naissance négative acceptée.
        let age_forge = instantane_avec(vec![personne(1, 0, 200_000_000, false)], vec![]);
        assert!(traduire(&age_forge, 1).is_err());
        let mut enfant = personne(2, 0, 0, false);
        enfant.vie.pere = 1;
        let parent_forge = personne_morte(1, 0, d - 12, 178_956_970);
        let ages_forges = instantane_avec(vec![enfant], vec![parent_forge]);
        assert!(traduire(&ages_forges, 2).is_err());

        // Même avec un âge égal à l'âge brut, une date extrême ne doit pas créer de naissance négative.
        let mut date_forgee = instantane_avec(vec![personne(1, 0, i32::MAX / 12, false)], vec![]);
        date_forgee.date = i32::MAX;
        let erreur = traduire(&date_forgee, 1).err().unwrap();
        assert!(erreur.contains("Dates impossibles après translation"), "{erreur}");
    }

    #[test]
    fn jouer_impose_le_foyer_de_la_personne_sans_changer_la_selection_par_defaut() {
        let d = ames::DEBARQUEMENT;
        let vivant = |id| personne(id, d - 30 * 12, 30, false);
        let mort = personne_morte(5, d - 30 * 12, d - 1, 29);
        let mut x = instantane_avec(vec![], vec![]);
        x.foyers = vec![
            FoyerVu { porte: 1, gens: vec![vivant(1), vivant(2)], croix: vec![] },
            FoyerVu { porte: 2, gens: vec![vivant(3), vivant(4)], croix: vec![mort] },
            FoyerVu { porte: 3, gens: vec![vivant(6)], croix: vec![] },
        ];
        let aids = |a: &Traduction| a.personnes.iter().map(|p| p.aid).collect::<Vec<_>>();
        // Sans choix, les portes 1 et 3 remplissent le budget ; le foyer de trois de la porte 2 est sauté.
        assert_eq!(aids(&traduire(&x, 3).unwrap()), vec![1, 2, 6]);

        let (mut a, pid) = traduire_pour_jouer(&x, 3, "#4").unwrap();
        assert_eq!(aids(&a), vec![3, 4, 5], "le foyer choisi est pris entier, morte comprise");
        assert_eq!((a.foyers, a.foyers_ignores, a.personnes_ignorees, a.vivants(), a.morts()), (1, 2, 3, 2, 1));
        assert_eq!(a.personnes.iter().find(|p| p.pid == pid).unwrap().aid, 4);
        assert!(a.monde.vie_libre(pid));
        assert!(a.fautes().is_empty(), "{}", a.fautes().join("\n"));
        let (b, autre_pid) = traduire_pour_jouer(&x, 3, "#4").unwrap();
        assert_eq!((pid, a.personnes.clone()), (autre_pid, b.personnes.clone()));
        assert_eq!(empreinte(&a.monde), empreinte(&b.monde));

        let erreur = traduire_pour_jouer(&x, 2, "#4").err().unwrap();
        assert!(erreur.contains("foyer") && erreur.contains('3') && erreur.contains("--maximum"), "{erreur}");
        a.monde.suite.push(pid);
        let erreur = verifier_vie_jouable(&a, pid).err().unwrap();
        assert!(erreur.contains("#4") && erreur.contains("pas libre"), "{erreur}");
    }

    #[test]
    fn jouer_refuse_les_homonymes_les_morts_les_enfants_et_les_noms_absents() {
        let x = scene_liens();
        let mort = x.foyers[0].croix[0].nom.clone();
        let erreur = traduire_pour_jouer(&x, 6, &mort).err().unwrap();
        assert!(erreur.contains("mort") && erreur.contains("#6"), "{erreur}");
        let enfant = x.foyers[0].gens[2].nom.clone();
        let erreur = traduire_pour_jouer(&x, 6, &enfant).err().unwrap();
        assert!(erreur.contains("18 ans") && erreur.contains("#3"), "{erreur}");
        let erreur = traduire_pour_jouer(&x, 6, "Personne Absente").err().unwrap();
        assert!(erreur.contains("nom entier") && erreur.contains("#Aid"), "{erreur}");
        assert!(traduire_pour_jouer(&x, 6, "#invalide").err().unwrap().contains("#"));

        let d = ames::DEBARQUEMENT;
        let (mut premier, mut second) = (personne(10, d - 30 * 12, 30, false), personne(11, d - 30 * 12, 30, true));
        premier.nom = "Jean Homonyme".into();
        second.nom = "jean homonyme".into();
        let mut x = instantane_avec(vec![premier], vec![]);
        x.foyers.push(FoyerVu { porte: 8, gens: vec![second], croix: vec![] });
        let erreur = traduire_pour_jouer(&x, 2, "JEAN HOMONYME").err().unwrap();
        assert!(erreur.contains("#10") && erreur.contains("#11") && erreur.contains("#Aid"), "{erreur}");
    }

    #[test]
    fn une_personne_traduite_peut_vivre_dans_la_bulle() {
        let x = scene_liens();
        let nom = x.foyers[0].gens[3].nom.clone();
        let (a, pid) = traduire_pour_jouer(&x, 6, &nom.to_uppercase()).unwrap();
        assert_eq!(a.personnes.iter().find(|p| p.pid == pid).unwrap().aid, 4);
        let mut b = Bulle::dans_la_peau(a.monde, pid);
        assert!(!b.temoin && b.moi == pid && b.w.joue(pid));
        assert!(b.corps.iter().any(|c| c.qui == pid), "le joueur importé doit avoir un corps");
        for _ in 0..crate::bulle::JOUR { b.tic(); }
        assert!(b.w.lois(0).is_empty(), "{}", b.w.lois(0).join("\n"));
    }

    #[test]
    fn la_correspondance_est_remplie_et_se_garde_a_cote_de_l_instantane() {
        let x = scene_liens();
        let a = traduire(&x, 6).unwrap();

        // La table est remplie : chaque personne traduite y est, dans les deux sens.
        assert_eq!(a.correspondance.len(), a.personnes.len());
        for p in &a.personnes {
            assert_eq!(a.correspondance.pid_de(p.aid), Some(p.pid), "Aid {} -> Pid {}", p.aid, p.pid);
            assert_eq!(a.correspondance.aid_de(p.pid), Some(p.aid), "Pid {} -> Aid {}", p.pid, p.aid);
        }
        // Le contexte de la table est celui de la traduction.
        assert_eq!(a.correspondance.graine_source, a.graine_source);
        assert_eq!(a.correspondance.date_source, a.date_source);
        assert_eq!(a.correspondance.graine_accueil, a.graine_accueil);
        assert_eq!(a.correspondance.date_accueil, a.date_accueil);
        assert_eq!(a.correspondance.lieu, a.lieu);
        assert_eq!(a.correspondance.nom_lieu, a.nom_lieu);

        // La table s'écrit à côté de l'instantané et se relit pareil.
        let chemin = std::env::temp_dir().join(format!("chronique-traduire-corr-{}.chr", std::process::id()));
        let _ = std::fs::remove_file(&chemin);
        let _ = std::fs::remove_file(chemin.with_extension("corr"));
        x.ecrire_fichier(&chemin).unwrap();
        let chemin_corr = a.ecrire_correspondance(&chemin).unwrap();
        assert!(chemin_corr.exists());
        assert_eq!(chemin_corr.extension().unwrap(), "corr");

        let relue = Traduction::lire_correspondance(&chemin).unwrap();
        assert_eq!(relue, a.correspondance);
        for p in &a.personnes {
            assert_eq!(relue.pid_de(p.aid), Some(p.pid));
            assert_eq!(relue.aid_de(p.pid), Some(p.aid));
        }

        // On ne réécrit pas par-dessus : le fichier existe déjà.
        assert!(a.ecrire_correspondance(&chemin).is_err());

        let _ = std::fs::remove_file(&chemin);
        let _ = std::fs::remove_file(&chemin_corr);
    }
}
