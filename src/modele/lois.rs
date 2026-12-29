//! Ce qui doit rester vrai, écrit pour la machine : les essais le demandent à chaque mois de chaque monde, et les robots à la fin de chaque partie.
//!
//! Une règle qui se vérifie va ici, pas dans une consigne. Voir [la page sur les lois](crate::wiki::lois).

use super::*;

impl Monde {
    /// Les lois que ce monde enfreint, en toutes lettres. Des événements, on ne relit que ceux d'après `depuis` : 0 pour toute l'histoire.
    pub fn lois(&self, depuis: Eid) -> Vec<String> {
        let mut fautes = vec![];
        self.lois_de_l_or(&mut fautes);
        self.lois_des_causes(depuis, &mut fautes);
        self.lois_des_vies(&mut fautes);
        self.lois_des_liens(&mut fautes);
        self.lois_des_places(&mut fautes);
        self.lois_des_vivants(&mut fautes);
        for f in &mut fautes { *f = format!("graine {}, {} : {f}", self.cfg.graine, date_txt(self.date)); }
        fautes
    }

    /// Rien ne se crée, rien ne se perd, et personne ne descend sous zéro.
    fn lois_de_l_or(&self, non: &mut Vec<String>) {
        let (vu, attendu) = (self.or_total(), self.or_initial + self.or_frappe);
        if vu != attendu { non.push(format!("{vu} pièces au lieu de {attendu}")); }
        if self.personnes.iter().any(|p| p.or < 0 || p.cache < 0) || self.maisons.iter().any(|m| m.or < 0) || self.lieux.iter().any(|l| l.or < 0) { non.push("une bourse est en négatif".into()); }
        for l in self.lieux.iter().filter(|l| l.peuple <= 0) { non.push(format!("{} n'a plus personne", l.nom)); }
    }

    /// Une cause précède son effet, un mort n'agit pas, et l'on ne se marie ni ne frappe avant dix-huit ans.
    fn lois_des_causes(&self, depuis: Eid, non: &mut Vec<String>) {
        for (i, e) in self.evts.iter().enumerate().skip(depuis) {
            for &c in &e.causes { if c >= i || self.evts[c].date > e.date { non.push(format!("la cause {c} suit son effet {i} : {}", e.titre)); } }
            let violent = [" frappe {", " détrousse {", "Un vol ", " au cachot ", " prend le maquis"].iter().any(|t| e.titre.contains(t));
            for &(r, p) in &e.acteurs {
                let q = &self.personnes[p];
                if q.naissance > e.date { non.push(format!("{} agit avant sa naissance : {}", self.nom(p), e.titre)); }
                if matches!(r, Role::Acteur | Role::Temoin) && q.mort.is_some_and(|m| m <= e.date && q.evt_mort.is_none_or(|x| x < i)) { non.push(format!("{} est mort et agit : {}", self.nom(p), e.titre)); }
                if (violent || e.genre == Genre::Mariage && r == Role::Acteur) && e.date - q.naissance < ADULTE { non.push(format!("{} n'a pas dix-huit ans : {}", self.nom(p), e.titre)); }
            }
        }
    }

    /// Une mère et un père en âge de l'être, un mariage qui va dans les deux sens, un don qui vient du sang.
    fn lois_des_vies(&self, non: &mut Vec<String>) {
        for (i, p) in self.personnes.iter().enumerate() {
            let parent = |x: Pid, s: Sexe| self.personnes[x].sexe == s && p.naissance - self.personnes[x].naissance >= 17 * 12;
            if p.mere.is_some_and(|m| !parent(m, Sexe::F) || self.personnes[m].mort.is_some_and(|d| d < p.naissance)) { non.push(format!("{} : une mère impossible", self.nom(i))); }
            if [p.pere, p.pere_reel].into_iter().flatten().any(|d| !parent(d, Sexe::H)) { non.push(format!("{} : un père impossible", self.nom(i))); }
            if p.conjoint.is_some_and(|c| p.mort.is_some() || !self.vivant(c) || self.personnes[c].conjoint != Some(i)) { non.push(format!("{} : un mariage à sens unique, ou avec un mort", self.nom(i))); }
            if p.epreuves.iter().any(|x| x.1 == 0 || self.evts[x.2].date < p.naissance) { non.push(format!("{} : changé par rien, ou par ce qui précède sa naissance", self.nom(i))); }
            if p.don != Don::Aucun && p.genes != 2 { non.push(format!("{} : un mage sans les deux allèles", self.nom(i))); }
            if p.croyances.iter().any(|(&c, k)| k.date < self.rumeurs[c].date || k.source == Some(i)) { non.push(format!("{} croit une rumeur avant qu'elle ne coure, ou la tient de soi", self.nom(i))); }
        }
    }

