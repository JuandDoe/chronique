//! Les pages à part : l'accueil, les records, les listes, celle qui a tout vu, les premiers, le générique, et la réponse, qu'il ne faut pas lire trop tôt.
//!
//! Repères : `accueil()`, `records()`, `temoin()`, `pires_journees()`, `les_folies()`, `les_premiers()`, `la_reponse()`, `generique()`, `la_terre_d_avant()` ; `FOLIES` dit ce qui n'aurait pas dû arriver.

use super::ames::*;
use super::avant::SorteAvant;
use super::dits::*;
use super::evts::{Eid, Genre, NULLE_PART};
use super::fiches::{ans, combien, page, Bloc, Fiche, PAGES};
use super::fiefs::{Titre, PERSONNE};
use super::loupe::Loupe;
use super::registre::Fin;
use super::savoirs::SAVOIRS;
use super::{etincelles::AFFAIRES, noms};
use std::cmp::Reverse;
use std::collections::{BTreeMap, BTreeSet};

/// Une ou deux par monde, jamais pour rien.
pub const FOLIES: [Genre; 31] = [
    Genre::Dragon, Genre::Coupe, Genre::DragonTue, Genre::Creux, Genre::Ressortis, Genre::PetiteFille, Genre::AnneesVolees, Genre::Hantise, Genre::DerniereVeuve, Genre::Verre, Genre::Mur, Genre::MurPasse, Genre::VerreArrete, Genre::VilleDesMages, Genre::DernierSort,
    Genre::Oubli, Genre::RoiDeVerre, Genre::ProcesDuMort, Genre::Poisson, Genre::Deesse, Genre::FinAnnoncee, Genre::Avril, Genre::Danse, Genre::Proces, Genre::Ile, Genre::IleCoule, Genre::RoiDesGueux, Genre::LacSouffle, Genre::VilleNoyee, Genre::Glace, Genre::FinDuMonde,
];

impl Loupe {
    fn les(&self, f: impl Fn(&super::evts::Evt) -> bool) -> Vec<Eid> { self.t.evts.iter().enumerate().filter(|x| f(x.1)).map(|x| x.0 as Eid).collect() }
    /// Les plus lourds d'abord.
    fn pires(&self, n: usize) -> Vec<Eid> { let t = &self.t; let mut v: Vec<(i64, Eid)> = (0..t.evts.len() as Eid).map(|e| (t.morts_de(e), e)).filter(|x| x.0 > 0).collect(); v.sort_unstable_by(|a, b| b.cmp(a)); v.truncate(n); v.into_iter().map(|x| x.1).collect() }
    fn sommaire(&self) -> Vec<String> { PAGES.iter().filter(|p| p.0 != "accueil" && p.0 != "masque" && (p.0 != "temoin" || !self.releve().temoins.is_empty())).map(|p| page(p.0)).collect() }

    pub(super) fn accueil(&self) -> Fiche {
        let t = &self.t;
        let gens = t.population();
        let nes = t.registre.suivant() as i64 - 1;
        let mut f = Fiche::new(match t.taille { super::Taille::Royaume => "Un royaume".to_string(), super::Taille::Continent => "Un continent".into(), super::Taille::Monde => "Un monde".into(), _ => format!("Un monde de {} × {} km", t.taille.largeur(), t.taille.hauteur()) }, format!("graine {}, {}", t.graine, ans(t.an() - 1)));
        f.fort(t.dire(0));
        f.dire(format!("{} plus tard, {} personnes ont vécu ici. {}", ans(t.an() - 1), milliers(nes), if gens == 0 { "Il ne reste personne.".into() } else { format!("{} vivent encore, dans {} lieux, sous {} maîtres.", milliers(gens as i64), milliers(t.lieux.iter().filter(|l| l.vivant()).count() as i64), milliers(t.souverains().count() as i64)) }));
        f.blocs.push(Bloc::Geste("film", 0, if t.an() == 1001 { "Regarder les mille ans" } else { "Regarder le film" }.into()));
        f.blocs.push(Bloc::Geste("feuilleton", self.episodes().len() as u32, "Lire le feuilleton".into()));
        f.blocs.push(Bloc::Geste("affiche", 0, "Ouvrir l’affiche à imprimer".into()));
        f.blocs.push(Bloc::Geste("mondes", 0, "Les mondes empilés".into()));
        f.blocs.push(Bloc::Geste("mondes", 1, "Le concours des mondes".into()));
        let pop: Vec<(Date, i64)> = t.annales.cliches.iter().map(|c| (c.date, c.gens.iter().map(|&x| x as i64).sum())).collect();
        f.blocs.push(Bloc::Courbe("Ceux qui vivaient".into(), pop));
        // Le pire, et sa plus petite cause.
        let mut pire: Vec<(i64, Eid, Eid)> = self.pires(60).into_iter().filter_map(|e| { let c = t.etincelle(e); (t.evts[c[0] as usize].genre == Genre::Querelle).then(|| (t.suites(c[0]).1, c[0], e)) }).collect();
        pire.sort_unstable_by(|a, b| b.cmp(a));
        if let Some(&(morts, c, _)) = pire.first() { f.fort(format!("{} morts pour {}.", milliers(morts), AFFAIRES[t.evts[c as usize].n[0] as usize % AFFAIRES.len()])); f.dire(self.renvoi(c)); }
        f.liste("À lire", self.sommaire());
        let mut g: Vec<Eid> = self.les(|x| x.poids >= 60);
        g.sort_by_key(|&e| (Reverse(t.evts[e as usize].poids), e));
        let mut vus: BTreeMap<Genre, u32> = BTreeMap::new();
        g.retain(|&e| { let n = vus.entry(t.evts[e as usize].genre).or_default(); *n += 1; *n <= 4 });
        g.truncate(26);
        f.fil("Les grandes dates", g.into_iter().map(|e| self.ligne(e)).collect());
        f
    }

