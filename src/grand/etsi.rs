//! Et si cela n'était pas arrivé ? On refait le monde sans ce jour-là, jusqu'à la même année, et l'on regarde ce qui change.
//!
//! Repères : `Autre::lancer()` refait le monde dans un fil à part et `etat()` dit où il en est ; une fois fini, `fiche()` raconte l'écart, `croiser()` ajoute à n'importe quelle page ce qu'elle devient dans l'autre monde, `par_qui()` dit comment le changement est entré dans un village, et `onde()` donne à la carte de quoi le montrer. Dans un texte, `⟦*p12|Raoul⟧` désigne quelqu'un de l'autre monde.

use super::ames::*;
use super::dits::{clair, de, lettres, majuscule, milliers};
use super::des::ensemble;
use super::ecart::{Double, Ecart, Premier, Quoi};
use super::evts::{Eid, Genre, NULLE_PART, RIEN};
use super::explorer::Explorateur;
use super::fiches::{ans, combien, Bloc, Fiche};
use super::fiefs::Titre;
use super::garder::Carnet;
use super::loupe::Loupe;
use super::registre::{Fin, Vie};
use super::vue::{js, liste};
use super::Terre;
use std::cmp::Reverse;
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering::Relaxed};
use std::sync::{Arc, Mutex, OnceLock};

/// Ce qu'on refait, et où l'on en est.
pub struct Autre {
    pub e: Eid,
    avance: Mutex<Avance>,
    fini: OnceLock<(Arc<Explorateur>, Ecart)>,
    /// On en a demandé un autre : celui-ci ne sert plus à rien.
    pub laisse: AtomicBool,
}
#[derive(Default)]
struct Avance {
    date: Date,
    gens: Vec<(Date, u32)>,
    /// Ce qui n'arrive plus, et ce qui arrive à la place, à mesure qu'on le voit.
    dits: Vec<(Date, bool, String)>,
    compare: bool,
    rate: Option<String>,
}
/// Combien de jours on peut effacer l'un après l'autre : chaque monde tient tout entier en mémoire.
const PROFOND: usize = 3;
/// Combien de mondes refaits restent sur le disque, en plus de celui qu'on regarde.
const GARDES: usize = 2;

/// Le texte d'un monde, lu depuis l'autre : ses jetons prennent une étoile.
fn la_bas(s: &str) -> String { s.replace('⟦', "⟦*") }
fn e_(v: &Vie) -> &'static str { if v.femme() { "e" } else { "" } }
fn il(v: &Vie) -> &'static str { if v.femme() { "elle" } else { "il" } }
fn enfants(n: i32) -> String { if n == 1 { "un enfant".into() } else { format!("{} enfants", lettres(n)) } }

/// Refait un monde sans un jour, année par année, tant que `suivre` dit oui. Déjà fait une fois : on le rouvre.
fn refaire(w: &Loupe, e: Eid, c: &Carnet, mut suivre: impl FnMut(&Terre) -> bool) -> std::io::Result<Terre> {
    let mut sans = w.interdits.clone();
    sans.push(w.sans(e));
    if c.est_un_monde() { if let Ok(t) = Terre::rouvrir(c) { if t.date == w.date && t.interdits == sans { return Ok(t); } } }
    std::fs::create_dir_all(c.cache())?;
    let mut t = Terre::creer(w.graine, w.taille, Some(&c.vies()))?;
    t.interdits = sans;
    while t.date < w.date { t.passer_un_an(); if !suivre(&t) { return Err(std::io::ErrorKind::Interrupted.into()); } }
    t.garder(c)?;
    Ok(t)
}

/// Un monde refait pèse son poids : on efface les plus anciens, et eux seuls (`sans-NUMÉRO`).
fn elaguer(dossier: &Path, garde: &Path) {
    let refait = |d: &Path| d.is_dir() && d.file_name().and_then(|n| n.to_str()?.strip_prefix("sans-")?.parse::<Eid>().ok()).is_some();
    let mut v: Vec<(std::time::SystemTime, PathBuf)> = std::fs::read_dir(dossier).into_iter().flatten().flatten().map(|d| d.path()).filter(|d| d != garde && refait(d)).filter_map(|d| Some((d.metadata().ok()?.modified().ok()?, d))).collect();
    v.sort_by_key(|x| Reverse(x.0));
    // Un dossier qu'on n'arrive pas à effacer ne gêne personne.
    for (_, d) in v.iter().skip(GARDES) { std::fs::remove_dir_all(d).ok(); }
}

impl Autre {
    /// Commence à refaire le monde de `x` sans l'événement `e`. Il se range dans le dossier du monde, à côté de l'original.
    pub fn lancer(x: &Arc<Explorateur>, e: Eid) -> Option<Arc<Autre>> {
        if e as usize >= x.w.evts.len() || !x.w.peut_s_effacer(e) || x.w.interdits.len() >= PROFOND { return None; }
        let c = Carnet(x.w.registre.chemin()?.parent()?.join(format!("sans-{e}")));
        elaguer(c.0.parent()?, &c.0);
        let a = Arc::new(Autre { e, avance: Mutex::default(), fini: OnceLock::new(), laisse: AtomicBool::new(false) });
        let (a2, x) = (a.clone(), x.clone());
        std::thread::spawn(move || {
            let t = refaire(&x.w, e, &c, |t| { a2.noter(&x.w, t); !a2.laisse.load(Relaxed) });
            let t = match t { Ok(t) => t, Err(m) => { a2.avance.lock().unwrap().rate = Some(m.to_string()); return; } };
            a2.avance.lock().unwrap().compare = true;
            let la = Loupe::new(t);
            let ecart = Ecart::faire(&x.w, &la, e);
            if a2.fini.set((Arc::new(Explorateur::new(la)), ecart)).is_err() { return; }
            if let Some((y, _)) = a2.fini.get() { y.preparer(); }
        });
        Some(a)
    }
    pub fn fini(&self) -> Option<&(Arc<Explorateur>, Ecart)> { self.fini.get() }

