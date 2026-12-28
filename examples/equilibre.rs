//! Des centaines de vies jouées toutes seules, pour savoir ce que le jeu fait vraiment aux gens.
//!
//! `cargo run --release --example equilibre` ; `-- 200 40` pour 200 parties par façon de vivre, de 40 jours chacune.
//! On compte de quoi l'on tombe, de quoi l'on meurt, ce qu'on gagne, ce que personne ne choisit jamais.
//!
//! `-- verifier` échoue si une façon de vivre sort de ses `BORNES`, ou si aucun robot n'a donné un ordre qui existe. Mêmes graines, mêmes chiffres :
//! rien ne bouge tant qu'aucune règle ne change. La vérification automatique de GitHub le lance à chaque envoi.

use chronique::{bulle::{combat::{Arme, Membre}, partie::Depart, plan::*, *}, modele::*};
use std::collections::BTreeMap;
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Mutex;

#[derive(Clone, Copy, PartialEq, Debug)]
enum Vie { Paysan, Curieux, Bagarreur, Marcheur, Voleur, Meneur, Sage, Riche }
const VIES: [Vie; 8] = [Vie::Paysan, Vie::Curieux, Vie::Bagarreur, Vie::Marcheur, Vie::Voleur, Vie::Meneur, Vie::Sage, Vie::Riche];

/// Ce qu'une vie doit rester : morts et chutes en pour cent des parties, de tant à tant. Vivre prudemment doit rester sûr, vivre dangereusement doit rester mortel sans être perdu d'avance.
/// Élargir une borne se décide : on le dit dans les notes de version.
struct Bornes { morts: (usize, usize), a_terre: (usize, usize), premier_jour: usize, affames: usize,
    /// Ce qu'on a de côté en médiane au jour 5 et au jour 15, et le nombre de choix par jour que quelqu'un vient nous mettre devant, en dixièmes.
    paliers: Option<[(usize, usize); 3]> }
fn bornes(v: Vie) -> Bornes {
    match v {
        Vie::Paysan => Bornes { morts: (0, 10), a_terre: (0, 15), premier_jour: 5, affames: 5, paliers: None },
        Vie::Curieux => Bornes { morts: (20, 55), a_terre: (65, 100), premier_jour: 25, affames: 10, paliers: None },
        // Dans un village où il y a du monde dehors, celui qui frappe trouve à qui parler.
        Vie::Bagarreur => Bornes { morts: (0, 20), a_terre: (10, 70), premier_jour: 15, affames: 15, paliers: None },
        Vie::Marcheur => Bornes { morts: (2, 30), a_terre: (25, 85), premier_jour: 30, affames: 10, paliers: None },
        Vie::Voleur => Bornes { morts: (20, 65), a_terre: (75, 100), premier_jour: 85, affames: 10, paliers: None },
        Vie::Meneur => Bornes { morts: (0, 20), a_terre: (50, 95), premier_jour: 20, affames: 20, paliers: None },
        // Il a de quoi tout s'offrir, et s'offre tout : lui dit si un choix est mauvais, ou seulement trop cher pour les autres.
        Vie::Riche => Bornes { morts: (15, 55), a_terre: (75, 100), premier_jour: 25, affames: 10, paliers: None },
        // Qui travaille, mange et dort doit pouvoir s'acheter un couteau vers le cinquième jour, et viser une épée avant le vingtième.
        Vie::Sage => Bornes { morts: (0, 10), a_terre: (0, 25), premier_jour: 5, affames: 5, paliers: Some([(8, 25), (20, 60), (4, 12)]) },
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
        Ordre::Renaitre => "Renaitre", Ordre::Incarner(_) => "Incarner", Ordre::Mettre(..) => "Mettre", Ordre::Jeter(_) => "Jeter", Ordre::Confier(..) => "Confier", Ordre::Troquer(..) => "Troquer",
    }
}
const GESTES: [&str; 37] = ["Jurer", "Mettre", "Jeter", "Confier", "Troquer", "Aller", "Parler", "Arreter", "Attaquer", "Traquer", "Panser", "Fouiller", "Garde", "Viser", "Appuyer", "Esquiver", "Bousculer", "Porter", "AuDos", "Payer", "Engager", "Mener",
    "Entrer", "Choisir", "Travailler", "Batir", "Monter", "Ouvrir", "Detrousser", "Equiper", "SeVetir", "Tenir", "Crier", "Attendre", "Invoquer", "Renaitre", "Incarner"];