    pub(super) fn pires_journees(&self) -> Fiche {
        let t = &self.t;
        let mut f = Fiche::new("Les pires journées", "les plus lourdes d'abord");
        for e in self.pires(20) {
            let (titre, quand) = (majuscule(&self.titre_de(e)), an(t.evts[e as usize].date).to_string());
            f.partie(&format!("⟦e{e}|{titre}⟧{}", if titre.contains(&quand) { String::new() } else { format!(", {quand}") }));
            f.dire(t.dire(e));
            let c = t.etincelle(e);
            if c.len() > 1 { let p = &t.evts[c[0] as usize]; f.dire(format!("Tout a commencé {} ans plus tôt : {}", milliers(((t.evts[e as usize].date - p.date) / 12) as i64), t.dire(c[0])).replace("0 ans plus tôt", "la même année")); }
        }
        f
    }

    pub(super) fn les_guerres(&self) -> Fiche {
        let t = &self.t;
        let mut v: Vec<usize> = (0..t.guerres.len()).collect();
        let morts = |g: usize| { let w = &t.guerres[g]; w.morts[0] + w.morts[1] + w.civils };
        v.sort_by_key(|&g| (Reverse(morts(g)), g));
        let mut f = Fiche::new("Les guerres", format!("{} en tout, les pires d'abord", milliers(v.len() as i64)));
        f.liste("", v.into_iter().take(80).map(|g| { let w = &t.guerres[g]; format!("{} : {}, {} morts{}", super::fiches::de_a(w.debut, w.fin), self.jg(g as u16), milliers(morts(g) as i64), if w.batailles == 0 { String::new() } else { format!(", {}", combien(w.batailles as i64, "bataille", "batailles")) }) }).collect());
        f
    }
    pub(super) fn les_batailles(&self) -> Fiche {
        let t = &self.t;
        let mut v: Vec<_> = t.batailles.iter().collect();
        v.sort_by_key(|b| (Reverse(b.camps[0].hommes + b.camps[1].hommes), b.evt));
        let mut f = Fiche::new("Les batailles", format!("{} en tout, les plus grandes d'abord", milliers(v.len() as i64)));
        f.liste("", v.into_iter().take(80).map(|b| format!("{} : ⟦e{}|{}⟧, {} hommes, {} morts", an(t.evts[b.evt as usize].date), b.evt, self.t.lieux[b.lieu as usize].nom, milliers((b.camps[0].hommes + b.camps[1].hommes) as i64), milliers(b.morts() as i64))).collect());
        f
    }
    pub(super) fn les_pays(&self) -> Fiche {
        let t = &self.t;
        let mut v: Vec<usize> = t.souverains().collect();
        v.sort_by_key(|&k| (Reverse(t.fiefs[k].gens), k));
        let mut f = Fiche::new("Les pays", format!("{} maîtres en {}", milliers(v.len() as i64), t.an()));
        f.liste("Ceux qui sont debout", v.into_iter().take(60).map(|k| format!("{} : {}", t.jf(k as u16), combien(t.fiefs[k].gens as i64, "personne", "personnes"))).collect());
        // Ceux qui ont été grands, et ne sont plus.
        let mut haut: BTreeMap<u16, (u32, Date)> = BTreeMap::new();
        for c in &t.annales.cliches { let v = t.terres_en(c.date); let mut n: BTreeMap<u16, u32> = BTreeMap::new(); for (l, &h) in v.iter().enumerate() { if h != NULLE_PART { *n.entry(h).or_default() += c.gens.get(l).copied().unwrap_or(0); } } for (h, n) in n { let x = haut.entry(h).or_default(); if n > x.0 { *x = (n, c.date); } } }
        let mut m: Vec<_> = haut.into_iter().filter(|(k, _)| !t.fiefs[*k as usize].souverain()).collect();
        m.sort_by_key(|x| (Reverse(x.1.0), x.0));
        f.liste("Ceux qui l'ont été", m.into_iter().take(60).map(|(k, (n, d))| format!("{} : {} en {}", t.jf_en(k, d), combien(n as i64, "personne", "personnes"), an(d))).collect());
        f
    }
    pub(super) fn les_villes(&self) -> Fiche {
        let t = &self.t;
        let mut v: Vec<usize> = (0..t.lieux.len()).filter(|&l| t.lieux[l].vivant()).collect();
        v.sort_by_key(|&l| (Reverse(t.lieux[l].ames.len()), l));
        let mut f = Fiche::new("Les villes", format!("{} lieux habités", milliers(v.len() as i64)));
        f.liste("Les plus grandes", v.iter().take(50).map(|&l| self.enseigne(l)).collect());
        let mut m: Vec<usize> = (0..t.lieux.len()).filter(|&l| !t.lieux[l].vivant()).collect();
        let n = m.len();
        m.sort_by_key(|&l| (Reverse(t.lieux[l].faste.0), l));
        f.liste(&format!("Celles qui n'y sont plus, {} en tout", milliers(n as i64)), m.iter().take(40).map(|&l| format!("{}, jusqu'à {} personnes, vide en {}", t.jl(l as u16), milliers(t.lieux[l].faste.0 as i64), an(t.lieux[l].mort.unwrap_or(t.date)))).collect());
        f
    }
    pub(super) fn les_folies(&self) -> Fiche {
        let v = self.les(|x| FOLIES.contains(&x.genre));
        let mut f = Fiche::new("Ce qui n'aurait pas dû arriver", format!("{} fois", v.len()));
        f.fil("", v.into_iter().map(|e| self.ligne(e)).collect());
        if self.t.folie.immortel.as_ref().is_some_and(|i| i.vies.len() > 1) { f.dire("Et une autre chose encore, que personne n'a remarquée. Une vieille femme dit avoir déjà vu quelqu'un. Un nom n'est sur aucun registre de naissance. Il faut chercher un peu."); }
        f
    }
    pub(super) fn les_savoirs(&self) -> Fiche {
        let t = &self.t;
        let mut f = Fiche::new("Ce qu'on a su, et oublié", "");
        let v = self.les(|x| matches!(x.genre, Genre::Savoir | Genre::SavoirPerdu));
        f.fil("", v.into_iter().map(|e| self.ligne(e)).collect());
        let jamais: Vec<String> = SAVOIRS.iter().enumerate().filter(|(k, _)| t.savoirs.trouves.get(*k).is_none_or(|x| x.is_none())).map(|(_, s)| majuscule(s.nom)).collect();
        f.liste("Ce que personne n'a encore trouvé", jamais);
        f
    }
    pub(super) fn les_cultes(&self) -> Fiche {
        let t = &self.t;
        let mut v: Vec<usize> = (0..t.foi.cultes.len()).collect();
        v.sort_by_key(|&c| (Reverse(t.foi.cultes[c].lieux), c));
        let mut f = Fiche::new("Ce qu'on a cru", "");
        f.liste("", v.into_iter().map(|c| { let x = &t.foi.cultes[c]; format!("{} : {}. {}.", self.jc(c as u8), super::foi::DOGMES[x.dogme as usize % super::foi::DOGMES.len()].0, combien(x.lieux as i64, "lieu", "lieux")) }).collect());
        f.fil("Ce qu'on s'est dit là-dessus", self.les(|x| matches!(x.genre, Genre::Schisme | Genre::Croisade | Genre::Deesse | Genre::VilleSainte | Genre::Conversion | Genre::Avril)).into_iter().map(|e| self.ligne(e)).collect());
        f
    }

