//! Des centaines de vies jouées toutes seules, pour savoir ce que le jeu fait vraiment aux gens.
//!
//! `cargo run --release --example equilibre` ; `-- 200 40` pour 200 parties par façon de vivre, de 40 jours chacune.
//! On compte de quoi l'on tombe, de quoi l'on meurt, ce qu'on gagne, ce que personne ne choisit jamais.
//!
//! `-- verifier` échoue si une façon de vivre sort de ses `BORNES`, ou si aucun robot n'a donné un ordre qui existe. Mêmes graines, mêmes chiffres :
//! rien ne bouge tant qu'aucune règle ne change. `-- neuves` prend les graines de cette version, qu'on n'a jamais vues : seule une loi du monde enfreinte y échoue. `./verifier` lance les deux.

#[path = "commun/graines.rs"]
mod graines;
use chronique::{bulle::{combat::{Arme, Membre}, partie::Depart, plan::*, *}, modele::*};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::{Arc, Mutex, OnceLock};

#[derive(Clone, Copy, PartialEq, Debug)]
enum Vie { Paysan, Curieux, Bagarreur, Marcheur, Voleur, Meneur, Sage, Chasseur, Marchand, Cambrioleur, Batisseur, Capitaine, Seigneur, Riche }
/// Chasseur, marchand et cambrioleur connaissent leur métier : ils disent ce que rapporte une vie risquée à qui s'y prend bien.
/// Les trois derniers jouent la suite du jeu, ce qu'on n'atteint qu'après des semaines : fonder un hameau, se battre pour une maison, tenir un village.
const VIES: [Vie; 14] = [Vie::Paysan, Vie::Curieux, Vie::Bagarreur, Vie::Marcheur, Vie::Voleur, Vie::Meneur, Vie::Sage, Vie::Chasseur, Vie::Marchand, Vie::Cambrioleur, Vie::Batisseur, Vie::Capitaine, Vie::Seigneur, Vie::Riche];
/// Bâtir prend du temps : ces vies-là durent deux fois plus, et l'on en joue deux fois moins.
fn longue(v: Vie) -> bool { matches!(v, Vie::Batisseur | Vie::Capitaine | Vie::Seigneur) }

/// Ce qu'une vie doit rester : morts et chutes en pour cent des parties, de tant à tant. Vivre prudemment doit rester sûr, vivre dangereusement doit rester mortel sans être perdu d'avance.
/// Élargir une borne se décide : on le dit dans les notes de version.
struct Bornes { morts: (usize, usize), a_terre: (usize, usize), premier_jour: usize, affames: usize,
    /// Ce qu'on a de côté en médiane au jour 5 et au jour 15, et le nombre de choix par jour que quelqu'un vient nous mettre devant, en dixièmes.
    paliers: Option<[(usize, usize); 3]> }
fn bornes(v: Vie) -> Bornes {
    match v {
        Vie::Paysan => Bornes { morts: (0, 10), a_terre: (0, 15), premier_jour: 5, affames: 5, paliers: None },
        Vie::Curieux => Bornes { morts: (8, 35), a_terre: (60, 100), premier_jour: 25, affames: 10, paliers: None },
        // Dans un village où il y a du monde dehors, celui qui frappe trouve à qui parler.
        Vie::Bagarreur => Bornes { morts: (0, 20), a_terre: (10, 95), premier_jour: 15, affames: 15, paliers: None },
        Vie::Marcheur => Bornes { morts: (1, 30), a_terre: (25, 85), premier_jour: 30, affames: 10, paliers: None },
        Vie::Voleur => Bornes { morts: (20, 65), a_terre: (75, 100), premier_jour: 92, affames: 10, paliers: None },
        Vie::Meneur => Bornes { morts: (0, 20), a_terre: (50, 95), premier_jour: 20, affames: 20, paliers: None },
        // Il a de quoi tout s'offrir, et s'offre tout : lui dit si un choix est mauvais, ou seulement trop cher pour les autres.
        Vie::Riche => Bornes { morts: (5, 35), a_terre: (65, 100), premier_jour: 25, affames: 10, paliers: None },
        // Qui travaille, mange et dort doit pouvoir s'acheter un couteau vers le cinquième jour, et viser une épée avant le vingtième.
        // Une partie sur deux tombe dans une époque, et toutes ne sont pas douces : la faim et la neige le couchent plus souvent.
        Vie::Chasseur => Bornes { morts: (0, 30), a_terre: (25, 90), premier_jour: 20, affames: 10, paliers: None },
        Vie::Marchand => Bornes { morts: (1, 50), a_terre: (20, 80), premier_jour: 15, affames: 10, paliers: None },
        Vie::Cambrioleur => Bornes { morts: (15, 60), a_terre: (75, 100), premier_jour: 60, affames: 10, paliers: None },
        // Une vie longue n'a que quarante-huit parties : trois malchanceux de plus ou de moins y font six pour cent.
        Vie::Batisseur => Bornes { morts: (0, 25), a_terre: (0, 50), premier_jour: 12, affames: 5, paliers: None },
        Vie::Capitaine => Bornes { morts: (1, 60), a_terre: (60, 100), premier_jour: 30, affames: 10, paliers: None },
        Vie::Seigneur => Bornes { morts: (1, 60), a_terre: (50, 100), premier_jour: 35, affames: 10, paliers: None },
        Vie::Sage => Bornes { morts: (0, 10), a_terre: (0, 25), premier_jour: 5, affames: 5, paliers: Some([(8, 25), (15, 60), (4, 12)]) },
    }
}

/// Le nom d'un ordre. Sans cas par défaut, exprès : un ordre nouveau ne se compile pas ici tant qu'on ne l'a pas nommé, et le contrôle échoue tant qu'aucun robot ne le donne.
fn geste(o: Ordre) -> &'static str {
    match o {
        Ordre::Aller(..) => "Aller", Ordre::Parler(_) => "Parler", Ordre::Arreter => "Arreter", Ordre::Attaquer(_) => "Attaquer", Ordre::Traquer(_) => "Traquer", Ordre::Panser(_) => "Panser",
        Ordre::Fouiller(_) => "Fouiller", Ordre::Garde(_) => "Garde", Ordre::Viser(_) => "Viser", Ordre::Appuyer => "Appuyer", Ordre::Esquiver => "Esquiver", Ordre::Bousculer(_) => "Bousculer",
        Ordre::Porter(_) => "Porter", Ordre::AuDos(_) => "AuDos", Ordre::Payer => "Payer", Ordre::Engager(_) => "Engager", Ordre::Mener(_) => "Mener", Ordre::Entrer(_) => "Entrer",
        Ordre::Choisir(_) => "Choisir", Ordre::Travailler => "Travailler", Ordre::Batir => "Batir", Ordre::Monter => "Monter", Ordre::Ouvrir(_) => "Ouvrir", Ordre::Detrousser(_) => "Detrousser",
        Ordre::Equiper(_) => "Equiper", Ordre::SeVetir => "SeVetir", Ordre::Jurer => "Jurer", Ordre::Tenir(_) => "Tenir", Ordre::Crier(_) => "Crier", Ordre::Attendre => "Attendre", Ordre::Invoquer(_) => "Invoquer",
        Ordre::Renaitre => "Renaitre", Ordre::Incarner(_) => "Incarner", Ordre::Voir(_) => "Voir", Ordre::Suivre(_) => "Suivre", Ordre::Mettre(..) => "Mettre", Ordre::Jeter(_) => "Jeter", Ordre::Confier(..) => "Confier", Ordre::Troquer(..) => "Troquer",
    }
}
const GESTES: [&str; 39] = ["Voir", "Suivre", "Jurer", "Mettre", "Jeter", "Confier", "Troquer", "Aller", "Parler", "Arreter", "Attaquer", "Traquer", "Panser", "Fouiller", "Garde", "Viser", "Appuyer", "Esquiver", "Bousculer", "Porter", "AuDos", "Payer", "Engager", "Mener",
    "Entrer", "Choisir", "Travailler", "Batir", "Monter", "Ouvrir", "Detrousser", "Equiper", "SeVetir", "Tenir", "Crier", "Attendre", "Invoquer", "Renaitre", "Incarner"];