/// Ce qu'aucun robot ne fait, et pourquoi : une partie s'arrête à la mort, une année sautée fausserait les jours comptés, et `Tenir` ne sert plus qu'à relire les vieilles parties.
const JAMAIS: [&str; 4] = ["Renaitre", "Incarner", "Attendre", "Tenir"];

/// Ce qu'une partie laisse derrière elle.
#[derive(Default)]
struct Bilan { abordables: BTreeMap<String, u32>, longueurs: Vec<usize>, rescape: bool, entier: bool, chute: Option<u64>, chutes: u32, par: BTreeMap<String, u32>, mort: Option<(u64, String)>, cachot: u64, or: Vec<i64>, arme: Option<u64>,
    faim: u64, impayes: u32, payes: u32, sollicite: u32, vues: BTreeMap<String, u32>, prises: BTreeMap<String, u32>, gestes: BTreeMap<&'static str, u32> }

/// Un hasard à part, pour ne rien prendre à celui du jeu.
struct De(u64);
impl De { fn tirer(&mut self, n: usize) -> usize { self.0 ^= self.0 << 13; self.0 ^= self.0 >> 7; self.0 ^= self.0 << 17; (self.0 >> 20) as usize % n.max(1) } }

fn porte(b: &Bulle, u: Usage) -> Option<Ordre> { b.plan.premier(u).map(Ordre::Entrer) }
fn sortir(b: &Bulle, k: usize) -> Ordre {
    let s = match b.route { Some((_, v)) => b.plan.sorties.iter().find(|s| s.0 == v), None => None }.unwrap_or(&b.plan.sorties[k % b.plan.sorties.len()]);
    Ordre::Aller(s.1.0 * CASE, s.1.1 * CASE)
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
        let combatif = matches!(vie, Vie::Bagarreur | Vie::Voleur | Vie::Meneur) && c.arme != Arme::Poings;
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
    let (h, or) = (b.heure().0, b.w.personnes[moi].or);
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
            Vie::Marcheur => trouver(if d.tirer(2) == 0 { &["Ceder", "Promettre", "Marche", "Escorter", "Charger", "Mule"] } else { &["Promettre", "Ceder", "Charger", "Marche"] }).filter(|_| d.tirer(6) > 0).unwrap_or(Ordre::Arreter),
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
    }
}

fn jouer(vie: Vie, graine: u64, jours: u64) -> Bilan {
    // Au même mois que le joueur.
    let w = Depart::monde(graine, 20 + graine as i32 % 5 * 15);
    let villages: Vec<Lid> = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).collect();
    let mut b = Bulle::new(w, villages[graine as usize % villages.len()]);
    let (moi, debut) = (b.moi, b.tic);
    if vie == Vie::Riche { b.w.personnes[moi].or += 300; }
    // Un meneur sans personne à mener n'apprend rien : il part avec une bourse et deux voisins.
    if vie == Vie::Meneur {
        b.w.personnes[moi].or += 40;
        let siens: Vec<Pid> = b.corps.iter().map(|c| c.qui).filter(|&q| q != moi && (18..50).contains(&b.w.age(q)) && b.w.vie_libre(q) && b.w.personnes[q].conjoint.is_none()).take(2).collect();
        b.bande.extend(siens);
    }
    let mut d = De(graine.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ (vie as u64 + 1) << 40 | 1);
    let (mut x, mut a_terre, mut titre) = (Bilan::default(), false, String::new());
    while b.tic - debut < jours * JOUR {
        let jour = (b.tic - debut) / JOUR;
        if x.or.len() as u64 <= jour { x.or.push(b.w.personnes[moi].or); }
        if !b.w.vivant(moi) { x.mort = Some((b.tic - debut, b.w.personnes[moi].cause_mort.clone())); break; }
        let t = b.a_terre(moi);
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
                for k in &c.choix { *x.vues.entry(k.genre()).or_default() += 1; if k.prix <= b.w.personnes[moi].or { *x.abordables.entry(k.genre()).or_default() += 1; } }
                titre = n;
            } } else { titre.clear(); }
            if let Some(o) = vouloir(&b, vie, &mut d, &x.prises) {
                if let Ordre::Choisir(n) = o { if let Some(k) = b.comptoir.as_ref().and_then(|c| c.choix.get(n)) { *x.prises.entry(k.genre()).or_default() += 1; } }
                *x.gestes.entry(geste(o)).or_default() += 1;
                b.ordonner(o);
            }
        }
        b.tic();
    }
    x.rescape = b.journal.iter().any(|l| l.1.starts_with("On t'a cru mort"));
    x.entier = b.w.personnes[moi].membres.iter().all(|&m| m == Moignon::Entier);
    if std::env::var("JOURNAL").is_ok_and(|g| g == format!("{vie:?}{graine}")) { for (t, l) in &b.journal { eprintln!("{}j{:02}h {l}", t / JOUR, t % JOUR * 24 / JOUR); } for o in &b.ordres { eprintln!("{} {:?}", o.0 as f64 / JOUR as f64, o.1); } }
    for (_, l) in &b.journal { x.impayes += l.contains("n'a plus de quoi te payer") as u32; x.payes += l.starts_with("On te donne ") as u32; x.sollicite += l.ends_with(" vient vers toi.") as u32; }
    x
}