    // ---------- Records ----------

    pub(super) fn records(&self) -> Fiche {
        let t = &self.t;
        let r = self.releve();
        let mut f = Fiche::new("Records", "");
        let mut v: Vec<String> = vec![];
        let le = |p: Aid| format!("{}, {}", t.jp(p), self.portrait(p));
        let max = |g: Genre, k: usize| t.evts.iter().enumerate().filter(|x| x.1.genre == g).max_by_key(|x| (x.1.n[k], Reverse(x.0))).map(|x| x.0 as Eid);
        if let Some(e) = self.pires(1).first() { v.push(format!("Le pire : {}, {} morts.", t.appeler(*e), milliers(t.morts_de(*e)))); }
        if let Some(b) = t.batailles.iter().max_by_key(|b| (b.camps[0].hommes + b.camps[1].hommes, Reverse(b.evt))) { v.push(format!("La plus grande bataille : ⟦e{}|{}⟧, {} hommes.", b.evt, t.lieux[b.lieu as usize].nom, milliers((b.camps[0].hommes + b.camps[1].hommes) as i64))); }
        if let Some(b) = t.batailles.iter().max_by_key(|b| (b.minutes, Reverse(b.evt))) { v.push(format!("La plus longue : ⟦e{}|{}⟧, {} minutes. La nuit les a séparés.", b.evt, t.lieux[b.lieu as usize].nom, b.minutes)); }
        if let Some(b) = t.batailles.iter().filter(|b| b.heros != 0).max_by_key(|b| (b.coups, Reverse(b.evt))) { v.push(format!("Celui qui en a tué le plus en un jour : {}, {}, à {}.", t.jp(b.heros), lettres(b.coups as i32), t.appeler(b.evt))); }
        if let Some((g, w)) = t.guerres.iter().enumerate().max_by_key(|(g, w)| (w.fin.unwrap_or(t.date) - w.debut, Reverse(*g))) { v.push(format!("La plus longue guerre : {}, {}.", self.jg(g as u16), ans((w.fin.unwrap_or(t.date) - w.debut) / 12))); }
        if let Some(&(a, p)) = r.doyens.first() { v.push(format!("Qui a vécu le plus vieux : {}. {}.", le(p), majuscule(&ans(a)))); }
        if let Some(&(n, p)) = r.meres.first() { v.push(format!("Le plus d'enfants : {}. {}.", le(p), majuscule(&lettres(n as i32)))); }
        if let Some(&(n, p)) = r.deuils.first() { v.push(format!("Qui en a enterré le plus : {}. {}.", le(p), majuscule(&lettres(n as i32)))); }
        // Régner.
        let mut regnes: Vec<(Date, Aid, u16, Date)> = vec![];
        for (k, x) in t.annales.par_terre.iter().enumerate() {
            let e: Vec<_> = x.iter().map(|&i| t.annales.pays[i as usize]).collect();
            let mut i = 0;
            while i < e.len() { let mut j = i; while j < e.len() && e[j].seigneur == e[i].seigneur { j += 1; } let fin = e.get(j).map_or(t.fiefs[k].mort.unwrap_or(t.date), |x| x.date); if e[i].seigneur != 0 && e[j - 1].titre >= Titre::Roi { regnes.push((fin - e[i].date, e[i].seigneur, k as u16, fin)); } i = j; }
        }
        regnes.sort_unstable_by_key(|r| (Reverse(r.0), r.1));
        if let Some(&(d, p, k, fin)) = regnes.first() { v.push(format!("Le plus long règne : {}, {} sur {}.", t.jp(p), ans(d / 12), t.jf_en(k, fin))); }
        if let Some(&(_, p, k, fin)) = regnes.iter().rev().find(|r| t.figures.get(&r.1).and_then(|q| q.mort).is_some_and(|m| m <= r.3)) { let q = &t.figures[&p]; let x = self.traces(p).find(|&e| t.evts[e as usize].genre == Genre::Heritage && t.evts[e as usize].qui[0] == p).map(|e| t.evts[e as usize].date); if let (Some(m), Some(x)) = (q.mort, x) { v.push(format!("Le plus court : {}, {} sur {}.", t.jp(p), combien((m - x).max(1) as i64, "mois", "mois"), t.jf_en(k, fin))); } }
        // Les villes.
        let compter = |g: Genre| { let mut n: BTreeMap<u16, i32> = BTreeMap::new(); for e in &t.evts { if e.genre == g && e.lieu != NULLE_PART { *n.entry(e.lieu).or_default() += 1; } } n };
        let (chutes, tenus) = (compter(Genre::Chute), compter(Genre::SiegeLeve));
        if let Some((&l, &n)) = chutes.iter().max_by_key(|x| (*x.1, Reverse(*x.0))) { v.push(format!("La plus prise : {}, {} fois.", t.jl(l), lettres(n))); }
        if let Some((&l, &n)) = tenus.iter().filter(|x| !chutes.contains_key(x.0)).max_by_key(|x| (*x.1, Reverse(*x.0))) { v.push(format!("Celle que personne n'a prise : {}, {}.", t.jl(l), combien(n as i64, "siège", "sièges"))); }
        if let Some(e) = max(Genre::Chute, 1) { v.push(format!("Le plus long siège : {}, {} jours.", t.jl(t.evts[e as usize].lieu), milliers(t.evts[e as usize].n[1] as i64))); }
        // Le village où il ne s'est rien passé.
        let calme = (0..t.lieux.len()).filter(|&l| t.lieux[l].vivant() && t.date - t.lieux[l].fonde > 300 * 12).min_by_key(|&l| (self.ici(l).iter().filter(|&&e| t.evts[e as usize].poids >= 9 && t.evts[e as usize].lieu as usize == l && t.evts[e as usize].genre != Genre::Fondation).count() as i32 * 1200 - (t.date - t.lieux[l].fonde) / 12, l));
        if let Some(l) = calme { v.push(format!("Celui où il ne s'est rien passé : {}, depuis {}. On n'en dira pas plus.", t.jl(l as u16), ans((t.date - t.lieux[l].fonde) / 12))); }
        if let Some(e) = max(Genre::Lettre, 0) { let x = &t.evts[e as usize]; v.push(format!("La lettre la plus lente : {} de retard. {}", ans(x.n[0] / 12), t.dire(e))); }
        if let Some(e) = max(Genre::Revenant, 0) { v.push(format!("Le retour le plus tardif : {}", t.dire(e))); }
        if let Some((m, x)) = t.maisons.iter().enumerate().max_by_key(|(m, x)| (x.eteinte.unwrap_or(t.date) - x.fonde, Reverse(*m))) { v.push(format!("La plus vieille famille : {}, {}{}.", self.jm(m as u16), ans((x.eteinte.unwrap_or(t.date) - x.fonde) / 12), if x.eteinte.is_some() { ", éteinte" } else { "" })); }
        if let Some(&(n, k)) = r.prenoms.first() { v.push(format!("Le prénom le plus donné : {}, {} fois.", noms::prenom(k), milliers(n as i64))); }
        f.liste("", v);
        // De quoi l'on meurt, siècle par siècle.
        f.partie("De quoi l'on est mort");
        let mut v = vec![];
        for (s, x) in r.fins.iter().enumerate() {
            let total: u64 = x.iter().map(|&n| n as u64).sum();
            if total < 1000 { continue; }
            let mut q: Vec<(u32, Fin)> = Fin::TOUTES.iter().filter(|f| f.violente()).map(|&f| (x[f as usize], f)).filter(|q| q.0 > 0).collect();
            q.sort_unstable_by(|a, b| b.cmp(a));
            v.push(format!("{} – {} : {} morts, dont {}.", s * 100 + 1, s * 100 + 100, milliers(total as i64), super::fiches::enumerer(&q.iter().take(3).map(|q| format!("{} {}", milliers(q.0 as i64), de_quoi(q.1))).collect::<Vec<_>>())));
        }
        f.blocs.push(Bloc::Liste(v));
        f
    }