    /// Un lien existe des deux côtés. Un projet, un serment, une promesse au plus par personne.
    fn lois_des_liens(&self, non: &mut Vec<String>) {
        for &p in &self.vivants {
            for k in &self.personnes[p].liens {
                if self.vivant(k.avec) && !self.personnes[k.avec].liens.iter().any(|x| x.avec == p && x.ami == k.ami) { non.push(format!("{} et {} : un lien à sens unique", self.nom(p), self.nom(k.avec))); }
            }
        }
        for (i, k) in self.projets.iter().enumerate() { if self.projets[..i].iter().any(|x| x.qui == k.qui && x.but == k.but) { non.push(format!("deux fois le même projet pour {}", self.nom(k.qui))); } }
        let mut deux = |quoi: &str, v: Vec<Pid>| for p in en_double(v) { non.push(format!("{quoi} pour {}", self.nom(p))); };
        deux("deux serments", self.jures.iter().map(|k| k.qui).collect());
        deux("deux promesses", self.promesses.iter().flat_map(|k| [k.a, k.b]).collect());
        deux("deux geôles", self.captifs.iter().map(|k| k.qui).collect());
        deux("deux bandes", self.bandes.iter().flat_map(|b| b.gens.iter().copied()).collect());
        for k in &self.projets { if k.etape >= 3 || k.echecs > 3 || self.evts[k.evt].date > self.date { non.push(format!("le projet {} n'a pas de sens", de(&self.nom(k.qui)))); } }
        for j in &self.jures { if j.debut - self.personnes[j.qui].naissance < ADULTE || self.evts[j.evt].date != j.debut { non.push(format!("{} jure trop jeune, ou un autre jour", self.nom(j.qui))); } }
        // Une mort de ce mois-ci n'a pas encore été annoncée à l'autre famille.
        let la = |p: Pid| self.vivant(p) || self.personnes[p].mort == Some(self.date);
        for p in self.promesses.iter().flat_map(|k| [k.a, k.b]) { if !la(p) || self.personnes[p].conjoint.is_some() { non.push(format!("{} : une promesse sans objet", self.nom(p))); } }
        for k in &self.captifs { if !self.vivant(k.qui) || !self.adulte(k.qui) || self.bande_de(k.qui).is_some() { non.push(format!("{} n'a rien à faire en geôle", self.nom(k.qui))); } }
        for (i, b) in self.bandes.iter().enumerate() {
            if b.gens.is_empty() || b.gens.iter().any(|&p| !self.vivant(p) || !self.adulte(p)) { non.push("une bande de morts ou d'enfants".into()); }
            if self.bandes[..i].iter().any(|c| c.entre == b.entre) { non.push("deux bandes sur la même route".into()); }
        }
        // La prime d'un mort se touche encore le mois où il tombe.
        for t in &self.tetes { if !la(t.qui) { non.push(format!("on cherche {}, qui est mort", self.nom(t.qui))); } }
    }

