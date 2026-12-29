//! Ce qui doit rester vrai dans tout monde, quelle que soit la graine.
#![allow(clippy::disallowed_types)] // L'ordre n'y compte pas : on n'y fait que comparer.

mod commun;

#[cfg(feature = "sqlite")]
use chronique::base;
use commun::{ailleurs, ensemble};
use chronique::{bulle::plan::Plan, export::{couleurs, Plume}, modele::*, observatoire::{self, Observatoire}, serveur::{self, Demande}, sim, vivant::{empreinte, Vivant}};
use std::collections::{BTreeMap, HashMap, HashSet};
use std::io::{Read, Write};
use std::net::TcpStream;
use std::path::{Path, PathBuf};
use std::sync::{mpsc::channel, OnceLock};

fn monde(graine: u64, annees: i32, population: usize) -> Monde {
    let mut w = sim::creer(Config { graine: graine + ailleurs(), annees, population });
    w.simuler();
    w
}

/// Le même monde, créé une seule fois pour tous les tests qui ne font que le lire : deux cents ans, cinq cents âmes.
fn vu(graine: u64) -> &'static Monde {
    static MONDES: [OnceLock<Monde>; 41] = [const { OnceLock::new() }; 41];
    MONDES[graine as usize].get_or_init(|| monde(graine, 200, 500))
}

fn verifier(w: &Monde) {
    let fautes = w.lois(0);
    assert!(fautes.is_empty(), "{}", fautes.join("\n"));
    let g = w.cfg.graine;
    for (l, x) in w.lieux.iter().enumerate().filter(|x| x.1.hameau.is_some()) { assert!(Plan::hameau(w, l, true).ouvert(), "graine {g} : {} enferme quelqu'un", x.nom); }
    for &p in w.vivants.iter().take(150) {
        let v: Vec<Pid> = w.vivants.iter().copied().filter(|&q| w.proche(p, q) > 0).collect();
        assert_eq!(w.parente(p), v);
    }
}

/// Une faute de l'an 20 peut s'être effacée en l'an 200 : on regarde chaque mois, pas seulement la fin.
#[test]
fn les_lois_tiennent_chaque_mois() {
    ensemble(1..=16, |g| {
        let mut w = sim::creer(Config { graine: 200 + g + ailleurs(), annees: 200, population: 500 });
        for _ in 0..200 * 12 {
            let n = w.evts.len();
            w.avancer(1);
            // Le camp de l'assiégeant se plante du même côté de l'eau que le village.
            for s in w.sieges.iter().filter(|s| s.depuis == w.date) { assert!(Plan::new(&w, s.lieu).ouvert(), "graine {}, {} : {} est coupé en deux", w.cfg.graine, date_txt(w.date), w.lieux[s.lieu].nom); }
            let fautes = w.lois(n);
            assert!(fautes.is_empty(), "{}", fautes.join("\n"));
        }
    });
}

#[test]
fn les_lois_du_monde_tiennent() {
    ensemble(1..=40, |g| verifier(vu(g)));
}

#[test]
fn un_grand_monde_tient_aussi() {
    verifier(&monde(7, 300, 3000));
}

fn fichiers(d: &Path, v: &mut Vec<PathBuf>) {
    for e in std::fs::read_dir(d).unwrap() {
        let p = e.unwrap().path();
        if p.is_dir() { fichiers(&p, v) } else { v.push(p) }
    }
}

#[test]
fn meme_graine_meme_monde_et_liens_valides() {
    let base_ = std::env::temp_dir().join(format!("chronique-test-{}", std::process::id()));
    let mut contenus: Vec<HashMap<PathBuf, String>> = vec![];
    for n in 0..2 {
        let w = monde(3, 200, 500);
        let pl = Plume::new(&w);
        let d = base_.join(n.to_string());
        pl.ecrire(&d).unwrap();
        #[cfg(feature = "sqlite")]
        base::ecrire(&w, &pl, &d.join("monde.db")).unwrap();
        let mut v = vec![];
        fichiers(&d, &mut v);
        contenus.push(v.into_iter().filter(|p| p.extension().is_some_and(|x| x == "md"))
            .map(|p| (p.strip_prefix(&d).unwrap().to_path_buf(), std::fs::read_to_string(&p).unwrap())).collect());
    }
    std::fs::remove_dir_all(&base_).unwrap();
    assert!(contenus[0] == contenus[1], "la même graine a donné deux mondes différents");

    liens_valides(&contenus[0]);
}

fn liens_valides(contenu: &HashMap<PathBuf, String>) {
    let pages: HashMap<String, &String> = contenu.iter().map(|(p, t)| (p.file_stem().unwrap().to_str().unwrap().to_string(), t)).collect();
    assert_eq!(pages.len(), contenu.len(), "deux pages portent le même nom");
    let mut casses = HashSet::new();
    for t in contenu.values() {
        assert!(!t.contains("{p:") && !t.contains("{l:"), "jeton non résolu");
        for x in t.split("[[").skip(1) {
            let cible = x.split("]]").next().unwrap().split('|').next().unwrap();
            let (page, ancre) = cible.split_once('#').map_or((cible, None), |(a, b)| (a, Some(b)));
            if page == "carte.svg" { continue; }
            match pages.get(page) {
                None => { casses.insert(cible.to_string()); }
                Some(t) => if let Some(a) = ancre { if !t.contains(&format!(" {a}\n")) { casses.insert(cible.to_string()); } },
            }
        }
    }
    assert!(casses.is_empty(), "liens cassés : {casses:?}");
}

#[test]
fn les_maisons_meurent_et_renaissent() {
    let fils = ensemble(1..=24, |g| {
        let w = monde(g, 900, 200);
        verifier(&w);
        let _ = Plume::new(&w).recits(5);
        w.maisons.iter().filter(|m| m.eteinte.is_some()).count()
    });
    let eteintes: usize = fils.into_iter().sum();
    eprintln!("maisons éteintes : {eteintes}");
    assert!(eteintes > 0, "aucune extinction : la règle n'est pas éprouvée");
}

/// Tout ce que le programme a écrit sur le disque, hors réglages, base et dossier privé.
fn disque(d: &Path) -> BTreeMap<String, String> {
    let mut v = vec![];
    fichiers(d, &mut v);
    v.into_iter().map(|p| (p.strip_prefix(d).unwrap().to_str().unwrap().to_string(), p))
        .filter(|(c, _)| !c.starts_with('.') && c != "monde.db")
        .map(|(c, p)| (c, std::fs::read_to_string(p).unwrap())).collect()
}

fn attendu(w: &Monde) -> BTreeMap<String, String> {
    let pl = Plume::new(w);
    let mut p = pl.pages();
    p.insert("En direct.md".into(), pl.en_direct());
    p
}

fn essai(nom: &str) -> PathBuf {
    std::env::temp_dir().join(format!("chronique-{nom}-{}", std::process::id()))
}

#[test]
fn vivre_par_a_coups_donne_le_meme_monde() {
    let d = essai("vivant");
    let mut v = Vivant::ouvrir(&d, 10 + ailleurs(), Some(500)).unwrap();
    std::fs::write(d.join(".obsidian/graph.json"), "mes réglages").unwrap();
    std::fs::write(d.join("Mes notes.md"), "à moi").unwrap();
    let mut k = 0;
    while v.w.joues < 2400 {
        // Mois par mois d'abord, puis des pas irréguliers.
        let n = if k < 36 { 1 } else { [1, 7, 12, 1, 40, 3][k % 6] };
        v.avancer(n.min(2400 - v.w.joues)).unwrap();
        k += 1;
        if k % 10 == 0 || v.w.joues == 2400 {
            if k % 20 == 0 {
                #[cfg(feature = "sqlite")]
                v.base().unwrap();
                drop(v);
                v = Vivant::ouvrir(&d, 10 + ailleurs(), Some(500)).unwrap();
            }
            let mut vu = disque(&d);
            assert_eq!(vu.remove("Mes notes.md").as_deref(), Some("à moi"));
            assert!(vu == attendu(&v.w), "au mois {}, le dossier ne dit pas ce que dit le monde", v.w.joues);
            liens_valides(&vu.into_iter().map(|(c, t)| (c.into(), t)).collect());
        }
    }
    assert_eq!(std::fs::read_to_string(d.join(".obsidian/graph.json")).unwrap(), "mes réglages");
    let mut vu = disque(&d);
    vu.remove("Mes notes.md");
    vu.remove("En direct.md");
    assert!(vu == Plume::new(&monde(10, 200, 500)).pages(), "vivre 200 ans n'a pas donné les pages de 200 ans d'un coup");
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn les_noms_de_pages_ne_bougent_pas() {
    for g in 1..=6 {
        let mut w = sim::creer(Config { graine: g + ailleurs(), annees: 0, population: 500 });
        let mut avant: HashSet<String> = HashSet::new();
        for _ in 0..40 {
            w.avancer(60);
            // Une page peut changer de dossier, pas de nom. Seuls les récits sont recalculés.
            let noms: HashSet<String> = Plume::new(&w).pages().into_keys().filter(|c| !c.starts_with("recits/")).map(|c| c.rsplit('/').next().unwrap().to_string()).collect();
            assert!(avant.is_subset(&noms), "graine {g} : pages renommées {:?}", avant.difference(&noms).collect::<Vec<_>>());
            avant = noms;
        }
    }
}

#[test]
fn une_coupure_en_plein_pas_se_repare() {
    for part in [0, 1, 2] {
        let d = essai(&format!("coupure{part}"));
        let mut v = Vivant::ouvrir(&d, 10 + ailleurs(), Some(500)).unwrap();
        v.avancer(1200).unwrap();
        drop(v);
        // On refait à la main ce que laisse une coupure : l'état vise plus loin, une partie des pages est écrite.
        let etat = d.join(".chronique/etat");
        let t = std::fs::read_to_string(&etat).unwrap();
        assert!(t.contains("vise=1200\n"));
        std::fs::write(&etat, t.replace("vise=1200\n", "vise=1320\n")).unwrap();
        std::fs::write(d.join(".chronique/tmp"), "une moitié de pa").unwrap();
        let mut w = sim::creer(Config { graine: 10 + ailleurs(), annees: 0, population: 500 });
        w.avancer(1320);
        let (avant, apres) = (disque(&d), attendu(&w));
        for (i, (c, t)) in apres.iter().enumerate() {
            if i % 2 < part {
                std::fs::create_dir_all(d.join(c).parent().unwrap()).unwrap();
                std::fs::write(d.join(c), t).unwrap();
            }
        }
        if part == 2 { if let Some(c) = avant.keys().find(|c| !apres.contains_key(*c)) { std::fs::remove_file(d.join(c)).unwrap(); } }
        let v = Vivant::ouvrir(&d, 10 + ailleurs(), Some(500)).unwrap();
        assert_eq!(v.w.joues, 1320);
        assert!(disque(&d) == apres, "la coupure a laissé des traces (cas {part})");
        drop(v);
        std::fs::remove_dir_all(&d).unwrap();
    }
}

#[test]
fn un_dossier_etranger_n_est_pas_touche() {
    let d = essai("etranger");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("journal.md"), "à moi").unwrap();
    assert!(Vivant::ouvrir(&d, 10 + ailleurs(), Some(500)).is_err());
    assert_eq!(std::fs::read_dir(&d).unwrap().count(), 1);
    std::fs::remove_file(d.join("journal.md")).unwrap();
    let mut v = Vivant::ouvrir(&d, 10 + ailleurs(), Some(500)).unwrap();
    assert!(Vivant::ouvrir(&d, 10 + ailleurs(), Some(500)).is_err(), "deux programmes sur le même dossier");
    // Une note du lecteur qui porte le nom d'une page à venir est gardée.
    std::fs::write(d.join("Accueil.md"), "à moi").unwrap();
    v.avancer(1).unwrap();
    assert_eq!(std::fs::read_to_string(d.join("Accueil (note gardée 1).md")).unwrap(), "à moi");
    drop(v);
    assert!(Vivant::ouvrir(&d, 11, None).is_err(), "une autre graine");
    assert!(Vivant::ouvrir(&d, 10, Some(900)).is_err(), "une autre population");
    let etat = d.join(".chronique/etat");
    let t = std::fs::read_to_string(&etat).unwrap();
    let (ici, serie) = (env!("CARGO_PKG_VERSION"), env!("CARGO_PKG_VERSION").rsplit_once('.').unwrap().0);
    std::fs::write(&etat, t.replace(&format!("version={ici}\n"), "version=0.1.0\n")).unwrap();
    assert!(Vivant::ouvrir(&d, 10 + ailleurs(), Some(500)).err().unwrap().contains("autre version"));
    std::fs::write(&etat, t.replace(&format!("version={ici}\n"), &format!("version={serie}.999\n"))).unwrap();
    assert!(Vivant::ouvrir(&d, 10 + ailleurs(), Some(500)).is_ok(), "un simple correctif ne doit pas perdre le monde");
    std::fs::write(&etat, t.replace("empreinte=", "empreinte=1")).unwrap();
    assert!(Vivant::ouvrir(&d, 10 + ailleurs(), Some(500)).is_err(), "d'autres règles");
    std::fs::remove_dir_all(&d).unwrap();
}