    // ---------- Celle qui a tout vu ----------

    pub(super) fn temoin(&self) -> Option<Fiche> {
        let t = &self.t;
        let &(_, p) = self.releve().temoins.first()?;
        let v = self.vie(p)?;
        let (il, e) = if v.femme() { ("elle", "e") } else { ("il", "") };
        let mut f = Fiche::new(if v.femme() { "Celle qui a tout vu" } else { "Celui qui a tout vu" }, format!("{}, {}", t.nom(p), self.portrait(p)));
        (f.lieu, f.date) = (Some(v.lieu_ne), Some(v.mort as Date));
        f.fort(format!("{} est né{e} {} en {}, et {il} y est mort{e} {} ans plus tard. {} n'en est jamais parti{e}.", t.jp(p), t.a_l(v.lieu_ne), an(v.ne as Date), lettres(v.age(0)), majuscule(il)));
        f.dire(format!("Personne n'a écrit sur {}. Voici ce qui est passé devant sa porte.", if v.femme() { "elle" } else { "lui" }));
        // Le plus lourd d'abord, et jamais quatre fois la même chose : une vie ne se souvient pas de tous les sièges.
        let mut la: Vec<(i64, Eid)> = self.ici(v.lieu_ne as usize).iter().map(|&e| (e, &t.evts[e as usize])).filter(|(e, x)| x.lieu == v.lieu_ne && (v.ne as Date + 48..=v.mort as Date).contains(&x.date) && (x.poids >= 20 || t.morts_de(*e) > 30) && !matches!(x.genre, Genre::Titre | Genre::Regence | Genre::Guerre)).map(|(e, x)| (x.poids as i64 + (t.morts_de(e) / 12).min(120), e)).collect();
        la.sort_unstable_by_key(|x| (Reverse(x.0), x.1));
        let mut vus: BTreeMap<Genre, u32> = BTreeMap::new();
        la.retain(|x| { let n = vus.entry(t.evts[x.1 as usize].genre).or_default(); *n += 1; *n <= 3 });
        la.truncate(22);
        let mut w: Vec<(Date, String, i32)> = la.into_iter().map(|(_, e)| { let x = &t.evts[e as usize]; (x.date, format!("À {}. {}", ans((x.date - v.ne as Date) / 12), t.dire(e)), x.poids as i32) }).collect();
        w.push((v.mort as Date, format!("À {}, {}. C'était un jour comme un autre.", ans(v.age(0)), t.finit(&v)), 60));
        f.fil("", w);
        f.dire(format!("Sa page, comme celle de tout le monde : {}.", t.jp(p)));
        Some(f)
    }