/// Ce qu'aucun robot ne fait, et pourquoi : une partie s'arrête à la mort, une année sautée fausserait les jours comptés, et `Tenir` ne sert plus qu'à relire les vieilles parties. `Voir` et `Suivre` ne sont qu'à un témoin, qui ne joue pas : voir `tests/bulle/temoin.rs`.
const JAMAIS: [&str; 6] = ["Voir", "Suivre", "Renaitre", "Incarner", "Attendre", "Tenir"];

/// Ce qu'une partie laisse derrière elle.
#[derive(Default)]
struct Bilan { abordables: BTreeMap<String, u32>, longueurs: Vec<usize>, rescape: bool, entier: bool, chute: Option<u64>, chutes: u32, par: BTreeMap<String, u32>, mort: Option<(u64, String)>, cachot: u64, or: Vec<i64>, arme: Option<u64>, faim: u64, impayes: u32, payes: u32, sollicite: u32, vues: BTreeMap<String, u32>, prises: BTreeMap<String, u32>, gestes: BTreeMap<&'static str, u32>,
    /// D'où vient l'or, où il part : le dernier choix ou le dernier geste, puis ce qu'on a reçu et ce qu'on a perdu.
    or_de: BTreeMap<String, (i64, i64)>,
    /// Les jours passés avec une prime promise, et l'or qu'ils ont rapporté.
    prime: (u64, i64),
    /// L'or, et tout ce qui se revendrait : ballots, bête de somme, arme au côté.
    fortune: Vec<i64>,
    /// Ce qu'on tient à la fin : les âmes et les bâtiments d'un hameau, un village ; et les batailles livrées.
    hameau: Option<(usize, usize)>, fief: bool, adoube: bool, batailles: u32,
    /// Les lois du monde que la partie a enfreintes.
    fautes: Vec<String> }

/// Un hasard à part, pour ne rien prendre à celui du jeu.
struct De(u64);
impl De { fn tirer(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 20) as usize % n.max(1) } }

fn porte(b: &Bulle, u: Usage) -> Option<Ordre> { b.plan.premier(u).map(Ordre::Entrer) }
fn sortir(b: &Bulle, k: usize) -> Ordre {
    let s = match b.route { Some((_, v)) => b.plan.sorties.iter().find(|s| s.0 == v), None => None }.unwrap_or(&b.plan.sorties[k % b.plan.sorties.len()]);
    Ordre::Aller(s.1.0 * CASE, s.1.1 * CASE)
}

/// La sortie qui mène vers ce lieu, par le plus court.
fn vers(b: &Bulle, but: Lid) -> Option<Ordre> {
    let (mut vus, mut file) = (vec![but], std::collections::VecDeque::from([but]));
    // On remonte depuis le but : le premier voisin d'ici qu'on trouve est l'étape suivante. Un hameau peut couper la route.
    let sortie = |l: Lid| b.plan.sorties.iter().find(|s| s.0 == l || b.w.lieux[s.0].hameau.as_ref().is_some_and(|h| h.entre.0 == l || h.entre.1 == l));
    while let Some(l) = file.pop_front() {
        if let Some(s) = sortie(l) { return Some(Ordre::Aller(s.1.0 * CASE, s.1.1 * CASE)); }
        for &v in &b.w.lieux[l].voisins { if !vus.contains(&v) { vus.push(v); file.push_back(v); } }
    }
    None
}
/// Le lieu voisin où se vend le mieux ce qu'on y porterait, et ce qu'on y gagne par ballot : ce que dit le marché.
fn bonne_affaire(b: &Bulle) -> Option<(i64, Lid, Denree)> {
    let l = b.lieu;
    b.plan.sorties.iter().flat_map(|s| Denree::TOUTES.map(|d| (b.cours(s.0, d) - b.cours(l, d) - 1, s.0, d))).max_by_key(|x| (x.0, x.1)).filter(|x| x.0 >= 2)
}

/// La porte qu'on cherche ; et là où il n'y en a pas, un hameau de trois cabanes, on reprend la route.
fn ouvert(b: &Bulle, d: &mut De, u: Usage) -> Option<Ordre> { porte(b, u).or_else(|| Some(sortir(b, d.tirer(9)))) }

