//! Les sessions importées : un instantané embarqué, un journal qui ne fait que s'allonger,
//! et une reprise qui se vérifie avant de rejouer quoi que ce soit.

use super::*;
use chronique::bulle::session::{self, bulle_initiale, exporter_session, extraire_chr, importer_session, sessions, Session, Source, SESSIONS};
use chronique::grand::ames::DEBARQUEMENT;
use chronique::grand::descendre::{FoyerVu, Instantane, PersonneVu};
use chronique::grand::noms;
use chronique::grand::registre::Vie;
use chronique::grand::Taille;

/// Un instantané tenu pour de vrai : une personne de trente ans derrière la porte 7.
fn instantane_de_essai() -> Instantane {
    let vie = Vie { ne: (DEBARQUEMENT - 30 * 12) as u16, prenom: noms::code(0, false, 1), ..Default::default() };
    let personne = PersonneVu { id: 1, nom: "Bertrand Test".into(), vie, age: 30 };
    Instantane { lieu: 0, nom: "Bourg-test".into(), date: DEBARQUEMENT, graine: 4, taille: Taille::Royaume, plan: Default::default(), foyers: vec![FoyerVu { porte: 7, gens: vec![personne], croix: vec![] }] }
}

fn source_de_essai(qui: Option<&str>) -> Source { Source { chr: instantane_de_essai().octets(), maximum: 10, qui: qui.map(str::to_string), mois: None, heure: None } }

/// Remplace la première occurrence de `de` dans ces octets.
fn remplace(o: &[u8], de: &str, vers: &str) -> Vec<u8> {
    let i = o.windows(de.len()).position(|w| w == de.as_bytes()).expect("la chaîne à remplacer y est");
    let mut r = o[..i].to_vec();
    r.extend_from_slice(vers.as_bytes());
    r.extend_from_slice(&o[i + de.len()..]);
    r
}