    // ---------- Les premiers ----------

    pub(super) fn les_premiers(&self) -> Fiche {
        let t = &self.t;
        let r = self.releve();
        let mut f = Fiche::new("Les premiers", "ceux du bateau");
        let n = r.premiers.len() as i64;
        let (perdus, tous) = (r.premiers.iter().filter(|x| x.1 == 0).count() as i64, r.premiers.iter().filter(|x| x.1 >= 63).count() as i64);
        f.fort(format!("Ils étaient {} à descendre du bateau. {} n'ont plus personne. Les vivants viennent tous des autres.", milliers(n), majuscule(&combien(perdus, "d'entre eux", "d'entre eux")).replace("1 d'entre", "Un d'entre")));
        if tous > 0 { f.dire(format!("{} d'entre eux sont les ancêtres de tout le monde : du roi, du mendiant, et de celui qui a tué l'un pour nourrir l'autre.", majuscule(&milliers(tous)))); }
        if let Some(a) = r.ancetre { let v = self.vie(a).unwrap_or_default(); f.partie("De qui tout le monde descend"); f.dire(format!("{}, {}. Les {} vivants d'aujourd'hui descendent tous {}. {} n'en a rien su : {} a eu {} enfants, et c'est tout.", t.jp(a), self.portrait(a), milliers(r.vivants as i64), if v.femme() { "d'elle" } else { "de lui" }, if v.femme() { "Elle" } else { "Il" }, if v.femme() { "elle" } else { "il" }, lettres(v.enfants as i32))); }
        let mut v: Vec<_> = r.premiers.iter().filter(|x| x.1 > 0).collect();
        v.sort_by_key(|x| (Reverse(x.1), x.0));
        f.liste("Ceux dont il reste quelqu'un", v.iter().take(60).map(|x| format!("{}{}", t.jp(x.0), if x.1 >= 63 { ", de tout le monde".into() } else { format!(", d'une personne sur {}", (63 / x.1.max(1)).max(2)) })).collect());
        f.liste("Ceux dont il ne reste personne", r.premiers.iter().filter(|x| x.1 == 0).take(60).map(|x| { let v = self.vie(x.0).unwrap_or_default(); format!("{}, {}", t.jp(x.0), t.finit(&v)) }).collect());
        f
    }