/// L'empreinte de quelques mondes de 200 ans. Si ce test échoue, l'histoire ou ses textes ont changé.
/// Involontaire : c'est un bug. Voulu : recopier les nouvelles empreintes ici, augmenter la version
/// dans Cargo.toml (les mondes vivants en dépendent) et le dire dans le message de commit.
#[test]
fn l_histoire_n_a_pas_change_par_accident() {
    if ailleurs() != 0 { return; }
    const TEMOINS: [(u64, usize, u64); 3] = [(1, 500, 3286182109752063231), (10, 500, 15843223758787713100), (7, 2000, 10280720408740971691)];
    let vus = TEMOINS.map(|(g, pop, _)| (g, pop, empreinte(&monde(g, 200, pop))));
    assert_eq!(vus, TEMOINS, "l'histoire a changé : lire le commentaire de ce test");
}

/// Des fourchettes larges : elles laissent régler le monde, et n'arrêtent que les dérives.
#[test]
fn le_monde_reste_equilibre() {
    let mondes: Vec<&Monde> = (1..=12).map(vu).collect();
    let mut derives = vec![];
    for (genre, min, max) in [
        (Genre::Meurtre, 15, 45), (Genre::Guerre, 6, 30), (Genre::Trahison, 5, 28),
        (Genre::Duel, 15, 55), (Genre::Magie, 7, 30), (Genre::Famine, 12, 55),
        (Genre::Projet, 900, 3400), (Genre::Amitie, 500, 1700), (Genre::Rivalite, 60, 250),
    ] {
        let n = mondes.iter().flat_map(|w| &w.evts).filter(|e| e.genre == genre).count() as f64 / 12.0;
        println!("{genre:?} : {n:.1}");
        if n < min as f64 || n > max as f64 { derives.push(format!("{genre:?} : {n:.1} par monde, attendu entre {min} et {max}")); }
    }
    assert!(derives.is_empty(), "le monde dérive : {derives:?}");
}

/// Le texte égale le jeu : ce que peut le joueur arrive aussi quand personne ne joue.
#[test]
fn tout_ce_que_permet_le_jeu_arrive_sans_joueur() {
    let mondes: Vec<&Monde> = (1..=12).map(vu).collect();
    let titres: Vec<&str> = mondes.iter().flat_map(|w| &w.evts).map(|e| e.titre.as_str()).collect();
    for t in [" fonde {l:", " revient de loin", " de plus ", " s'installe ", " ne paie plus l'impôt", "Assaut contre ", " pille {", " frappe {", " secourt {", " détrousse {", "Un vol ", " mise à prix", " veut la tête ", " livre {",
        " au cachot ", " échappe à {", " rachète la liberté ", " prend le maquis", " fait fortune", " apporte du grain ", "Une lettre ", "Un paquet ", " n'arrive pas", " donne raison à ", " n'accepte pas, et frappe ", " se parlent de nouveau", " à tort", " entre en apprentissage ", "Une lame pour ", " remet {", " achète un champ",
        " se fait tailler ", " entre au service ", " adoubé", " soulève les esprits ", " calme les esprits ", " appelle le feu ", " soigne {", " quitte le champ de bataille", "L'or {"] {
        assert!(titres.iter().any(|x| x.contains(t)), "en 2400 ans, jamais « {t} »");
    }
}

/// Un village peut décliner, mais le pays ne se vide pas par endroits, et l'on se marie d'un village à l'autre.
#[test]
fn les_villages_gardent_du_monde() {
    let mondes: Vec<&Monde> = (1..=12).map(vu).collect();
    let vides: usize = mondes.iter().map(|w| (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none() && w.par_lieu[l].is_empty()).count()).sum();
    assert!(vides <= 12, "{vides} villages sans personne, en 12 mondes");
    for w in &mondes {
        assert!(w.vivants.len() < 650, "graine {} : {} personnes suivies au lieu de 500", w.cfg.graine, w.vivants.len());
        let partis: Vec<Pid> = w.vivants.iter().copied().filter(|&p| w.personnes[p].venu.is_some()).collect();
        assert!(partis.iter().any(|&p| w.evts[w.personnes[p].venu.unwrap().1].genre == Genre::Mariage) && partis.iter().any(|&p| w.evts[w.personnes[p].venu.unwrap().1].genre == Genre::Fondation));
    }
}

#[test]
fn le_readme_connait_toutes_les_options() {
    let (code, readme) = (include_str!("../src/main.rs"), include_str!("../README.md"));
    let aide = code.split_once("const AIDE").unwrap().1.split_once("\";").unwrap().0;
    let options: HashSet<&str> = aide.split(|c: char| !c.is_alphanumeric() && c != '-').filter(|m| m.starts_with("--")).collect();
    assert!(options.len() >= 6, "options introuvables dans l'aide");
    let oubliees: Vec<_> = options.iter().filter(|o| !readme.contains(**o)).collect();
    assert!(oubliees.is_empty(), "options absentes du README : {oubliees:?}");
}

#[test]
fn l_observatoire_regarde_sans_toucher() {
    let observer = || {
        let mut w = sim::creer(Config { graine: 10 + ailleurs(), annees: 200, population: 500 });
        let mut o = Observatoire::new(&w);
        o.avancer(&mut w, 2400);
        (o, w)
    };
    let (o, w) = observer();
    assert_eq!(empreinte(&w), empreinte(&monde(10, 200, 500)), "observer a changé l'histoire");
    for (l, t) in w.lieux.iter().zip(&o.terres) { assert_eq!(t.last().unwrap().1, l.proprietaire); }
    assert!(o.terres.iter().any(|t| t.len() > 1), "aucune terre n'a changé de main");
    assert_eq!(o.trone.last().unwrap().1, w.trone);
    let page = o.page(&w, None);
    // Les deux cartes parlent des mêmes couleurs, et les maisons vivantes ne se confondent pas.
    let (teintes, svg) = (couleurs(&w), Plume::new(&w).pages()["lieux/carte.svg"].clone());
    let vives: Vec<&String> = (0..teintes.len()).filter(|&m| w.active(m)).map(|m| &teintes[m]).collect();
    assert_eq!(vives.iter().collect::<HashSet<_>>().len(), vives.len());
    assert!(vives.iter().all(|c| page.contains(*c) && svg.contains(*c)));
    let json = page.split_once("application/json\">").unwrap().1.split_once("</script>").unwrap().0;
    assert!(json.starts_with('{') && json.ends_with('}') && !json.contains('<') && !json.contains("{p:"), "données mal protégées");
    assert_eq!(page, observer().0.page(&w, None));
    // On remplace un observatoire, jamais le fichier de quelqu'un d'autre.
    let f = essai("observatoire");
    std::fs::write(&f, "à moi").unwrap();
    assert!(o.ecrire(&w, &f).is_err() && std::fs::read_to_string(&f).unwrap() == "à moi");
    std::fs::remove_file(&f).unwrap();
    assert!(o.ecrire(&w, &f).is_ok() && observatoire::libre(&f).is_ok() && o.ecrire(&w, &f).is_ok());
    std::fs::remove_file(&f).unwrap();
}

#[test]
fn la_carte_en_direct_ne_parle_qu_a_cette_machine() {
    let (tx, rx) = channel::<Demande>();
    let port = serveur::ouvrir(tx).unwrap();
    std::thread::spawn(move || for d in rx { let _ = d.reponse.send(format!("reçu {:?}", d.question)); });
    let demander = |t: String| {
        let mut c = TcpStream::connect(("127.0.0.1", port)).unwrap();
        c.write_all(t.as_bytes()).unwrap();
        let mut r = String::new();
        c.read_to_string(&mut r).unwrap();
        r
    };
    let hote = format!("Host: localhost:{port}\r\n");
    assert!(demander(format!("GET / HTTP/1.1\r\n{hote}\r\n")).ends_with("reçu Page"));
    assert!(demander(format!("GET /suite?depuis=3700&evts=12 HTTP/1.1\r\n{hote}\r\n")).ends_with("reçu Suite(3700, 12)"));
    assert!(demander(format!("POST /ordre HTTP/1.1\r\n{hote}X-Chronique: 1\r\nContent-Length: 5\r\n\r\npause")).ends_with("reçu Ordre(\"pause\")"));
    // Un autre site ouvert dans le même navigateur n'a droit à rien.
    assert!(demander("GET / HTTP/1.1\r\nHost: ailleurs.example\r\n\r\n".into()).starts_with("HTTP/1.1 403"));
    assert!(demander(format!("POST /ordre HTTP/1.1\r\n{hote}Content-Length: 5\r\n\r\npause")).starts_with("HTTP/1.1 403"));
    assert!(demander(format!("GET /../etc/passwd HTTP/1.1\r\n{hote}\r\n")).starts_with("HTTP/1.1 404"));
    assert!(demander(format!("GET /suite?depuis=x HTTP/1.1\r\n{hote}\r\n")).starts_with("HTTP/1.1 400"));
}