/// Ceux qui savent s'y prendre. Rien de ce qu'ils savent n'est caché au joueur.
fn metier(b: &Bulle, vie: Vie, d: &mut De) -> Option<Ordre> {
    let (moi, h) = (b.moi, b.heure().0);
    let (c, or) = (b.corps_de(moi)?, b.w.personnes[moi].or());
    let jour = (6..20).contains(&h);
    // On vide les poches de ceux qui voulaient les nôtres.
    if vie == Vie::Chasseur && b.route.is_some() {
        if let Some(k) = b.corps.iter().find(|k| k.qui != moi && b.a_terre(k.qui) && b.w.adulte(k.qui) && b.prime.is_some() && (b.w.personnes[k.qui].or() > 0 || k.arme != Arme::Poings)) { return Some(Ordre::Fouiller(k.qui)); }
    }
    if b.route.is_some() { return b.prime.filter(|p| p.faite.is_some()).and_then(|p| vers(b, p.de)).or_else(|| Some(sortir(b, 0))); }
    if let Some(k) = b.comptoir.as_ref().filter(|k| !k.choix.is_empty()) {
        let trouver = |mots: &[&str]| mots.iter().find_map(|m| k.choix.iter().position(|x| x.prix <= or && x.genre() == *m)).map(Ordre::Choisir);
        if c.sante.mal_en_point() { if let Some(o) = trouver(&["Soigner"]) { return Some(o); } }
        if b.faim(moi) > 0 { if let Some(o) = trouver(&["Manger", "Aumone"]) { return Some(o); } }
        if vie == Vie::Marchand { if let Some(i) = k.choix.iter().position(|x| x.genre() == "Mule" && x.prix + 12 <= or) { return Some(Ordre::Choisir(i)); } }
        if vie == Vie::Marchand { if let Some(v) = b.etal() {
            let porte = b.commerce.charge();
            // Le cours bouge à chaque ballot : on ne revend pas ici ce qu'on y achète, ni l'inverse.
            let vient_de = |q: Denree, achete: bool| b.ordres.iter().rev().take_while(|o| b.tic - o.0 < JOUR / 4).any(|o| matches!(o.1, Ordre::Troquer(x, a) if x == q && a == achete));
            // Ce qu'il porte se vend ici, sauf si l'on en donne nettement plus à côté.
            if let Some(r) = v.iter().find(|r| r.mien > 0 && !vient_de(r.quoi, true) && b.plan.sorties.iter().all(|s| b.cours(s.0, r.quoi) <= r.vente)) { return Some(Ordre::Troquer(r.quoi, false)); }
            if !b.commerce.mule && or >= 40 && d.tirer(4) == 0 { if let Some(o) = trouver(&["VoirBetes"]) { return Some(o); } }
            if let Some((_, _, q)) = bonne_affaire(b).filter(|_| porte < b.portage()) { if !vient_de(q, false) && v.iter().any(|r| r.quoi == q && r.place && r.achat + 4 <= or) { return Some(Ordre::Troquer(q, true)); } }
            return Some(Ordre::Arreter);
        } }
        // La meilleure lame qu'on puisse payer en gardant de quoi manger.
        if vie == Vie::Chasseur { if let Some(i) = (0..k.choix.len()).filter(|&i| k.choix[i].genre() == "Acheter")
            .filter(|&i| k.choix[i].prix + 4 <= or && k.choix[i].prix >= 8 && !k.choix[i].mots.contains("manteau") && !k.choix[i].mots.contains("carquois")).max_by_key(|&i| k.choix[i].prix) { return Some(Ordre::Choisir(i)); } }
        return Some(match vie {
            Vie::Chasseur => trouver(&["Toucher", "Prime", "Vendre"]),
            Vie::Marchand => trouver(&["Marche", "Promettre", "Escorter"]),
            Vie::Cambrioleur => trouver(&["Coffre", "Forcer", "Vendre", "Etal", "Receler", "Laver"]),
            _ => None,
        }.or_else(|| trouver(if h >= 20 && vie != Vie::Cambrioleur || vie == Vie::Cambrioleur && jour && d.tirer(3) == 0 { &["Dormir"] } else { &[] })).unwrap_or(Ordre::Arreter));
    }
    // Le temps de réunir du monde, le chasseur laisse là le champ.
    let recrute = vie == Vie::Chasseur && b.bande.len() < 3 && b.prime.is_some_and(|p| p.faite.is_none() && p.de == b.lieu) && (7..18).contains(&h);
    if b.au_travail() && !(recrute && b.bande.len() < 2 && d.tirer(8) == 0) || !c.chemin_vide() { return None; }
    if b.faim(moi) > 0 && jour { return ouvert(b, d, if or >= 2 { Usage::Taverne } else { Usage::Chapelle }); }
    if c.sante.mal_en_point() && or >= 3 && d.tirer(3) == 0 { return ouvert(b, d, Usage::Chapelle); }
    let embauche = |d: &mut De| if jour { Some(Ordre::Travailler) } else { ouvert(b, d, Usage::Taverne) };
    match vie {
        Vie::Chasseur => {
            // Seul contre trois, on ne revient pas : il cherche d'abord qui le suivrait pour une part, les mieux armés s'il peut.
            if recrute && d.tirer(6) > 0 {
                if let Some(k) = b.corps.iter().filter(|k| k.dedans.is_none() && k.qui != moi && !b.bande.contains(&k.qui))
                    .filter(|k| b.w.adulte(k.qui) && b.w.age(k.qui) < 50 && b.w.personnes[k.qui].maison.is_none() && b.w.opinion(k.qui, moi) > -5).max_by_key(|k| (b.w.personnes[k.qui].traits.armes + d.tirer(60) as i32, k.qui)) { return Some(Ordre::Engager(k.qui)); }
            }
            // De retour, il touche sa prime. Entouré et dispos, il part ; sinon il se refait.
            if let Some(p) = b.prime { return if p.faite.is_some() {
                 if b.lieu == p.de { ouvert(b, d, Usage::Taverne) } else if (6..15).contains(&h) { vers(b, p.de) } else { embauche(d) }
            } else if c.sante.mal_en_point() || b.bande.len() < 2 && d.tirer(if b.bande.is_empty() { 60 } else { 12 }) > 0 || !(6..13).contains(&h) { embauche(d) } else { vers(b, if b.lieu == p.de { p.vers } else { p.de }) }; }
            if !jour { return ouvert(b, d, Usage::Taverne); }
            if (!b.sac.is_empty() || c.arme == Arme::Poings && or >= 12 || or >= 49 && c.arme != Arme::Epee) && d.tirer(4) > 0 { return ouvert(b, d, Usage::Forge); }
            // Rien à chasser ici : on demande au village d'à côté.
            if !c.sante.mal_en_point() && (7..12).contains(&h) { match d.tirer(12) { 0..=1 => return Some(sortir(b, d.tirer(9))), 2..=6 => return ouvert(b, d, Usage::Taverne), _ => {} } }
            embauche(d)
        }
        Vie::Marchand => {
            if !jour { return ouvert(b, d, Usage::Taverne); }
            if let Some(m) = b.missions.iter().find(|m| m.faite.is_none()) { if b.corps_de(m.vers).is_some() { return Some(Ordre::Parler(m.vers)); } }
            let (charge, tot) = (b.commerce.charge(), (6..14).contains(&h));
            // Où porter ce qu'on a.
            let ou = b.commerce.cargaison.iter().filter(|x| *x.1 > 0).flat_map(|(&q, _)| b.plan.sorties.iter().map(move |s| (b.cours(s.0, q) - b.cours(b.lieu, q), s.0))).max_by_key(|x| (x.0, x.1)).filter(|x| x.0 >= 1);
            if charge > 0 { return match ou { Some((_, l)) if tot && (charge >= b.portage() || d.tirer(3) == 0) => vers(b, l), Some(_) if !tot => embauche(d), _ => ouvert(b, d, Usage::Atelier) }; }
            // Sans avance, on n'achète qu'un ballot et le voyage le mange : il travaille d'abord.
            if or >= 18 && bonne_affaire(b).is_some() { return ouvert(b, d, Usage::Atelier); }
            if let Some(m) = b.missions.iter().find(|m| m.faite.is_none()).filter(|_| tot) { return vers(b, b.w.personnes[m.vers].lieu); }
            if or >= 18 && tot && d.tirer(4) == 0 { return Some(sortir(b, d.tirer(9))); }
            embauche(d)
        }
        Vie::Cambrioleur => {
            // Une nuit sur deux dehors ; recherché, il change de village.
            if !(5..22).contains(&h) { return Some(Ordre::Entrer(d.tirer(b.plan.batiments.len()))); }
            if b.w.prix_de_sa_tete(moi) >= 15 && (6..14).contains(&h) { return Some(sortir(b, d.tirer(9))); }
            if !b.sac.is_empty() && jour && d.tirer(2) == 0 { return ouvert(b, d, Usage::Forge); }
            embauche(d)
        }
        _ => None,
    }
}

/// Un capitaine sur deux loue sa bande, l'autre prête serment.
fn mercenaire(b: &Bulle) -> bool { b.moi.is_multiple_of(2) }