fn mediane(mut v: Vec<f64>) -> f64 { v.sort_by(f64::total_cmp); v.get(v.len() / 2).copied().unwrap_or(f64::NAN) }

fn main() {
    let a: Vec<u64> = std::env::args().skip(1).filter_map(|x| x.parse().ok()).collect();
    let (n, jours) = (a.first().copied().unwrap_or(96), a.get(1).copied().unwrap_or(20));
    let (suivant, bilans) = (AtomicUsize::new(0), Mutex::new(vec![]));
    let fils = std::thread::available_parallelism().map_or(4, |n| n.get() * 2 / 3).max(1);
    std::thread::scope(|s| for _ in 0..fils { s.spawn(|| loop {
        let k = suivant.fetch_add(1, Ordering::Relaxed);
        if k >= n as usize * VIES.len() { break; }
        let x = jouer(VIES[k % VIES.len()], 100 + (k / VIES.len()) as u64, jours);
        bilans.lock().unwrap().push((k % VIES.len(), x));
    }); });
    let bilans = bilans.into_inner().unwrap();
    let mut ecarts: Vec<String> = vec![];
    println!("{n} parties de {jours} jours par façon de vivre\n");
    let jour = |t: u64| t as f64 / JOUR as f64;
    for (v, vie) in VIES.iter().enumerate() {
        let x: Vec<&Bilan> = bilans.iter().filter(|b| b.0 == v).map(|b| &b.1).collect();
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
        println!("  or, au jour 0, 5, 10, 20, dernier : {}", [0, 5, 10, 20, jours as usize - 1].map(|j| format!("{:.0}", mediane(x.iter().filter_map(|b| b.or.get(j)).map(|&o| o as f64).collect()))).join(", "));
        let (mut par, mut morts) = (BTreeMap::<&str, u32>::new(), BTreeMap::<&str, u32>::new());
        for b in &x { for (k, n) in &b.par { *par.entry(k).or_default() += n; } if let Some(m) = &b.mort { *morts.entry(m.1.split(" {").next().unwrap()).or_default() += 1; } }
        println!("  chutes : {par:?}\n  morts : {morts:?}\n");
    }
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
    let jamais: Vec<&str> = offres.iter().filter(|(k, (_, p))| *p == 0 && abordables.get(*k).is_some_and(|&n| n > 100)).map(|(k, _)| *k).collect();
    ecarts.extend(jamais.iter().map(|k| format!("{k} : à portée de bourse plus de cent fois, et personne n'en veut")));
    println!("== Vues plus de cent fois, prises jamais ou presque\n  {}", offres.iter().filter(|(_, (v, p))| *v > 100 && p * 200 < *v).map(|(k, _)| *k).collect::<Vec<_>>().join(", "));
    ecarts.extend(GESTES.iter().filter(|g| !gestes.contains_key(*g) && !JAMAIS.contains(g)).map(|g| format!("{g} : aucun robot ne donne cet ordre")));
    println!("== Écarts\n  {}", if ecarts.is_empty() { "aucun".into() } else { ecarts.join("\n  ") });
    if !ecarts.is_empty() && std::env::args().any(|a| a == "verifier") { std::process::exit(1); }
}