    // ---------- La réponse ----------

    /// Celui qu'on a déjà vu. La page ne se propose nulle part : il faut avoir trouvé un de ses noms.
    pub(super) fn la_reponse(&self) -> Option<Fiche> {
        let t = &self.t;
        let i = t.folie.immortel.as_ref().filter(|i| i.vies.len() > 1)?;
        let mut f = Fiche::new("La réponse", "à ne lire qu'après avoir cherché");
        let il = if i.femme { "elle" } else { "il" };
        f.fort(format!("{} vies, une seule personne.", majuscule(&lettres(i.vies.len() as i32))));
        f.liste("Ses noms", i.vies.iter().map(|m| format!("{}, {}, de {} à {}.{}", t.jp(m.qui), t.a_l(m.lieu), an(m.de), m.a.map_or("maintenant".into(), |a| an(a).to_string()), if m.tue { format!(" On l'a tué{}. {} est revenu{}.", if i.femme { "e" } else { "" }, majuscule(il), if i.femme { "e" } else { "" }) } else { String::new() })).collect());
        f.fil("Ce qu'on ne savait pas", i.faits.iter().map(|&e| self.ligne(e)).collect());
        f.dire(format!("Ce qu'{il} voulait, le registre ne le dit pas."));
        Some(f)
    }
    /// Est-ce un de ses noms ?
    pub fn est_un_masque(&self, p: Aid) -> bool { self.t.folie.immortel.as_ref().is_some_and(|i| i.vies.len() > 1 && i.vies.iter().any(|m| m.qui == p)) }