/// Ceux qui ont déjà fait leur chemin : ils bâtissent, se battent pour d'autres, ou gouvernent.
fn grande_vie(b: &Bulle, vie: Vie, d: &mut De) -> Option<Ordre> {
    let (moi, h) = (b.moi, b.heure().0);
    let (c, or) = (b.corps_de(moi)?, b.w.personnes[moi].or());
    let jour = (6..20).contains(&h);
    let chez = if vie == Vie::Batisseur { b.mon_hameau() } else { b.mon_fief() };
    // Devant la ligne, il crie ; ensuite il laisse faire.
    if b.forces().is_some() && b.comptoir.is_none() { return (d.tirer(20) == 0).then_some(Ordre::Crier(None)); }
    if let Some(k) = b.comptoir.as_ref().filter(|k| !k.choix.is_empty()) {
        let trouver = |mots: &[&str]| mots.iter().find_map(|m| k.choix.iter().position(|x| x.prix <= or && x.genre() == *m)).map(Ordre::Choisir);
        let hasard = |mots: &[&str], d: &mut De| { let v: Vec<usize> = (0..k.choix.len()).filter(|&i| k.choix[i].prix <= or && mots.contains(&k.choix[i].genre().as_str())).collect(); if v.is_empty() { None } else { Some(Ordre::Choisir(v[d.tirer(v.len())])) } };
        if c.sante.mal_en_point() { if let Some(o) = trouver(&["Soigner"]) { return Some(o); } }
        if b.faim(moi) > 0 { if let Some(o) = trouver(&["Manger", "Aumone"]) { return Some(o); } }
        if b.captif.is_some() { return hasard(&["Purger", "Racheter", "Evader"], d); }
        let pret = |l: Lid| b.w.lieux[l].tenure.as_ref().is_some_and(|t| t.gardes.len() >= 2) && b.w.lieux[l].hameau.as_ref().is_some_and(|h| h.batis.iter().any(|x| x.quoi == Edifice::Palissade));
        let o = match vie {
            // Derrière une palissade, avec deux gardes, il cesse de payer l'impôt : le seigneur viendra voir.
            Vie::Batisseur => trouver(&["Fonder", "Loger"]).or_else(|| k.choix.iter().position(|x| x.mots.starts_with("confier la garde")).filter(|_| d.tirer(2) == 0).map(Ordre::Choisir))
                .or_else(|| if chez.is_some_and(pret) && d.tirer(3) == 0 { trouver(&["Refuser"]) } else { None })
                .or_else(|| k.choix.iter().position(|x| x.prix <= or && x.mots.contains("palissade")).filter(|_| chez.is_some_and(|l| b.w.par_lieu[l].len() >= 6)).map(Ordre::Choisir))
                .or_else(|| hasard(&["Elever", "Travaux"], d)),
            Vie::Capitaine => trouver(if mercenaire(b) { &["Combattre", "Butin", "Solliciter", "Adouber", "Louer", "Servir"] } else { &["Combattre", "Butin", "Solliciter", "Adouber", "Servir"] }).or_else(|| hasard(&["Ranger", "Crier"], d)),
            _ => trouver(&["Acquitter", "Solliciter", "Entendre", "Juger"]).or_else(|| hasard(&["Raison", "Sentence", "Ranger", "Crier"], d)).or_else(|| if d.tirer(4) == 0 { hasard(&["Travaux", "Taille", "Moeurs", "Edicter", "Lever"], d) } else { None }),
        };
        return o.or_else(|| if h >= 20 { trouver(&["Dormir"]) } else { None }).or(Some(Ordre::Arreter));
    }
    if b.route.is_some() {
        if vie == Vie::Batisseur && chez.is_none() && or >= 60 && c.chemin_vide() { return Some(if d.tirer(6) == 0 { sortir(b, d.tirer(9)) } else { Ordre::Batir }); }
        return if c.chemin_vide() { chez.and_then(|l| vers(b, l)).filter(|_| h >= 12).or_else(|| Some(sortir(b, 0))) } else { None };
    }
    if b.au_travail() || !c.chemin_vide() { return None; }
    if !jour { return if b.chez_nous().is_some() { b.chez_nous().map(Ordre::Entrer) } else { ouvert(b, d, if chez == Some(b.lieu) { Usage::Manoir } else { Usage::Taverne }) }; }
    if b.faim(moi) > 0 { return b.chez_nous().map(Ordre::Entrer).filter(|_| d.tirer(2) == 0).or_else(|| ouvert(b, d, if or >= 2 { Usage::Taverne } else { Usage::Chapelle })); }
    if c.sante.mal_en_point() && or >= 3 && d.tirer(3) == 0 { return ouvert(b, d, Usage::Chapelle); }
    let passant = |d: &mut De| { let v: Vec<Pid> = b.corps.iter().filter(|k| k.dedans.is_none() && k.qui != moi && b.w.adulte(k.qui) && b.w.personnes[k.qui].maison.is_none()).map(|k| k.qui).collect(); if v.is_empty() { None } else { Some(Ordre::Parler(v[d.tirer(v.len())])) } };
    let tot = (6..13).contains(&h);
    match (vie, chez) {
        (Vie::Batisseur, None) => if or < 60 { Some(Ordre::Travailler) } else { Some(sortir(b, d.tirer(9))) },
        // Chez lui, il finit ce qu'il a commencé, puis commence autre chose ; des lits vides, et il va chercher du monde.
        (_, Some(l)) if vie == Vie::Batisseur && l == b.lieu => {
            let x = b.w.lieux[l].hameau.as_ref()?;
            if b.w.par_lieu[l].len() >= 6 && b.w.lieux[l].tenure.as_ref().is_some_and(|t| t.gardes.len() < 2) && d.tirer(4) == 0 { return passant(d); }
            if !x.chantiers.is_empty() { Some(Ordre::Travailler) } else if tot && b.w.lits_libres(l) > 0 && or >= 4 && d.tirer(3) > 0 || or < 8 && d.tirer(4) == 0 { Some(sortir(b, d.tirer(9))) } else if or >= 8 && d.tirer(3) > 0 { Some(Ordre::Batir) } else { Some(Ordre::Travailler) }
        }
        (Vie::Batisseur, Some(l)) => if tot && (b.w.lits_libres(l) == 0 && or >= 20 || d.tirer(25) == 0) { vers(b, l) } else if b.w.lits_libres(l) > 0 && d.tirer(3) > 0 { passant(d) } else { Some(Ordre::Travailler) },
        // Au manoir, il gouverne ; dehors, il écoute, puis travaille comme tout le monde.
        (_, Some(l)) if l == b.lieu => match d.tirer(4) { 0 => porte(b, Usage::Manoir), 1 => Some(Ordre::Batir), 2 => passant(d), _ => Some(Ordre::Travailler) },
        (_, Some(l)) => vers(b, l),
        // Sans terre ni guerre ici, il va voir ailleurs.
        _ => match d.tirer(6) { 0 | 1 => porte(b, Usage::Manoir).or_else(|| Some(sortir(b, d.tirer(9)))), 2 if tot => Some(sortir(b, d.tirer(9))), 3 => passant(d), _ => Some(Ordre::Travailler) },
    }
}