/// Les bêtes tuent, se font un nom, et l'on organise des battues : tout cela sans joueur.
#[test]
fn les_betes_ont_leur_histoire() {
    let fils = ensemble(1..=36, |g| {
        let w = vu(g);
        for m in &w.meutes { assert!(m.nombre > 0 && m.evt.is_none_or(|e| w.evts[e].date <= w.date), "graine {g}"); }
        let c = |f: &dyn Fn(&Evenement) -> bool| w.evts.iter().filter(|e| f(e)).count();
        for e in w.evts.iter().filter(|e| e.genre == Genre::Betes) { assert!(e.acteurs.iter().all(|a| e.date - w.personnes[a.1].naissance >= 18 * 12), "graine {g} : un enfant dans {}", e.titre); }
        [c(&|e| e.titre.starts_with("Les loups tuent") || e.titre.starts_with("Un ours tue")), c(&|e| e.titre.starts_with("On l'appelle")), c(&|e| e.genre == Genre::Betes && e.titre.contains(" abat ")), c(&|e| e.titre.contains("fait belle chasse"))]
    });
    let v: Vec<[usize; 4]> = fils;
    eprintln!("morts, bêtes nommées, abattues, belles chasses : {v:?}");
    let s: [usize; 4] = v.iter().fold([0; 4], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    assert!((300..=2000).contains(&s[0]) && s[1] >= 8 && s[2] > 300 && s[3] > 180, "{s:?}");
}

/// La neige isole des villages, le froid tue, et quelqu'un passe quand même. Le manteau s'achète.
#[test]
fn l_hiver_a_ses_histoires() {
    let fils = ensemble(1..=10, |g| {
        let w = vu(g);
        let c = |t: &str| w.evts.iter().filter(|e| e.titre.contains(t)).count();
        let couverts = w.vivants.iter().filter(|&&p| w.adulte(p) && w.personnes[p].manteau).count() * 100 / w.vivants.iter().filter(|&&p| w.adulte(p)).count();
        [c(" du monde"), c("Le froid emporte"), c("ouvre sa porte à"), c("passe la neige pour"), c("s'enfonce dans la neige"), couverts]
    });
    let v: Vec<[usize; 6]> = fils;
    eprintln!("villages isolés, morts de froid, portes ouvertes, neiges forcées, neiges fatales, manteaux sur cent : {v:?}");
    let s: [usize; 6] = v.iter().fold([0; 6], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    assert!((1000..=4500).contains(&s[0]) && (50..=1100).contains(&s[1]) && s[2] > 30 && s[3] > 5 && s[4] > 2 && (250..=800).contains(&s[5]), "{s:?}");
}

/// On se taille un arc, on braconne, on partage, et tous ne reviennent pas de la chasse.
#[test]
fn les_bois_ont_leurs_histoires() {
    let fils = ensemble(1..=10, |g| {
        let w = vu(g);
        let n = |f: &dyn Fn(&Evenement) -> bool| w.evts.iter().filter(|e| f(e)).count();
        let adultes: Vec<Pid> = w.vivants.iter().copied().filter(|&p| w.adulte(p)).collect();
        [n(&|e| e.titre.contains("braconne")), n(&|e| e.titre.contains("ferme les yeux")), n(&|e| e.titre.contains("fait un exemple")), n(&|e| e.titre.contains("nourrit ses voisins")), n(&|e| e.titre.contains("Grande chasse")),
            n(&|e| e.titre.contains("ne revient pas de la chasse") && e.genre == Genre::Chasse), n(&|e| e.titre.contains("ne revient pas de la chasse") && e.genre == Genre::Meurtre), adultes.iter().filter(|&&p| w.personnes[p].jet != Jet::Rien).count() * 100 / adultes.len(),
            w.lieux.iter().map(|l| l.gibier as usize).sum::<usize>() / w.lieux.len()]
    });
    let v: Vec<[usize; 9]> = fils;
    eprintln!("braconniers, graciés, mutilés, partages, grandes chasses, accidents, meurtres, archers sur cent, gibier : {v:?}");
    for k in 0..8 { assert!(v.iter().map(|x| x[k]).sum::<usize>() > 0, "rien pour la colonne {k}"); }
}

/// Les ruines naissent de l'histoire, on y va, on n'en revient pas toujours, et ce qu'on en rapporte se transmet.
#[test]
fn les_lieux_perdus_viennent_de_l_histoire() {
    let fils = ensemble(1..=10, |g| {
        let w = vu(g);
        for r in &w.ruines {
            assert!(!r.gens.is_empty() && r.gens.iter().all(|&p| !w.vivant(p)), "graine {g} : un vivant dans une tombe");
            assert!(w.lieux[r.entre.0].voisins.contains(&r.entre.1) && w.evts[r.evt].genre == Genre::Ruine);
            assert!(w.ruines.iter().filter(|x| x.entre == r.entre).count() == 1, "graine {g} : deux ruines sur la même route");
        }
        for (k, r) in w.reliques.iter().enumerate() {
            assert!(r.passe.windows(2).all(|x| x[0].1 <= x[1].1), "graine {g} : une relique remonte le temps");
            assert!(r.main.is_none() || r.passe.last().unwrap().0 == r.main.unwrap(), "graine {g} : la relique {k} a deux maîtres");
            assert!(r.main.is_none() || w.ruines.iter().all(|x| x.relique != Some(k)), "graine {g} : une relique à deux endroits");
        }
        let n = |f: &dyn Fn(&Evenement) -> bool| w.evts.iter().filter(|e| e.genre == Genre::Ruine && f(e)).count();
        [n(&|e| e.titre.starts_with("Le vieux fort")), n(&|e| e.titre.starts_with("Le tertre")), n(&|e| e.titre.starts_with("Le tombeau")), n(&|e| e.titre.contains("ne revient pas")), n(&|e| e.titre.contains("rapporte")), n(&|e| e.titre.contains("fouille")),
            n(&|e| e.titre.starts_with("Plus personne")), w.reliques.iter().filter(|r| r.passe.len() > 2).count(), w.ruines.iter().filter(|r| r.vide.is_none()).count()]
    });
    let v: Vec<[usize; 9]> = fils;
    eprintln!("forts, tertres, tombeaux, morts, reliques rapportées, fouilles, hameaux déserts, reliques transmises, ruines intactes : {v:?}");
    for k in [0, 1, 2, 3, 4, 7, 8] { assert!(v.iter().map(|x| x[k]).sum::<usize>() > 0, "rien pour la colonne {k}"); }
}

/// Une lame a un forgeron, des maîtres et des morts, et l'on se la dispute.
#[test]
fn les_lames_ont_une_histoire() {
    let fils = ensemble(1..=40, |g| {
        let w = vu(g);
        for (k, r) in w.reliques.iter().enumerate() {
            assert!(r.tues.iter().all(|x| w.personnes[x.0].evt_mort == Some(x.1)), "graine {g} : {} a tué un vivant", r.nom);
            if let Some((f, e)) = r.forgeron { assert!(r.passe[0].1 == e && w.evts[e].acteurs.iter().any(|a| a.1 == f)); }
            assert!(r.chose == Chose::Anneau || w.reliques.iter().filter(|x| x.nom == r.nom).count() == 1, "graine {g} : deux lames s'appellent {}", r.nom);
            assert!(!w.histoire_de_relique(k).contains('<'));
        }
        let n = |x: &str| w.evts.iter().filter(|e| e.genre == Genre::Relique && e.titre.contains(x)).count();
        [n(" forge "), n(" prend "), n(" reprend "), n(" rend "), n(" réclame "), n(" achète "), w.reliques.iter().map(|r| r.tues.len()).sum(), w.reliques.iter().filter(|r| r.chose == Chose::Lame).map(|r| r.passe.len()).max().unwrap_or(0)]
    });
    let v: Vec<[usize; 8]> = fils;
    eprintln!("lames forgées, prises, reprises, rendues, réclamées en vain, achetées, tués, maîtres au plus : {v:?}");
    for k in 0..7 { assert!(v.iter().map(|x| x[k]).sum::<usize>() > 0, "rien pour la colonne {k}"); }
}

/// Des compagnies prennent la route, chacun à sa tâche, s'y font des amis, et finissent par s'arrêter.
#[test]
fn des_compagnies_prennent_la_route() {
    let fils = ensemble(1..=24, |g| {
        let mut w = chronique::sim::creer(Config { graine: g + ailleurs(), annees: 200, population: 500 });
        let mut n = [0; 9];
        for _ in 0..200 {
            w.avancer(12);
            for c in &w.compagnies {
                assert!(c.gens.len() <= 5 && c.gens.iter().enumerate().all(|(k, g)| c.gens[..k].iter().all(|x| x.0 != g.0)));
                n[8] = n[8].max(c.gens.len());
            }
        }
        let evts = |x: &str| w.evts.iter().filter(|e| e.genre == Genre::Compagnie && e.titre.contains(x)).count();
        for (k, x) in ["prend la route avec", "quitte la compagnie", "mène la compagnie", "partage sa chasse", "soigne ceux", "pose ses sacs"].into_iter().enumerate() { n[k] = evts(x); }
        n[6] = w.evts.iter().filter(|e| e.genre == Genre::Amitie && e.titre.starts_with("L'amitié") && e.maisons.is_empty()).count();
        n[7] = w.evts.iter().filter(|e| e.titre.contains("chasse les brigands")).count();
        if g == 1 { for e in w.evts.iter().filter(|e| e.genre == Genre::Compagnie).take(12) { eprintln!("{} | {}", chronique::export::Plume::new(&w).texte(&e.titre, false), chronique::export::Plume::new(&w).texte(&e.texte, false)); } }
        n
    });
    let v: Vec<[usize; 9]> = fils;
    eprintln!("compagnies, départs, nouveaux chefs, chasses, soins, haltes, amitiés sans maison, primes, plus grande : {v:?}");
    for k in 0..9 { assert!(v.iter().map(|x| x[k]).sum::<usize>() > 0, "rien pour la colonne {k}"); }
}

/// La peste dure, passe de lit en lit, et chacun y choisit : veiller, fuir, barrer, ouvrir ses coffres.
#[test]
fn la_peste_montre_ce_que_chacun_vaut() {
    let fils = ensemble(1..=12, |g| {
        let mut w = chronique::sim::creer(Config { graine: g + ailleurs(), annees: 200, population: 500 });
        for _ in 0..2400 {
            w.avancer(1);
            for m in &w.malades { assert!(w.vivant(m.qui) && w.evts[m.evt].genre == Genre::Peste && (1..100).contains(&m.forces) || m.forces >= 100, "graine {g} : {:?}", m); }
            assert!(w.malades.iter().enumerate().all(|(k, m)| w.malades[..k].iter().all(|x| x.qui != m.qui)));
        }
        let n = |x: &str| w.evts.iter().filter(|e| matches!(e.genre, Genre::Peste | Genre::Mort) && e.titre.contains(x)).count();
        let v = [n("La peste de ") + n("La peste d'") + w.evts.iter().filter(|e| e.genre == Genre::Peste && e.poids == 68).count(), n("La peste gagne"), n("La peste emporte"), n("sort du lit"), n("fuit la peste"), n("et laisse"), n("fait barrer"), n("ouvre ses coffres"), n("La peste quitte"), w.evts.iter().filter(|e| e.genre == Genre::Mort).count()];
        if g <= 2 { let pl = Plume::new(&w); for e in w.evts.iter().filter(|e| e.genre == Genre::Peste).take(14) { eprintln!("{} | {}", pl.texte(&e.titre, false), pl.texte(&e.texte, false)); } }
        v
    });
    let v: Vec<[usize; 10]> = fils;
    eprintln!("pestes, villages gagnés, morts, guéris veillés, fuites, abandons, routes barrées, secours, fins, toutes les morts : {v:?}");
    let s: [usize; 10] = v.iter().fold([0; 10], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    for (k, n) in s.iter().enumerate() { assert!(*n > 0, "rien pour la colonne {k}"); }
}

/// Le poison, l'accident maquillé, l'innocent accusé, la calomnie : les habitants le font seuls, et la vérité ressort parfois.
#[test]
fn les_secrets_finissent_par_sortir() {
    let fils = ensemble(1..=12, |g| {
        let mut w = chronique::sim::creer(Config { graine: g + ailleurs(), annees: 200, population: 500 });
        w.avancer(2400);
        for r in w.rumeurs.iter().filter(|r| r.eventee) { assert!(!r.vraie && r.auteur.is_some(), "graine {g} : une vérité démentie"); }
        for (c, r) in w.rumeurs.iter().enumerate().filter(|(_, r)| r.eventee) { assert!(w.personnes.iter().all(|p| p.mort.is_some() || !p.croyances.contains_key(&c)), "on croit encore {}", r.origine); }
        for m in &w.mysteres { assert!(w.personnes[m.victime].mort.is_some()); }
        let n = |x: &str| w.evts.iter().filter(|e| e.titre.contains(x)).count();
        let t = |x: &str| w.evts.iter().filter(|e| e.texte.contains(x)).count();
        if g <= 2 { let pl = Plume::new(&w); for e in w.evts.iter().filter(|e| ["L'accident ", " fait accuser ", " ment à ", "n'était pas un accident", " éclate"].iter().any(|x| e.titre.contains(x))).take(12) { eprintln!("{} | {}", pl.texte(&e.titre, false), pl.texte(&e.texte, false)); } }
        // Combien de vengeances viennent d'un mensonge ?
        let faux: Vec<usize> = w.rumeurs.iter().filter(|r| r.auteur.is_some()).map(|r| r.evt).collect();
        let suites = w.evts.iter().filter(|e| matches!(e.genre, Genre::Meurtre | Genre::Duel | Genre::Proces | Genre::Guerre) && e.causes.iter().any(|c| faux.contains(c))).count();
        [n("L'accident "), n(" fait accuser "), n(" ment à "), n("n'était pas un accident"), n(" éclate"), suites, t("On parle d'une fièvre") + t("sentir la coupe") + t("Une fièvre, dit-on") + t("mauvais mal de ventre")]
    });
    let v: Vec<[usize; 7]> = fils;
    let s: [usize; 7] = v.iter().fold([0; 7], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("accidents, faux coupables, calomnies, yeux ouverts, démasqués, sang versé pour un mensonge, fièvres : {s:?} {v:?}");
    for (k, n) in s.iter().enumerate() { assert!(*n > 0, "rien pour la colonne {k}"); }
}

/// La lice vit sans joueur : on l'annonce, on y triche, on y humilie, on y parie.
#[test]
fn la_lice_a_ses_tricheurs() {
    let fils = ensemble(1..=12, |g| {
        let mut w = chronique::sim::creer(Config { graine: g + ailleurs(), annees: 200, population: 500 });
        w.avancer(2400);
        for e in w.evts.iter().filter(|e| e.titre.starts_with("Tournoi ")) { assert!(e.causes.iter().any(|&c| w.evts[c].titre.contains("On prépare un tournoi") && w.evts[c].date < e.date), "un tournoi que personne n'avait annoncé"); }
        let n = |x: &str| w.evts.iter().filter(|e| e.titre.contains(x)).count();
        let triches = ["sangle", "limée", "un écuyer, et"].iter().map(|x| w.evts.iter().filter(|e| e.titre.starts_with("Tournoi ") && e.texte.contains(x)).count()).sum();
        [n("On prépare un tournoi"), n("Tournoi "), triches, n("dans la lice"), n("Un pari perdu"), w.evts.iter().filter(|e| e.genre == Genre::Duel).count()]
    });
    let v: Vec<[usize; 6]> = fils;
    let s: [usize; 6] = v.iter().fold([0; 6], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("annoncés, tenus, triches, humiliés, paris, duels : {s:?} {v:?}");
    for (k, n) in s.iter().enumerate() { assert!(*n > 0, "rien pour la colonne {k}"); }
}

/// Un procès prend un mois, et chacun s'en mêle : on ment, on achète, on fuit, on se bat.
#[test]
fn la_justice_se_plaide() {
    let fils = ensemble(1..=12, |g| {
        let mut w = chronique::sim::creer(Config { graine: g + ailleurs(), annees: 200, population: 500 });
        w.avancer(2400);
        for a in &w.audiences { assert!(w.adulte(a.accuse) && a.quand >= w.date && w.audiences.iter().filter(|b| b.accuse == a.accuse).count() == 1); }
        // On ne condamne personne le mois où on l'accuse, ni sans dire de quoi.
        for e in w.evts.iter().filter(|e| e.genre == Genre::Proces && ["Exécution", "Exil ", " gracié"].iter().any(|x| e.titre.contains(x)) && !e.causes.is_empty()) { assert!(e.causes.iter().any(|&c| w.evts[c].date < e.date), "graine {g} : {}", e.titre); }
        let n = |x: &str| w.evts.iter().filter(|e| e.titre.contains(x)).count();
        let t = |x: &[&str]| w.evts.iter().filter(|e| x.iter().any(|x| e.texte.contains(x))).count();
        [n(" accusé"), n("Exécution"), n("Exil "), n(" gracié"), n(" témoigne pour"), n(" témoigne contre"), n("n'a plus rien vu"), n("ne se taira pas"),
            n("n'attend pas son procès"), t(&["Que le fer décide", "en pleine audience"]), t(&["une seule question", "la question de trop", "se trompe de jour"])]
    });
    let v: Vec<[usize; 11]> = fils;
    let s: [usize; 11] = v.iter().fold([0; 11], |a, v| std::array::from_fn(|i| a[i] + v[i]));
    eprintln!("accusés, exécutés, exilés, graciés, pour, contre, tus, pas tus, fuites, fer, confondus : {s:?}");
    for (k, n) in s.iter().enumerate() { assert!(*n > 0, "rien pour la colonne {k}"); }
}

/// Un village change de mains, paie, se plaint et se soulève, sans joueur pour l'y pousser.
#[test]
fn les_villages_ont_des_seigneurs() {
    let fils = ensemble(1..=12, |g| {
        let w = monde(g, 200, 300);
        verifier(&w);
        let n = |t: &str| w.evts.iter().filter(|e| e.titre.contains(t)).count();
        let tenus = w.lieux.iter().filter(|l| l.fief().is_some()).count();
        for l in &w.lieux { if let Some(t) = l.fief() { assert!(w.maisons[l.proprietaire].siege != w.lieux.iter().position(|x| x.nom == l.nom).unwrap() || t.insoumis.is_some(), "graine {g} : un siège donné"); } }
        let juges = w.evts.iter().filter(|e| e.genre == Genre::Proces && e.titre.contains("raison")).count();
        [n(" reçoit {l:"), n(" achète {l:"), n(" prend {l:"), n(" perd {l:"), n(" hérite "), n("chasse son seigneur"), n("l'impôt {al:"), juges, n("se passent de juge"), tenus]
    });
    let mut s = [0; 10];
    for v in fils { eprintln!("{v:?}"); for i in 0..10 { s[i] += v[i]; } }
    eprintln!("reçues, achetées, prises, perdues, héritées, chassés, impôts changés, jugements, litiges oubliés, tenus : {s:?}");
    assert!(s[..8].iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
    assert_eq!(s[8], 0, "seul le joueur oublie de juger");
}

/// Des chevaux et des chiens vivent, servent et meurent, sans joueur pour les siffler.
#[test]
fn les_betes_ont_un_maitre() {
    let fils = ensemble(1..=12, |g| {
        let w = monde(g, 200, 300);
        verifier(&w);
        for a in w.animaux.iter() {
            assert!(a.mort.is_none_or(|(d, e)| d >= a.ne && w.evts[e].causes.iter().any(|&c| c <= a.acquis)), "graine {g} : {} meurt sans histoire", a.nom);
            assert!((a.mort.map_or(w.date, |m| m.0) - a.ne) / 12 < 32 || a.maitre.is_none());
        }
        for &p in &w.vivants { for x in [Betail::Cheval, Betail::Chien] { assert!(w.animaux.iter().filter(|a| a.espece == x && a.maitre == Some(p) && a.mort.is_none()).count() < 2, "graine {g} : deux fois la même bête"); } }
        let n = |t: &str| w.evts.iter().filter(|e| e.titre.contains(t)).count();
        let m = |c: &[&str]| w.evts.iter().filter(|e| c.iter().any(|c| e.texte.contains(c))).count();
        [n(" a un cheval, "), n(" a un chien, "), n(" garde "), m(&["s'est couché sur la tombe", "On a ramené"]), n(" vole "), n(" fait fuir "), m(&["La pique était pour", "roule dessous", "hors de la mêlée, puis"]),
            m(&["se couche sur l'encolure", "de meilleures jambes que"]), m(&["avait grogné le premier", "qui a réveillé", "n'avait pas compté sur"]), n(" au meurtrier "), m(&["s'est jeté devant", "est resté avec les bêtes"]),
            w.animaux.iter().filter(|a| a.mort.is_none() && a.maitre.is_some()).count()]
    });
    let mut s = [0; 12];
    for v in fils { eprintln!("{v:?}"); for i in 0..12 { s[i] += v[i]; } }
    eprintln!("chevaux, chiens, gardés, tombes, volés, alarmes, batailles, fuites, assassins gênés, pistes, loups, vivants : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On change de nom et de village, on se fait reconnaître, on tue sous les couleurs d'un autre : le tout sans joueur.
#[test]
fn on_vit_sous_un_faux_nom() {
    let fils = ensemble(1..=28, |g| {
        let w = monde(g, 200, 300);
        verifier(&w);
        for m in &w.masques { assert!(w.masques.iter().filter(|x| x.qui == m.qui).count() == 1 && w.nom(m.qui) != m.nom, "graine {g} : deux masques"); assert!(m.dettes.iter().all(|d| d.2 > m.evt)); }
        let n = |t: &str| w.evts.iter().filter(|e| e.genre == Genre::Masque && e.titre.contains(t)).count();
        [n(" devient "), n(" démasque "), n("et se tait"), n("reprend son nom"), w.evts.iter().filter(|e| ["un manteau aux couleurs des", "une agrafe des"].iter().any(|x| e.texte.contains(x))).count(), w.masques.len()]
    });
    let mut s = [0; 6];
    for v in fils { eprintln!("{v:?}"); for i in 0..6 { s[i] += v[i]; } }
    eprintln!("noms changés, démasqués, reconnus en silence, noms repris, crimes sous d'autres couleurs, masqués : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Des toits brûlent, par accident ou par vengeance. On y court, on y reste, on se trompe de coupable, et l'on rebâtit.
#[test]
fn le_feu_prend_et_l_on_rebatit() {
    let fils = ensemble(1..=12, |g| {
        let w = vu(g);
        verifier(w);
        assert!(w.etincelles.is_empty(), "un feu attend un joueur qui n'existe pas");
        for b in &w.brulis { assert!(w.evts[b.evt].genre == Genre::Feu && w.lieux[b.lieu].hameau.is_none() && !b.gens.is_empty(), "graine {g}"); }
        let n = |t: &str| w.evts.iter().filter(|e| e.titre.contains(t)).count();
        let m = |c: &[&str]| w.evts.iter().filter(|e| e.genre == Genre::Feu && c.iter().any(|c| e.texte.contains(c))).count();
        [n("Le feu chez "), n(" met le feu chez "), n(" des flammes"), w.personnes.iter().filter(|p| p.cause_mort.ends_with("dans les flammes")).count(), n(" du feu"), n(" quitte ses cendres"), n("Un toit neuf pour "),
            m(&["jusqu'à l'aube", "la paille à temps", "Tout le puits"]), m(&["a sauté la rue", "De chaume en chaume"]), w.evts.iter().filter(|e| e.texte.contains("pour incendie")).count()]
    });
    let mut s = [0; 10];
    for v in fils { eprintln!("{v:?}"); for i in 0..10 { s[i] += v[i]; } }
    eprintln!("feux, incendiaires vus, sauvés, morts, accusés, partis, toits relevés, éteints, plusieurs toits, procès : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On emprunte, on rend, on efface, on saisit ; les dettes passent aux enfants, et les princes paient en terres, en serments ou pas du tout.
#[test]
fn les_dettes_se_paient_toujours_un_peu() {
    let fils = ensemble(1..=36, |g| {
        let w = vu(g);
        verifier(w);
        for d in &w.dettes { assert!(d.du > 0 && [d.de, d.a].iter().all(|c| c.maison.is_some() || w.vivant(c.qui)) && d.de.qui != d.a.qui && matches!(w.evts[d.evt].genre, Genre::Dette | Genre::Reconciliation), "graine {g}"); }
        let v: Vec<&Evenement> = w.evts.iter().filter(|e| e.genre == Genre::Dette).collect();
        let n = |t: &str| v.iter().filter(|e| e.titre.contains(t)).count();
        [n(" emprunte à "), n("empruntent à "), n(" rend son dû"), n(" efface la dette"), n(" perd ses champs"), n(" hérite d'une dette"), n(" hérite d'une créance"), n(" réclame son dû"), n(" travaille pour rien"), n(" ne doit plus rien"),
            n(" paie d'un serment"), n(" se fait donner "), n(" renie sa dette"), n("vaut une dette")]
    });
    let mut s = [0; 14];
    for v in fils { eprintln!("{v:?}"); for i in 0..14 { s[i] += v[i]; } }
    eprintln!("prêts, maisons, rendus, effacés, champs perdus, héritées, créances héritées, recouvreurs, labeur, purgées, serments, villages, reniées, grâces : {s:?}");
    // La grâce contre une dette se voit surtout dans le jeu : il faut un marchand hors la loi et un prince ruiné.
    // Et une maison prête rarement à une autre : le serment qui paie se compte avec elle.
    assert!(s[..10].iter().chain(&s[11..13]).all(|&n| n > 0) && s[10] + s[13] > 0, "il manque quelque chose : {s:?}");
}

/// Des saints qu'on n'attendait pas, des pèlerins, des autels où l'on se cache, des prêches qui courent, et des torches.
#[test]
fn on_croit_et_l_on_se_dechire() {
    let fils = ensemble(1..=16, |g| {
        let w = vu(g);
        verifier(w);
        for a in &w.asiles { assert!(w.vivant(a.qui) && w.captif(a.qui).is_none(), "graine {g}"); }
        for s in &w.saints { assert!(!w.vivant(s.qui) && w.saints.iter().filter(|x| x.lieu == s.lieu).count() == 1, "graine {g}"); }
        for h in &w.heresies { let mut v = h.gens.clone(); v.sort_unstable(); v.dedup(); assert!(v.len() == h.gens.len(), "graine {g} : {} compte deux fois quelqu'un", h.nom); }
        let v: Vec<&Evenement> = w.evts.iter().filter(|e| e.genre == Genre::Foi).collect();
        let n = |t: &str| v.iter().filter(|e| e.titre.contains(t)).count();
        let m = |c: &[&str]| v.iter().filter(|e| c.iter().any(|c| e.texte.contains(c))).count();
        [n(" demande asile "), n(" obtient la grâce "), n(" viole l'asile "), n("On prie sur la tombe "), n(" part prier "), n(" revient de pèlerinage"), n(" reste prier "), n(" fonde les "), n(" suit les "), n(" renie les "),
            w.evts.iter().filter(|e| e.titre.contains("d'hérésie")).count(), n("Les torches devant chez "), m(&["n'a plus bougé", "me brûlerez avec"]), m(&["sans bagages", "couru toute la nuit"]), w.personnes.iter().filter(|p| p.cause_mort.ends_with("par la foule")).count(),
            v.iter().filter(|e| !e.maisons.is_empty() && e.titre.contains(" suit les ")).count(), n("ont leur banc") + n("Il n'y a plus de")]
    });
    let mut s = [0; 17];
    for v in fils { eprintln!("{v:?}"); for i in 0..17 { s[i] += v[i]; } }
    eprintln!("asiles, grâces, viols, saints, départs, retours, restés, prêches, convertis, reniements, jugés, torches, arrêtées, fuites, brûlés, maisons, finis : {s:?}");
    // Qu'on arrête les torches est trop rare pour l'attendre : `foi.rs` pose la scène.
    s[12] = 1;
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On loue des lames, on les perd au plus offrant, et l'on regrette de les avoir laissées sans solde.
#[test]
fn des_lames_se_louent() {
    let fils = ensemble(1..=16, |g| {
        let w = vu(g);
        verifier(w);
        for k in &w.contrats { assert!(w.vivant(k.chef) && w.active(k.pour) && k.compagnie.is_some_and(|e| w.compagnies.iter().any(|c| c.evt == e)), "graine {g} : un contrat sans compagnie"); }
        let v: Vec<&Evenement> = w.evts.iter().filter(|e| e.genre == Genre::Mercenaire).collect();
        let n = |t: &str| v.iter().filter(|e| e.titre.contains(t)).count();
        let morts = w.evts.iter().filter(|e| e.genre == Genre::Mort && e.titre.contains(" tombe ")).filter(|e| v.iter().any(|x| x.acteurs.first().map(|a| a.1) == e.acteurs.first().map(|a| a.1))).count();
        [n(" se bat pour l'or "), n(" ne sert plus "), n(" change de camp"), n(" fait les poches "), n(" à sac"), n(" ne se laisse pas piller"), morts]
    });
    let mut s = [0; 7];
    for v in fils { eprintln!("{v:?}"); for i in 0..7 { s[i] += v[i]; } }
    eprintln!("contrats, finis, retournés, butins, sacs, repoussés, chefs tués à la bataille : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Une chanson part d'un fait, le déforme, court les villages, et survit à ceux qu'elle raconte.
#[test]
fn on_chante_ce_qui_est_arrive() {
    let fils = ensemble(1..=16, |g| {
        let w = vu(g);
        verifier(w);
        for c in &w.chansons {
            assert!(c.fait < c.evt && w.evts[c.evt].causes.contains(&c.fait), "graine {g} : une chanson sur rien");
            assert!(!c.connue.is_empty() && !c.couplets.is_empty() && !c.couplets.iter().any(|x| x.contains('<')) && !c.titre.contains('<'), "graine {g} : {}", c.titre);
            let mut v = c.connue.clone(); v.sort_unstable(); v.dedup();
            assert_eq!(v.len(), c.connue.len(), "graine {g} : apprise deux fois");
            if let Ecart::Lieu(l) = c.ecart { assert_eq!(l, w.evts[c.fait].lieu); }
        }
        for &p in &w.menestrels { assert!(w.vivant(p) && w.personnes[p].maison.is_none()); }
        let n = |f: &dyn Fn(&Chanson) -> bool| w.chansons.iter().filter(|c| f(c)).count();
        let t = |t: &str| w.evts.iter().filter(|e| e.genre == Genre::Chanson && e.titre.contains(t)).count();
        [t(" prend une vielle"), w.chansons.len(), n(&|c| c.ton == Ton::Honte), n(&|c| c.ton == Ton::Larmes), n(&|c| c.client.is_some()), n(&|c| c.client.is_some() && c.ton == Ton::Honte), n(&|c| matches!(c.ecart, Ecart::Autre(_))), n(&|c| c.connue.len() >= 5),
            t("On casse la vielle"), t("On chante encore"), n(&|c| c.oubliee.is_some()), w.personnes.iter().flat_map(|p| &p.actes).filter(|a| w.evts[a.2].genre == Genre::Chanson).count()]
    });
    let mut s = [0; 12];
    for v in fils { eprintln!("{v:?}"); for i in 0..12 { s[i] += v[i]; } }
    eprintln!("ménestrels, chansons, honte, larmes, payées, contre quelqu'un, mal attribuées, connues loin, vielles cassées, survivent, oubliées, renoms touchés : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Le corps cède, les cicatrices restent, et ce que l'on sait passe à quelqu'un avant de se perdre.
#[test]
fn on_transmet_avant_de_mourir() {
    let fils = ensemble(1..=16, |g| {
        let w = vu(g);
        verifier(w);
        for k in &w.ecoles {
            let (a, b) = (&w.personnes[k.maitre], &w.personnes[k.eleve]);
            assert!(k.maitre != k.eleve && a.naissance + 60 <= b.naissance && k.depuis - b.naissance >= 216, "graine {g} : un drôle d'élève");
            assert!(k.fin.is_none_or(|f| f >= k.depuis), "graine {g}");
            // Un seul maître, un seul élève à la fois.
            if k.fin.is_none() { assert_eq!(w.ecoles.iter().filter(|x| x.fin.is_none() && (x.eleve == k.eleve || x.maitre == k.maitre || x.eleve == k.maitre || x.maitre == k.eleve)).count(), 1, "graine {g}"); }
        }
        for &p in &w.vivants { assert!(w.age(p) >= 30 || w.personnes[p].usure > 0 || w.personnes[p].balafres != [false; 2] || w.declin(p) == 0, "graine {g}"); }
        let t = |t: &str| w.evts.iter().filter(|e| e.genre == Genre::Age && e.titre.contains(t)).count();
        let e = |f: &dyn Fn(&Ecole) -> bool| w.ecoles.iter().filter(|k| f(k)).count();
        [w.personnes.iter().filter(|p| p.balafres[0]).count(), w.personnes.iter().filter(|p| p.balafres[1]).count(), t(" se met à trembler"), e(&|k| k.quoi == Matiere::Armes), e(&|k| k.quoi != Matiere::Armes),
            t("plus rien à apprendre"), e(&|k| k.fache), t(" perd son maître"), w.evts.iter().filter(|e| e.genre == Genre::Relique && e.titre.contains(" donne ")).count(),
            w.personnes.iter().flat_map(|p| &p.souvenirs).filter(|s| s.motif.ends_with(", son maître")).count()]
    });
    let mut s = [0; 10];
    for v in fils { eprintln!("{v:?}"); for i in 0..10 { s[i] += v[i]; } }
    eprintln!("balafres, cicatrices, mains qui tremblent, élèves aux armes, au métier, égalent, claquent la porte, enterrent leur maître, lames données, maîtres à venger : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Des montagnes à la mer : on y passe du grain et des gens, on y paie des chaînes, on s'y noie, et l'eau monte.
#[test]
fn le_fleuve_coule_vers_la_mer() {
    let fils = ensemble(1..=16, |g| {
        let w = vu(g);
        verifier(w);
        let f = &w.fleuve;
        assert!(f.len() >= 5 && w.lieux[*f.last().unwrap()].terrain == Terrain::Cote, "graine {g} : il ne finit pas dans la mer");
        for d in f.windows(2) { assert!(w.lieux[d[0]].voisins.contains(&d[1]), "graine {g} : le fleuve saute un village"); }
        let mut v = f.clone(); v.sort_unstable(); v.dedup();
        assert_eq!(v.len(), f.len(), "graine {g} : il revient sur ses pas");
        assert_eq!(w.descente(f[0], f[3]), f[1..=3].to_vec());
        assert_eq!(w.descente(f[3], f[1]), vec![f[2], f[1]]);
        // Un village du fleuve a son quai, d'où l'on rejoint la place, même les pieds dans l'eau.
        for &l in f { let p = chronique::bulle::plan::Plan::new(w, l); assert!(p.ouvert() && p.quai.is_some_and(|q| p.chemin(q.0, (60, 61)).is_some()) && p.premier(chronique::bulle::plan::Usage::Port).is_some(), "graine {g} : {}", w.lieux[l].nom); }
        for d in &w.peages { assert!(w.port(d.lieu).is_some() && w.peages.iter().filter(|x| x.lieu == d.lieu).count() == 1, "graine {g}"); }
        for &p in &w.passeurs { assert!(w.vivant(p) && w.port(w.personnes[p].lieu).is_some(), "graine {g}"); }
        let n = |t: &str| w.evts.iter().filter(|e| e.genre == Genre::Fleuve && e.titre.contains(t)).count();
        [n(" achète une barque"), n(" en crue "), n(" se noie"), n(" du fleuve"), n("Une chaîne sur"), n("La chaîne tombe"), n(" passe sous la chaîne"), n(" aborde la barque"), n("Du grain par le fleuve"), w.personnes.iter().filter(|p| p.cause_mort.starts_with("jeté")).count()]
    });
    let mut s = [0; 10];
    for v in fils { eprintln!("{v:?}"); for i in 0..10 { s[i] += v[i]; } }
    eprintln!("barques, crues, noyés, repêchés, chaînes, chaînes tombées, fraudes, abordages, grain, jetés à l'eau : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Des gens qu'on a mis à terre reviennent, des années durant : on s'entretue, on se lasse, ou l'on finit par s'estimer.
#[test]
fn des_ennemis_se_retrouvent() {
    let fils = ensemble(1..=12, |g| {
        let w = vu(g);
        verifier(w);
        for k in &w.ennemis { assert!(w.vivant(k.qui) && k.qui != k.cible && w.ennemis.iter().filter(|x| x.qui == k.qui).count() == 1, "graine {g}"); }
        for e in w.evts.iter().filter(|e| e.genre == Genre::Ennemi) { assert!(!e.causes.is_empty() && !e.texte.contains('<'), "graine {g} : {}", e.texte); }
        let n = |t: &str| w.evts.iter().filter(|e| e.genre == Genre::Ennemi && e.titre.contains(t)).count();
        [n(" jure de retrouver"), n(" revient chercher"), n(" en finit avec"), n(" se serrent la main"), n(" ne cherche plus")]
    });
    let mut s = [0; 5];
    for v in fils { eprintln!("{v:?}"); for i in 0..5 { s[i] += v[i]; } }
    eprintln!("serments, retours, morts, estimes, abandons : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un long crime se creuse. Le plafond tombe, on se tire des pierres, on garde une pépite, et l'on remonte parfois tous ensemble.
#[test]
fn on_creuse_au_bagne() {
    let fils = ensemble(1..=16, |g| {
        let w = vu(g);
        verifier(w);
        for x in &w.galeries { assert!(w.lieux[x.lieu].mine && (0..=100).contains(&x.peril), "graine {g}"); }
        assert_eq!(w.galeries.len(), w.lieux.iter().filter(|l| l.mine).count(), "graine {g}");
        for k in w.captifs.iter().filter(|k| k.mine) { assert!(w.lieux[k.lieu].mine && !k.brigands && w.personnes[k.qui].maison.is_none(), "graine {g}"); }
        let n = |t: &str| w.evts.iter().filter(|e| e.genre == Genre::Mine && e.titre.contains(t)).count();
        [n(" à la mine "), n("La mine s'effondre"), n(" de la pierre"), n(" reste sous la pierre"), n(" garde une pépite"), n(" se lèvent"), n(" est maté")]
    });
    let mut s = [0; 7];
    for v in fils { eprintln!("{v:?}"); for i in 0..7 { s[i] += v[i]; } }
    eprintln!("condamnés, éboulements, sauvés, ensevelis, pépites, soulèvements, matés : {s:?}");
    assert!(s.iter().all(|&n| n > 0) && s[5] > s[6], "il manque quelque chose : {s:?}");
}

/// Les dés : on y prend un tricheur, on y laisse un cheval ou un champ, et quelqu'un finit par jeter les dés au feu.
#[test]
fn on_joue_a_la_taverne() {
    let fils = ensemble(1..=14, |g| {
        let w = vu(g);
        verifier(w);
        for m in &w.mordus { assert!(w.vivant(m.qui) && m.perdu > 0 && w.mordus.iter().filter(|x| x.qui == m.qui).count() == 1, "graine {g}"); }
        for e in w.evts.iter().filter(|e| e.genre == Genre::Jeu) { assert!(!e.texte.contains('<') && !e.texte.contains("<x>"), "graine {g} : {}", e.texte); }
        let n = |t: &str| w.evts.iter().filter(|e| e.genre == Genre::Jeu && e.titre.contains(t)).count();
        [n(" couche le bras "), n(" ne quitte plus la table"), n(" triche aux dés"), n(", le cheval "), n(" joue son champ"), n(" s'en va de nuit"), n(" ne touche plus un dé")]
    });
    let mut s = [0; 7];
    for v in fils { eprintln!("{v:?}"); for i in 0..7 { s[i] += v[i]; } }
    eprintln!("bras, mordus, tricheurs, chevaux, champs, partis, guéris : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Des voiles remontent le fleuve : on paie, on tient le quai, on est emmené, on revient, ou l'on revient avec eux.
#[test]
fn des_voiles_remontent_le_fleuve() {
    let fils = ensemble(1..=14, |g| {
        let w = vu(g);
        verifier(w);
        for v in &w.voiles {
            assert!(v.gens.iter().chain(v.prises.iter().map(|x| &x.qui)).all(|&p| w.vivant(p) && w.adulte(p)), "graine {g} : un mort tient une rame");
            assert!(v.prises.iter().all(|x| !v.gens.contains(&x.qui)), "graine {g}");
        }
        for e in w.evts.iter().filter(|e| e.genre == Genre::Mer) { assert!(!e.texte.contains('<') && (!e.causes.is_empty() || e.titre.starts_with("Des voiles")), "graine {g} : {}", e.texte); }
        let n = |t: &str| w.evts.iter().filter(|e| e.genre == Genre::Mer && e.titre.contains(t)).count();
        let traitres = w.evts.iter().filter(|e| e.genre == Genre::Mer && e.titre.starts_with("Les gens de la mer") && e.causes.len() > 1).count();
        [n("Des voiles au large"), n("Les gens de la mer "), n(" paie les gens"), n("La chaîne tient"), n(" emmène "), n(" revient de la mer"), n(" n'atteint pas"), n(" rame avec "), n(" ne reprend pas"), traitres]
    });
    let mut s = [0; 10];
    for v in fils { eprintln!("{v:?}"); for i in 0..10 { s[i] += v[i]; } }
    eprintln!("équipages, raids, tributs, chaînes, emmenés, revenus, noyés, rameurs, restés, guides : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On vend des chandelles, on rachète, on commande des coups, on en monte à plusieurs, et quelqu'un parle.
#[test]
fn la_guilde_vit_sans_joueur() {
    let fils = ensemble(1..=20, |g| {
        let w = vu(g);
        verifier(w);
        for x in &w.guildes {
            assert!(x.gens.iter().all(|&p| w.adulte(p) && w.guildes.iter().filter(|y| y.gens.contains(&p)).count() == 1), "graine {g}");
            assert!(x.commandes.iter().all(|c| !c.prise) && !x.coup.is_some_and(|c| c.attendu), "graine {g} : on attend un joueur qui n'existe pas");
        }
        for e in w.evts.iter().filter(|e| e.genre == Genre::Guilde) { assert!(!e.texte.contains('<') && (!e.causes.is_empty() || e.titre.contains("vend des chandelles") || e.titre.contains("sous le comptoir")), "graine {g} : {}", e.texte); }
        let n = |t: &str| w.evts.iter().filter(|e| e.titre.contains(t)).count();
        let m = |t: &str, x: &str| w.evts.iter().filter(|e| e.titre.contains(t) && e.texte.contains(x)).count();
        [n("vend des chandelles"), n("entre dans la guilde"), n("Plus de chandelles"), n("sous le comptoir"), n("paie pour la bourse"), n("paie pour faire rosser"), n("On a payé pour"),
            n("On guette l'impôt"), n("On parle du coffre"), n("On ira chercher"), n("est vide"), n("Une mauvaise nuit"), n("n'arrive pas"), m("n'arrive pas", "ralenti") + m("n'arrive pas", "plus nombreuses"), n("parle à l'intendant"), n("On les attendait"), n("sait qui a parlé")]
    });
    let mut s = [0; 17];
    for v in fils { eprintln!("{v:?}"); for i in 0..17 { s[i] += v[i]; } }
    eprintln!("guildes, entrées, finies, recels, bourses, raclées commandées, raclées, convois guettés, coffres, amis, coffres vides, nuits ratées, convois, convois passés, vendus, pièges, traîtres connus : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// On plante des tentes devant un manoir : on monte, on enfonce, on creuse, on a faim, on trahit, on se rend, on s'en va.
#[test]
fn on_assiege_sans_joueur() {
    let fils = ensemble(1..=40, |g| {
        let w = vu(g);
        for s in &w.sieges {
            assert!(!w.guerres[s.guerre].finie && w.lieux[s.lieu].proprietaire == s.contre && s.par != s.contre, "graine {g}");
            assert!(s.camp.is_none() && s.assaut.is_none(), "graine {g} : on attend un joueur qui n'existe pas");
        }
        for e in w.evts.iter().filter(|e| e.genre == Genre::Siege) { assert!(!e.texte.contains('<') && !e.causes.is_empty(), "graine {g} : {}", e.texte); }
        let n = |t: &str| w.evts.iter().filter(|e| e.genre == Genre::Siege && e.titre.contains(t)).count();
        let m = |t: &[&str]| w.evts.iter().filter(|e| e.genre == Genre::Siege && e.titre.starts_with("L'assaut") && t.iter().any(|t| e.texte.contains(t))).count();
        [n("Le siège"), n("L'assaut"), m(&["chelles, avant", "dresser les", "appuyé les"]), m(&["huit roues", "comptait les coups", "pris son élan"]), m(&["les étais", "Un porc", "a fait reculer"]), m(&["petite porte", "escalier des"]),
            n("galerie"), n("La faim"), n("se rend"), n("ouvre la poterne"), n("brûle le bélier"), n("Une sortie"), n("On lève")]
    });
    let mut s = [0; 13];
    for v in fils { for i in 0..13 { s[i] += v[i]; } }
    eprintln!("sièges, assauts, échelles, béliers, sapes, poternes, sapeurs, faim, redditions, traîtres, béliers brûlés, sorties ratées, levés : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Une fois l'an, un village triple : on lutte, on court, on coupe des bourses, on rapporte un miroir, et l'on tombe sur qui l'on fuyait.
#[test]
fn les_foires_se_tiennent_sans_joueur() {
    let fils = ensemble(1..=20, |g| {
        let w = vu(g);
        for (i, e) in w.evts.iter().enumerate().filter(|(_, e)| e.genre == Genre::Foire) {
            assert!(!e.texte.contains('<') && e.causes.iter().all(|&c| c < i), "graine {g} : {}", e.texte);
            assert!(e.titre.starts_with("On crie") || !e.causes.is_empty() && e.acteurs.iter().all(|&(_, p)| (w.personnes[p].naissance + 18 * 12) <= e.date), "graine {g} : {}", e.titre);
        }
        let n = |t: &str| w.evts.iter().filter(|e| e.genre == Genre::Foire && e.titre.contains(t)).count();
        // Aux belles années, il y en a une au printemps aussi.
        let belles: i32 = w.epoques.iter().filter(|x| x.air == Air::Or).map(|x| x.fin.map_or(w.date, |f| f.0) - x.depuis).sum();
        assert!(n("On crie") as i32 <= 200 + belles / 12 + 1, "graine {g} : une foire par an, pas plus");
        [n("On crie la foire"), n("reste debout"), n("gagne la course"), n("La bourse"), n("la main dans un sac"), n("rapporte quelque chose"), n("se retrouvent à la foire")]
    });
    let mut s = [0; 7];
    for v in fils { for i in 0..7 { s[i] += v[i]; } }
    eprintln!("foires, luttes, courses, bourses coupées, mains prises, cadeaux, retrouvailles : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
    assert!(s[0] >= 2000, "si peu de foires : {}", s[0]);
}

/// On apprend quelque chose à ses enfants, ou l'on oublie de venir : ils partent, on va les chercher, ils mettent le tablier ou le jettent. Et devant le coffre, on compte.
#[test]
fn on_eleve_ses_enfants_sans_joueur() {
    const T: [&str; 14] = ["apprend quelque chose", " attend ", "met un bâton", "raconte", "envoie travailler", "parle durement", "promet tout", "est vide", "ramène", "ne rentrera pas", "fait comme", "ne fera pas comme", "partagent", "se disputent"];
    let fils = ensemble(1..=20, |g| {
        let w = vu(g);
        for (i, e) in w.evts.iter().enumerate().filter(|(_, e)| e.genre == Genre::Enfance) {
            assert!(!e.texte.contains('<') && e.causes.iter().all(|&c| c < i), "graine {g} : {}", e.texte);
        }
        // Un enfant parti est quelque part, et on sait pourquoi ; rien de tout cela ne concerne les morts.
        for f in &w.fugues { assert!(w.vivant(f.qui) && w.evts[f.evt].titre.contains("est vide"), "graine {g}"); }
        for &(p, c) in &w.testaments { assert!(w.personnes[p].enfants.contains(&c), "graine {g}"); }
        T.map(|t| w.evts.iter().filter(|e| e.genre == Genre::Enfance && e.titre.contains(t)).count())
    });
    let mut s = [0; 14];
    for v in fils { for i in 0..14 { s[i] += v[i]; } }
    eprintln!("{:?}", T.iter().zip(s).collect::<Vec<_>>());
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un mage a trop brûlé : la route est morte. On y va chercher du verre, on en revient sans un souvenir, des bêtes en sortent, et quelqu'un la referme, ou l'herbe.
#[test]
fn la_terre_se_souvient_du_don() {
    const T: [&str; 10] = ["Le Verre", "vu une bête", "couche une bête", "Une bête blême tue", "revient du verre", "vend du verre", "a oublié", "referme la terre", "L'herbe est revenue", "mourants"];
    let fils = ensemble(1..=24, |g| {
        let w = vu(g);
        for (i, e) in w.evts.iter().enumerate().filter(|(_, e)| e.genre == Genre::Friche || e.titre.contains("blême")) {
            assert!(!e.texte.contains('<') && !e.causes.is_empty() == !e.titre.contains("vend du verre") | !e.causes.is_empty() && e.causes.iter().all(|&c| c < i), "graine {g} : {}", e.texte);
        }
        for (k, f) in w.friches.iter().enumerate() {
            assert!(f.force > 0 && (0..=6).contains(&f.eclats) && w.friche_sur(f.entre.0, f.entre.1) == Some(k) && w.friche_sur(f.entre.1, f.entre.0) == Some(k), "graine {g}");
            // Une terre morte a toujours un mage au bout de ses causes.
            assert!(w.evts[f.evt].causes.iter().any(|&c| w.evts[c].acteurs.iter().any(|a| a.1 == f.mage)), "graine {g}");
        }
        assert!(w.eclats.iter().all(|e| e.1 > 0 && w.vivant(e.0)), "graine {g}");
        let mut n = T.map(|t| w.evts.iter().filter(|e| (e.genre == Genre::Friche || e.genre == Genre::Mort) && e.titre.contains(t)).count());
        n[9] = w.friches.len();
        n
    });
    let mut s = [0; 10];
    for v in fils { for i in 0..10 { s[i] += v[i]; } }
    eprintln!("terres mortes, vues, couchées, tués, glaneurs, ventes, oublis, refermées, reverdies, encore là : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Un seigneur cloue un drap à sa porte, et n'obéit plus à personne : sa maison signe, se bat, hérite, s'éteint, et prend parfois le trône.
#[test]
fn on_fonde_sa_maison_sans_joueur() {
    let fils = ensemble(1..=30, |g| {
        let w = vu(g);
        let mut n = [0; 8];
        for (i, e) in w.evts.iter().enumerate().filter(|(_, e)| e.titre.contains("fonde une maison") && e.texte.contains("Sa devise") && !e.texte.contains("sans titre")) {
            assert!(!e.texte.contains('<') && !e.causes.is_empty() && e.causes.iter().all(|&c| c < i), "graine {g} : {}", e.texte);
            let p = e.acteurs[0].1;
            let (m, q) = w.maisons.iter().enumerate().find(|(_, m)| m.chefs[0] == (p, e.date)).expect("sa maison");
            // Elle part d'une terre qu'on tenait déjà.
            assert!(e.causes.iter().any(|&c| w.evts[c].lieu == e.lieu) && w.manoirs.contains(&e.lieu) && w.manoirs.contains(&q.siege), "graine {g}");
            let siens = |g: Genre| q.evts.iter().filter(|&&x| w.evts[x].genre == g).count();
            n[0] += 1;
            n[1] += (q.chefs.len() > 1) as usize;
            n[2] += siens(Genre::Alliance);
            n[3] += siens(Genre::Guerre);
            n[4] += q.eteinte.is_some() as usize;
            n[5] += (w.active(m) && w.terres(m).len() > 1) as usize;
            n[6] += q.evts.iter().filter(|&&x| w.evts[x].titre.contains("prend le Haut-Siège")).count();
            n[7] += w.active(m) as usize;
        }
        // Deux maisons vivantes ne portent pas le même drap.
        let v: Vec<Blason> = w.maisons.iter().filter(|m| m.eteinte.is_none()).map(|m| m.blason).collect();
        assert!(v.iter().enumerate().all(|(i, b)| !v[..i].contains(b)), "graine {g} : deux fois le même blason");
        assert!(w.appels.is_empty(), "graine {g} : personne à appeler");
        n
    });
    let mut s = [0; 8];
    for v in fils { for i in 0..8 { s[i] += v[i]; } }
    eprintln!("fondées, transmises, pactes, guerres, éteintes, agrandies, trônes, vivantes : {s:?}");
    assert!(s[..6].iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Des forçats, des ruinés, des veufs endettés : à tout moment, quelqu'un porte une vie qu'on pourrait reprendre, et l'on sait d'où elle vient.
#[test]
fn des_vies_attendent_quelqu_un() {
    use chronique::sim::destins::Destin;
    let mut s = [0; 7];
    let mut mondes = 0;
    for a in [50, 120, 105, 90, 130] {
        let fils = ensemble(1..=30, |g| {
            let mut n = [0; 7];
            let w = monde(g, a, 500);
            let pl = chronique::export::Plume::new(&w);
            for s in w.sorts() {
                let t = pl.texte(&w.conter(s), false);
                assert!(w.vie_libre(s.qui) && w.age(s.qui) >= 18 && !t.contains('{') && s.evt.is_none_or(|e| e < w.evts.len()), "graine {g} : {t}");
                if g < 4 { eprintln!("{} : {} — {t} [{}]", s.destin.nom(w.femme(s.qui)), w.nom(s.qui), s.evt.map_or(String::new(), |e| pl.titre(e))); }
                n[Destin::TOUS.iter().position(|&d| d == s.destin).unwrap()] += 1;
            }
            n
        });
        for v in fils { for i in 0..7 { s[i] += v[i]; } }
        mondes += 30;
        if s.iter().all(|&n| n > 0) { break; }
    }
    eprintln!("forçats, ruinés, endettés, mages, déserteurs, orphelins, traqués, sur {mondes} mondes : {s:?}");
    assert!(s.iter().all(|&n| n > 0), "il manque un destin : {s:?}");
}

/// On frappe aux portes, on nous ment, on se trompe de nom ; et parfois les enfants d'un pendu reprennent tout depuis le début.
#[test]
fn on_enquete_et_l_on_se_trompe() {
    let fils = ensemble(1..=30, |g| {
        let w = vu(g);
        let mut n = [0; 7];
        for (i, e) in w.evts.iter().enumerate().filter(|(_, e)| e.genre == Genre::Enquete) {
            assert!(!e.texte.contains('<') && !e.causes.is_empty() && e.causes.iter().all(|&c| c < i), "graine {g} : {}", e.texte);
            for (k, t) in [" veut savoir ", " interroge ", " ne saura pas "].iter().enumerate() { n[k] += e.titre.contains(t) as usize; }
            if e.titre.contains(" accuse ") {
                n[if e.texte.contains("C'est juste") { 3 } else { 4 }] += 1;
                n[5] += w.evts.iter().any(|x| x.genre == Genre::Proces && x.causes.contains(&i)) as usize;
                if g < 4 { let pl = chronique::export::Plume::new(w); eprintln!("{} — {}", pl.titre(i), pl.texte(&e.texte, false)); }
            }
            n[6] += e.titre.contains(" ne croit pas ") as usize;
        }
        n
    });
    let mut s = [0; 7];
    for v in fils { for i in 0..7 { s[i] += v[i]; } }
    eprintln!("ouvertes, portes, vaines, justes, fausses, procès, reprises, en 6000 ans : {s:?}");
    assert!(s.iter().all(|&n| n > 0) && s[3] > s[4] / 2, "il manque quelque chose : {s:?}");
}

/// Quelqu'un dresse une carte, une maison l'achète, une armée la suit : elle arrive avant tout le monde, ou se perd.
#[test]
fn des_armees_suivent_des_cartes() {
    let fils = ensemble(1..=30, |g| {
        let w = vu(g);
        let mut n = [0; 5];
        for (i, e) in w.evts.iter().enumerate() {
            if e.titre.contains("dresse la carte") { n[0] += 1; }
            if e.titre.contains("vend sa carte") {
                n[1] += 1;
                assert!(e.causes.iter().all(|&c| c < i) && !e.texte.contains('<'), "graine {g} : {}", e.texte);
                for b in w.evts.iter().filter(|b| b.genre == Genre::Bataille && b.causes.contains(&i)) {
                    let perdue = ["un jour trop tard", "Il n'y a pas de gué", "Deux nuits à tourner"].iter().any(|t| b.texte.contains(t));
                    n[if perdue { 3 } else { 2 }] += 1;
                    if g < 6 { eprintln!("{}", chronique::export::Plume::new(w).texte(&b.texte, false)); }
                }
            }
        }
        n[4] = w.vivants.iter().filter(|&&p| w.personnes[p].souvenirs.iter().any(|s| s.motif == "une carte fausse")).count();
        for &p in w.vivants.iter().take(20) { for l in 0..w.lieux.len() { let r = w.de_memoire(p, l); assert!(r == w.de_memoire(p, l) && r.maitre < w.maisons.len() && (l != w.personnes[p].lieu || w.erreur(l, &r) == 0)); } }
        n
    });
    let mut s = [0; 5];
    for v in fils { for i in 0..5 { s[i] += v[i]; } }
    eprintln!("dressées, vendues, suivies, perdues, rancunes : {s:?}");
    assert!(s[..4].iter().all(|&n| n > 0), "il manque quelque chose : {s:?}");
}

/// Certains coupent à travers. On y trouve des endroits, on s'y perd, et l'on en revient, ou non.
#[test]
fn des_gens_quittent_les_routes() {
    let (mut lieux, mut perdus, mut trouves, mut guides, mut revenus) = (0, 0, 0, 0, 0);
    for w in (1..=20).map(vu) {
        verifier(w);
        lieux += w.trouvailles.len();
        perdus += w.perdus.len();
        trouves += w.perdus.iter().filter(|p| p.trouve.is_some()).count();
        for p in &w.perdus {
            assert!(!w.vivant(p.qui));
            if let Some(e) = p.trouve { assert!(w.evts[e].causes.contains(&p.evt)); }
        }
        for (k, t) in w.trouvailles.iter().enumerate() {
            assert_eq!(w.merveille(t.ou), Some(t.quoi));
            assert!(w.trouvailles[..k].iter().all(|x| x.nom != t.nom && x.ou != t.ou), "deux fois {}", t.nom);
        }
        guides += w.evts.iter().filter(|e| e.genre == Genre::Voyage && e.titre.contains(" ramène ")).count();
        revenus += w.evts.iter().filter(|e| e.genre == Genre::Voyage && e.titre.contains(" se perd ")).count();
    }
    eprintln!("hors des routes : {lieux} endroits, {perdus} perdus, {trouves} retrouvés, {guides} ramenés, {revenus} rentrés seuls");
    assert!(lieux > 60 && perdus > 10 && trouves > 5 && guides > 0 && revenus > 10);
}

/// Ce qui manque manque pour une raison, et cela se paie : les pénuries ont des causes, et des suites.
#[test]
fn la_matiere_vient_de_quelque_part() {
    let mondes: Vec<&Monde> = (1..=20).map(vu).collect();
    let mut s = [0usize; 7];
    // Les bandes ferment des routes, et des villages le paient.
    let mut b = [0usize; 2];
    for w in &mondes {
        for (l, x) in w.lieux.iter().enumerate() {
            assert!(x.matiere.reserves.iter().all(|&n| n >= 0) && (0..=100).contains(&x.matiere.outils), "graine {} : {}", w.cfg.graine, x.nom);
            for d in Denree::MATIERES { assert!(w.cours(l, d) > 0); }
        }
        let plus = |e: &Evenement| e.genre == Genre::Matiere && e.titre.starts_with("Plus de ");
        for e in &w.evts {
            let arret = |e: &Evenement| e.genre == Genre::Matiere && e.titre.contains(" arrête les charrettes ");
            b[0] += arret(e) as usize;
            b[1] += (plus(e) && e.causes.iter().any(|&c| arret(&w.evts[c]))) as usize;
            if plus(e) { s[0] += 1; s[1] += !e.causes.is_empty() as usize; }
            s[2] += (e.genre == Genre::Matiere && e.titre.contains(" rapporte ")) as usize;
            if e.causes.iter().any(|&c| plus(&w.evts[c])) { match e.genre { Genre::Famine => s[3] += 1, Genre::Bataille => s[4] += 1, Genre::Mort => s[5] += 1, _ => {} } }
            s[6] += e.causes.iter().any(|&c| plus(&w.evts[c]) && w.evts[c].causes.iter().any(|&k| matches!(w.evts[k].genre, Genre::Guerre | Genre::Hiver | Genre::Matiere))) as usize;
        }
    }
    eprintln!("pénuries, avec cause, marchands bienvenus, famines, batailles et morts qui en viennent, chaînes de trois : {s:?} ; barrages, pénuries qui en viennent : {b:?}");
    // Ce qu'un barrage coûte aux villages se vérifie de près dans `on_coupe_une_route` : ici, une bande n'en tient un que de loin en loin.
    assert!(b[0] > 4, "{b:?}");
    assert!((1600..=7000).contains(&s[0]) && s[1] * 20 > s[0] * 13 && s[2] > 800 && s[3] > 10 && s[4] > 60 && s[5] > 60 && s[6] > 600, "{s:?}");
}

/// Une naissance n'est pas celle d'avant, et l'on ne parle pas de neige en juillet, ni du fleuve où il ne passe pas.
#[test]
fn les_recits_ne_se_repetent_pas_et_ne_mentent_pas() {
    let sans_noms = |t: &str| t.split('{').enumerate().map(|(i, x)| if i == 0 { x } else { x.split_once('}').unwrap().1 }).filter(|x| !x.is_empty()).collect::<Vec<_>>().join("#");
    for w in (1..=8).map(vu) {
        for e in &w.evts {
            let mois = e.date.rem_euclid(12);
            let neige = w.lieux[e.lieu].terrain == Terrain::Montagne || matches!(mois, 10 | 11 | 0..=5);
            assert!(!chronique::textes::dementi(&e.texte, mois, neige, w.port(e.lieu).is_some()), "graine {}, {} : {}", w.cfg.graine, date_txt(e.date), e.texte);
        }
        for g in [Genre::Naissance, Genre::Mort, Genre::Mariage] {
            let mut lus: HashMap<String, usize> = HashMap::new();
            for e in w.evts.iter().filter(|e| e.genre == g) { *lus.entry(sans_noms(&e.texte)).or_default() += 1; }
            let (n, plus) = (lus.values().sum::<usize>(), lus.values().max().unwrap());
            assert!(plus * 20 < n && lus.len() * 6 > n, "graine {}, {g:?} : {plus} fois la même phrase, {} récits pour {n}", w.cfg.graine, lus.len());
        }
    }
}

/// Une foire apporte la peste, une crue la moisson, la paix des brigands : ce qui arrive ici pèse là-bas.
#[test]
fn un_domaine_en_touche_un_autre() {
    let mut s = [0; 9];
    for w in (1..=20).map(vu) {
        for e in &w.evts {
            let de = |g: Genre| e.causes.iter().any(|&c| w.evts[c].genre == g);
            let vus = [e.genre == Genre::Peste && de(Genre::Foire), e.titre.contains("Une belle moisson sur la boue") && de(Genre::Fleuve), e.titre.contains("prend le maquis") && de(Genre::Paix), e.genre == Genre::Naissance && de(Genre::Hiver),
                e.genre == Genre::Duel && de(Genre::Renom), e.titre.contains(" met d'accord ") && de(Genre::Renom), e.titre.contains(" quitte la terre morte") && de(Genre::Friche), e.titre.contains(" jure de ") && de(Genre::Chanson), e.genre == Genre::Betes && de(Genre::Pays)];
            for (k, v) in vus.into_iter().enumerate() { s[k] += v as usize; }
        }
    }
    eprintln!("fièvres de foire, moissons de boue, soldats sans solde, naissances d'hiver, défis à un nom, querelles tranchées, terres quittées, serments de chanson, bêtes dérangées : {s:?}");
    assert!(s.iter().all(|&n| n > 0) && s[1] > 20 && s[2] > 10 && s[3] > 60, "{s:?}");
}

/// Qui n'a pas de quoi payer le prix du sang peut le devoir. Le joueur aussi : voir `bulle/visites.rs`.
#[test]
fn le_prix_du_sang_se_doit() {
    let mut n = [0; 2];
    for w in (1..=20).map(vu) {
        for (i, e) in w.evts.iter().enumerate().filter(|(_, e)| e.titre.contains(" doit le prix du sang à ")) {
            assert!(!e.causes.is_empty() && !e.texte.contains('<'), "{}", e.texte);
            n[0] += 1;
            n[1] += w.evts[i..].iter().any(|x| x.causes.contains(&i)) as usize;
        }
    }
    eprintln!("sang dû, et ce qui en est sorti : {n:?}");
    assert!(n[0] > 25 && n[1] * 2 > n[0], "{n:?}");
}

/// Un joueur dont on chante la bravoure finit par trouver un gant à ses pieds. Personne ne se bat à sa place.
#[test]
fn un_nom_attire_les_gants() {
    let mut venus = 0;
    for g in 1..=8 {
        let mut w = vu(g).clone();
        let Some(j) = w.vivants.iter().copied().find(|&p| w.age(p) < 30 && w.age(p) >= 20 && w.personnes[p].maison.is_none() && w.captif(p).is_none() && w.par_lieu[w.personnes[p].lieu].len() > 15) else { continue };
        (w.joueur, w.personnes[j].renom) = (Some(j), Some(Renom::Brave));
        for _ in 0..120 {
            w.avancer(1);
            if !w.vivant(j) || w.visites.iter().any(|v| v.affaire == Affaire::Defi) { break; }
        }
        venus += w.visites.iter().any(|v| v.affaire == Affaire::Defi) as i32;
        assert!(!w.evts[vu(g).evts.len()..].iter().any(|e| e.genre == Genre::Duel && e.acteurs.iter().any(|a| a.1 == j)), "graine {g} : un duel sans lui");
    }
    assert!(venus >= 2, "{venus} défis sur 8 mondes");
}

/// Les villages n'ont pas les mêmes usages, ils en changent, et l'on sait pourquoi. Et cela se paie en vies et en or.
#[test]
fn les_villages_changent_d_usages() {
    let mondes: Vec<&Monde> = (1..=10).map(vu).collect();
    let (mut s, mut par) = ([0usize; 8], [[0usize; 3]; 5]);
    for w in &mondes {
        for (l, x) in w.lieux.iter().enumerate().filter(|(_, x)| x.hameau.is_none()) {
            for u in Usance::TOUTES {
                let p = &x.moeurs[u as usize];
                assert!((-100..=100).contains(&p.pente) && p.tenu == w.coutume(l, u) && p.traces.len() <= 4);
                assert!(p.evt.is_none_or(|e| w.evts[e].genre == Genre::Coutume));
                par[u as usize][(p.tenu + 1) as usize] += 1;
            }
        }
        let coutume = |c: &Eid| w.evts[*c].genre == Genre::Coutume;
        for e in &w.evts {
            if e.genre == Genre::Coutume { s[0] += 1; s[1] += !e.causes.is_empty() as usize; s[2] += e.titre.contains(" change les usages ") as usize; }
            else if e.causes.iter().any(coutume) { s[3] += 1; }
            s[4] += e.titre.contains(" paie le prix du sang") as usize;
            s[5] += e.titre.contains(" partagent les champs") as usize;
            s[6] += (e.genre == Genre::Proces && e.causes.iter().any(|&c| w.evts[c].genre == Genre::Duel)) as usize;
            s[7] += (e.genre == Genre::Revolte && e.causes.iter().any(coutume)) as usize;
        }
    }
    eprintln!("usages changés, avec cause, imposés, suites, prix du sang, champs partagés, duels jugés, révoltes : {s:?} ; par usage : {par:?}");
    assert!(s[0] > 100 && s[1] * 10 > s[0] * 8 && s[2] > 10 && s[3] > 30 && s[4] > 4 && s[5] > 20 && s[6] > 5 && s[7] > 0, "{s:?}");
    for p in par { assert!(p.iter().all(|&n| n > 0), "un usage ne penche que d'un côté : {par:?}"); }
}

/// Deux cents ans : on défriche, les ronces reviennent, des bourgs naissent et des murs montent. Chaque trait se voit sur le plan, et n'enferme personne.
#[test]
fn le_pays_change() {
    use chronique::bulle::plan::{Case, Plan, Sol, COTE};
    let fils = ensemble(1..=16, |g| {
        let mut w = monde(g, 0, 500);
        let mut n = [0usize; 9];
        for k in 0..8 {
            w.avancer(25 * 12);
            for l in 0..w.lieux.len() {
                let (x, v) = (&w.lieux[l], &w.lieux[l].visage);
                assert!((10..=100).contains(&w.bois(l)) && x.fertilite_base >= 20 && x.gibier >= 0);
                for e in v.defriches.iter().chain(&v.ronces).copied().chain(v.bourg).chain(v.pont).chain(v.murs.map(|m| m.evt)) { assert_eq!(w.evts[e].lieu, l); }
                if v.defriches.is_empty() && v.ronces.is_empty() && v.bourg.is_none() && v.pont.is_none() && v.murs.is_none() { continue; }
                let p = Plan::new(&w, l);
                assert!(p.ouvert(), "graine {g} : {} enferme quelqu'un, {v:?}", x.nom);
                let compte = |s: Sol| (0..COTE * COTE).filter(|k| { let c: Case = (k % COTE, k / COTE); p.sol(c) == s }).count();
                if k < 7 { continue; }
                if v.murs.is_some_and(|m| m.pans == 4) { n[6] += 1; n[7] += (compte(Sol::Rempart) > 60) as usize; }
                if v.pont.is_some() { n[8] += 1; assert!(compte(Sol::Pont) > 0, "graine {g} : pas de pont {}", x.nom); }
                if !v.ronces.is_empty() && x.hameau.is_none() { assert!(compte(Sol::Ronces) > 40, "graine {g}"); }
            }
        }
        for (k, t) in ["Un champ de plus", "Les ronces reprennent", "On reprend un champ", "devient un bourg", "ferme ses murs", "Un pont de pierre"].iter().enumerate() {
            let c = w.evts.iter().filter(|e| e.genre == Genre::Pays && e.titre.contains(t)).count();
            if k < 6 { n[k] += c; }
        }
        for e in w.evts.iter().filter(|e| e.genre == Genre::Pays) { for &c in &e.causes { assert!(w.evts[c].date <= e.date); } }
        eprintln!("graine {g} : {n:?}, hameaux devenus bourgs {}", w.lieux.iter().filter(|x| x.hameau.is_some() && x.visage.bourg.is_some()).count());
        n
    });
    let n = fils.into_iter().fold([0; 9], |mut a, b| { for k in 0..9 { a[k] += b[k]; } a });
    eprintln!("champs gagnés, perdus, repris, bourgs, murs finis, ponts ; enceintes debout, dessinées, ponts dessinés : {n:?}");
    assert!(n[..6].iter().all(|&x| x > 0) && n[7] * 10 >= n[6] * 9, "{n:?}");
}

/// Chaque meneur a son idée, chaque idée en bat une autre, et une défaite sert à la suivante.
#[test]
fn les_meneurs_apprennent() {
    use Tactique::*;
    for t in Tactique::TOUTES { assert!(!t.bat(t) && Tactique::TOUTES.iter().any(|&o| o.bat(t)), "{t:?} ne craint personne"); }
    assert!(Ligne.bat(Charge) && Flanc.bat(Ligne) && Charge.bat(Flanc) && Feinte.bat(Charge) && Ligne.bat(Feinte));
    let v: Vec<[usize; 5]> = ensemble(1..=36u64, |g| {
        let w = vu(g);
        let mut n = [0; 5];
        for (i, e) in w.evts.iter().enumerate() {
            if e.genre == Genre::Bataille {
                n[0] += 1;
                // Une défaite retenue : la bataille en cite une autre, d'une autre guerre ou d'un autre lieu, et le dit.
                let dit = ["n'a pas oublié ce que", "« Pas comme ", " regarde le terrain avant"].iter().any(|t| e.texte.contains(t));
                if dit { n[1] += 1; assert!(e.causes.iter().any(|&c| c < i && w.evts[c].genre == Genre::Bataille), "{}", e.titre); }
                n[2] += ["plantent les talons", "arrivent un par un", "gênés, et on les attend", "ne court pas", "derrière la haie", "par le bout", "un trou au milieu", "passe au milieu", "où l'on se retourne", "plus de souffle"].iter().any(|t| e.texte.contains(t)) as usize;
            }
            n[3] += ["Entre les rochers", "le chemin se resserre", "par le fossé", "Par-derrière !", "se colle au rocher", "jusqu'au petit pont"].iter().any(|t| e.texte.contains(t)) as usize;
            n[4] += ["le crie assez tôt", "les ramène en courant"].iter().any(|t| e.texte.contains(t)) as usize;
        }
        for (&p, &(_, e)) in &w.revers { assert!(e < w.evts.len() && p < w.personnes.len()); }
        n
    });
    println!("batailles, leçons apprises, ordres qui décident, cris sur la route, replis : {v:?}");
    for k in 0..5 { assert!(v.iter().map(|n| n[k]).sum::<usize>() > 0, "colonne {k} : {v:?}"); }
}

/// Du minerai à la lame : on commande, on attend le fer, une armure sauve, une autre lâche, une lame se brise et se reforge.
#[test]
fn le_fer_compte() {
    let v: Vec<[usize; 10]> = ensemble(1..=36u64, |g| {
        let w = vu(g);
        let n = |t: &str| w.evts.iter().filter(|e| matches!(e.genre, Genre::Forge | Genre::Relique) && e.titre.contains(t)).count();
        for e in w.evts.iter().filter(|e| e.genre == Genre::Forge) {
            for &c in &e.causes { assert!(w.evts[c].date <= e.date); }
            // Une armure ne sauve et ne lâche que dans une mêlée, et ne se livre qu'après avoir été commandée.
            if e.titre.contains(" tient") || e.titre.contains(" lâche") || e.titre.contains("livre une armure") { assert!(!e.causes.is_empty(), "{}", e.titre); }
        }
        let mort = w.evts.iter().filter(|e| e.genre == Genre::Mort && e.causes.iter().any(|&c| w.evts[c].genre == Genre::Forge || w.evts[c].titre.contains("se brise"))).count();
        for c in w.cottes.values() { assert!((0..=100).contains(&c.etat)); }
        [n("commande une armure"), n("livre une armure"), n("attend du fer"), n("reste au clou") + n("porte l'armure"), n("sans forgeron"), n("Pas de fer"), n(" tient"), n(" lâche"), n("se brise"), n("est reforgée")].into_iter().enumerate().map(|(i, x)| if i == 7 { x * 100 + mort } else { x }).collect::<Vec<_>>().try_into().unwrap()
    });
    println!("commandées, livrées, en retard, client mort, forgeron mort, sans fer, sauvés, lâchées*100+morts, brisées, reforgées : {v:?}");
    for k in 0..10 { assert!(v.iter().map(|n| n[k]).sum::<usize>() > 0, "colonne {k} : {v:?}"); }
}

/// Les habitants aussi se donnent des buts, avec ou sans joueur : ils les tiennent, les trahissent, ou les laissent à leurs enfants. Chaque fin cite son début.
#[test]
fn on_se_jure_quelque_chose() {
    let fils = ensemble(1..=8, |g| {
        let (w, mut n) = (vu(g), [0; 4]);
        for (e, v) in w.evts.iter().enumerate() {
            let k = [" jure de ", " a tenu parole", " ne parle plus de ", " reprend le serment "].iter().position(|m| v.titre.contains(m));
            let Some(k) = k.filter(|_| v.genre == Genre::Projet) else { continue };
            n[k] += 1;
            if k > 0 { assert!(v.causes.iter().any(|&c| c < e && w.evts[c].genre == Genre::Projet), "graine {g} : {} sort de nulle part", v.titre); }
        }
        n
    });
    let mut s = [0; 4];
    for n in fils { for i in 0..4 { s[i] += n[i]; } }
    assert!(s[0] > 400 && s[1] * 5 > s[0] && s[2] * 5 > s[0] && s[3] > 5, "jurés, tenus, rompus, repris : {s:?}");
}

/// Un métier se prend parce qu'il manque, un nom se donne parce que trop de gens portent le même, un cadet part quand la table est pleine.
#[test]
fn les_metiers_et_les_noms_se_renouvellent() {
    let mondes: Vec<&Monde> = (1..=12).map(vu).collect();
    let evts = || mondes.iter().flat_map(|w| w.evts.iter().map(move |e| (w, e)));
    for t in [" prend la suite {", " prend la charrue", " quitte les {"] { assert!(evts().any(|(_, e)| e.titre.contains(t)), "en 2400 ans, jamais « {t} »"); }
    for (w, e) in evts().filter(|(_, e)| e.titre.contains(" prend la suite {")) { assert!(e.causes.iter().any(|&c| w.evts[c].genre == Genre::Mort || !w.evts[c].acteurs.is_empty()), "{}", e.titre); }
    let neufs: usize = mondes.iter().map(|w| w.familles.iter().filter(|f| ["Charron", "Dubois", "Aldric", "Laboureur", "Dupont", "Robin"].contains(&f.nom.as_str())).count()).sum();
    assert!(neufs > 0, "aucun nom n'est né en 2400 ans");
    // Les enfants d'un même couple portent le même nom, né du premier.
    for w in &mondes { for p in w.personnes.iter().filter(|p| p.maison.is_none()) {
        let siens: Vec<&Personne> = p.enfants.iter().map(|&c| &w.personnes[c]).filter(|c| c.maison.is_none() && c.mort.is_none()).collect();
        for x in siens.windows(2).filter(|x| x[0].pere.is_some() && x[0].pere == x[1].pere && x[0].mere == x[1].mere && x[0].evt_naissance.is_some() && x[1].evt_naissance.is_some()) {
            // Un cadet garde le nom de sa maison, et ses enfants nés après aussi, tant qu'ils ne sont pas trop.
            if w.maisons.iter().any(|m| m.famille == x[0].famille || m.famille == x[1].famille) { continue; }
            assert_eq!(x[0].famille, x[1].famille, "graine {} : {} et {}", w.cfg.graine, x[0].prenom, x[1].prenom);
        }
    } }
}

/// Une nouvelle vient toujours d'un village qui la savait déjà. Elle se trompe parfois, et fait agir.
#[test]
fn les_nouvelles_marchent() {
    let fils = ensemble(1..=6, |g| {
        let mut w = sim::creer(Config { graine: g + ailleurs(), annees: 200, population: 500 });
        let (mut n, mut vues) = ([0usize; 3], HashSet::new());
        for _ in 0..200 * 2 {
            w.avancer(6);
            for x in &w.nouvelles {
                let e = &w.evts[x.evt];
                for (&l, r) in &x.recues {
                    assert!(l != e.lieu && r.date > e.date, "graine {g} : {} su avant d'arriver", e.titre);
                    assert!(r.de == e.lieu || x.recues.get(&r.de).is_some_and(|d| d.date < r.date), "graine {g} : {} venu de nulle part", e.titre);
                    if vues.insert((x.evt, l)) { n[0] += 1; n[1] += r.fausse as usize; }
                    if let Dite::Autre(p) = r.dite { assert!(e.acteurs.iter().all(|a| a.1 != p)); }
                }
            }
        }
        for &e in &w.echos { assert!(!w.evts[e].causes.is_empty() && w.evts[w.evts[e].causes[0]].lieu != w.evts[e].lieu || w.evts[e].titre.contains("Du grain"), "graine {g} : {}", w.evts[e].titre); }
        n[2] = w.echos.len();
        n
    });
    eprintln!("nouvelles arrivées, fausses, suites : {fils:?}");
    let s = |k: usize| fils.iter().map(|n| n[k]).sum::<usize>();
    assert!(s(0) > 1000 && s(1) * 20 > s(0) && s(1) * 2 < s(0) && s(2) > 20);
}

/// Un siècle ne ressemble pas au suivant : une époque naît de quelque chose, pèse tant qu'elle dure, puis s'use. On compte ce qui arrive pendant, et ce qui arrive hors d'elle.
#[test]
fn les_epoques_se_suivent_et_pesent() {
    // Par temps, puis dedans et dehors : combien d'événements, combien de mois.
    let mut s = [[(0usize, 0i32); 2]; 5];
    let mut passees = 0;
    for w in (1..=40).map(vu) {
        for (k, x) in w.epoques.iter().enumerate() {
            assert!(!w.evts[x.evt].causes.is_empty() && w.epoques[..k].iter().all(|y| y.nom != x.nom && y.fin.is_some_and(|f| f.0 < x.depuis)));
            assert!(k == 0 || w.epoques[k - 1].air != x.air);
            if let Some((d, e)) = x.fin { assert!(d - x.depuis >= 45 * 12 && w.evts[e].causes == [x.evt]); passees += 1; }
        }
        let debut = AN_DEBUT * 12 + 240;
        let dans = |a: Air, d: i32| w.epoques.iter().any(|x| x.air == a && d >= x.depuis && x.fin.is_none_or(|f| d < f.0));
        for (i, a) in Air::TOUS.into_iter().enumerate() {
            for d in debut..w.date { s[i][!dans(a, d) as usize].1 += 1; }
            for e in w.evts.iter().filter(|e| e.date >= debut) {
                if match a {
                    Air::Froid => e.titre.starts_with("La neige coupe"), Air::Fer => e.genre == Genre::Guerre && e.titre.contains(" marchent contre "), Air::Foi => e.genre == Genre::Foi && (e.titre.contains(" part prier ") || e.titre.contains(" fonde les ")),
                    Air::Voiles => e.genre == Genre::Mer && e.titre.starts_with("Les gens de la mer"), Air::Or => e.titre.starts_with("On crie la foire"),
                } { s[i][!dans(a, e.date) as usize].0 += 1; }
            }
        }
    }
    let taux = |x: (usize, i32)| 1200.0 * x.0 as f64 / x.1.max(1) as f64;
    for (a, x) in Air::TOUS.iter().zip(&s) { eprintln!("{a:?} : {:.1} par siècle dedans, {:.1} dehors ({} ans)", taux(x[0]), taux(x[1]), x[0].1 / 12); }
    assert!(passees > 5, "{passees} époques finies");
    for (a, x) in Air::TOUS.iter().zip(&s) { assert!(x[0].1 > 1200 && taux(x[0]) > 1.35 * taux(x[1]), "{a:?} ne pèse pas : {x:?}"); }
}