    /// Une année de plus dans l'autre monde : combien ils sont, et ce qui n'y ressemble plus au nôtre.
    fn noter(&self, w: &Loupe, t: &Terre) {
        let mut a = self.avance.lock().unwrap();
        a.date = t.date;
        if t.an() % 5 == 1 { a.gens.push((t.date, t.population() as u32)); }
        let debut = w.evts[self.e as usize].date;
        if t.date <= debut { return; }
        // Au début, la moindre chose compte ; ensuite, seulement ce dont on se souviendra.
        let seuil = if t.date - debut < 15 * 12 { 20 } else { 52 };
        let cle = |t: &Terre, k: usize| { let x = &t.evts[k]; (x.date, x.genre, t.cle_lieu(x.lieu as usize), t.cle_lieu(x.autre as usize)) };
        let annee = |t: &Terre, fin: Date| (t.evts.partition_point(|x| x.date < fin - 12))..(t.evts.partition_point(|x| x.date < fin));
        let (ici, la) = (annee(w, t.date), annee(t, t.date));
        let (vi, vl): (BTreeSet<_>, BTreeSet<_>) = (ici.clone().map(|k| cle(w, k)).collect(), la.clone().map(|k| cle(t, k)).collect());
        let choisir = |t: &Terre, r: std::ops::Range<usize>, autres: &BTreeSet<_>| -> Vec<usize> { let mut v: Vec<usize> = r.filter(|&k| t.evts[k].poids >= seuil && !autres.contains(&cle(t, k))).collect(); v.sort_by_key(|&k| (Reverse(t.evts[k].poids), k)); v.truncate(2); v };
        for k in choisir(w, ici, &vl) { a.dits.push((w.evts[k].date, false, w.dire(k as Eid))); }
        for k in choisir(t, la, &vi) { a.dits.push((t.evts[k].date, true, clair(&t.dire(k as Eid)))); }
    }
    /// Où l'on en est, en JSON. `g` et `d` : ce que la page a déjà reçu. `haut` : c'est lui qui le demande, et l'autre est celui dont il vient.
    pub fn etat(&self, w: &Loupe, g: usize, d: usize, haut: bool) -> String {
        let a = self.avance.lock().unwrap();
        let mot = if self.fini.get().is_some() { "pret" } else if a.rate.is_some() { "rate" } else if a.compare { "compare" } else { "refait" };
        format!("{{\"evt\":{},\"haut\":{haut},\"mot\":\"{mot}\",\"rate\":{},\"titre\":{},\"depuis\":{},\"date\":{},\"fin\":{},\"gens\":{},\"dits\":{}}}", self.e, js(a.rate.as_deref().unwrap_or("")), js(&w.et_si(self.e)), w.evts[self.e as usize].date, a.date, w.date,
            liste(a.gens.iter().skip(g), |x| format!("[{},{}]", x.0, x.1)), liste(a.dits.iter().skip(d), |x| format!("[{},{},{}]", x.0, x.1 as u8, js(&x.2))))
    }
}

impl Loupe {
    /// La question, telle qu'on la pose.
    pub fn et_si(&self, e: Eid) -> String {
        let x = &self.evts[e as usize];
        let nom = |p: Aid| clair(&self.jp(p));
        match x.genre {
            Genre::Querelle => format!("Et si l'on n'avait pas tué {} ?", nom(x.qui[0])),
            Genre::Guerre => format!("Et si {} n'avait pas eu lieu ?", self.titre_de(e)),
            Genre::Ligue => format!("Et si personne ne s'était ligué contre {} ?", clair(&self.jf_en(x.trones[1], x.date))),
            Genre::Pretendant => format!("Et si {} n'avait rien réclamé ?", nom(x.qui[0])),
            Genre::Peste => "Et si la peste n'était pas venue ?".into(),
            Genre::Danse => "Et si personne n'avait dansé ?".into(),
            Genre::Horde => "Et si la horde avait pris un autre chemin ?".into(),
            Genre::Gueux => "Et si les fourches étaient restées dans la grange ?".into(),
            Genre::Culte => format!("Et si {} s'était tu{} ?", nom(x.qui[0]), if self.vie(x.qui[0]).is_some_and(|v| v.femme()) { "e" } else { "" }),
            Genre::Schisme => "Et si l'on avait gardé le même mot ?".into(),
            Genre::Croisade => "Et si personne n'avait prêché la croisade ?".into(),
            Genre::Coupe => "Et si la coupe s'était renversée ?".into(),
            Genre::AnneesVolees => "Et si chacun avait gardé ses années ?".into(),
            Genre::FausseLettre => "Et si personne n'avait cru la lettre ?".into(),
            Genre::Genie => format!("Et si personne n'avait regardé {} ?", nom(x.qui[0])),
            Genre::Eruption => "Et si la montagne avait dormi ?".into(),
            Genre::Tremblement => "Et si la terre n'avait pas bougé ?".into(),
            Genre::DigueRompue => "Et si la digue avait tenu ?".into(),
            Genre::Vague => "Et si la mer était restée à sa place ?".into(),
            Genre::Incendie => "Et si quelqu'un avait soufflé la chandelle ?".into(),
            Genre::Verre => "Et si le Verre n'était pas né ?".into(),
            _ => "Et si cela n'était pas arrivé ?".into(),
        }
    }
    /// Une vie en une ligne : « berger à Brumevent, six enfants, mort de vieillesse à 71 ans ». Celui qui a régné porte son titre.
    pub(super) fn destin(&self, p: Aid, v: &Vie) -> String {
        let (f, age, brume) = (v.femme(), self.vecu(p, v, self.date), self.brume(p, v));
        let l = if v.lieu_mort as usize >= self.lieux.len() { v.lieu_ne } else { v.lieu_mort };
        let regne = self.figures.get(&p).filter(|q| q.fief != NULLE_PART && q.titre >= Titre::Comte);
        let mut o = vec![if let Some(q) = regne { format!("{} {}", q.titre.dire(f), self.de_l(self.fiefs[q.fief as usize].siege)) } else if age < 12 { self.a_l(l) } else { format!("{} {}", v.metier.nom(f), self.a_l(l)) }];
        if v.enfants > 0 { o.push(enfants(v.enfants as i32)); }
        if let Some(c) = brume.filter(|c| c.rendu) { o.push(format!("entré dans ⟦e{}|le brouillard⟧ en {}, ressorti en {} sans une ride", c.evt, an(c.depuis), an(c.retour))); }
        o.push(if let Some(c) = brume.filter(|c| !c.rendu) { format!("perdu dans ⟦e{}|le brouillard⟧ depuis {}", c.evt, an(c.depuis)) } else if v.vit() { format!("vit encore, à {}", ans(age)) } else if v.fin == Fin::Berceau { "au berceau".into() } else { format!("{} à {}", self.finit(v), if age == 0 { "quelques mois".into() } else { ans(age) }) });
        o.join(", ")
    }
}