/// Ce que ferait quelqu'un qui vit ainsi, là, maintenant.
fn vouloir(b: &Bulle, vie: Vie, d: &mut De, deja: &BTreeMap<String, u32>) -> Option<Ordre> {
    let moi = b.moi;
    if let Some(k) = b.captif {
        if k.en_fuite { return b.plan.premier(Usage::Manoir).map(|m| b.plan.batiments[m].porte).map(|c| Ordre::Aller(c.0 * CASE, c.1 * CASE)); }
        return b.comptoir.as_ref().filter(|c| !c.choix.is_empty()).map(|c| Ordre::Choisir(d.tirer(c.choix.len())));
    }
    let c = b.corps_de(moi)?;
    if b.a_terre(moi) || c.occupe() && !(vie == Vie::Meneur && c.en_combat()) { return None; }
    if let Some(x) = b.exigence() {
        let combatif = matches!(vie, Vie::Bagarreur | Vie::Voleur | Vie::Meneur | Vie::Chasseur | Vie::Capitaine | Vie::Seigneur) && c.arme != Arme::Poings || vie == Vie::Chasseur && b.bande.len() >= 2;
        return Some(if combatif { Ordre::Attaquer(x.qui) } else { Ordre::Payer });
    }
    if c.en_combat() {
        // Le meneur connaît ses mains, et crie ; les autres laissent faire leur corps.
        let contre = c.adversaire()?;
        if vie != Vie::Meneur || d.tirer(2) > 0 { return None; }
        return Some(match d.tirer(8) { 0 => Ordre::Viser([None, Some(Membre::Tete), Some(Membre::BrasD), Some(Membre::JambeG)][d.tirer(4)]), 1 => Ordre::Appuyer, 2 => Ordre::Esquiver, 3 => Ordre::Bousculer(contre), 4 | 5 => Ordre::Garde(!c.garde), _ => Ordre::Crier(Some(contre)) });
    }
    // Quand les doigts s'engourdissent, n'importe qui cherche un toit.
    if b.transi(moi) > 0 && b.route.is_none() && b.comptoir.is_none() { return if c.chemin_vide() && b.pieces.is_empty() { porte(b, if (8..23).contains(&b.heure().0) { Usage::Taverne } else { Usage::Chapelle }) } else { None }; }
    if c.sante.saigne > 0 { return Some(Ordre::Panser(moi)); }
    if matches!(vie, Vie::Chasseur | Vie::Marchand | Vie::Cambrioleur) { return metier(b, vie, d); }
    if longue(vie) { return grande_vie(b, vie, d); }
    let (h, or) = (b.heure().0, b.w.personnes[moi].or());
    // Le sage et le paysan vont où vont les autres : une noce, un enterrement, une veillée.
    if let Some(a) = b.assemblee().filter(|_| matches!(vie, Vie::Sage | Vie::Paysan) && b.route.is_none() && b.comptoir.is_none() && b.faim(moi) == 0) {
        let (x, y) = (a.ou.0 * CASE + CASE / 2, a.ou.1 * CASE + CASE / 2);
        return ((c.x - x).abs().max((c.y - y).abs()) > 4 * CASE && c.chemin_vide()).then_some(Ordre::Aller(x, y));
    }
    if let Some(k) = b.comptoir.as_ref().filter(|k| !k.choix.is_empty()) {
        let trouver = |mots: &[&str]| mots.iter().find_map(|m| k.choix.iter().position(|x| x.prix <= or && x.genre() == *m)).map(Ordre::Choisir);
        let vital = trouver(if b.faim(moi) > 0 { &["Manger", "Aumone"] } else { &[] }).or_else(|| if c.sante.mal_en_point() { trouver(&["Soigner"]) } else { None }).or_else(|| if h >= 20 { trouver(&["Dormir"]) } else { None });
        if vital.is_some() { return vital; }
        // À l'étal, il achète bas et vend haut, sans jamais revendre sur place ce qu'il vient de prendre.
        if let Some(v) = b.etal().filter(|_| vie == Vie::Marcheur && d.tirer(3) > 0) {
            if let Some(r) = v.iter().find(|r| r.mien > 0 && r.vente >= 4) { return Some(Ordre::Troquer(r.quoi, false)); }
            if let Some(r) = v.iter().filter(|r| r.place && r.achat <= 3.min(or / 2) && r.mien < 2).min_by_key(|r| r.achat) { return Some(Ordre::Troquer(r.quoi, true)); }
        }
        return Some(match vie {
            // Toujours ce qu'il a le moins essayé, tant qu'il lui reste de quoi manger ; une fois sur six, il s'en va.
            Vie::Riche => (0..k.choix.len()).filter(|&i| k.choix[i].prix == 0 || k.choix[i].prix + 10 <= or).min_by_key(|&i| (deja.get(&k.choix[i].genre()).copied().unwrap_or(0), d.tirer(99))).filter(|_| d.tirer(6) > 0).map_or(Ordre::Arreter, Ordre::Choisir),
            Vie::Paysan => trouver(&["Manger", "Acquerir", "Defricher", "Epouser", "Soiree"]).filter(|_| d.tirer(3) > 0).unwrap_or(Ordre::Arreter),
            Vie::Bagarreur => trouver(&["Prime", "Toucher", "Acheter", "Vendre", "VoirParis", "Parier", "Combattre", "Servir", "Defier"]).filter(|_| d.tirer(3) > 0).unwrap_or(Ordre::Arreter),
            // Un cri se choisit au hasard ; le reste, comme un bagarreur qui nourrit les siens.
            Vie::Meneur => k.choix.iter().position(|x| x.genre() == "Crier").map(|n| n + d.tirer(k.choix.iter().filter(|x| x.genre() == "Crier").count())).map(Ordre::Choisir)
                .or_else(|| trouver(&["Prime", "Toucher", "Acheter", "Armures", "Croiser", "Provoquer", "Servir", "Ranger", "Vendre", "VoirParis", "Parier"])).filter(|_| d.tirer(4) > 0).unwrap_or(Ordre::Arreter),
            // Il écoute, rend service quand c'est sans danger, et garde son or.
            Vie::Sage => trouver(&["Vouloir", "Ecouter", "Departager", "Jurer", "Haranguer"]).unwrap_or(Ordre::Arreter),
            Vie::Marcheur => trouver(if d.tirer(2) == 0 { &["Ceder", "Promettre", "Marche", "Escorter", "Charger", "VoirBetes", "Mule"] } else { &["Promettre", "Ceder", "Charger", "Marche"] }).filter(|_| d.tirer(6) > 0).unwrap_or(Ordre::Arreter),
            _ if d.tirer(5) == 0 => Ordre::Arreter,
            // On essaie tout, sauf de mourir pour une phrase : sans arme, on ne se bat pas à mort.
            _ => { let v: Vec<usize> = (0..k.choix.len()).filter(|&i| k.choix[i].prix <= or && !(c.arme == Arme::Poings && k.choix[i].mots.contains("mort"))).collect(); if v.is_empty() { Ordre::Arreter } else { Ordre::Choisir(v[d.tirer(v.len())]) } }
        });
    }
    if b.route.is_some() {
        if matches!(vie, Vie::Curieux | Vie::Riche) && d.tirer(12) == 0 { return Some(Ordre::Batir); }
        return Some(sortir(b, 0));
    }
    if b.au_travail() { return None; }
    // Un jour, on se demande ce qu'on veut. Le curieux, lui, change d'avis.
    if vie == Vie::Curieux && d.tirer(40) == 0 || vie == Vie::Sage && b.tic > JOUR * 2 && b.w.jure_de(moi).is_none() && d.tirer(10) == 0 { return Some(Ordre::Jurer); }
    if vie == Vie::Sage && (6..20).contains(&h) && b.faim(moi) == 0 { return Some(Ordre::Travailler); }
    if b.faim(moi) > 0 && d.tirer(2) == 0 { return porte(b, if or >= 2 { Usage::Taverne } else { Usage::Chapelle }); }
    if c.sante.mal_en_point() { return porte(b, Usage::Chapelle).filter(|_| d.tirer(4) == 0); }
    if !(6..21).contains(&h) { return if vie == Vie::Voleur && d.tirer(3) == 0 { Some(Ordre::Entrer(d.tirer(b.plan.batiments.len()))) } else { porte(b, Usage::Taverne).filter(|_| d.tirer(4) == 0) }; }
    if !c.chemin_vide() { return None; }
    let passant = |d: &mut De| { let v: Vec<Pid> = b.corps.iter().filter(|k| k.dedans.is_none() && k.qui != moi && b.w.adulte(k.qui)).map(|k| k.qui).collect(); if v.is_empty() { None } else { Some(v[d.tirer(v.len())]) } };
    match vie {
        Vie::Paysan => if d.tirer(4) > 0 { Some(Ordre::Travailler) } else if d.tirer(2) == 0 { passant(d).map(Ordre::Parler) } else { Some(Ordre::Entrer(d.tirer(b.plan.batiments.len()))) },
        Vie::Bagarreur => if c.arme == Arme::Poings && or < 6 || or < 2 { Some(Ordre::Travailler) } else if let Some(p) = b.prime { Some(match b.plan.sorties.iter().find(|s| s.0 == p.vers || s.0 == p.de).filter(|_| p.faite.is_none()) { Some(s) => Ordre::Aller(s.1.0 * CASE, s.1.1 * CASE), None => porte(b, Usage::Taverne)? }) } else { porte(b, [Usage::Forge, Usage::Taverne, Usage::Manoir, Usage::Atelier][d.tirer(4)]) },
        // Il s'entoure, s'occupe des siens, et va chercher les brigands.
        Vie::Meneur => {
            let siens: Vec<Pid> = b.bande.iter().copied().filter(|&q| b.corps_de(q).is_some()).collect();
            let sien = |d: &mut De| if siens.is_empty() { None } else { Some(siens[d.tirer(siens.len())]) };
            let couche = b.corps.iter().map(|k| k.qui).find(|&q| q != moi && b.a_terre(q));
            if b.mene != moi { return Some(Ordre::Mener(moi)); }
            if let Some(q) = couche { match d.tirer(6) { 0 => return Some(Ordre::Panser(q)), 1 => return Some(Ordre::Fouiller(q)), 2 => return Some(Ordre::Porter(q)), _ => {} } }
            if let Some(id) = b.bete_proche().filter(|_| d.tirer(4) == 0) { return Some(Ordre::Traquer(id)); }
            // Il tient le sac : chacun essaie ce qui s'y trouve, et ce qui ne sert à personne reste sur place.
            let sac = b.dans_le_sac().len();
            if sac > 0 && d.tirer(6) == 0 { let n = d.tirer(sac); return Some(if d.tirer(4) == 0 { Ordre::Jeter(n) } else { Ordre::Mettre(n, sien(d).unwrap_or(moi)) }); }
            if let Some(q) = sien(d).filter(|_| d.tirer(12) == 0) { return Some(Ordre::Confier(q, [None, Some(Emploi::Garder), Some(Emploi::Chasser), Some(Emploi::Soigner)][d.tirer(4)])); }
            match d.tirer(14) {
                0..=2 if siens.len() < 4 => passant(d).map(Ordre::Engager), 3 => sien(d).map(Ordre::Equiper), 4 => sien(d).map(Ordre::Mener), 5 => Some(Ordre::Crier(None)),
                6 => Some(Ordre::AuDos(!b.au_dos.contains(&moi))), 7 => Some(Ordre::Monter), 8 => Some(Ordre::SeVetir), 9 => Some(Ordre::Invoquer(None)), 10 => Some(Ordre::Ouvrir(d.tirer(b.plan.batiments.len()))),
                _ => vouloir(b, Vie::Bagarreur, d, deja),
            }
        }
        // Ce qu'on lui a confié, il le porte.
        Vie::Marcheur => if let Some(m) = b.missions.iter().find(|m| m.faite.is_none() && b.corps_de(m.vers).is_some()) { Some(Ordre::Parler(m.vers)) } else if let Some(m) = b.missions.iter().find(|m| m.faite.is_none()).filter(|_| (7..14).contains(&h)) { let l = b.w.personnes[m.vers].lieu; Some(b.plan.sorties.iter().find(|s| s.0 == l).map_or_else(|| sortir(b, d.tirer(9)), |s| Ordre::Aller(s.1.0 * CASE, s.1.1 * CASE))) } else { match d.tirer(6) { 0 => Some(sortir(b, d.tirer(9))), 1 if or < 12 => Some(Ordre::Travailler), 2 | 3 => porte(b, Usage::Atelier), _ => passant(d).map(Ordre::Parler) } },
        Vie::Sage => if (6..20).contains(&h) { Some(Ordre::Travailler) } else { porte(b, Usage::Taverne) },
        Vie::Voleur => match d.tirer(6) { 0 => passant(d).map(Ordre::Detrousser), 1 => Some(sortir(b, d.tirer(9))), 2 | 3 => passant(d).map(Ordre::Parler), _ => Some(Ordre::Entrer(d.tirer(b.plan.batiments.len()))) },
        Vie::Curieux | Vie::Riche => match d.tirer(8) { 0 => Some(sortir(b, d.tirer(9))), 1 => Some(Ordre::Travailler), 2 => Some(Ordre::Batir), 3 => passant(d).map(Ordre::Engager), 4 | 5 => passant(d).map(Ordre::Parler), _ => Some(Ordre::Entrer(d.tirer(b.plan.batiments.len()))) },
        Vie::Chasseur | Vie::Marchand | Vie::Cambrioleur | Vie::Batisseur | Vie::Capitaine | Vie::Seigneur => None,
    }
}

