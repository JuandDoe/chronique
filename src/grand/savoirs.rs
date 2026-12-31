//! Ce que des gens savent faire, et qu'on peut oublier. Un savoir vit dans des villes ; quand la dernière brûle, plus personne ne sait, et l'on regarde les ponts des anciens en se demandant comment.
//!
//! Repères : `SAVOIRS` est la liste, dans l'ordre où l'on peut les trouver ; `Lieu::sait` dit, bit par bit, ce qu'une ville sait. `apprendre_des_autres()` les trouve et les fait passer une fois l'an, `oublier()` les perd avec une ville, `sait()` répond pour un peuple.

use super::ames::*;
use super::des::{brasser, Des};
use super::evts::{Eid, Evt, Genre};
use super::Terre;

pub struct Savoir {
    pub nom: &'static str,
    /// Comment on l'a trouvé. `{q}` : celui ou celle qui l'a trouvé.
    pub trouve: &'static str,
    /// Ce qu'il ajoute aux moissons, sur cent.
    pub champs: i32,
    pub metier: Metier,
}

const fn s(nom: &'static str, champs: i32, metier: Metier, trouve: &'static str) -> Savoir { Savoir { nom, trouve, champs, metier } }
pub const ETRIER: usize = 3;
pub const ARBALETE: usize = 7;
pub const VOUTE: usize = 8;
pub const QUARANTAINE: usize = 9;
pub const GOUVERNAIL: usize = 10;
pub const PIQUE: usize = 11;
pub const CHANGE: usize = 13;
pub const POUDRE: usize = 16;
pub const PLOMB: usize = 20;
pub const EAU_BOUILLIE: usize = 21;

/// Tout ce qu'on peut savoir. L'ordre compte : on ne saute pas trop de marches.
pub const SAVOIRS: [Savoir; 24] = [
    s("le soc de fer", 6, Metier::Forgeron, "{q} met du fer au bout de la charrue. Les voisins disent que cela va blesser la terre."),
    s("le collier qui n'étrangle pas", 7, Metier::Artisan, "{q} a remarqué que le cheval tirait avec le cou. Maintenant il tire avec les épaules, et laboure deux fois plus."),
    s("le moulin à eau", 5, Metier::Macon, "{q} fait travailler la rivière. Les femmes qui broyaient le grain restent un moment sans savoir quoi faire de leurs mains."),
    s("l'étrier", 0, Metier::Forgeron, "{q} pend deux anneaux à une selle. On peut maintenant frapper sans tomber."),
    s("le champ qui dort", 9, Metier::Paysan, "{q} laisse un champ sur trois sans rien, et se fait traiter de fou. Au bout de trois ans, on vient lui demander pourquoi."),
    s("la grue à écureuil", 0, Metier::Macon, "{q} met un homme dans une roue, et l'homme soulève six bœufs."),
    s("le moulin à vent", 5, Metier::Macon, "{q} bâtit une maison qui tourne. Les chevaux ont peur."),
    s("l'arbalète", 0, Metier::Artisan, "{q} fabrique un arc qu'un enfant peut tirer. Un chevalier met vingt ans à se faire ; le carreau, une matinée."),
    s("la voûte qui tient toute seule", 0, Metier::Macon, "{q} enlève les étais un matin. Tout le monde s'écarte. Cela tient."),
    s("la quarantaine", 0, Metier::Scribe, "{q} propose de faire attendre les navires quarante jours. Les marchands demandent sa tête."),
    s("le gouvernail d'étambot", 0, Metier::Marin, "{q} met la rame derrière au lieu de la mettre sur le côté. On peut rentrer au port par mauvais vent."),
    s("la pique de six pas", 0, Metier::Soldat, "{q} donne aux paysans des bâtons trop longs, et leur apprend à ne pas bouger."),
    s("le papier", 0, Metier::Artisan, "{q} fait bouillir des chiffons. On peut maintenant écrire des choses qui n'en valent pas la peine."),
    s("la lettre de change", 0, Metier::Marchand, "{q} envoie un bout de papier à la place de l'or. Le plus étonnant est que cela marche."),
    s("la boussole", 0, Metier::Marin, "{q} pose une aiguille sur un bouchon. Elle montre toujours le même côté, et personne ne sait pourquoi."),
    s("l'horloge", 0, Metier::Forgeron, "{q} accroche le temps au clocher. Depuis, on est en retard."),
    s("la poudre noire", 0, Metier::Forgeron, "{q} cherchait autre chose. On a retrouvé son tablier sur le toit d'en face."),
    s("le verre à vitre", 0, Metier::Artisan, "{q} met du soleil dans un mur. L'hiver, on lit."),
    s("le haut fourneau", 6, Metier::Forgeron, "{q} souffle si fort que le fer coule comme de l'eau. On abat la forêt pour nourrir la bête."),
    s("l'écluse", 5, Metier::Macon, "{q} fait monter un bateau en haut d'une colline. Il a fallu recommencer pour ceux qui n'avaient pas vu."),
    s("les lettres de plomb", 0, Metier::Scribe, "{q} fait en un jour ce que douze scribes faisaient en un an. Les douze scribes attendent {q} dans la rue."),
    s("l'eau qu'on fait bouillir", 4, Metier::Artisan, "{q} fait bouillir l'eau avant de la boire, et n'enterre personne cette année-là. On cherche le rapport."),
    s("le champ de trèfle", 9, Metier::Paysan, "{q} sème de l'herbe là où il pourrait semer du blé. Ses vaches sont les plus grosses de la foire."),
    s("la lunette", 0, Metier::Artisan, "{q} met deux verres l'un devant l'autre, et la lune a des montagnes. On lui demande de ne pas trop le dire."),
];

