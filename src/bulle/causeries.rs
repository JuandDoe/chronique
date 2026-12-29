//! Ce que les habitants se disent entre eux, et qu'on surprend en passant. Rien n'est inventé : tout ce qui se dit est arrivé.
//!
//! Repères : Ce que les habitants se disent près du joueur (`Causerie`, `de_quoi_parler()`) : tout vient d'un fait du monde, `public()` dit lesquels ne trahissent personne ; un bruit s'y apprend par `apprendre()`, comme ailleurs.

use super::*;
use crate::sim::nouvelles::public;

/// Jusqu'où porte une voix ordinaire, et à combien se tiennent deux personnes qui se parlent.
const OUIE: i32 = 900;
const FACE: i32 = 260;
/// Le temps d'une réplique.
const REPLIQUE: u64 = 4 * TICS_PAR_SECONDE;

/// Deux personnes qui parlent.
#[derive(Clone, Debug)]
pub struct Causerie {
    pub qui: [Pid; 2],
    /// Laquelle des deux, et quoi.
    mots: Vec<(usize, String)>,
    dits: usize,
    prochain: u64,
    /// Ce qui passe d'une bouche à l'autre.
    bruit: Option<Cid>,
    /// C'est de nous qu'on parle.
    de_nous: bool,
}

/// Un échange possible : les répliques, le bruit qu'il répand, et s'il porte sur nous.
struct Propos { sorte: Sorte, mots: Vec<(usize, String)>, bruit: Option<Cid>, de_nous: bool }
impl Propos {
    /// Ce qui fait que c'est la même chose, même dite autrement.
    fn cle(&self) -> String {
        let t = &self.mots[(self.sorte == Sorte::Mort) as usize].1;
        t.split_once(". ").filter(|x| x.0.len() > 14).map_or(t.as_str(), |x| x.0).to_string()
    }
}
fn propos(sorte: Sorte, mots: Vec<(usize, String)>) -> Propos { Propos { sorte, mots, bruit: None, de_nous: false } }

/// De quoi l'on parle. On ne reprend pas ce qu'on vient d'entendre à côté.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Sorte { Rancune, Mort, Bruit, Nous, Nouvelle, Manque, Guerre, Brouille, Eloge, Ami, Enfant, Amour, Temps }


impl Bulle {
    /// Une fois par seconde : la suite de ce qui se dit, ou le début d'autre chose.
    pub(super) fn causer(&mut self) {
        if !self.tic.is_multiple_of(TICS_PAR_SECONDE) { return; }
        let ecoute = self.route.is_none() && self.captif.is_none() && self.comptoir.is_none() && (self.temoin || self.w.vivant(self.moi));
        let Some(i) = self.oreille().filter(|_| ecoute) else { self.causerie = None; return };
        let Some(mut c) = self.causerie.take() else { return self.engager_une_causerie(i) };
        // On s'éloigne, on se bat, on est appelé ailleurs : la phrase reste en l'air.
        let Some([a, b]) = self.face_a_face(c.qui) else { return };
        if self.ecart(a, self.ou(i)) > OUIE + 200 { return; }
        // Une réponse qu'on nous fait passe avant.
        if self.parole.as_ref().is_some_and(|p| self.tic - p.2 < REPLIQUE && !c.qui.contains(&p.0)) { return; }
        if c.de_nous && !self.temoin && [a, b].iter().any(|&k| self.ecart(k, self.ou(i)) < 330) {
            self.parole = Some((c.qui[0], "« … » Ils se taisent en te voyant approcher.".into(), self.tic));
            return;
        }
        if self.tic < c.prochain { self.causerie = Some(c); return; }
        if let Some((k, t)) = c.mots.get(c.dits).cloned() {
            self.parole = Some((c.qui[k], t, self.tic));
            // Ils ne s'en vont pas au milieu d'une phrase.
            for k in [a, b] { self.corps[k].pause = self.corps[k].pause.max(self.tic + REPLIQUE + TICS_PAR_SECONDE); }
            c.dits += 1;
            c.prochain = self.tic + REPLIQUE;
            self.causerie = Some(c);
            return;
        }
        // Le dernier mot est dit : celui qui écoutait sait, et nous aussi.
        if let Some(r) = c.bruit {
            self.w.apprendre(c.qui[1], r, Some(c.qui[0]));
            if !self.temoin && !self.w.personnes[self.moi].croyances.contains_key(&r) {
                self.w.apprendre(self.moi, r, Some(c.qui[0]));
                let t = format!("Tu as entendu, sans le vouloir, ce que {} disait à {}.", self.w.nom(c.qui[0]), self.w.nom(c.qui[1]));
                self.noter(t);
            }
        }
        self.silence = self.tic + self.alea.entre(6, 18) as u64 * TICS_PAR_SECONDE;
    }