#[test]
fn une_session_se_sauve_et_se_reprend() {
    let d = dossier("sessions");
    std::fs::create_dir_all(&d).unwrap();
    let f = d.join("lieu.chr");
    instantane_de_essai().ecrire_fichier(&f).unwrap();
    let source = Source::lire(&f, 10, Some("#1".into()), None, None).unwrap();
    let (mut s, mut b) = Session::commencer(&d, source.clone()).unwrap();
    // Personne d'autre ne peut écrire en même temps.
    assert!(Session::reprendre(&s.chemin, &mut |_| ()).is_err_and(|e| e.contains("déjà ouverte")));
    // Le .chr d'origine peut déménager ou disparaître : la session embarque ses octets exacts.
    assert_eq!(extraire_chr(&s.chemin).unwrap(), source.chr);
    std::fs::remove_file(&f).unwrap();
    jouer(&mut b, 8000);
    assert!(s.sauver(&b).unwrap() && !s.sauver(&b).unwrap());
    let avant = std::fs::read(&s.chemin).unwrap();
    jouer(&mut b, 3000);
    s.sauver(&b).unwrap();
    // Une sauvegarde ne fait qu'ajouter.
    let t = std::fs::read(&s.chemin).unwrap();
    assert!(t.starts_with(&avant) && t.len() > avant.len());
    let (chemin, juste) = (s.chemin.clone(), b.empreinte());
    drop(s);

    // Coupure au milieu d'une ligne : on reprend juste avant, et l'on continue, sans le .chr d'origine.
    std::fs::write(&chemin, [t.as_slice(), b"ordre 99"].concat()).unwrap();
    let (mut s, mut c) = Session::reprendre(&chemin, &mut |_| ()).unwrap();
    assert_eq!(c.empreinte(), juste);
    assert_eq!(std::fs::read(&chemin).unwrap(), t);
    jouer(&mut b, 2000);
    jouer(&mut c, 2000);
    assert_eq!(b.empreinte(), c.empreinte());
    s.sauver(&c).unwrap();
    drop(s);

    // Exporter puis importer redonne la même session, sans rien écraser.
    let ailleurs = d.join("copie.txt");
    exporter_session(&chemin, &ailleurs).unwrap();
    assert!(exporter_session(&chemin, &ailleurs).is_err_and(|e| e.contains("existe déjà")));
    let copie = importer_session(&ailleurs, &d, &mut |_| ()).unwrap();
    assert!(copie != importer_session(&ailleurs, &d, &mut |_| ()).unwrap());
    assert_eq!(Session::reprendre(&copie, &mut |_| ()).unwrap().1.empreinte(), c.empreinte());

    // La liste ne montre que des sessions reprenables, et aucune partie n'a été écrite.
    assert!(sessions(&d).iter().any(|(f, lieu)| f == &chemin && lieu == "Bourg-test"));
    assert!(parties(&d).is_empty(), "une session n'écrit pas de .partie");
    assert_eq!(session::regles_de_session(&chemin).as_deref(), Some(session::nos_regles_session().as_str()));
    assert_eq!(session::nos_regles_session().matches('-').count(), 2, "version, REGLES, SESSIONS");
    assert!(session::anciennes_sessions(&d).is_empty());
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn memes_ordres_meme_session_et_memes_reglages() {
    // Deux ouvertures du même instantané donnent le même monde de départ, mois et heure compris.
    let source = Source { chr: instantane_de_essai().octets(), maximum: 10, qui: Some("#1".into()), mois: Some(1), heure: Some(5) };
    let a = bulle_initiale(&source).unwrap();
    let b = bulle_initiale(&source).unwrap();
    assert_eq!(a.bulle.empreinte(), b.bulle.empreinte());
    assert_eq!((a.bulle.w.date + 1).rem_euclid(12), 0, "--mois 1 affiche janvier, même après le passage de 3 h");
    assert_eq!(a.bulle.heure().0, 5, "--heure règle l'heure d'ouverture");
    assert!(a.bulle.w.lois(0).is_empty(), "{}", a.bulle.w.lois(0).join("\n"));
    assert_eq!(a.choisi.as_ref().map(|c| c.aid), Some(1));
    // Et une session notée se rouvre sur le même monde, avec les mêmes réglages.
    let d = dossier("sessions-mois");
    let (s, bulle) = Session::commencer(&d, source.clone()).unwrap();
    assert_eq!(bulle.empreinte(), a.bulle.empreinte());
    let chemin = s.chemin.clone();
    drop(s);
    let (s2, b2) = Session::reprendre(&chemin, &mut |_| ()).unwrap();
    assert_eq!(b2.empreinte(), a.bulle.empreinte());
    assert_eq!(s2.source, source, "les réglages se relisent pareils");
    drop(s2);
    // Sans personne choisie, on regarde en témoin.
    let regard = bulle_initiale(&source_de_essai(None)).unwrap();
    assert!(regard.bulle.temoin && regard.choisi.is_none());
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn une_session_trafiquee_est_refusee_sans_etre_touchee() {
    let d = dossier("sessions-trafiquees");
    let source = source_de_essai(Some("#1"));
    let chr = source.chr.clone();
    let (mut s, mut b) = Session::commencer(&d, source).unwrap();
    jouer(&mut b, 2000);
    s.sauver(&b).unwrap();
    let chemin = s.chemin.clone();
    drop(s);
    let t = std::fs::read(&chemin).unwrap();
    let texte = String::from_utf8_lossy(&t);
    let ligne_version = texte.lines().find(|l| l.starts_with("version ")).unwrap().to_string();
    let mut m = ligne_version.split_whitespace();
    let (mot, v, r, s_) = (m.next().unwrap(), m.next().unwrap(), m.next().unwrap(), m.next().unwrap());
    // La version, REGLES ou SESSIONS qui changent : refusée, et le fichier intact.
    for faux in [format!("{mot} {v} {r} 99"), format!("{mot} {v} 99 {s_}"), format!("{mot} 99.0.0 {r} {s_}")] {
        let f = d.join("faux.session");
        std::fs::write(&f, remplace(&t, &ligne_version, &faux)).unwrap();
        let avant = std::fs::read(&f).unwrap();
        let e = Session::reprendre(&f, &mut |_| ()).err().unwrap();
        assert!(e.contains("autre version"), "attendu « autre version », reçu « {e} »");
        assert_eq!(std::fs::read(&f).unwrap(), avant, "le fichier refusé n'a pas été touché");
    }
    // Le blob : un octet changé n'importe où, ou tronqué.
    let debut = t.windows(chr.len()).position(|w| w == chr.as_slice()).unwrap();
    let mut flipped = t.clone();
    flipped[debut + chr.len() / 2] ^= 0xFF;
    let tronque = &t[..debut + chr.len() / 2];
    for (faux, raison) in [(flipped, "abîmé"), (tronque.to_vec(), "incomplet")] {
        let f = d.join("faux.session");
        std::fs::write(&f, &faux).unwrap();
        let e = Session::reprendre(&f, &mut |_| ()).err().unwrap();
        assert!(e.contains(raison), "attendu « {raison} », reçu « {e} »");
        assert_eq!(std::fs::read(&f).unwrap(), faux, "le fichier refusé n'a pas été touché");
    }
    // L'empreinte de départ, l'Aid choisi, ou une ligne du journal : refusés pareil.
    let i = t.windows(10).position(|w| w == b"empreinte ").unwrap();
    let mut faux_empreinte = t.clone();
    faux_empreinte[i + 10] = if faux_empreinte[i + 10] == b'a' { b'b' } else { b'a' };
    for (faux, raison) in [
        (faux_empreinte, "ne se rejoue pas"),
        (remplace(&t, "\naid 1\n", "\naid 2\n"), "ne se rejoue pas"),
        (remplace(&t, "qui #1", "qui #2"), "Le fichier n'a pas été touché"),
        (remplace(&t, "ordre ", "ordre x"), "abîmée"),
    ] {
        let f = d.join("faux.session");
        std::fs::write(&f, &faux).unwrap();
        let avant = std::fs::read(&f).unwrap();
        let e = Session::reprendre(&f, &mut |_| ()).err().unwrap();
        assert!(e.contains(raison), "attendu « {raison} », reçu « {e} »");
        assert_eq!(std::fs::read(&f).unwrap(), avant, "le fichier refusé n'a pas été touché");
    }
    std::fs::remove_dir_all(&d).unwrap();
}

#[test]
fn les_sessions_d_une_autre_version_se_distinguent() {
    let d = dossier("sessions-anciennes");
    std::fs::create_dir_all(&d).unwrap();
    std::fs::write(d.join("vieille.session"), "chronique session\nversion 0.1.0 1 1\nlieu Nulle part\n").unwrap();
    std::fs::write(d.join("pas-une-session.session"), "chronique partie\nversion 0.1.0 1 1\n").unwrap();
    let (s, _b) = Session::commencer(&d, source_de_essai(None)).unwrap();
    drop(s);
    let anciennes = session::anciennes_sessions(&d);
    assert_eq!(anciennes.len(), 1, "seule la vieille session est d'une autre version : {anciennes:?}");
    assert_eq!(anciennes[0].1, "0.1-1-1");
    assert_eq!(sessions(&d).len(), 1, "seule la session valide se reprend");
    assert!(session::regles_de_session(&d.join("pas-une-session.session")).is_none(), "une partie n'est pas une session");
    assert!(parties(&d).is_empty());
    std::fs::remove_dir_all(&d).unwrap();
}

/// Si ce test échoue, la traduction ou les règles de la bulle ont changé : les sessions sauvegardées ne se rejoueraient plus.
/// Si c'est voulu, augmenter `SESSIONS` dans `session.rs`, recopier les valeurs, et prévenir le joueur.
#[test]
fn les_sessions_en_cours_se_rejouent_encore() {
    const TEMOIN: (u32, u32, u64) = (SESSIONS, REGLES, 17250956271990981819);
    let mut b = bulle_initiale(&source_de_essai(Some("#1"))).unwrap().bulle;
    jouer(&mut b, JOUR * 2);
    eprintln!("TEMOIN_SESSION = {:?}", (SESSIONS, REGLES, b.empreinte()));
    assert_eq!((SESSIONS, REGLES, b.empreinte()), TEMOIN);
}