/// Pourquoi quelqu'un d'ici n'est jamais né là-bas.
fn jamais_ne(ici: &Loupe, la: &Loupe, p: Aid, v: &Vie) -> String {
    let chercher = |q: Aid| ici.registre.vie(q).filter(|_| q != 0).and_then(|x| la.retrouver(&x)).and_then(|q| Some((q, la.vie(q)?)));
    let nom = |q: Aid| la_bas(&la.jp(q));
    match (chercher(v.mere), chercher(v.pere)) {
        (Some((a, m)), Some((b, f))) => {
            for (q, x, qui) in [(a, m, "sa mère"), (b, f, "son père")] { if !x.vit() && x.mort <= v.ne { let f = la.finit(&x); return format!("Dans l'autre, {qui}, {}, {} {f} en {}, trop tôt pour l'avoir.", nom(q), if f.starts_with("jamais") { "n'est" } else { "est" }, an(x.mort as Date)); } }
            if m.conjoint != b && m.conjoint != 0 { format!("Dans l'autre, sa mère a épousé {}.", nom(m.conjoint)) } else if f.conjoint != a && f.conjoint != 0 { format!("Dans l'autre, son père a épousé {}.", nom(f.conjoint)) }
            else if m.conjoint != b { "Dans l'autre, ses parents ne se sont pas mariés.".into() } else { "Dans l'autre, ses parents ont eu d'autres enfants.".into() }
        }
        (Some((a, m)), None) => format!("Dans l'autre, son père n'est pas né. Sa mère, {}, {}.", nom(a), if m.conjoint == 0 { "ne s'y est pas mariée".into() } else { format!("a épousé {}", nom(m.conjoint)) }),
        (None, Some((b, f))) => format!("Dans l'autre, sa mère n'est pas née. Son père, {}, {}.", nom(b), if f.conjoint == 0 { "ne s'y est pas marié".into() } else { format!("a épousé {}", nom(f.conjoint)) }),
        _ => {
            // De mère en mère : dès qu'une existe là-bas, toutes celles d'avant aussi.
            let l = ici.lignee(p);
            let k = l.partition_point(|&q| chercher(q).is_none());
            match l.get(k) { Some(&q) => format!("De mère en mère, il faut remonter {} fois pour trouver quelqu'un qui existe dans les deux : {}, née en {}.", lettres(k as i32 + 1), ici.jp(q), an(ici.registre.vie(q).map_or(0, |x| x.ne as Date)).max(1)), None => "Aucun des siens n'existe dans l'autre.".into() }
        }
    }
}