    /// Les deux corps, s'ils sont encore l'un devant l'autre et tranquilles.
    fn face_a_face(&self, qui: [Pid; 2]) -> Option<[usize; 2]> {
        let v = [self.indice(qui[0])?, self.indice(qui[1])?];
        let la = v.iter().all(|&k| self.tranquille(k) && !self.corps[k].occupe() && self.corps[k].chemin.is_empty() && !matches!(self.corps[k].fait, Fait::Dort | Fait::SeBat | Fait::Fuit | Fait::SeRemet));
        (la && self.corps[v[0]].dedans == self.corps[v[1]].dedans && self.ecart(v[0], self.ou(v[1])) <= FACE).then_some(v)
    }

    fn engager_une_causerie(&mut self, i: usize) {
        // La nuit, on rentre : deux bavards y passeraient jusqu'au matin.
        if !(6..22).contains(&self.heure().0) || self.tic < self.silence || self.parole.as_ref().is_some_and(|p| self.tic - p.2 < 7 * TICS_PAR_SECONDE) { return; }
        let ici = self.ou(i);
        let mut la: Vec<(i32, usize)> = (0..self.corps.len()).filter(|&k| (k != i || self.temoin) && self.corps[k].dedans == self.corps[i].dedans && self.w.adulte(self.corps[k].qui)).map(|k| (self.ecart(k, ici), k)).filter(|x| x.0 <= OUIE).collect();
        la.sort_unstable();
        for (n, &(_, a)) in la.iter().enumerate() { for &(_, b) in &la[n + 1..] {
            let (p, q) = (self.corps[a].qui, self.corps[b].qui);
            if self.face_a_face([p, q]).is_none() { continue; }
            // L'un ou l'autre commence ; ce qui a déjà été dit ne se redit pas.
            let qui = if self.alea.pct(50) { [p, q] } else { [q, p] };
            let v: Vec<Propos> = self.de_quoi_parler(qui).into_iter().filter(|x| !self.redites.contains(&x.cle())).collect();
            if v.is_empty() { continue; }
            // Le plus pressant est en tête : on y vient deux fois sur trois.
            let neufs = v.iter().filter(|x| !self.sujets.contains(&x.sorte)).count();
            let v: Vec<Propos> = v.into_iter().filter(|x| neufs == 0 || !self.sujets.contains(&x.sorte)).collect();
            let k = if self.alea.pct(65) { 0 } else { self.alea.i32(0, v.len() as i32 - 1) as usize };
            let Some(x) = v.into_iter().nth(k) else { continue };
            self.redites.push_back(x.cle());
            self.sujets.push_back(x.sorte);
            if self.sujets.len() > 3 { self.sujets.pop_front(); }
            if self.redites.len() > 80 { self.redites.pop_front(); }
            for (k, o) in [(a, b), (b, a)] { self.corps[k].cap = ((self.corps[o].x - self.corps[k].x).signum(), (self.corps[o].y - self.corps[k].y).signum()); }
            self.causerie = Some(Causerie { qui, mots: x.mots, dits: 0, prochain: self.tic, bruit: x.bruit, de_nous: x.de_nous });
            return;
        } }
        // Personne n'est face à face : quelqu'un qui n'a rien de mieux à faire traverse, et va parler à un autre.
        self.silence = self.tic + 3 * TICS_PAR_SECONDE;
        if self.corps[i].dedans.is_some() { return; }
        let oisif = |k: usize| self.tranquille(k) && !self.corps[k].occupe() && (matches!(self.corps[k].fait, Fait::Flane | Fait::Attend | Fait::Boit | Fait::Puise) || matches!(self.corps[k].cible, Some(Cible::Place | Cible::Seuil(_))))
            && self.corps[k].fait != Fait::Garde && self.habite_ici(self.corps[k].qui) && !self.guide(self.corps[k].qui) && self.attendu(self.corps[k].qui, (self.tic % JOUR * 1440 / JOUR) as i64).is_none();
        let v: Vec<usize> = la.iter().map(|x| x.1).filter(|&k| oisif(k)).collect();
        let mut deux: Vec<(i32, usize, usize)> = v.iter().enumerate().flat_map(|(n, &a)| v[n + 1..].iter().map(move |&b| (a, b))).map(|(a, b)| (self.ecart(a, self.ou(b)), a, b)).collect();
        deux.sort_unstable();
        // Chercher quoi se dire relit deux ans d'histoire : on ne le fait que pour les plus proches.
        let deux = deux.into_iter().filter(|&(_, a, b)| self.w.opinion(self.corps[a].qui, self.corps[b].qui) > -25).take(3).find(|&(_, a, b)| !self.de_quoi_parler([self.corps[a].qui, self.corps[b].qui]).is_empty());
        if let Some((_, a, b)) = deux {
            let q = self.corps[b].qui;
            for k in [a, b] { self.corps[k].pause = self.tic + 15 * TICS_PAR_SECONDE; }
            self.corps[b].chemin.clear();
            self.viser(a, Cible::Avec(q));
            self.silence = self.tic + 4 * TICS_PAR_SECONDE;
        }
    }