#[derive(Default)]
pub struct Savoirs {
    /// La première fois, et qui sait encore : l'événement, la date, et le dernier compte des villes.
    pub trouves: Vec<Option<(Eid, Date)>>,
    pub villes: Vec<u32>,
    /// Ce que sait chaque peuple, bit par bit : ce que savent les villes où vit au moins un quart de ses citadins.
    pub peuples: Vec<u32>,
}

impl Terre {
    /// Ce peuple sait-il faire cela ?
    pub fn sait(&self, peuple: usize, quoi: usize) -> bool { self.savoirs.peuples.get(peuple).is_some_and(|x| x >> quoi & 1 == 1) }
    pub fn ville_sait(&self, l: usize, quoi: usize) -> bool { self.lieux[l].sait >> quoi & 1 == 1 }

    /// Une fois l'an : quelqu'un a une idée, et quelqu'un d'autre la lui prend.
    pub(super) fn apprendre_des_autres(&mut self) {
        self.savoirs.trouves.resize(SAVOIRS.len(), None);
        let cle = self.cle("idée");
        // Une idée naît d'autant plus vite qu'il y a de gens : le taux suit la population, pas la taille de la carte.
        let mesure = (720_000 * self.taille.mesure() / 18_000) as u32;
        let villes: Vec<usize> = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant() && self.lieux[l].ames.len() >= 900).collect();
        for &l in &villes {
            let n = self.lieux[l].ames.len() as u32;
            let mut d = cle.pour(self.cle_lieu(l));
            // Un marchand revient avec un dessin, de la plus proche de trois villes.
            let ici = self.lieux[l].case as usize;
            let (km, autre) = (0..3).filter_map(|_| self.au_sort(&villes, &mut d)).map(|v| (self.carte.distance(ici, self.lieux[v].case as usize), v)).min().unwrap_or((0, l));
            let neuf = self.lieux[autre].sait & !self.lieux[l].sait;
            if neuf != 0 && d.pct(if km < self.portee(320) { 11 } else { 4 }) { let quoi = neuf.trailing_zeros(); self.lieux[l].sait |= 1 << quoi; }
            // Une idée. Il en faut beaucoup de mauvaises.
            let su = self.lieux[l].sait;
            let marche = su.count_ones() as usize + 6;
            let libres: Vec<usize> = (0..SAVOIRS.len().min(marche)).filter(|&s| su >> s & 1 == 0).collect();
            if libres.is_empty() || !d.sur(n * if self.effet(l) == super::foi::Effet::Livres { 2 } else { 1 }, mesure) { continue; }
            self.trouver_une_idee(l, *d.choix(&libres), &mut d);
        }
        self.compter_les_savoirs();
    }
    pub(super) fn trouver_une_idee(&mut self, l: usize, quoi: usize, d: &mut Des) {
        let date = self.date;
        self.lieux[l].sait |= 1 << quoi;
        // Ailleurs, on le sait depuis longtemps.
        if self.savoirs.villes.get(quoi).is_some_and(|&n| n > 0) { return; }
        // Le plus malin de quarante, pas de toute la ville : une idée passe où elle veut.
        let v: Vec<Ame> = self.lieux[l].ames.iter().filter(|a| a.metier == SAVOIRS[quoi].metier && (19..66).contains(&a.age(date)) && a.rang < 2).copied().collect();
        let sel = d.brut();
        let q = v.iter().filter(|a| v.len() < 40 || brasser(sel ^ u64::from(a.etoile)) % (v.len() as u64) < 40).max_by_key(|a| (a.trait_(Trait::Ruse), a.id)).or(v.first()).map_or(self.lieux[l].ames[0].id, |a| a.id);
        let avant = self.savoirs.trouves[quoi];
        let e = self.arrive(Evt::new(Genre::Savoir).a(l).qui(q).n(quoi as i32, avant.map_or(0, |x| (date - x.1) / 12)).car(avant.map(|x| x.0)));
        self.savoirs.trouves[quoi] = Some((e, date));
        self.connaitre(l, q, e);
    }

    /// Qui sait quoi, et ce que cela fait aux champs.
    fn compter_les_savoirs(&mut self) {
        let np = self.peuples.len();
        let mut villes = vec![0u32; SAVOIRS.len()];
        let mut citadins = vec![0u64; np];
        let mut savants = vec![[0u64; 24]; np];
        for l in &self.lieux {
            if l.ames.len() < 500 || !l.vivant() { continue; }
            let (p, n) = (l.peuple as usize, l.ames.len() as u64);
            citadins[p] += n;
            for s in 0..SAVOIRS.len() { if l.sait >> s & 1 == 1 { savants[p][s] += n; villes[s] += 1; } }
        }
        let avant = std::mem::replace(&mut self.savoirs.villes, villes);
        for (s, &a) in avant.iter().enumerate() {
            if a == 0 || self.savoirs.villes[s] > 0 { continue; }
            // La dernière ville. Il y avait un vieux qui savait, et l'on ne l'a pas écouté.
            let Some((e, d)) = self.savoirs.trouves[s] else { continue };
            // Ce qu'on savait depuis dix ans ne manque à personne.
            if self.date - d < 25 * 12 { continue; }
            let l = (0..self.lieux.len()).filter(|&l| self.lieux[l].vivant() && self.lieux[l].plaie != super::evts::RIEN).max_by_key(|&l| (self.evts[self.lieux[l].plaie as usize].poids, self.evts[self.lieux[l].plaie as usize].date, l)).unwrap_or(0);
            let date = self.date;
            let vieux = self.lieux[l].ames.iter().filter(|a| a.metier == SAVOIRS[s].metier || a.age(date) > 55).max_by_key(|a| (a.metier == SAVOIRS[s].metier, a.age(date), a.id)).map_or(0, |a| a.id);
            let x = self.arrive(Evt::new(Genre::SavoirPerdu).a(l).qui(vieux).n(s as i32, (date - d) / 12).car(Some(self.lieux[l].plaie).filter(|&p| p != super::evts::RIEN)).car(e));
            self.savoirs.trouves[s] = Some((x, date));
        }
        self.savoirs.peuples = (0..np).map(|p| (0..SAVOIRS.len()).filter(|&s| citadins[p] > 0 && savants[p][s] * 4 >= citadins[p]).fold(0, |b, s| b | 1 << s)).collect();
        // Ceux qui n'ont pas de villes font comme leurs pères.
        for p in 0..np { if citadins[p] == 0 { if let Some(q) = self.peuples[p].parent { self.savoirs.peuples[p] = self.savoirs.peuples[q as usize]; } } }
        for p in 0..np {
            let vise = 100 + (0..SAVOIRS.len()).map(|s| {
                let champs = SAVOIRS[s].champs;
                (champs as u64 * savants[p][s]).checked_div(citadins[p]).map_or_else(|| champs * (self.savoirs.peuples[p] >> s & 1) as i32, |n| n as i32)
            }).sum::<i32>();
            // Les champs changent moins vite que les villes.
            let o = &mut self.outils[p];
            *o += (vise - *o).signum() * ((vise - *o).abs() + 7) / 8;
        }
    }

    /// Une ville qui brûle, c'est aussi ce qu'elle savait. `part` : sur cent, ce qui en a péri.
    pub(super) fn oublier(&mut self, l: usize, part: i32, e: Eid) {
        if self.lieux[l].sait == 0 || part < 18 { return; }
        let mut d = self.cle("oublier").pour2(self.cle_lieu(l), self.cle_evt(e));
        let part = if self.ville_sait(l, PLOMB) { part / 3 } else { part };
        for s in 0..SAVOIRS.len() { if self.ville_sait(l, s) && d.pct(part) { self.lieux[l].sait &= !(1 << s); } }
    }
}