/// Par qui le changement est entré dans un lieu : la première chose qui y diffère, et sa cause la plus proche.
fn par_qui(ici: &Loupe, la: &Loupe, x: &Premier) -> String {
    let nom = |q: Aid| la_bas(&la.jp(q));
    let double = |de: &Loupe, vers: &Loupe, q: Aid| de.registre.vie(q).filter(|_| q != 0).and_then(|v| vers.retrouver(&v)).and_then(|q| Some((q, vers.vie(q)?)));
    let d_ou = |w: &Loupe, v: &Vie, l: u16| if v.lieu_ne != l && (v.lieu_ne as usize) < w.lieux.len() { format!(", {}", w.de_l(v.lieu_ne)) } else { String::new() };
    match x.quoi {
        Quoi::Vit => {
            let (v, w) = (ici.vie(x.ici).unwrap_or_default(), la.vie(x.la).unwrap_or_default());
            let suite = if w.vit() { format!("{} vit encore", majuscule(il(&w))) } else { match la.vecu(x.la, &w, la.date) - ici.vecu(x.ici, &v, ici.date) { 0 => format!("{} gagne quelques mois", majuscule(il(&w))), n => format!("{} vivra encore {}", majuscule(il(&w)), ans(n)) } };
            format!("{} ne meurt pas. {suite}{}.", ici.jp(x.ici), if w.enfants > v.enfants { format!(", et aura {} de plus", enfants((w.enfants - v.enfants) as i32)) } else { String::new() })
        }
        Quoi::Meurt => { let (v, w) = (ici.vie(x.ici).unwrap_or_default(), la.vie(x.la).unwrap_or_default()); format!("{} meurt à {}, {}. Ici, {} vit {}.", nom(x.la), if w.age(0) == 0 { "quelques mois".into() } else { ans(la.vecu(x.la, &w, la.date)) }, la.finit(&w), il(&v), if v.vit() { "encore".into() } else { format!("jusqu'en {}", an(v.mort as Date)) }) }
        Quoi::Nait => {
            let w = la.vie(x.la).unwrap_or_default();
            let (m, f) = (la.registre.vie(w.mere).unwrap_or_default(), la.registre.vie(w.pere).unwrap_or_default());
            let dit = format!("{} naît", nom(x.la));
            match (double(la, ici, w.mere), double(la, ici, w.pere)) {
                (_, Some((q, v))) if !v.vit() && v.mort < w.ne => format!("{dit}. Ici, son père, {}{}, était mort en {}.", ici.jp(q), d_ou(ici, &v, w.lieu_ne), an(v.mort as Date)),
                (Some((q, v)), _) if !v.vit() && v.mort < w.ne => format!("{dit}. Ici, sa mère, {}{}, était morte en {}.", ici.jp(q), d_ou(ici, &v, w.lieu_ne), an(v.mort as Date)),
                (Some((a, v)), Some((b, _))) if v.conjoint != b => format!("{dit} {} et {}{}. Ici, {} {}.", de(&nom(w.mere)), de(&nom(w.pere)), la_bas(&d_ou(la, &f, w.lieu_ne)), ici.jp(a), if v.conjoint == 0 { "ne s'est pas mariée".into() } else { format!("a épousé {}", ici.jp(v.conjoint)) }),
                (Some(_), Some(_)) => format!("{dit} chez {} et {}. Ici, ils n'ont pas eu cet enfant-là.", nom(w.mere), nom(w.pere)),
                (_, None) if w.pere != 0 => format!("{dit}. Son père, {}{}, n'existe pas ici.", nom(w.pere), la_bas(&d_ou(la, &f, w.lieu_ne))),
                _ => format!("{dit}. Sa mère, {}{}, n'existe pas ici.", nom(w.mere), la_bas(&d_ou(la, &m, w.lieu_ne))),
            }
        }
        Quoi::Manque => {
            let v = ici.vie(x.ici).unwrap_or_default();
            format!("{} ne naît pas. {}", ici.jp(x.ici), jamais_ne(ici, la, x.ici, &v).replacen("Dans l'autre, ", "", 1).replacen("Dans l'autre, ", "", 1)).replace(" pas. s", " pas. S")
        }
    }
}

/// D'où le changement est venu : le village de celui par qui il arrive, s'il avait déjà changé, sinon le plus proche de ceux qui avaient changé.
fn d_ou(ici: &Loupe, la: &Loupe, x: &Ecart, l: u16, deja: &[u16]) -> Option<(i32, u16)> {
    let p = x.premiers[l as usize]?;
    let km = |a: u16| ici.carte.distance(ici.lieux[a as usize].case as usize, ici.lieux[l as usize].case as usize);
    let change = |a: u16| a != l && (a as usize) < x.premiers.len() && x.premiers[a as usize].is_some_and(|q| q.date < p.date);
    let parent = |w: &Loupe, q: Aid, vers: &dyn Fn(u16) -> u16| w.registre.vie(q).filter(|_| q != 0).map(|v| vers(v.lieu_ne));
    let (tel, traduit) = (|a: u16| a, |a: u16| x.retour.get(a as usize).copied().unwrap_or(NULLE_PART));
    let mut v: Vec<u16> = vec![];
    match p.quoi {
        Quoi::Nait => { if let Some(w) = la.registre.vie(p.la) { v.extend(parent(la, w.pere, &traduit)); v.extend(parent(la, w.mere, &traduit)); } }
        Quoi::Manque => { if let Some(w) = ici.registre.vie(p.ici) { v.extend(parent(ici, w.pere, &tel)); v.extend(parent(ici, w.mere, &tel)); } }
        _ => v.extend(parent(ici, p.ici, &tel)),
    }
    v.retain(|&a| change(a));
    v.first().copied().or_else(|| deja.iter().copied().min_by_key(|&a| (km(a), a))).map(|a| (km(a), a))
}

/// Un pas du changement : quand, où, d'où il vient, à combien de kilomètres, et combien de gens y vivent.
struct Pas { date: Date, l: u16, de: u16, km: i32, gens: u32 }
fn marcher(ici: &Loupe, la: &Loupe, x: &Ecart) -> Vec<Pas> {
    let (mut deja, marche): (Vec<u16>, _) = (vec![], x.marche());
    // Un village fondé dans un monde déjà changé ne tient le changement de personne : inutile de rouvrir le registre pour lui.
    let bout = tout_change(ici, &marche);
    marche.into_iter().map(|(date, l)| {
        // Chercher le plus proche parmi des milliers coûterait trop : les derniers venus suffisent, une fois que tout a commencé.
        let (km, de) = if date > bout { (0, l) } else { d_ou(ici, la, x, l, &deja[deja.len().saturating_sub(600)..]).unwrap_or((0, l)) };
        deja.push(l);
        Pas { date, l, de, km, gens: ici.gens_en(l as usize, date) }
    }).collect()
}