    // ---------- Le générique ----------

    pub(super) fn generique(&self) -> Fiche {
        let t = &self.t;
        let r = self.releve();
        let mut f = Fiche::new("Générique", "dans l'ordre d'apparition");
        // Ceux que l'histoire a le plus nommés, chacun dans son rôle.
        let mut n: BTreeMap<Aid, i32> = BTreeMap::new();
        for e in &t.evts { for p in e.qui { if p != 0 && e.poids >= 14 { *n.entry(p).or_default() += e.poids as i32; } } }
        let mut v: Vec<(i32, Aid)> = n.into_iter().map(|(p, n)| (n, p)).collect();
        v.sort_unstable_by(|a, b| b.cmp(a));
        v.truncate(70);
        v.sort_unstable_by_key(|x| x.1);
        let mut vus = BTreeSet::new();
        f.liste("Avec", v.iter().filter(|x| vus.insert(x.1)).map(|&(_, p)| { let q = t.figures.get(&p); let role = match q { Some(q) if q.fief != PERSONNE && q.titre >= Titre::Comte => format!("{} {}", q.titre.dire(q.femme), clair(&t.de_l(t.fiefs[q.fief as usize].siege))), _ => self.portrait(p) }; format!("{}, {role}", t.jp(p)) }).collect());
        let mut petits: Vec<String> = vec![];
        for (g, dit) in [(Genre::Querelle, "La vache, la borne et la barque"), (Genre::Prophete, "L'homme qui l'avait dit"), (Genre::Coupable, "Celui qu'on a pendu à la place"), (Genre::Epargnee, "Le village où elle n'est pas passée"), (Genre::DerniereVeuve, "La dernière veuve"), (Genre::PetiteFille, "La petite-fille")] {
            if let Some(e) = self.les(|x| x.genre == g && x.qui[0] != 0).into_iter().max_by_key(|&e| (t.suites(e).1.min(1 << 40), Reverse(e))) { petits.push(format!("{dit} : {}", t.jp(t.evts[e as usize].qui[0]))); }
        }
        f.liste("Petits rôles", petits);
        let mut b: Vec<_> = t.batailles.iter().filter(|b| b.heros != 0).collect();
        b.sort_by_key(|b| (Reverse(b.coups), b.evt));
        f.liste("Cascades", b.iter().take(8).map(|b| t.jp(b.heros)).collect());
        f.liste("Mauvais temps", self.les(|x| matches!(x.genre, Genre::Eruption | Genre::GrandHiver | Genre::Vague | Genre::Tremblement) && x.poids >= 44).into_iter().take(10).map(|e| majuscule(&self.titre_de(e))).collect());
        f.partie("Figuration");
        let nes = t.registre.suivant() as i64 - 1;
        f.fort(format!("{} personnes. Chacune avait un nom, une mère, et une raison de se lever.", milliers(nes)));
        f.dire(format!("{} sont mortes pendant le tournage. {} n'ont pas passé le berceau, et figurent quand même.", milliers(t.registre.morts as i64), milliers(t.registre.fins[Fin::Berceau as usize] as i64)));
        if let Some(a) = r.ancetre { f.dire(format!("Et {}, de qui tout le monde descend.", t.jp(a))); }
        if t.folie.immortel.as_ref().is_some_and(|i| i.vies.len() > 1) { f.dire("Quelqu'un apparaît plusieurs fois, sous plusieurs noms. Ce n'est pas une erreur."); }
        f.dire(format!("Le reste est vrai. Relancez la graine {}, et ils recommenceront.", t.graine));
        f
    }