    /// Ce que p aurait à dire à q aujourd'hui, du plus pressant au moins pressant.
    fn de_quoi_parler(&self, [p, q]: [Pid; 2]) -> Vec<Propos> {
        let (w, pl) = (&self.w, Plume::new(&self.w));
        let (x, y) = (&w.personnes[p], &w.personnes[q]);
        let dit = |k: usize, t: String| (k, format!("« {t} »"));
        let motif = |s: &Souvenir| pl.texte(&s.motif, false);
        // « Je repense au mariage », « aux années ».
        let a = |s: &Souvenir| { let m = motif(s); match m.split_once(' ') { Some(("le", r)) => format!("au {r}"), Some(("les", r)) => format!("aux {r}"), _ => format!("à {m}") } };
        let prenom = |r: Pid| w.personnes[r].prenom.clone();
        let accord = |r: Pid, f: &'static str, m: &'static str| if w.femme(r) { f } else { m };
        let entre = w.opinion(p, q);
        // Chacun a sa façon de parler, et ne la perd pas.
        let ton = |v: &[&'static str], k: usize| v[k % v.len()];
        let mut v: Vec<Propos> = vec![];
        // Deux qui ne se supportent pas n'ont qu'un sujet.
        if entre <= -25 {
            if let Some(s) = x.souvenirs.iter().filter(|s| s.cible == q && w.poids_actuel(s) <= -15).min_by_key(|s| w.poids_actuel(s)) {
                let ans = (w.date - s.date) / 12;
                v.push(propos(Sorte::Rancune, vec![dit(0, format!("Et {}, {} ?", motif(s), prenom(q))), dit(1, if ans > 1 { format!("C'était il y a {ans} ans.") } else { "Encore ça.".into() }), dit(0, if ans > 1 { "Pas pour moi." } else { "Encore ça, oui." }.into())]));
            }
            return v;
        }
        // Un mort dans l'année.
        if let Some(m) = w.parents(q).into_iter().chain(y.unions.iter().copied()).chain(y.enfants.iter().copied()).filter(|&m| w.personnes[m].mort.is_some_and(|d| w.date - d < 6)).max_by_key(|&m| (w.personnes[m].mort, m)) {
            let fin = if w.proche(p, m) == 3 { "Moi aussi. Je n'osais pas le dire." } else if x.traits.compassion > 50 { "Viens manger chez nous, ce soir." } else { "Ça passe. On te dira que non, mais ça passe." };
            v.push(propos(Sorte::Mort, vec![dit(0, "Tu dors, au moins ?".into()), dit(1, format!("{} {}.", ton(&["Je me lève encore pour", "Ce matin, j'ai appelé", "Je parle encore à"], q + m), prenom(m))), dit(0, fin.into())]));
        }
        // Ce qu'on a appris, et que l'autre ne sait pas.
        for &(c, _) in x.recents.iter().rev().filter(|r| w.date - r.1 < 40) {
            if w.concerne(p, c) || w.concerne(q, c) || w.rumeurs[c].eventee || y.croyances.contains_key(&c) || entre < -10 { continue; }
            let Some(croyance) = x.croyances.get(&c) else { continue };
            let source = match croyance.source { Some(s) if s != q => format!("{}. Et ne dis pas que ça vient de moi.", w.nom(s)), _ => "Personne. Je sais ce que je sais.".into() };
            let (sur, tete, reponse) = match w.rumeurs[c].sujet {
                Sujet::Meurtre { tueur, victime } => (tueur, format!("La mort {}, c'était {}.", de(&w.nom(victime)), w.nom(tueur)), None),
                Sujet::Batard { enfant, pere } => (enfant, format!("Regarde bien {}. Et regarde {}, après.", w.nom(enfant), w.nom(pere)), Some("Oh. Ne dis pas ça ici.")),
                Sujet::Mage { qui } => (qui, format!("{} a le don.", w.nom(qui)), Some(if y.traits.piete > 55 { "Alors on ne lui doit plus rien." } else { "Et alors ? Le puits est toujours plein." })),
            };
            let n = w.opinion(q, sur);
            let reponse = if n >= 25 { format!("{} ? Jamais. Je {} connais.", prenom(sur), accord(sur, "la", "le")) } else if n <= -20 { "Ça ne m'étonne pas.".into() } else { reponse.unwrap_or("Qui te l'a dit ?").to_string() };
            let suite = reponse.starts_with("Qui");
            let mut mots = vec![dit(0, format!("Approche. {tete}")), dit(1, reponse)];
            if suite { mots.push(dit(0, source)); }
            v.push(Propos { sorte: Sorte::Bruit, mots, bruit: Some(c), de_nous: sur == self.moi });
            break;
        }
        // Nous, tant qu'on est assez loin pour ne pas être censé entendre.
        if w.masque_de(self.moi).is_none() && self.corps_de(self.moi).is_some_and(|c| [p, q].iter().all(|&r| self.indice(r).is_some_and(|k| self.ecart(k, (c.x, c.y)) >= 330))) {
            let n = w.opinion(p, self.moi);
            if let Some(s) = x.souvenirs.iter().filter(|s| s.cible == self.moi && w.poids_actuel(s).abs() >= 8 && (w.poids_actuel(s) > 0) == (n > 0)).max_by_key(|s| (w.poids_actuel(s).abs(), s.evt)) {
                let m = w.opinion(q, self.moi);
                let (t, r) = if n > 0 { (format!("Tu vois {}, là-bas ? Je pense {}.", w.nom(self.moi), a(s)),
                    if m < 0 { "On ne parle pas de la même personne." } else if m > 12 { "Moi aussi, j'ai de quoi m'en souvenir." } else { "On verra bien si ça dure." }) }
                    else { (format!("Ne te retourne pas. C'est {}. Moi, je n'oublie pas {}.", w.nom(self.moi), motif(s)), if m > 12 { "Avec moi, pourtant, rien à dire." } else if m < 0 { "Moi non plus, je n'oublie rien." } else { "Tant que ça reste loin de ma porte." }) };
                v.push(Propos { sorte: Sorte::Nous, mots: vec![dit(0, t), dit(1, r.into())], bruit: None, de_nous: true });
            }
        }
        // Ce qui vient d'arriver : ici tout de suite, ailleurs le temps que cela marche jusqu'ici.
        let su = |e: Eid| { let e = &w.evts[e]; public(e.genre) && !e.acteurs.iter().any(|a| a.1 == p || a.1 == q) };
        let recent = |f: &dyn Fn(&Evenement) -> bool| (0..w.evts.len()).rev().take_while(|&e| w.date - w.evts[e].date < 24).find(|&e| su(e) && f(&w.evts[e]));
        let ici = recent(&|e| e.lieu == self.lieu && w.date - e.date < 4 && e.poids >= 14);
        let loin = w.nouvelles_ici(self.lieu).into_iter().find(|(n, r)| w.date - r.date < 10 && su(n.evt)).map(|(n, r)| (n.evt, r.dite));
        let dite = loin.map_or(Dite::Vraie, |x| x.1);
        for (e, la) in ici.map(|e| (e, true)).into_iter().chain(loin.map(|x| (x.0, false))) {
            let ev = &w.evts[e];
            let lie = ev.acteurs.iter().map(|a| w.opinion(q, a.1)).max_by_key(|n| n.abs()).unwrap_or(0);
            let tete = if la { format!("{}. {}", pl.titre(e), ton(&["Tu y crois, toi ?", "C'est tout frais.", "On ne parle que de ça."], p + e)) }
                else { pl.texte(&format!("Un marchand le disait, {} : {}.", crate::sim::al(self.lieu), w.telle_qu_on_la_dit(e, dite)), false) };
            let cause = ev.causes.iter().copied().find(|&c| public(w.evts[c].genre));
            let mut mots = vec![dit(0, tete)];
            match (lie, cause) {
                (25.., _) => mots.push(dit(1, "Je n'arrive pas à penser à autre chose.".into())),
                (..=-20, _) => mots.push(dit(1, if matches!(ev.genre, Genre::Mort | Genre::Meurtre | Genre::Duel | Genre::Bataille)
                    { "Je ne vais pas faire semblant d'avoir de la peine." } else { "Grand bien leur fasse." }.into())),
                (_, Some(c)) => mots.extend([dit(1, ton(&["Et tout ça pour quoi ?", "Ça vient d'où, cette histoire ?", "Il y a bien une raison."], q + e).into()), dit(0, format!("{}. Ça remonte à là.", pl.titre(c)))]),
                _ => mots.push(dit(1, ton(&["On vit une drôle d'époque.", "Il fallait bien que ça arrive.", "Et demain, on n'en parlera plus.", "J'ai entendu, oui."], q + e).into())),
            }
            v.push(propos(Sorte::Nouvelle, mots));
        }
        // L'époque, que l'un a vue venir ou finir et que l'autre n'a pas connue.
        if let Some(t) = w.epoques.last() {
            let depuis = |d: Date| (w.date - d) / 12;
            let vu = |r: Pid, d: Date| w.age(r) >= depuis(d) + 12;
            match t.fin {
                None if vu(p, t.depuis) && !vu(q, t.depuis) && depuis(t.depuis) > 3 => v.push(propos(Sorte::Temps, vec![dit(0, format!("Tu n'as connu que {}. {}", t.nom, match t.air {
                    Air::Froid => "Moi, j'ai vu des étés.", Air::Fer => "Avant, on fermait la porte pour le vent, pas pour les soldats.", Air::Foi => "Avant, la cloche sonnait l'heure. C'est tout.",
                    Air::Voiles => "Avant, une voile, c'était du poisson.", Air::Or => "Avant, une foire, on l'attendait un an." })), dit(1, ton(&["Et on était plus heureux ?", "Ça reviendra.", "Tu le dis chaque fois."], q).into())])),
                Some((d, _)) if vu(p, d) && !vu(q, d) && depuis(d) < 40 => v.push(propos(Sorte::Temps, vec![dit(0, format!("Tu es né{} après {}.", accord(q, "e", ""), t.nom)), dit(1, "C'était comment ?".into()), dit(0, match t.air {
                    Air::Froid => "Blanc. Et long.", Air::Fer => "On savait qui était mort au nombre de volets fermés.", Air::Foi => "On avait peur de son voisin, et on priait pour lui.",
                    Air::Voiles => "On dormait avec ses chaussures.", Air::Or => "On se plaignait déjà. C'est maintenant que je m'en rends compte." }.into())])),
                _ => {}
            }
        }
        // Ce qui manque, et la guerre des autres.
        if let Some(d) = w.penuries.iter().find(|k| k.lieu == self.lieu) {
            v.push(propos(Sorte::Manque, vec![dit(0, format!("Il te reste {} {} ?", d.quoi.du(), d.quoi.nom())),
                dit(1, if y.traits.avidite > 60 { "Ça dépend de ce que tu as à donner." } else if entre > 25 { "Un peu. Passe avant la nuit, et n'en parle pas." } else { "Plus depuis des semaines." }.into())]));
        }
        let m = w.lieux[self.lieu].proprietaire;
        if let Some(g) = w.guerres.iter().find(|g| !g.finie && (g.attaque.contains(&m) || g.defense.contains(&m))) {
            let fils = y.enfants.iter().copied().find(|&f| w.vivant(f) && !w.femme(f) && (14..30).contains(&w.age(f)));
            v.push(propos(Sorte::Guerre, vec![dit(0, format!("{}, depuis {}. Et pour quoi ?", pl.texte(&g.nom, false),
                match (w.date - g.debut) / 12 { 0 => "cette année".to_string(), 1 => "un an".into(), n => format!("{n} ans") })),
                dit(1, match fils { Some(f) => format!("{} a {} ans. Je compte tous les matins.", prenom(f), w.age(f)), None => "Ils la font avec notre pain.".into() })]));
        }
        // Les absents, dont on dit du bien ou du mal.
        let absent = |s: &&Souvenir| s.cible != q && s.cible != self.moi && w.vivant(s.cible) && w.proche(q, s.cible) < 2;
        if let Some(s) = x.souvenirs.iter().filter(absent).filter(|s| w.poids_actuel(s) <= -25).min_by_key(|s| (w.poids_actuel(s), s.evt)) {
            let n = w.opinion(q, s.cible);
            v.push(propos(Sorte::Brouille, vec![dit(0, match (p + s.evt) % 3 {
                0 => format!("{}, je ne lui parle plus. Entre nous, il y a {}.", w.nom(s.cible), motif(s)), 1 => format!("Si {} s'assied, je me lève. Tu sais pourquoi : {}.", w.nom(s.cible), motif(s)),
                _ => format!("Il y a des nuits où je repense {}. {} dort, à cette heure-là.", a(s), w.nom(s.cible)) }),
                dit(1, if n >= 25 { "Tu devrais lui parler quand même." } else if n <= -20 { ton(&["Moi non plus.", "On est deux.", "Il y en a d'autres que toi, tu sais."], q + s.evt) }
                    else { ton(&["Laisse. Ça te mange.", "Et tu en ferais quoi, de tes excuses ?", "Je ne veux pas m'en mêler."], q + s.evt) }.into())]));
        }
        if let Some(s) = x.souvenirs.iter().filter(absent).filter(|s| w.poids_actuel(s) >= 22).max_by_key(|s| (w.poids_actuel(s), s.evt)) {
            let n = w.opinion(q, s.cible);
            v.push(propos(Sorte::Eloge, vec![dit(0, match (p + s.evt) % 4 {
                0 => format!("{}, on peut compter dessus. Je repense {}.", w.nom(s.cible), a(s)), 1 => format!("Il y a eu {}. Sans {}, je ne sais pas.", motif(s), w.nom(s.cible)),
                2 => format!("Ne dis pas de mal {} devant moi. Il y a eu {}.", de(&w.nom(s.cible)), motif(s)), _ => format!("Je dois quelque chose à {} : {}.", w.nom(s.cible), motif(s)) }),
                dit(1, if n <= -20 { "Alors on ne connaît pas la même personne." } else if n >= 25 { ton(&["On n'en a pas tant, des comme ça.", "Je pense pareil.", "Dis-le-lui, un jour."], q + s.evt) }
                    else { ton(&["Si tu le dis.", "Je ne savais pas.", "On ne voit pas toujours ce que font les gens."], q + s.evt) }.into())]));
        }
        if let Some(k) = x.liens.iter().find(|k| k.ami && w.vivant(k.avec) && k.avec != q && w.personnes[k.avec].lieu != self.lieu) {
            v.push(propos(Sorte::Ami, vec![dit(0, format!("Des nouvelles {} ?", de(&prenom(k.avec)))), dit(1, pl.texte(&format!("Toujours {}, à ce qu'on dit.", crate::sim::al(w.personnes[k.avec].lieu)), false))]));
        }
        // À deux, le soir, on parle de peu de chose.
        if x.conjoint == Some(q) {
            if let Some(&f) = x.enfants.iter().filter(|&&f| w.vivant(f) && y.enfants.contains(&f)).max_by_key(|&&f| f) {
                let n = w.age(f);
                v.push(propos(Sorte::Enfant, vec![dit(0, if n < 1 { format!("{} ne fait pas encore ses nuits.", prenom(f)) } else if n < 2 { format!("{} a un an. Déjà.", prenom(f)) } else { format!("{} a {n} ans. Déjà.", prenom(f)) }),
                    dit(1, if entre > 40 { ton(&["Reste là. On rentrera après.", "On n'a rien vu passer.", "Et nous, on ne bouge pas."], q + f + n as usize) } else { "Et nous, on en a combien ?" }.into())]));
            }
        } else if x.amour == Some(q) && y.amour == Some(p) {
            v.push(propos(Sorte::Amour, vec![dit(0, "Il faut que je rentre.".into()), dit(1, "Tu l'as dit il y a une heure.".into())]));
        }
        v
    }
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Deux habitants l'un devant l'autre, et nous à cinq pas.
    fn scene() -> (Bulle, Pid, Pid) {
        let mut w = crate::sim::creer(Config { graine: 6, annees: 60, population: 500 });
        w.avancer(24);
        let l = (0..w.lieux.len()).filter(|&l| w.lieux[l].hameau.is_none()).max_by_key(|&l| (w.par_lieu[l].len(), l)).unwrap();
        let mut b = Bulle::new(w, l);
        while b.heure().0 != 10 { b.tic(); }
        b.assemblees.clear();
        let v: Vec<Pid> = b.w.par_lieu[l].iter().copied().filter(|&p| p != b.moi && b.w.adulte(p) && b.w.personnes[p].maison.is_none() && b.indice(p).is_some()).collect();
        let (p, q) = v.iter().flat_map(|&p| v.iter().map(move |&q| (p, q))).find(|&(p, q)| p != q && b.w.proche(p, q) == 0).unwrap();
        // Rien d'autre en tête, et personne d'autre alentour.
        for &r in &v { let x = &mut b.w.personnes[r]; x.souvenirs.clear(); x.liens.clear(); x.recents.clear(); x.croyances.clear(); x.amour = None; }
        for i in 0..b.corps.len() { let r = b.corps[i].qui; if r != p && r != q && r != b.moi { b.placer_sur(r, (2, 2)); } }
        (b, p, q)
    }
    fn ecouter(b: &mut Bulle, p: Pid, q: Pid, pas: i32, secondes: u64) -> Vec<(Pid, String)> {
        let mut v: Vec<(Pid, String)> = vec![];
        b.parole = None;
        b.silence = 0;
        for _ in 0..secondes * TICS_PAR_SECONDE {
            for (r, c) in [(p, (CENTRE.0 + 4, CENTRE.1)), (q, (CENTRE.0 + 5, CENTRE.1)), (b.moi, (CENTRE.0 + 4 - pas, CENTRE.1))] {
                b.placer_sur(r, c);
                let i = b.indice(r).unwrap();
                b.corps[i].chemin.clear();
                b.corps[i].fait = Fait::Flane;
                b.corps[i].pause = b.tic + 100;
            }
            b.comptoir = None;
            b.tic += 1;
            b.causer();
            if let Some((r, t, _)) = &b.parole { if v.last().is_none_or(|x| x.1 != *t) { v.push((*r, t.clone())); } }
        }
        v
    }

    #[test]
    fn un_bruit_passe_d_une_bouche_a_l_autre_et_jusqu_a_nous() {
        let (mut b, p, q) = scene();
        let (mort, tueur) = { let v: Vec<Pid> = (0..b.w.personnes.len()).filter(|&r| ![p, q, b.moi].contains(&r) && b.w.proche(p, r) == 0 && b.w.proche(q, r) == 0).collect(); (*v.iter().find(|&&r| !b.w.vivant(r)).unwrap(), *v.iter().find(|&&r| b.w.vivant(r) && b.w.adulte(r)).unwrap()) };
        let e = b.w.evt(Genre::Meurtre, b.lieu, 30, "Meurtre".into(), String::new(), &[(Role::Evoque, mort)], &[]);
        let c = b.w.rumeur(Sujet::Meurtre { tueur, victime: mort }, true, e, None, "un essai".into());
        b.w.apprendre(p, c, None);
        b.w.personnes[b.moi].croyances.clear();
        let v = ecouter(&mut b, p, q, 3, 240);
        assert!(v.iter().any(|x| x.0 == p && x.1.contains(&b.w.nom(tueur))), "{v:?}");
        assert!(b.w.personnes[q].croyances.contains_key(&c) && b.w.personnes[b.moi].croyances.contains_key(&c));
    }

    #[test]
    fn on_se_tait_quand_on_parle_de_nous() {
        let (mut b, p, q) = scene();
        let moi = b.moi;
        b.w.retenir(p, moi, -60, 0, "une poule volée".into());
        assert!(b.w.masque_de(moi).is_none());
        let v = ecouter(&mut b, p, q, 5, 240);
        assert!(v.iter().any(|x| x.1.contains("une poule volée")), "{v:?}");
        // De près, jamais.
        b.redites.clear();
        let v = ecouter(&mut b, p, q, 2, 240);
        assert!(!v.iter().any(|x| x.1.contains("une poule volée")), "{v:?}");
        // En s'approchant au milieu, on les fait taire.
        b.redites.clear();
        for _ in 0..40 { ecouter(&mut b, p, q, 5, 1); if b.causerie.as_ref().is_some_and(|c| c.de_nous) { break; } }
        if b.causerie.as_ref().is_some_and(|c| c.de_nous) { assert!(ecouter(&mut b, p, q, 2, 2).iter().any(|x| x.1.contains("se taisent"))); }
    }

    #[test]
    fn on_ne_se_repete_pas() {
        let (mut b, p, q) = scene();
        let v = ecouter(&mut b, p, q, 3, 900);
        let mut premiers: Vec<&String> = v.iter().map(|x| &x.1).filter(|t| t.len() > 45).collect();
        let n = premiers.len();
        premiers.sort(); premiers.dedup();
        assert_eq!(n, premiers.len(), "{v:?}");
    }
}