/// La page de l'écart : ce que ce jour a changé.
pub fn fiche(ici: &Loupe, la: &Loupe, x: &Ecart) -> Fiche {
    let e = &ici.evts[x.e as usize];
    let mut f = Fiche::new(ici.et_si(x.e), format!("Le même monde, sans ⟦e{}|{}⟧, {}{}", x.e, ici.titre_de(x.e), en_toutes_lettres(e.date), if e.lieu != NULLE_PART { format!(", {}", ici.a_l(e.lieu)) } else { String::new() }));
    (f.lieu, f.date) = (Some(e.lieu).filter(|&l| l != NULLE_PART), Some(e.date));
    let (na, nb) = (ici.population() as i64, la.population() as i64);
    f.fort(match x.encore { 0 => format!("Des {} personnes qui vivent en {}, pas une ne serait née.", milliers(na), ici.an()), n => format!("Des {} personnes qui vivent en {}, {} seraient nées quand même.", milliers(na), ici.an(), milliers(n as i64)) });
    if let Some(d) = x.derniers.first().filter(|_| x.encore == 0) {
        let (v, w) = (ici.vie(d.ici).unwrap_or_default(), la.vie(d.la).unwrap_or_default());
        let (a, b) = (ici.destin(d.ici, &v), la.destin(d.la, &w));
        let suite = if clair(&a) == clair(&b) { format!("Ici comme ⟦*p{}|là-bas⟧, {a}.", d.la) } else { format!("Ici, {a}. ⟦*p{}|Là-bas⟧, {}.", d.la, la_bas(&b)) };
        f.dire(format!("{} est né{} en {}. Après, plus personne n'existe dans les deux mondes. {suite}", ici.jp(d.ici), e_(&v), an(v.ne as Date)));
    }
    f.blocs.push(Bloc::Geste("onde", x.e, "Voir le changement gagner la carte".into()));

    // Ceux que ce jour-là a tués, et ce qu'ils deviennent.
    let raconter = |d: &Double| { let (v, w) = (ici.vie(d.ici).unwrap_or_default(), la.vie(d.la).unwrap_or_default()); format!("{}, {} à {}. ⟦*p{}|Là-bas⟧, {}.", ici.jp(d.ici), ici.finit(&v), if v.age(0) == 0 { "quelques mois".into() } else { ans(ici.vecu(d.ici, &v, ici.date)) }, d.la, la_bas(&la.destin(d.la, &w))) };
    if let Some(premier) = x.sauves.first() {
        f.partie(match (premier.direct, x.sauves.len()) { (true, 1) => "Celui que ce jour a tué", (true, _) => "Ceux que ce jour a tués", _ => "Ceux que la suite a tués" });
        for (d, n) in x.sauves.iter().zip(&x.lignees).take(2) {
            f.dire(raconter(d));
            if n.nes > 3 { f.fort(format!("{} personnes en descendent{}.", milliers(n.nes as i64), if n.vivants > 0 { format!(". {} vivent encore{}", milliers(n.vivants as i64), n.maitres.first().map_or(String::new(), |&p| format!(", dont {}", la_bas(&la.titre_et_nom(p))))) } else { String::new() })); }
        }
        // Les autres : ceux qui tiennent une terre d'abord, puis un de chaque métier. Six paysans à quinze enfants ne diraient rien de plus.
        let mut reste: Vec<&Double> = x.sauves.iter().skip(2).collect();
        reste.sort_by_key(|d| la.figures.get(&d.la).is_none_or(|q| q.fief == NULLE_PART));
        let mut vus = BTreeSet::new();
        f.liste("", reste.into_iter().filter(|d| la.vie(d.la).is_some_and(|w| vus.insert((w.metier as u8, w.femme())))).take(5).map(raconter).collect());
        let mut fins = BTreeSet::new();
        let sursis: Vec<String> = x.sursis.iter().filter_map(|d| { let (v, w) = (ici.vie(d.ici)?, la.vie(d.la)?); fins.insert(w.fin as u8).then(|| format!("{}, {} à {}. ⟦*p{}|Là-bas⟧, {}{}.", ici.jp(d.ici), ici.finit(&v), ans(v.age(0)), d.la, la.finit(&w), match d.mois { 1 => " le mois d'après".into(), n if n < 24 => format!(" {} mois après", lettres(n)), n => format!(" {} ans après", lettres(n / 12)) })) }).take(3).collect();
        f.liste(if premier.direct { "Ceux que cela n'aurait pas sauvés longtemps" } else { "" }, sursis);
    }

    // Le changement marche.
    let pas = marcher(ici, la, x);
    let mut fil: Vec<(Date, String, i32)> = vec![];
    let (mut dits, debout) = (BTreeSet::new(), |d: Date| ici.lieux.iter().filter(|l| l.fonde <= d && l.mort.is_none_or(|m| m > d)).count());
    let raconte = |p: &Pas| -> (Date, String, i32) { let q = x.premiers[p.l as usize].unwrap(); (p.date, format!("{}{}. {}", majuscule(&ici.jl(p.l)), if p.km > 0 { format!(", à {} kilomètres {}", milliers(p.km as i64), ici.de_l(p.de)) } else { String::new() }, par_qui(ici, la, &q)), 30) };
    let mut choix: Vec<&Pas> = pas.iter().take(4).collect();
    let mut loin: Vec<&Pas> = pas.iter().skip(4).filter(|p| p.km >= 30).collect();
    loin.sort_by_key(|p| (Reverse(p.km * 10 / ((p.date - x.date) / 12 + 10)), p.l));
    choix.extend(loin.into_iter().take(4));
    choix.retain(|p| dits.insert(p.l));
    fil.extend(ensemble(1 << 30, &mut choix, |_, p| raconte(p)));
    for (part, mot) in [(10, "Un village sur dix n'est plus le même."), (50, "La moitié du monde a changé."), (99, "Plus rien n'est pareil nulle part.")] {
        if let Some((k, p)) = pas.iter().enumerate().find(|(k, p)| (*k + 1) * 100 >= debout(p.date) * part && (k % 16 == 0 || *k + 1 == pas.len())) { fil.push((p.date, format!("{mot} {} ont passé.", majuscule(&duree(p.date - x.date))), if part == 50 { 60 } else { 40 })); if k + 1 == pas.len() { break; } }
    }
    f.fil("Le changement en marche", fil);
    let part: Vec<(Date, i64)> = (an(x.date).max(1) as usize..x.nes.len()).step_by(5).filter_map(|a| { let n = x.nes[a..(a + 5).min(x.nes.len())].iter().fold([0u64; 3], |s, n| [s[0] + n[0] as u64, s[1], s[2] + n[2] as u64]); (n[0] > 0).then(|| (DEBARQUEMENT + (a as Date - 1) * 12, (n[2] * 100 / n[0]) as i64)) }).collect();
    f.blocs.push(Bloc::Courbe("Sur cent enfants nés ici, ceux qui naissent aussi là-bas".into(), part));

    // Mille ans après.
    let morts = |k: &str, v: &[Fin]| { let n = |w: usize| milliers(v.iter().map(|&f| x.fins[w][f as usize] as i64).sum()); [k.to_string(), n(0), n(1)] };
    let grand = |w: &Loupe| w.souverains().max_by_key(|&f| (w.fiefs[f].gens, Reverse(f))).map_or(String::new(), |f| w.jf(f as u16));
    let ville = |w: &Loupe| (0..w.lieux.len()).max_by_key(|&l| (w.lieux[l].ames.len(), Reverse(l))).map_or(String::new(), |l| format!("{}, {}", w.jl(l as u16), milliers(w.lieux[l].ames.len() as i64)));
    let batailles = |w: &Loupe| milliers(w.batailles.len() as i64);
    let debout = |w: &Loupe| milliers(w.lieux.iter().filter(|l| l.vivant()).count() as i64);
    const GUERRE: [Fin; 5] = [Fin::Guerre, Fin::Fuite, Fin::Noye, Fin::Siege, Fin::Sac];
    f.partie(&format!("En {}", ici.an()));
    let deux = |k: &str, g: &dyn Fn(&Loupe) -> String| [k.to_string(), g(ici), la_bas(&g(la))];
    f.blocs.push(Bloc::Deux(vec![deux("Vivants", &|w| milliers(w.population() as i64)), deux("Nés en tout", &|w| milliers(w.registre.suivant() as i64 - 1)), deux("Villes et villages", &debout), deux("Le plus grand pays", &grand), deux("La plus grande ville", &ville), deux("Peuples", &|w| milliers(w.peuples.len() as i64)), deux("Batailles", &batailles), morts("Morts par la guerre", &GUERRE), morts("Morts de la peste", &[Fin::Peste]), morts("Morts de faim", &[Fin::Faim])]));
    if (na - nb).abs() * 100 > na { f.dire(format!("{} personnes de {} là-bas.", milliers((na - nb).abs()), if nb > na { "plus" } else { "moins" })); }

    // Ce qui n'arrive plus, ce qui arrive à la place, et ce qui s'en moque.
    let lourds = |w: &Loupe, autre: &[Eid], seuls: bool, depuis: Date| { let mut v: Vec<Eid> = (x.e as usize..w.evts.len()).filter(|&k| w.evts[k].poids >= 40 && (w.evts[k].poids >= 58 || w.morts_de(k as Eid) > 300) && (autre[k] == RIEN) == seuls && w.evts[k].date >= depuis && k != x.e as usize).map(|k| k as Eid).collect(); v.sort_by_key(|&k| (Reverse(w.evts[k as usize].poids), k)); let mut vus = std::collections::BTreeMap::new(); v.retain(|&k| { let n = vus.entry(w.evts[k as usize].genre).or_insert(0); *n += 1; *n <= 3 }); v.truncate(9); v };
    f.fil("Ce qui n'arrive plus", lourds(ici, &x.evts, true, x.date).into_iter().map(|k| ici.ligne(k)).collect());
    f.fil("Ce qui arrive à la place", lourds(la, &x.evts_retour, true, x.date).into_iter().map(|k| { let (d, s, p) = la.ligne(k); (d, la_bas(&s), p) }).collect());
    let quand_meme = lourds(ici, &x.evts, false, x.date + 40 * 12);
    if !quand_meme.is_empty() { f.fil("Ce qui arrive quand même, le même mois", quand_meme.into_iter().map(|k| ici.ligne(k)).collect()); }

    // Les grands noms de ce temps-là.
    let mut grands: Vec<(i32, Aid)> = ici.figures.values().filter(|q| q.ne < x.date + 60 * 12 && q.mort.is_none_or(|m| m > x.date) && (q.titre >= Titre::Duc || q.surnom.is_some())).map(|q| (-(q.titre as i32 * 20 + q.surnom.is_some() as i32 * 30), q.id)).collect();
    grands.sort_unstable();
    let v: Vec<String> = grands.into_iter().take(60).filter_map(|(_, p)| {
        let v = ici.vie(p)?;
        let q = la.retrouver(&v)?;
        let w = la.vie(q)?;
        let (a, b) = (ici.destin(p, &v), la.destin(q, &w));
        (clair(&a) != clair(&b)).then(|| format!("{}, {a}. ⟦*p{q}|Là-bas⟧, {}.", ici.jp(p), la_bas(&b)))
    }).take(8).collect();
    f.liste("Les grands d'alors", v);
    f.dire(format!("Parmi ceux qui existent dans les deux mondes, {} vivent plus longtemps là-bas, et {} moins longtemps.", milliers(x.plus as i64), milliers(x.moins as i64)));
    f
}
/// « deux ans », « onze mois ».
fn duree(mois: Date) -> String { if mois < 24 { format!("{} mois", lettres(mois)) } else { format!("{} ans", lettres(mois / 12)) } }