    // ---------- La terre d'avant ----------

    /// Le peuple qui marchait ici avant le débarquement, le jour où son monde s'est éteint, et ce qu'on voit encore de lui.
    pub(super) fn la_terre_d_avant(&self) -> Fiche {
        let a = &self.t.avant;
        let chute = (DEBARQUEMENT - a.chute) / 12;
        let mut f = Fiche::new("La terre d'avant", format!("un monde éteint {} avant le débarquement", ans(chute)));
        f.fort(format!("Avant que les bateaux n'arrivent, {} marchaient sur cette terre. La chronique date la fin de leur monde à {} avant le débarquement.", a.peuple, ans(chute)));
        f.dire(format!(
            "Les arrivants ne savaient ni qui ils étaient ni comment appeler ces ruines. La chronique ne connaît pas toute leur civilisation : elle leur prête un nom, date leur chute et nomme les {} ci-dessous ; ces noms ne sont pas un savoir retrouvé chez les arrivants.",
            combien(a.sites.len() as i64, "site", "sites"),
        ));
        let sorte = |s: SorteAvant| match s { SorteAvant::Ruine => "des ruines", SorteAvant::Enceinte => "une enceinte", SorteAvant::Tombeau => "un tombeau", SorteAvant::Voie => "une voie" };
        f.liste("Ce qu'on voit encore", a.sites.iter().map(|s| format!("{} : {}", s.nom, sorte(s.sorte))).collect());
        f
    }
}

/// « de faim », « à la guerre ».
fn de_quoi(f: Fin) -> &'static str {
    match f {
        Fin::Faim => "de faim", Fin::Froid => "de froid", Fin::Guerre | Fin::Fuite => "à la guerre", Fin::Noye => "noyés", Fin::Siege => "pendant un siège", Fin::Sac => "dans un sac", Fin::Peste => "de la peste", Fin::Feu => "dans le feu", Fin::Eau => "dans les crues", Fin::Terre => "sous les décombres",
        Fin::Cendre => "sous la cendre", Fin::Meurtre => "assassinés", Fin::Supplice => "sur l'échafaud", Fin::Soif => "de soif", Fin::Danse => "d'avoir dansé", Fin::Souffle => "dans leur sommeil", Fin::Magie => "d'un sort", Fin::Dragon => "brûlés par le dragon", Fin::Route => "sur la route", Fin::Mine => "au fond", Fin::Disparu => "on ne sait où", _ => "autrement",
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};

    /// La page de la terre d'avant : la dernière des pages à part, sans décaler les autres, au sommaire, et ce qu'elle dit.
    #[test]
    fn la_terre_d_avant_a_sa_page_au_sommaire() {
        let mut t = Terre::creer(9, Taille::Royaume, None).unwrap();
        for _ in 0..12 { t.passer_un_an(); }
        let w = Loupe::new(t);
        assert_eq!(PAGES.len(), 16);
        assert_eq!(PAGES[15], ("avant", "La terre d'avant"));
        assert_eq!(PAGES[14].0, "generique");
        assert_eq!(page("avant"), "⟦x15|La terre d'avant⟧");
        // Sa branche répond, comme le navigateur et le coffre le demandent.
        let f = w.page_a_part("avant").unwrap();
        assert_eq!(f.titre, "La terre d'avant");
        assert_eq!(w.fiche('x', 15).unwrap().titre, "La terre d'avant");
        // Elle est au sommaire de l'accueil.
        assert!(w.sommaire().contains(&page("avant")));
        // Elle nomme le peuple, date la chute en années avant le débarquement, et liste les sites.
        let a = &w.t.avant;
        assert!(a.chute < DEBARQUEMENT);
        let j = f.json();
        assert!(j.contains(&a.peuple), "{}", a.peuple);
        assert!(j.contains(&ans((DEBARQUEMENT - a.chute) / 12)));
        assert!(!a.sites.is_empty());
        for s in &a.sites { assert!(j.contains(&s.nom), "{}", s.nom); }
    }
}