    /// Là où l'on range des vivants, pas de mort. Le monde s'ouvre ici champ par champ, sans « .. », exprès : un champ nouveau ne se compile pas
    /// tant qu'on n'a pas dit s'il désigne des gens, et pourquoi l'un d'eux aurait le droit d'être mort.
    fn lois_des_vivants(&self, non: &mut Vec<String>) {
        let Monde {
            // Personne n'y est désigné : de l'or, des dates, des lieux, des maisons, des événements.
            cfg: _, alea: _, verbe: _, dits: _, nb_maisons: _, date: _, joues: _, idx_rumeurs: _, evts: _, pactes: _, guerres: _, trone: _, tournoi: _, fleaux: _, a_eprouver: _, meutes: _, meutes_vues: _,
            penuries: _, evts_juges: _, evts_vus: _, evts_annonces: _, evts_precises: _, evts_retombes: _, epoques: _, echos: _, fleuve: _, peages: _, crues: _, galeries: _, sieges: _, foire: _, appels: _, manoirs: _, cours: _, prix: _, trajets: _, passages: _, nourris: _,
            or_initial: _, or_frappe: _, meteo: _, evt_meteo: _, a_regler: _,
            // Les gens eux-mêmes, et les index : `lois_des_places` les relit.
            personnes: _, vivants: _, par_lieu, par_maison: _, familles: _,
            // Ce qui est arrivé reste arrivé, même à un mort : meurtres, bruits, cartes, chansons, tombes, trouvailles, reliques, malades guéris, terres brûlées.
            suspects: _, contestes: _, droits: _, attentes: _, revenants: _, rumeurs: _, mysteres: _, cartes: _, palmares: _, remis: _, ruines: _, trouvailles: _, perdus: _, reliques: _, saints: _, nouvelles: _, chansons: _, friches: _, a_enterrer: _,
            // Un serment attend qu'on le reprenne. Des sceaux sans personne sont une charge à donner. Une armure se rend en fin d'année. Une défaite ne se retient que pour qui se bat encore.
            jures: _, senechal: _, cottes: _, revers: _,
            // Le joueur meurt dans la bulle, et y choisit la suite ; ceux qui venaient le voir l'apprennent en arrivant. Un feu prend le mois même. D'autres prennent les pierres d'un toit dont tout le monde est mort.
            joueur: _, visites: _, etincelles: _, brulis: _,
            maisons, lieux, enquetes, promesses, projets, audiences, litiges, suite, tetes, captifs, bandes, compagnies, malades, facons, animaux, masques, dettes, asiles, pelerins, heresies, contrats, barrage,
            menestrels, ecoles, passeurs, ennemis, mordus, voiles, guildes, fugues, eclats, testaments,
        } = self;
        let mut v: Vec<(&str, Pid)> = vec![];
        for m in maisons.iter().filter(|m| m.eteinte.is_none()) { v.extend(m.chef.map(|p| ("à la tête d'une maison", p))); v.extend(m.regent.map(|p| ("régent", p))); }
        // Un hameau désert, ou sans un adulte pour reprendre la clé, garde le nom de son dernier maître. L'exilé arrivé ce mois-ci la prendra le mois prochain.
        let releve = |gens: &Vec<Pid>| gens.iter().any(|&p| self.adulte(p) && !self.joue(p) && self.captif(p).is_none() && self.personnes[p].maison.is_none() && self.personnes[p].evts.last().is_none_or(|&e| self.evts[e].date < self.date));
        for t in lieux.iter().zip(par_lieu).filter(|(l, gens)| l.hameau.is_none() || releve(gens)).filter_map(|(l, _)| l.tenure.as_ref()) { v.push(("maître d'une terre", t.maitre)); v.extend(t.gardes.iter().map(|&p| ("garde", p))); }
        v.extend(enquetes.iter().map(|k| ("en train d'enquêter", k.qui)));
        v.extend(promesses.iter().flat_map(|k| [k.a, k.b]).map(|p| ("promis en mariage", p)));
        // Celui qu'on vise peut mourir avant qu'on l'apprenne : le projet tombe à l'étape suivante.
        v.extend(projets.iter().map(|k| ("en plein projet", k.qui)));
        v.extend(audiences.iter().flat_map(|k| [("accusé", k.accuse), ("plaignant", k.plaignant)]));
        v.extend(litiges.iter().flat_map(|k| [k.entre.0, k.entre.1]).map(|p| ("en procès", p)));
        v.extend(suite.iter().map(|&p| ("à la suite du joueur", p)));
        v.extend(tetes.iter().map(|k| ("recherché", k.qui)));
        v.extend(captifs.iter().flat_map(|k| [("captif", k.qui), ("geôlier", k.par)]));
        v.extend(bandes.iter().flat_map(|k| &k.gens).map(|&p| ("dans les bois", p)));
        v.extend(compagnies.iter().flat_map(|k| &k.gens).map(|k| ("sur les routes", k.0)));
        for k in malades { v.push(("malade", k.qui)); v.extend(k.garde.map(|p| ("au chevet d'un malade", p))); }
        v.extend(facons.iter().flat_map(|k| [("en attente d'une armure", k.pour), ("à la forge", k.artisan)]));
        v.extend(animaux.iter().filter(|k| k.mort.is_none()).filter_map(|k| k.maitre).map(|p| ("maître d'une bête", p)));
        v.extend(masques.iter().map(|k| ("sous un faux nom", k.qui)));
        v.extend(dettes.iter().flat_map(|k| [("endetté", k.de.qui), ("créancier", k.a.qui)]));
        v.extend(asiles.iter().flat_map(|k| [("réfugié", k.qui), ("gardien d'un asile", k.gardien)]));
        v.extend(pelerins.iter().map(|k| ("en pèlerinage", k.qui)));
        v.extend(heresies.iter().flat_map(|k| &k.gens).map(|&p| ("dans une hérésie", p)));
        v.extend(contrats.iter().map(|k| ("à la solde d'une maison", k.chef)));
        v.extend(barrage.iter().map(|k| ("en travers d'une route", k.par)));
        v.extend(menestrels.iter().map(|&p| ("ménestrel", p)));
        v.extend(ecoles.iter().filter(|k| k.fin.is_none()).flat_map(|k| [("maître d'un élève", k.maitre), ("élève", k.eleve)]));
        v.extend(passeurs.iter().map(|&p| ("passeur", p)));
        v.extend(ennemis.iter().flat_map(|k| [("en quête d'un ennemi", k.qui), ("cherché par un ennemi", k.cible)]));
        v.extend(mordus.iter().map(|k| ("à la table de jeu", k.qui)));
        for k in voiles { v.extend(k.gens.iter().map(|&p| ("en mer", p))); v.extend(k.prises.iter().map(|x| ("emmené par la mer", x.qui))); }
        // Un contrat est payé d'avance : la mort de qui l'a payé n'y change rien.
        for k in guildes { v.extend(k.gens.iter().map(|&p| ("dans une guilde", p))); v.extend(k.commandes.iter().map(|x| ("visé par un contrat", x.cible))); }
        v.extend(fugues.iter().map(|k| ("en fugue", k.qui)));
        v.extend(eclats.iter().map(|k| ("chargé d'éclats", k.0)));
        v.extend(testaments.iter().flat_map(|k| [("testateur", k.0), ("héritier désigné", k.1)]));
        // Une mort de ce mois-ci n'est pas encore connue de tous.
        for (quoi, p) in v { if self.personnes[p].mort.is_some_and(|m| m < self.date) { non.push(format!("{} est mort, et encore {quoi}", self.nom(p))); } }
    }