/// Ajoute à une page ce qu'elle devient dans l'autre monde. `envers` : la page est celle de là-bas.
pub fn croiser(ici: &Loupe, la: &Loupe, x: &Ecart, envers: bool, lettre: char, n: u32, f: &mut Fiche) {
    let (lieux, evts) = if envers { (&x.retour, &x.evts_retour) } else { (&x.lieux, &x.evts) };
    let dit = match lettre {
        'p' => ici.vie(n).map(|v| match la.retrouver(&v).and_then(|q| Some((q, la.vie(q)?))) {
            Some((q, w)) => {
                let pareil = |a: Aid, b: Aid| (a == 0) == (b == 0) && (a == 0 || ici.registre.vie(a).zip(la.registre.vie(b)).is_some_and(|(a, b)| a.etoile == b.etoile));
                if (v.mort, v.fin, v.enfants, v.metier) == (w.mort, w.fin, w.enfants, w.metier) && pareil(v.conjoint, w.conjoint) { format!("Dans ⟦*p{q}|l'autre monde⟧, la même vie, au mois près.") }
                else { format!("Dans ⟦*p{q}|l'autre monde⟧ : {}{}.", la_bas(&la.destin(q, &w)), if w.conjoint != 0 && !pareil(v.conjoint, w.conjoint) { format!(". A épousé {}", la_bas(&la.jp(w.conjoint))) } else { String::new() }) }
            }
            None => format!("N'existe que dans ce monde-ci. {}", jamais_ne(ici, la, n, &v)),
        }),
        'l' => lieux.get(n as usize).map(|&k| if k == NULLE_PART { "Dans l'autre monde, personne ne s'est arrêté ici.".into() } else {
            let l = &la.lieux[k as usize];
            let tete = la.tete_de(k as usize).map_or(String::new(), |t| format!(", {}", la_bas(&la.jf(t as u16))));
            let mut s = if l.vivant() { format!("Dans l'autre monde : {}, {}{tete}.", la_bas(&la.jl(k)), combien(l.ames.len() as i64, "personne", "personnes")) } else { format!("Dans l'autre monde, {} est mort en {}.", la_bas(&la.jl(k)), an(l.mort.unwrap_or(la.date))) };
            if let Some(p) = x.premiers.get(if envers { k } else { n as u16 } as usize).copied().flatten() { s += &format!(" Rien n'y change avant {}.", en_toutes_lettres(p.date)); if !envers { s += &format!(" {}", par_qui(ici, la, &p)); } }
            s
        }),
        'e' => evts.get(n as usize).filter(|_| n >= x.e).map(|&k| if k == RIEN { "N'arrive pas dans l'autre monde.".into() } else { format!("Arrive aussi dans ⟦*e{k}|l'autre monde⟧, le même mois.") }),
        'f' => ici.fiefs.get(n as usize).map(|a| { let c = ici.cle_lieu(a.siege as usize); match (0..la.fiefs.len()).find(|&g| la.fiefs[g].fonde == a.fonde && la.cle_lieu(la.fiefs[g].siege as usize) == c) { Some(g) if la.fiefs[g].vit() => format!("Dans l'autre monde : {}, {} personnes.", la_bas(&la.jf(g as u16)), milliers(la.fiefs[g].gens as i64)), Some(g) => format!("Dans l'autre monde, {} n'est plus.", la_bas(&la.jf(g as u16))), None => "N'existe pas dans l'autre monde.".into() } }),
        _ => None,
    };
    // Juste après la première phrase : c'est la première chose qu'on veut savoir.
    if let Some(s) = dit { let k = f.blocs.iter().position(|b| !matches!(b, Bloc::Fort(_) | Bloc::Dit(_))).unwrap_or(f.blocs.len()).min(2); f.blocs.insert(k, Bloc::Autre(s)); }
}

