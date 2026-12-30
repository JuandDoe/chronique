//! Un lieu, raconté comme une personne : quelqu'un l'a mis au monde, il a grandi, on l'a blessé, il a son caractère et ses cicatrices, et un jour il ne reste personne.
//!
//! Repères : `fiche_du_lieu()` ; `blessures()` et `humeur()` lisent ce qui s'y est passé, `cicatrice()` dit ce qu'il en reste à voir.

use super::ames::*;
use super::dits::*;
use super::evts::{Eid, Genre, NULLE_PART, RIEN};
use super::fiches::{ans, combien, enumerer, Bloc, Fiche};
use super::fiefs::{Titre, PERSONNE};
use super::lieux::Pourquoi;
use super::loupe::Loupe;
use super::noms;
use super::savoirs::SAVOIRS;
use super::villes::OEUVRES;
use std::cmp::Reverse;

impl Loupe {
    /// Ce qu'on en dit en deux mots : « ville », « bourg », « village mort ».
    pub fn genre_de_lieu(&self, l: usize) -> &'static str {
        let x = &self.t.lieux[l];
        let n = if x.vivant() { x.ames.len() as u32 } else { x.faste.0 };
        match (x.vivant(), n) { (true, 12_000..) => "cité", (true, 3_000..) => "ville", (true, 900..) => "bourg", (true, _) => "village", (false, 3_000..) => "ville morte", (false, _) => "village mort" }
    }

    /// Ce qu'on lui a fait.
    fn blessures(&self, l: usize) -> Vec<Eid> {
        let t = &self.t;
        self.ici(l).iter().copied().filter(|&e| { let x = &t.evts[e as usize]; x.lieu as usize == l && matches!(x.genre, Genre::Sac | Genre::Incendie | Genre::DigueRompue | Genre::Tremblement | Genre::Eruption | Genre::Vague | Genre::LacSouffle | Genre::Deportation | Genre::Assaut | Genre::Bouches | Genre::VouteTombee | Genre::Raid | Genre::DernierSort) && t.morts_de(e) + matches!(x.genre, Genre::Deportation) as i64 * x.n[0] as i64 > 20 }).collect()
    }
    /// Ce qu'on montre aux enfants, des siècles après.
    fn cicatrice(&self, e: Eid) -> String {
        let x = &self.t.evts[e as usize];
        let k = (super::des::brasser(self.cle_evt(e) ^ self.t.graine) % 3) as usize;
        match x.genre {
            Genre::Sac => ["Une porte est restée noire. On la repeint, et cela revient.", "Il y a une rue où l'on ne chante pas.", "On compte les maisons en sautant un numéro."][k],
            Genre::Incendie => ["Les maisons d'en bas sont plus neuves que celles d'en haut.", "On sonne encore la cloche à l'heure où le feu a pris.", "Sous les pavés, la terre est grise."][k],
            Genre::DigueRompue => ["Une marque sur le mur de l'église dit jusqu'où c'est monté.", "Personne ne dort au rez-de-chaussée.", "Les vieux regardent la rivière avant de regarder le ciel."][k],
            Genre::Tremblement => ["Les murs penchent tous du même côté.", "On ne bâtit plus d'étage.", "La grande rue fait un pas de côté, sans raison."][k],
            Genre::Eruption => ["La terre est noire, et elle donne trois fois plus.", "On a cessé de regarder la montagne.", "En creusant une cave, on trouve des toits."][k],
            Genre::Vague => ["Le port est à une lieue de l'ancien port.", "Il y a un bateau dans un champ. On l'a laissé.", "Les cloches sont en haut de la colline."][k],
            Genre::Deportation => ["Un quartier entier porte le nom d'une ville qui n'existe plus.", "Des clés pendent aux portes, pour des gens partis il y a longtemps.", "On garde une place à table, sans savoir pour qui."][k],
            Genre::Bouches => "On ne ferme jamais la petite porte. C'est la règle, et personne n'explique.",
            Genre::VouteTombee => "Il y a un grand chœur, et le ciel dedans.",
            Genre::DernierSort => "Rien ne pousse au milieu de la place.",
            Genre::Raid => "Des tuiles ont fondu.",
            Genre::LacSouffle => "On n'allume pas de feu près de l'eau.",
            _ => "On a remis les pierres, pas dans le même ordre.",
        }.into()
    }
    /// Son caractère : ce qui lui arrive plus souvent qu'aux autres.
    fn humeur(&self, l: usize) -> Vec<String> {
        let t = &self.t;
        let n = |g: Genre| self.ici(l).iter().filter(|&&e| { let x = &t.evts[e as usize]; x.genre == g && x.lieu as usize == l }).count() as i32;
        let mut v = vec![];
        let (emeutes, portes) = (n(Genre::Emeute), n(Genre::Trahison));
        if emeutes > 1 { v.push(format!("Elle a mauvais caractère : {} émeutes pour du pain.", lettres(emeutes))); }
        if portes > 1 { v.push(format!("{} fois, quelqu'un de chez elle a ouvert la porte à l'ennemi. On ne lui confie plus de clé.", majuscule(&lettres(portes)))); }
        let tenus = self.ici(l).iter().filter(|&&e| t.evts[e as usize].genre == Genre::SiegeLeve).count() as i32;
        if tenus > 2 { v.push(format!("Elle est têtue : {} armées sont reparties sans être entrées.", lettres(tenus))); }
        if n(Genre::Danse) > 0 { v.push("Un été, elle a dansé jusqu'à en mourir.".into()); }
        if n(Genre::Prophete) + n(Genre::Culte) > 1 { v.push("Elle croit facilement ce qu'on lui dit sur une place.".into()); }
        if t.lieux[l].livres { v.push("Elle lit. On la dit prétentieuse.".into()); }
        v
    }
    /// Ceux qui l'ont tenue, et combien de temps.
    fn maitres(&self, l: usize) -> Vec<(Date, Date, u16)> {
        let t = &self.t;
        let mut v: Vec<(Date, Date, u16)> = vec![];
        for &(d, _, f) in t.annales.terres.iter().filter(|x| x.1 as usize == l) { if let Some(q) = v.last_mut() { q.1 = d; } v.push((d, t.lieux[l].mort.unwrap_or(Date::MAX), f)); }
        v.retain(|x| x.2 != NULLE_PART && x.1 > x.0);
        // Revenu au même : c'est le même.
        let mut r: Vec<(Date, Date, u16)> = vec![];
        for x in v { match r.last_mut() { Some(q) if q.2 == x.2 => q.1 = x.1, _ => r.push(x) } }
        r
    }

    pub(super) fn fiche_du_lieu(&self, l: usize) -> Fiche {
        let t = &self.t;
        let x = &t.lieux[l];
        let vit = x.vivant();
        let n = x.ames.len();
        let mut f = Fiche::new(x.nom.clone(), match x.mort { Some(m) => format!("{}, {} – {}", self.genre_de_lieu(l), an(x.fonde), an(m)), None => format!("{} de {} personnes, {} ans", self.genre_de_lieu(l), milliers(n as i64), milliers(((t.date - x.fonde) / 12) as i64)) });
        (f.lieu, f.date) = (Some(l as u16), x.mort.map(|m| m - 6));
        // Naître.
        if let Some(&e) = self.ici(l).iter().find(|&&e| { let y = &t.evts[e as usize]; matches!(y.genre, Genre::Fondation | Genre::Debarquement) && y.lieu as usize == l }) { f.fort(format!("Née en {}. {}", an(x.fonde), t.dire(e))); }
        if let Some(nom) = &x.avant { f.dire(format!("Elle s'appelait autrement, avant l'année où l'on a tout oublié : {nom}. Personne là-bas ne le sait.")); }
        if let Pourquoi::Souvenir(e) = x.pourquoi { f.dire(format!("Son nom vient de ce qui s'est passé là : {}.", t.appeler(e))); }
        let mere = (x.mere != NULLE_PART).then_some(x.mere as usize);
        let filles: Vec<usize> = (0..t.lieux.len()).filter(|&k| t.lieux[k].mere as usize == l && k != l).collect();
        f.faits(vec![("Sa mère", mere.map_or(String::new(), |m| t.jl(m as u16))),
            ("Ses filles", if filles.is_empty() { String::new() } else { let mortes = filles.iter().filter(|&&k| !t.lieux[k].vivant()).count(); format!("{}{}", enumerer(&filles.iter().take(6).map(|&k| t.jl(k as u16)).chain((filles.len() > 6).then(|| format!("{} autres", filles.len() - 6))).collect::<Vec<_>>()), if mortes > 0 { format!(" ; {} mort{}", lettres(mortes as i32), if mortes > 1 { "es" } else { "e" }) } else { String::new() }) }),
            ("Peuple", self.ju(x.peuple)), ("On y croit", if t.foi.cultes.is_empty() { String::new() } else { self.jc(x.culte) }),
            ("Elle obéit", if vit && x.fief != PERSONNE { let h = t.fiefs[x.fief as usize].tete; if h == x.fief { t.jf(h) } else { format!("{}, qui obéit {}", t.jf(x.fief), a_f(&t.jf(h))) } } else { String::new() }),
            ("Remparts", if x.murs >= 60 { "hauts, et on y dort bien".into() } else if x.murs >= 12 { "de quoi faire hésiter".into() } else { String::new() })]);
        // Grandir.
        let courbe: Vec<(Date, i64)> = t.annales.cliches.iter().filter(|c| c.date >= x.fonde && x.mort.is_none_or(|m| c.date <= m + 120)).map(|c| (c.date, c.gens.get(l).copied().unwrap_or(0) as i64)).collect();
        if courbe.len() > 2 { f.blocs.push(Bloc::Courbe("Ceux qui y vivaient".into(), courbe.clone())); }
        let mut grandir = vec![];
        let a = |d: Date| (d - x.fonde) / 12;
        for (seuil, dit) in [(1000i64, "mille habitants : on ne se connaît plus tous"), (5000, "cinq mille : il faut faire venir le pain"), (15_000, "quinze mille : la nuit, il y a encore de la lumière"), (30_000, "trente mille : des gens y naissent et y meurent sans avoir vu un champ")] { if let Some(c) = courbe.iter().find(|c| c.1 >= seuil) { grandir.push(format!("À {} ans, elle a {dit}.", milliers(a(c.0) as i64))); } }
        // Le pire, entre deux comptes.
        if let Some((d, avant, apres)) = courbe.windows(2).filter(|w| w[0].1 > 200).map(|w| (w[1].0, w[0].1, w[1].1)).min_by_key(|w| w.2 * 1000 / w.1) { if apres * 100 < avant * 72 { let quoi = self.pire_entre(l, d - 120, d); grandir.push(format!("Entre {} et {}, elle perd {} personnes sur cent{}.", an(d) - 10, an(d), 100 - apres * 100 / avant.max(1), quoi.map_or(String::new(), |e| format!(" : {}", t.appeler(e))))); } }
        if let Some(h) = courbe.iter().max_by_key(|c| c.1).filter(|h| vit && h.1 > n as i64 * 2 && h.1 > 300) { grandir.push(format!("Elle a été deux fois plus grande : {} personnes en {}. Les rues sont restées trop larges.", milliers(h.1), an(h.0))); }
        f.liste("Grandir", grandir);
        // Être blessée.
        let b = self.blessures(l);
        if !b.is_empty() {
            let mut g = b.clone();
            g.sort_by_key(|&e| (Reverse(t.morts_de(e)), e));
            f.partie("Ses cicatrices");
            f.blocs.push(Bloc::Liste(g.iter().take(5).map(|&e| format!("{}, {} morts. {}", majuscule_jeton(&t.appeler(e)), milliers(t.morts_de(e).max(t.evts[e as usize].n[0] as i64)), self.cicatrice(e))).collect()));
        }
        f.liste("Son caractère", self.humeur(l));
        // Ce dont elle est fière.
        let mut fierte: Vec<String> = t.chantiers.iter().filter(|c| c.lieu as usize == l).map(|c| match c.fini { Some(d) => format!("{}, fini en {} après {} ans.", majuscule(OEUVRES[c.quoi as usize % OEUVRES.len()]), an(d), milliers(((d - t.evts[c.evt as usize].date) / 12) as i64)), None => format!("{}. On y travaille depuis {}, et {} maîtres sont morts avant d'en voir la fin.", majuscule(OEUVRES[c.quoi as usize % OEUVRES.len()]), an(t.evts[c.evt as usize].date), lettres(c.maitres.len() as i32)) }).collect();
        for &e in self.ici(l) { let y = &t.evts[e as usize]; if y.lieu as usize == l { match y.genre { Genre::Savoir if y.n[1] == 0 => fierte.push(format!("C'est là qu'on a trouvé {}, en {}.", SAVOIRS[y.n[0] as usize % SAVOIRS.len()].nom, an(y.date))), Genre::Charte => fierte.push(format!("Depuis {}, elle n'est à personne. Elle s'est payée elle-même.", an(y.date))), Genre::Sainte | Genre::VilleSainte | Genre::Banque => fierte.push(t.dire(e)), _ => {} } } }
        f.liste("Ce dont elle est fière", fierte);
        // Ses maîtres.
        let m = self.maitres(l);
        if !m.is_empty() { f.liste(&format!("Elle a changé de maître {}", if m.len() == 1 { "une fois".into() } else { format!("{} fois", lettres(m.len() as i32)) }), m.iter().rev().take(14).map(|&(a, b, k)| format!("{} : {}", super::fiches::de_a(a, Some(b).filter(|&b| b < Date::MAX)), t.jf_en(k, b.min(t.date)))).collect()); }
        // Ses enfants connus.
        let mut g: Vec<_> = self.releve().figures_nees[l].iter().collect();
        g.sort_by_cached_key(|&&(p, v)| {
            let q = &t.figures[&p];
            (Reverse(q.titre as i32 * 20 + (genie(v.etoile) - 900).max(0) / 5 + q.surnom.is_some() as i32 * 15 + self.traces(p).count().min(20) as i32), p)
        });
        f.liste("Ceux qui y sont nés", g.into_iter().take(12).map(|&(p, v)| {
            let portrait = if v.vit() { self.portrait(p) } else { self.portrait_su(&v) };
            format!("{}, {portrait}", t.jp(p))
        }).collect());
        // Les noms sur la pierre.
        if let Some(p) = t.memoire.pierres.iter().filter(|p| p.lieu as usize == l).max_by_key(|p| p.noms.len()) { f.partie("La pierre"); f.dire(format!("{} noms, gravés en {} après {}.", milliers(p.noms.len() as i64), an(t.evts[p.deuil as usize].date), t.evts[p.deuil as usize].pourquoi().next().map_or("la guerre".into(), |e| t.appeler(e)))); f.dire(p.noms.iter().take(30).map(|n| format!("⟦p{}|{} {}⟧", n.0, noms::prenom(n.1), noms::famille(n.2, false))).collect::<Vec<_>>().join(", ")); }
        f.blocs.push(Bloc::Geste("rue", l as u32, if vit { "Entrer dans les maisons".into() } else { "Y retourner, du temps où l'on y vivait".into() }));
        f.blocs.push(Bloc::Geste("croire", l as u32, if vit { "Voir le monde comme on le croit ici".into() } else { "Voir le monde comme on l'y croyait".into() }));
        let mut v: Vec<Eid> = self.ici(l).iter().copied().filter(|&e| { let y = &t.evts[e as usize]; y.poids >= 12 && !matches!(y.genre, Genre::Fondation | Genre::Soumission) || y.lieu as usize == l && y.genre == Genre::Abandon }).collect();
        v.sort_by_key(|&e| (Reverse(t.evts[e as usize].poids as i64 + t.morts_de(e).min(2000) / 40 - (t.evts[e as usize].lieu as usize != l) as i64 * 14), e));
        v.truncate(40);
        f.fil("Son histoire", v.into_iter().map(|e| self.ligne(e)).collect());
        f
    }
    /// Le pire qui soit arrivé là entre deux dates.
    fn pire_entre(&self, l: usize, a: Date, b: Date) -> Option<Eid> {
        let t = &self.t;
        let peste = t.annales.touches.iter().filter(|x| x.lieu as usize == l && (a..=b).contains(&x.date)).map(|x| (x.morts as i64, x.evt)).fold(std::collections::BTreeMap::new(), |mut m: std::collections::BTreeMap<Eid, i64>, (n, e)| { *m.entry(e).or_default() += n; m }).into_iter().max_by_key(|x| x.1);
        let autre = self.ici(l).iter().copied().filter(|&e| { let y = &t.evts[e as usize]; y.lieu as usize == l && (a..=b).contains(&y.date) }).map(|e| (e, t.morts_de(e).max(if t.evts[e as usize].genre == Genre::Deportation { t.evts[e as usize].n[0] as i64 } else { 0 }))).max_by_key(|x| x.1);
        [peste, autre].into_iter().flatten().filter(|x| x.1 > 30 && x.0 != RIEN).max_by_key(|x| x.1).map(|x| x.0)
    }
    /// Le nombre de gens et le seigneur, en une ligne, pour les listes.
    pub fn enseigne(&self, l: usize) -> String { let x = &self.t.lieux[l]; format!("{}, {}", self.t.jl(l as u16), if x.vivant() { combien(x.ames.len() as i64, "personne", "personnes") } else { format!("{}, {}", self.genre_de_lieu(l), ans((x.mort.unwrap_or(0) - x.fonde) / 12)) }) }
    pub fn a_un_roi(&self, l: usize) -> bool { let f = self.t.lieux[l].fief; f != PERSONNE && self.t.fiefs[self.t.fiefs[f as usize].tete as usize].titre >= Titre::Roi }
}

/// « au royaume d'Orval », « à la ville libre d'Orval ».
fn a_f(jeton: &str) -> String { match jeton.split_once("|le ") { Some((a, b)) => format!("au {a}|{b}"), None => format!("à {jeton}") } }
/// Une majuscule à l'intérieur du jeton.
pub fn majuscule_jeton(s: &str) -> String { match (s.starts_with('⟦'), s.split_once('|')) { (true, Some((a, b))) => format!("{a}|{}", majuscule(b)), _ => majuscule(s) } }