/// De l'or pour quelqu'un, pris aux plus riches : il ne naît pas ici.
fn donner(w: &mut Monde, p: Pid, mut n: i64) {
    let mut v: Vec<Bourse> = (0..w.lieux.len()).map(Bourse::Lieu).chain((0..w.maisons.len()).map(Bourse::Maison)).chain(w.vivants.iter().filter(|&&q| q != p).map(|&q| Bourse::Personne(q))).collect();
    v.sort_by_key(|&b| std::cmp::Reverse(w.solde(b)));
    for b in v { n -= w.payer(b, Bourse::Personne(p), n); }
    assert!(n == 0, "tout le royaume n'y suffit pas");
}

/// Une graine sert à toutes les façons de vivre : on ne crée son monde qu'une fois, et l'on oublie ceux dont personne n'a plus besoin.
fn depart(graine: u64) -> Monde {
    static MONDES: Mutex<BTreeMap<u64, Arc<OnceLock<Monde>>>> = Mutex::new(BTreeMap::new());
    let m = { let mut v = MONDES.lock().unwrap(); while v.len() > 12 { v.pop_first(); } v.entry(graine).or_default().clone() };
    // Au même mois que le joueur.
    m.get_or_init(|| Depart::monde(graine, 20 + graine as i32 % 5 * 15)).clone()
}

fn jouer(vie: Vie, graine: u64, jours: u64) -> Bilan {
    let mut w = depart(graine);
    let villages: Vec<Lid> = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).collect();
    let mut ici = villages[graine as usize % villages.len()];
    // Les guerres sont rares : le capitaine commence devant la porte d'une maison qui se bat, sinon il n'en verrait pas une.
    if vie == Vie::Capitaine {
        for _ in 0..360 { if (0..w.maisons.len()).any(|m| w.en_guerre(m)) { break; } w.avancer(1); }
        if let Some(m) = (0..w.maisons.len()).find(|&m| w.en_guerre(m)) { ici = w.maisons[m].siege; }
    }
    let mut b = Bulle::new(w, ici);
    let (moi, debut) = (b.moi, b.tic);
    if vie == Vie::Riche { donner(&mut b.w, moi, 300); }
    // Un meneur sans personne à mener n'apprend rien : il part avec une bourse et deux voisins.
    if vie == Vie::Meneur || matches!(vie, Vie::Capitaine | Vie::Seigneur) {
        donner(&mut b.w, moi, match vie { Vie::Seigneur => 300, Vie::Capitaine => 80, _ => 40 });
        let siens: Vec<Pid> = b.corps.iter().map(|c| c.qui).filter(|&q| q != moi && (18..50).contains(&b.w.age(q)) && b.w.vie_libre(q) && b.w.personnes[q].conjoint.is_none()).take(if vie == Vie::Meneur { 2 } else { 3 }).collect();
        if vie != Vie::Meneur { for c in b.corps.iter_mut().filter(|c| c.qui == moi || siens.contains(&c.qui)) { c.arme = Arme::Epee; } b.w.personnes[moi].traits.armes = 60; for &q in siens.iter().chain([&moi]) { b.w.personnes[q].manteau = true; } }
        b.bande.extend(siens);
    }
    if vie == Vie::Batisseur { donner(&mut b.w, moi, 150); b.w.personnes[moi].manteau = true; }
    let mut d = De(graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (vie as u64 + 1) << 40 | 1);
    let (mut x, mut a_terre, mut titre) = (Bilan::default(), false, String::new());
    let (mut bourse, mut dernier) = (b.w.personnes[moi].or(), String::new());
    let (mut promis, mut avant) = (false, 0);
    while b.tic - debut < jours * JOUR {
        let jour = (b.tic - debut) / JOUR;
        if x.or.len() as u64 <= jour { x.or.push(b.w.personnes[moi].or()); x.fortune.push(fortune(&b)); }
        if !b.w.vivant(moi) { x.mort = Some((b.tic - debut, b.w.personnes[moi].cause_mort.clone())); break; }
        let t = b.a_terre(moi);
        if promis { x.prime.0 += 1; }
        if t && !a_terre {
            x.chutes += 1;
            x.chute.get_or_insert(b.tic - debut);
            let qui = b.journal.iter().rev().take(6).map(|l| l.1.as_str()).find(|l| l.contains("à terre") || l.contains("écroules") || l.contains("noir") || l.contains("froid") || l.contains("sang")).unwrap_or("?");
            // Le nom ne compte pas, la façon oui.
            let quoi = if qui.contains("te met à terre") { let s = b.corps.iter().any(|c| b.w.est_garde(c.qui) && c.degaine); if s { "coups, un garde s'en mêle" } else if b.route.is_some() { "coups, sur la route" } else { "coups, au village" } } else if qui.contains("ventre") { "la faim" } else if qui.contains("souffles") { "les bêtes" } else { b.journal.last().map_or("?", |l| l.1.as_str()) };
            *x.par.entry(quoi.into()).or_default() += 1;
        }
        a_terre = t;
        x.cachot += b.captif.is_some() as u64;
        x.faim += (b.faim(moi) >= 2) as u64;
        if x.arme.is_none() && b.corps_de(moi).is_some_and(|c| c.arme != Arme::Poings) { x.arme = Some(b.tic - debut); }
        if b.tic.is_multiple_of(40) {
            if let Some(c) = &b.comptoir { let n = format!("{}{}{}", c.titre, c.mots, c.choix.len()); if n != titre {
                x.longueurs.push(c.choix.len());
                for k in &c.choix { *x.vues.entry(k.genre()).or_default() += 1; if k.prix <= b.w.personnes[moi].or() { *x.abordables.entry(k.genre()).or_default() += 1; } }
                titre = n;
            } } else { titre.clear(); }
            if let Some(o) = vouloir(&b, vie, &mut d, &x.prises) {
                dernier = geste(o).into();
                if let Ordre::Choisir(n) = o { if let Some(k) = b.comptoir.as_ref().and_then(|c| c.choix.get(n)) { *x.prises.entry(k.genre()).or_default() += 1; dernier = k.genre(); } }
                *x.gestes.entry(geste(o)).or_default() += 1;
                b.ordonner(o);
                compter(&mut x, &b, &mut bourse, &dernier);
            }
        }
        b.tic();
        let or = b.w.personnes[moi].or();
        if promis { x.prime.1 += or - avant; }
        (promis, avant) = (b.prime.is_some(), or);
        compter(&mut x, &b, &mut bourse, &dernier);
    }
    x.rescape = b.journal.iter().any(|l| l.1.starts_with("On t'a cru mort"));
    x.fautes = b.w.lois(0);
    x.entier = b.w.personnes[moi].membres.iter().all(|&m| m == Moignon::Entier);
    if b.w.vivant(moi) {
        x.hameau = b.mon_hameau().map(|l| (b.w.par_lieu[l].len(), b.w.lieux[l].hameau.as_ref().map_or(0, |h| h.batis.len())));
        (x.fief, x.adoube) = (b.mon_fief().is_some(), b.w.personnes[moi].metier == Metier::Chevalier);
    }
    // `JOURNAL=Chasseur101` raconte une partie, `JOURNAL=Chasseur` toutes celles de cette vie.
    let nom = format!("{vie:?}{graine}");
    if std::env::var("JOURNAL").is_ok_and(|g| g == nom || g == format!("{vie:?}")) {
        let recit: String = b.journal.iter().map(|(t, l)| format!("{nom} {}j{:02}h {l}\n", t / JOUR, t % JOUR * 24 / JOUR)).chain(b.ordres.iter().map(|o| format!("{nom} {:.3} {:?}\n", o.0 as f64 / JOUR as f64, o.1))).collect();
        eprint!("{recit}");
    }
    for (_, l) in &b.journal { x.impayes += l.contains("n'a plus de quoi te payer") as u32; x.payes += l.starts_with("On te donne ") as u32; x.sollicite += l.ends_with(" vient vers toi.") as u32; x.batailles += (l.starts_with("Ils lâchent.") || l.starts_with("La ligne casse.")) as u32; }
    x
}