/// De quoi montrer le changement qui court : pour chaque lieu, le mois où il cesse d'être le même et d'où cela vient ; et ce qu'on lit en chemin.
pub fn onde(ici: &Loupe, la: &Loupe, x: &Ecart) -> String {
    let pas = marcher(ici, la, x);
    let (mut mois, mut par) = (vec![-1i32; ici.lieux.len()], vec![NULLE_PART; ici.lieux.len()]);
    for p in &pas { mois[p.l as usize] = p.date - x.date; par[p.l as usize] = p.de; }
    // Une vingtaine de phrases : les premières, puis dans chaque tranche de temps celle qui vient de plus loin, ou touche le plus de monde.
    let bout = (tout_change(ici, &x.marche()) - x.date).max(1);
    let mut dits: Vec<&Pas> = pas.iter().take(3).collect();
    // Les tranches s'allongent : au début, un mois compte autant qu'une année ensuite.
    for k in 0..18 { let (a, b) = (bout * k * k / 324, bout * (k + 1) * (k + 1) / 324); if let Some(p) = pas.iter().skip(3).filter(|p| (a..b).contains(&(p.date - x.date))).max_by_key(|p| (p.km.min(200) + p.gens.min(20_000).isqrt() as i32, Reverse(p.l))) { dits.push(p); } }
    let phrases = ensemble(1 << 30, &mut dits, |_, p| format!("[{},{},{}]", p.date - x.date, p.l, js(&par_qui(ici, la, &x.premiers[p.l as usize].unwrap()))));
    format!("{{\"evt\":{},\"lieu\":{},\"date\":{},\"titre\":{},\"bout\":{bout},\"mois\":{},\"par\":{},\"dits\":[{}]}}", x.e, ici.evts[x.e as usize].lieu, x.date, js(&ici.et_si(x.e)), liste(mois, |m| m.to_string()), liste(par, |l| l.to_string()), phrases.join(","))
}
/// Le jour où il ne reste presque plus un village pareil, parmi ceux qui sont debout. `marche` : quand chacun a changé, dans l'ordre.
fn tout_change(ici: &Loupe, marche: &[(Date, u16)]) -> Date {
    let (Some(&(debut, _)), Some(&(fin, _))) = (marche.first(), marche.last()) else { return 0 };
    (debut..=fin).step_by(6).find(|&d| {
        let debout = |l: usize| ici.lieux[l].fonde <= d && ici.lieux[l].mort.is_none_or(|m| m > d);
        let n = (0..ici.lieux.len()).filter(|&l| debout(l)).count();
        let k = marche.iter().take_while(|p| p.0 <= d).filter(|p| debout(p.1 as usize)).count();
        k * 1000 >= n * 995
    }).unwrap_or(fin)
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::Taille;

    #[test]
    fn l_autre_monde_a_les_memes_gens_puis_d_autres() {
        let dossier = std::env::temp_dir().join(format!("chronique-etsi-{}", std::process::id()));
        let c = |n: &str| { let c = Carnet(dossier.join(n)); std::fs::create_dir_all(c.cache()).unwrap(); c };
        let mut t = Terre::creer(1, Taille::Royaume, Some(&c("ici").vies())).unwrap();
        while t.an() < 380 { t.passer_un_an(); }
        let ici = Loupe::new(t);
        let e = (0..ici.evts.len() as Eid).rfind(|&e| { let x = &ici.evts[e as usize]; x.genre == Genre::Querelle && ici.peut_s_effacer(e) && ici.date - x.date > 60 * 12 }).unwrap();
        let mut annees = 0;
        let la = Loupe::new(refaire(&ici, e, &c("la"), |_| { annees += 1; true }).unwrap());
        assert_eq!(annees, 379);
        // Une deuxième fois, on le rouvre sans rien refaire.
        assert_eq!(refaire(&ici, e, &c("la"), |_| panic!("déjà fait")).unwrap().population(), la.population());
        let x = Ecart::faire(&ici, &la, e);
        let mort = &ici.evts[e as usize];
        // Rien avant ce jour ; et le premier qui diffère est celui qu'on n'a pas tué.
        assert!(x.marche().iter().all(|m| m.0 >= mort.date));
        let p = x.premiers[mort.lieu as usize].unwrap();
        assert_eq!((p.date, p.quoi, p.ici), (mort.date, Quoi::Vit, mort.qui[0]));
        assert_eq!(x.sauves[0].ici, mort.qui[0]);
        assert!(x.nes[an(mort.date) as usize - 10].iter().all(|&n| n == x.nes[an(mort.date) as usize - 10][0]), "avant, tous naissent dans les deux mondes");
        assert!(x.nes[379][2] < x.nes[379][0], "soixante ans après, il en naît d'autres");
        // Tout le monde a sa phrase, dans les deux sens, et chaque double se retrouve.
        for (a, b, envers) in [(&ici, &la, false), (&la, &ici, true)] {
            for p in (1..a.registre.suivant()).rev().step_by(997).take(60) { let mut f = a.fiche('p', p).unwrap(); croiser(a, b, &x, envers, 'p', p, &mut f); assert!(f.blocs.iter().any(|b| matches!(b, Bloc::Autre(s) if s.len() > 20))); if let Some(q) = b.retrouver(&a.vie(p).unwrap()) { assert_eq!(a.retrouver(&b.vie(q).unwrap()), Some(p)); } }
            for l in 0..a.lieux.len().min(40) { let mut f = a.fiche('l', l as u32).unwrap(); croiser(a, b, &x, envers, 'l', l as u32, &mut f); assert!(f.blocs.iter().any(|b| matches!(b, Bloc::Autre(_)))); }
        }
        assert!(fiche(&ici, &la, &x).json().contains("⟦*p"));
        assert!(onde(&ici, &la, &x).contains("ne meurt pas"));
        std::fs::remove_dir_all(&dossier).unwrap();
    }
    #[test]
    fn un_enfant_se_dit_en_lettres() { assert_eq!((enfants(1), enfants(6), duree(11), duree(30)), ("un enfant".into(), "six enfants".into(), "onze mois".into(), "deux ans".into())); }
}