    /// Les index disent la même chose qu'une relecture complète, et toute terre a un maître.
    fn lois_des_places(&self, non: &mut Vec<String>) {
        let (mut lieux, mut maisons, mut vivants) = (vec![vec![]; self.lieux.len()], vec![vec![]; self.maisons.len()], vec![]);
        for (i, p) in self.personnes.iter().enumerate().filter(|x| x.1.mort.is_none()) {
            vivants.push(i);
            lieux[p.lieu].push(i);
            if let Some(m) = p.maison { maisons[m].push(i); }
        }
        if vivants != self.vivants { non.push("l'index des vivants est faux".into()); }
        for (l, _) in lieux.iter().enumerate().filter(|(l, v)| **v != self.par_lieu[*l]) { non.push(format!("l'index {} est faux", de(&self.lieux[l].nom))); }
        for (m, _) in maisons.iter().enumerate().filter(|(m, v)| **v != self.par_maison[*m]) { non.push(format!("l'index des {} est faux", self.nom_maison(m))); }
        for (m, n) in (0..self.maisons.len()).filter(|&m| self.active(m)).flat_map(|m| (0..m).filter(|&n| self.active(n)).map(move |n| (m, n))) { if self.maisons[m].famille == self.maisons[n].famille { non.push(format!("deux maisons {}", self.nom_maison(m))); } }
        for m in (0..self.maisons.len()).filter(|&m| self.active(m)) { if self.lieux[self.maisons[m].siege].proprietaire != m { non.push(format!("les {} siègent chez les autres", self.nom_maison(m))); } }
        if !self.active(self.trone) { non.push("une maison éteinte tient le trône".into()); }
        for l in &self.lieux { if !self.active(l.proprietaire) { non.push(format!("{} est à une maison éteinte", l.nom)); } }
        for m in self.maisons.iter().filter(|m| m.eteinte.is_none() && self.lieux[m.siege].hameau.is_some()) { non.push(format!("les {} siègent dans un hameau", self.familles[m.famille].nom)); }
    }
}

/// Dix-huit ans, en mois.
const ADULTE: Date = 18 * 12;

fn en_double(mut v: Vec<Pid>) -> Vec<Pid> {
    v.sort_unstable();
    let mut d: Vec<Pid> = v.windows(2).filter(|x| x[0] == x[1]).map(|x| x[0]).collect();
    d.dedup();
    d
}

#[cfg(test)]
mod essais {
    use super::*;

    /// Une loi que rien n'enfreint ne dit pas si elle regarde : on lui montre un mort dans une liste.
    #[test]
    fn un_mort_dans_une_liste_se_voit() {
        let mut w = crate::sim::creer(Config { graine: 10, annees: 5, population: 200 });
        w.avancer(12);
        assert_eq!(w.lois(0), Vec::<String>::new());
        let p = w.vivants.iter().copied().find(|&p| w.adulte(p) && w.personnes[p].maison.is_none()).unwrap();
        w.suite.push(p);
        assert_eq!(w.lois(0), Vec::<String>::new());
        let e = w.evts.len() - 1;
        w.mourir(p, "une fièvre".into(), e);
        assert!(!w.lois(0).iter().any(|f| f.contains("à la suite")), "le mois même, la nouvelle n'est pas encore connue");
        w.date += 1;
        assert!(w.lois(0).iter().any(|f| f.contains("est mort, et encore à la suite du joueur")));
    }
}