/// Tout ce qu'on a, en pièces.
fn fortune(b: &Bulle) -> i64 {
    let p = &b.w.personnes[b.moi];
    let arme = b.corps_de(b.moi).map_or(0, |c| match c.arme { Arme::Poings => 0, Arme::Gourdin => 1, Arme::Couteau => 4, Arme::Fourche => 6, Arme::Marteau => 7, Arme::Epee => 22 });
    p.or() + p.cache() + arme + 15 * b.commerce.mule as i64 + b.commerce.cargaison.iter().map(|(&d, n)| n * b.cours(b.lieu, d)).sum::<i64>() + b.foyer.map_or(0, |f| 20 + 15 * f.terres)
}

/// La bourse a bougé : à cause de quoi ? L'or enterré reste à nous.
fn compter(x: &mut Bilan, b: &Bulle, bourse: &mut i64, dernier: &str) {
    let p = &b.w.personnes[b.moi];
    let n = p.or() + p.cache() - *bourse;
    if n == 0 { return; }
    *bourse += n;
    let dit = b.journal.last().map_or("", |l| l.1.as_str());
    let quoi = if b.a_terre(b.moi) { "dépouillé à terre" } else if dit.starts_with("On te donne ") { "journée" } else { dernier };
    let k = x.or_de.entry(quoi.into()).or_default();
    if n > 0 { k.0 += n } else { k.1 -= n }
}

fn mediane(mut v: Vec<f64>) -> f64 { v.sort_by(f64::total_cmp); v.get(v.len() / 2).copied().unwrap_or(f64::NAN) }

fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    let (n, jours) = (a.first().copied().unwrap_or(96), a.get(1).copied().unwrap_or(20));
    let premiere = graines::premiere(100);
    let (suivant, bilans) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let fils = std::thread::available_parallelism().map_or(4, |n| n.get() * 2 / 3).max(1);
    std::thread::scope(|s| for _ in 0..fils { s.spawn(|| loop {
        let k = suivant.fetch_add(1, Ordering::Relaxed);
        // Une prime rapporte beaucoup ou rien : il faut deux fois plus de chasseurs pour une moyenne qui se tienne.
        let tour = n as usize * VIES.len();
        if k >= tour + n as usize { break; }
        let (v, graine) = if k < tour { (k % VIES.len(), (k / VIES.len()) as u64) } else { (VIES.iter().position(|&v| v == Vie::Chasseur).unwrap(), n + (k - tour) as u64) };
        let vie = VIES[v];
        if longue(vie) && graine * 2 >= n { continue; }
        let x = jouer(vie, premiere + graine, if longue(vie) { jours * 2 } else { jours });
        bilans.lock().unwrap().push((v, x));
    }); });
    let bilans = bilans.into_inner().unwrap();
    let fautes = bilans.iter().any(|b| !b.1.fautes.is_empty());
    let mut ecarts: Vec<String> = bilans.iter().flat_map(|b| b.1.fautes.iter().map(|f| format!("{:?}, {f}", VIES[b.0]))).collect();
    println!("{n} parties de {jours} jours par façon de vivre\n");
    let jour = |t: u64| t as f64 / JOUR as f64;
    for (v, vie) in VIES.iter().enumerate() {
        let x: Vec<&Bilan> = bilans.iter().filter(|b| b.0 == v).map(|b| &b.1).collect();
        let jours = if longue(*vie) { jours * 2 } else { jours };
        let pour = |f: &dyn Fn(&Bilan) -> bool| 100 * x.iter().filter(|b| f(b)).count() / x.len();
        println!("== {vie:?}");
        let (l, affames) = (bornes(*vie), (x.iter().map(|b| b.faim as f64).sum::<f64>() / (x.len() as u64 * jours * JOUR) as f64 * 100.0) as usize);
        for (quoi, n, (bas, haut)) in [("morts", pour(&|b| b.mort.is_some()), l.morts), ("à terre", pour(&|b| b.chute.is_some()), l.a_terre), ("à terre le premier jour", pour(&|b| b.chute.is_some_and(|t| t < JOUR)), (0, l.premier_jour)), ("affamés", affames, (0, l.affames))] {
            if !(bas..=haut).contains(&n) { ecarts.push(format!("{vie:?}, {quoi} : {n} %, attendu de {bas} à {haut} %")); }
        }
        println!("  à terre : {} % le premier jour, {} % en tout, {:.1} chutes par partie", pour(&|b| b.chute.is_some_and(|t| t < JOUR)), pour(&|b| b.chute.is_some()), x.iter().map(|b| b.chutes as f64).sum::<f64>() / x.len() as f64);
        println!("  morts : {} %, vers le jour {:.0} ; armés : {} %, vers le jour {:.1}", pour(&|b| b.mort.is_some()), mediane(x.iter().filter_map(|b| b.mort.as_ref()).map(|m| jour(m.0)).collect()), pour(&|b| b.arme.is_some()), mediane(x.iter().filter_map(|b| b.arme).map(jour).collect()));
        println!("  laissés pour morts, et revenus : {} % ; un membre en moins : {} %", pour(&|b| b.rescape), pour(&|b| !b.entier));
        let sollicite = (x.iter().map(|b| b.sollicite as f64).sum::<f64>() / (x.len() as u64 * jours) as f64 * 10.0) as usize;
        println!("  on vient lui parler : {:.1} fois par jour", sollicite as f64 / 10.0);
        if let Some(p) = l.paliers {
            let or = |j: usize| mediane(x.iter().filter_map(|b| b.or.get(j)).map(|&o| o as f64).collect()) as usize;
            for (quoi, n, (bas, haut)) in [("or au jour 5", or(5), p[0]), ("or au jour 15", or(15), p[1]), ("sollicité, en dixièmes par jour", sollicite, p[2])] { if !(bas..=haut).contains(&n) { ecarts.push(format!("{vie:?}, {quoi} : {n}, attendu de {bas} à {haut}")); } }
        }
        println!("  temps au cachot : {:.0} %, affamé : {:.0} %", x.iter().map(|b| b.cachot as f64).sum::<f64>() / (x.len() as u64 * jours * JOUR) as f64 * 100.0, x.iter().map(|b| b.faim as f64).sum::<f64>() / (x.len() as u64 * jours * JOUR) as f64 * 100.0);
        println!("  journées payées : {}, refusées faute d'or : {} ; parties où l'on refuse plus souvent qu'on ne paie : {} %", x.iter().map(|b| b.payes).sum::<u32>(), x.iter().map(|b| b.impayes).sum::<u32>(), pour(&|b| b.impayes > b.payes));
        println!("  or, au jour 0, 5, 10, 20, dernier : {}", [0, 5, 10, 20, jours as usize - 1].into_iter().filter(|&j| j < jours as usize).map(|j| format!("{:.0}", mediane(x.iter().filter_map(|b| b.or.get(j)).map(|&o| o as f64).collect()))).collect::<Vec<_>>().join(", "));
        let mut or_de = BTreeMap::<&str, (i64, i64)>::new();
        for b in &x { for (k, n) in &b.or_de { let e = or_de.entry(k).or_default(); (e.0, e.1) = (e.0 + n.0, e.1 + n.1); } }
        let dire = |gain: bool| {
            let mut v: Vec<(i64, &str)> = or_de.iter().map(|(k, n)| (if gain { n.0 } else { n.1 }, *k)).filter(|n| n.0 > 0).collect(); v.sort_by(|a, b| b.cmp(a)); v.truncate(9); v.iter().map(|(n, k)| format!("{k} {:.1}", *n as f64 / x.len() as f64)).collect::<Vec<_>>().join(", ") };
        println!("  fortune, au jour 5, 10, dernier : {}", [5, 10, jours as usize - 1].map(|j| format!("{:.0}", mediane(x.iter().map(|b| b.fortune.get(j).copied().unwrap_or(0) as f64).collect()))).join(", "));
        let (t, n) = x.iter().fold((0, 0), |a, b| (a.0 + b.prime.0, a.1 + b.prime.1));
        if t > 0 { println!("  une prime en main : {:.1} jours par partie, {:.1} pièces par jour", jour(t) / x.len() as f64, n as f64 / jour(t)); }
        if longue(*vie) {
            let h: Vec<(usize, usize)> = x.iter().filter_map(|b| b.hameau).collect();
            println!("  à la fin : un hameau {} % ({:.0} âmes, {:.0} bâtiments), un village {} %, l'épée {} % ; {:.1} batailles par partie",
                pour(&|b| b.hameau.is_some()), mediane(h.iter().map(|h| h.0 as f64).collect()), mediane(h.iter().map(|h| h.1 as f64).collect()), pour(&|b| b.fief), pour(&|b| b.adoube), x.iter().map(|b| b.batailles as f64).sum::<f64>() / x.len() as f64);
        }
        println!("  or gagné par partie : {}\n  or perdu par partie : {}", dire(true), dire(false));
        let (mut par, mut morts) = (BTreeMap::<&str, u32>::new(), BTreeMap::<&str, u32>::new());
        for b in &x { for (k, n) in &b.par { *par.entry(k).or_default() += n; } if let Some(m) = &b.mort { *morts.entry(m.1.split(" {").next().unwrap()).or_default() += 1; } }
        println!("  chutes : {par:?}\n  morts : {morts:?}\n");
    }
    // Ce qui doit rester vrai d'une vie à l'autre : le risque paie, et la suite du jeu s'atteint.
    let de = |v: Vie| bilans.iter().filter(move |b| VIES[b.0] == v).map(|b| &b.1);
    let part = |v: Vie, f: &dyn Fn(&Bilan) -> bool| 100 * de(v).filter(|b| f(b)).count() / de(v).count().max(1);
    let champs = mediane(de(Vie::Sage).map(|b| b.fortune.last().copied().unwrap_or(0) as f64).collect()) / jours as f64;
    let (t, or) = de(Vie::Chasseur).fold((0, 0), |a, b| (a.0 + b.prime.0, a.1 + b.prime.1));
    let prime = or as f64 / jour(t.max(1));
    println!("== Le risque paie-t-il ?\n  une journée sage : {champs:.1} pièces ; une journée de prime, morts et chutes comprises : {prime:.1}\n");
    if prime < champs * 1.2 { ecarts.push(format!("une journée de prime rapporte {prime:.1} pièces, une journée sage {champs:.1} : le risque ne paie plus")); }
    for (quoi, n, bas) in [("bâtisseurs qui ont encore leur hameau", part(Vie::Batisseur, &|b| b.hameau.is_some()), 60), ("capitaines qui ont livré bataille", part(Vie::Capitaine, &|b| b.batailles > 0), 30), ("seigneurs qui tiennent un village", part(Vie::Seigneur, &|b| b.fief), 15)] {
        if n < bas { ecarts.push(format!("{quoi} : {n} %, attendu au moins {bas} %")); }
    }
    // Essayer de tout doit coûter quelque chose, pas les quatre membres.
    let mutiles = part(Vie::Curieux, &|b| !b.entier);
    if mutiles > 65 { ecarts.push(format!("curieux à qui il manque un membre : {mutiles} %, attendu au plus 65 %")); }
    let mut offres = BTreeMap::<&str, (u32, u32)>::new();
    for (_, b) in &bilans { for (k, n) in &b.vues { offres.entry(k).or_default().0 += n; } for (k, n) in &b.prises { offres.entry(k).or_default().1 += n; } }
    let mut abordables = BTreeMap::<&str, u32>::new();
    for (_, b) in &bilans { for (k, n) in &b.abordables { *abordables.entry(k).or_default() += n; } }
    println!("== Offres (vues, à portée de bourse, prises)\n  {}", offres.iter().map(|(k, (v, p))| format!("{k} {v}/{}/{p}", abordables.get(*k).copied().unwrap_or(0))).collect::<Vec<_>>().join(", "));
    let longueurs: Vec<f64> = bilans.iter().flat_map(|b| b.1.longueurs.iter().map(|&n| n as f64)).collect();
    println!("== Listes : {:.1} choix en moyenne, {} % en ont plus de six", longueurs.iter().sum::<f64>() / longueurs.len() as f64, 100 * longueurs.iter().filter(|&&n| n > 6.0).count() / longueurs.len());
    let mut gestes = BTreeMap::<&str, u32>::new();
    for (_, b) in &bilans { for (k, n) in &b.gestes { *gestes.entry(k).or_default() += n; } }
    println!("== Ordres donnés\n  {}", gestes.iter().map(|(k, n)| format!("{k} {n}")).collect::<Vec<_>>().join(", "));
    // Un marchand qui ne veut pas d'un blason ne dit rien du blason : on ne compte que ceux qui essaient de tout.
    let tentes = |k: &str| bilans.iter().filter(|b| matches!(VIES[b.0], Vie::Curieux | Vie::Riche)).map(|b| b.1.abordables.get(k).copied().unwrap_or(0)).sum::<u32>();
    let jamais: Vec<&str> = offres.iter().filter(|(k, (_, p))| *p == 0 && tentes(k) > 100).map(|(k, _)| *k).collect();
    ecarts.extend(jamais.iter().map(|k| format!("{k} : à portée de bourse plus de cent fois, et personne n'en veut")));
    println!("== Vues plus de cent fois, prises jamais ou presque\n  {}", offres.iter().filter(|(_, (v, p))| *v > 100 && p * 200 < *v).map(|(k, _)| *k).collect::<Vec<_>>().join(", "));
    ecarts.extend(GESTES.iter().filter(|g| !gestes.contains_key(*g) && !JAMAIS.contains(g)).map(|g| format!("{g} : aucun robot ne donne cet ordre")));
    println!("== Écarts\n  {}", if ecarts.is_empty() { "aucun".into() } else { ecarts.join("\n  ") });
    // Une loi du monde enfreinte est un bug, quelles que soient les graines.
    if fautes || !ecarts.is_empty() && std::env::args().any(|a| a == "verifier") { std::process::exit(1); }
}
