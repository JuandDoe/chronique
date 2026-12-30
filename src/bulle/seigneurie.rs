//! Tenir un village : ce qu'on y décide, qui l'on y juge, et comment on l'a pris. Les règles sont dans `sim/seigneurie.rs`.
//!
//! Repères : Tenir un village (`Tenure`, `Lieu::fief()`) : le recevoir, l'acheter, le prendre ; impôt, litiges, émeutes. Un hameau a aussi sa `Tenure` ; `Motif` dit pourquoi l'on se bat. Aussi : `src/sim/seigneurie.rs`.

use super::*;
use crate::sim::{seigneurie::{Titre, JUSTE, LEGERE, LOURDE}, pays::Travaux, Motif};

impl Bulle {
    pub fn mon_fief(&self) -> Option<Lid> { self.w.fief_de(self.moi) }
    fn dans_mon_fief(&self) -> bool { self.route.is_none() && self.mon_fief() == Some(self.lieu) }

    // ---------- Chez soi ----------

    /// Ce qu'un seigneur décide dans son village, où qu'il s'y tienne.
    pub(super) fn choix_du_seigneur(&self) -> (String, Choses) {
        let (w, l) = (&self.w, self.lieu);
        let (t, x) = (w.ten(l), &w.lieux[l]);
        let humeur = match x.colere { ..=10 => "On te salue.", 11..=45 => "On grogne un peu.", 46..=80 => "Les conversations s'arrêtent quand tu passes.", _ => "Quelqu'un a craché sur ta porte." };
        let mut mots = format!("{} habitants, {} dans leurs bourses, {} mesures de grain. Tu prends {} pièces sur cent. {humeur}", x.peuple, pieces(x.or()), x.grenier, t.taille);
        if t.emeute { mots += " Le village attend ta réponse, et il n'attendra pas longtemps."; }
        else { mots += &format!("\n{}", self.etat_de_siege()); }
        let mut v: Choses = vec![];
        for a in w.audiences.iter().filter(|a| a.lieu == l && w.vivant(a.accuse) && w.juge_de(a) == Some(self.moi)).take(2) { v.push((format!("juger {}, qu'on accuse {}", w.nom(a.accuse), a.pourquoi), 0, Offre::Juger(a.accuse))); }
        v.extend(self.oser_fonder());
        if let Some(k) = w.litiges.iter().find(|k| k.lieu == l) { v.push((format!("entendre {} et {} : {}", w.nom(k.entre.0), w.nom(k.entre.1), k.quoi), 0, Offre::Entendre)); }
        for (n, quoi) in [(LEGERE, "alléger l'impôt"), (JUSTE, "lever l'impôt d'usage"), (LOURDE, "presser le village")] { if n != t.taille { v.push((format!("{quoi} : {n} pièces sur cent"), 0, Offre::Taille(n))); } }
        v.push(("changer un usage".into(), 0, Offre::Moeurs));
        if !self.choix_des_travaux().is_empty() { v.push(("changer le pays : les bois, les champs, la pierre".into(), 0, Offre::Travaux(None))); }
        v.extend(self.choix_de_la_chaine());
        v.extend(self.choix_du_maitre());
        let n = self.mes_hommes().len();
        if n > 0 { v.push((format!("emmener tes gardes ({n})"), 0, Offre::Lever)); }
        (mots, v)
    }

    /// Ce qu'on peut changer au pays, pour de bon.
    pub(super) fn choix_des_travaux(&self) -> Choses {
        Travaux::TOUS.into_iter().filter(|&t| self.w.peut_travailler(self.lieu, t)).map(|t| (match t {
            Travaux::Defricher => "faire abattre un bois, et y labourer", Travaux::Arracher => "faire arracher les ronces d'un champ perdu",
            Travaux::Murer => "commencer des murs : quatre ans, si la caisse du lieu suit", Travaux::Ponter => "jeter un pont de pierre sur le fleuve",
        }.into(), t.prix(), Offre::Travaux(Some(t)))).collect()
    }

    /// Les gardes d'ici qui peuvent nous suivre tout de suite.
    fn mes_hommes(&self) -> Vec<Pid> {
        let place = self.places().saturating_sub(self.bande.len());
        self.w.ten(self.lieu).gardes.iter().copied().filter(|&q| !self.bande.contains(&q) && self.w.vivant(q) && self.indice(q).is_some_and(|i| self.tranquille(i))).take(place).collect()
    }

    // ---------- Obtenir une terre ----------

    /// Au manoir de la maison m : ce qu'elle donnerait, ou vendrait.
    pub(super) fn choix_de_la_terre(&self, m: Mid) -> Choses {
        let (w, moi) = (&self.w, self.moi);
        if self.mon_fief().is_some() || w.personnes[moi].maison.is_some() { return vec![]; }
        let (Some(l), Some(d)) = (w.terre_a_ceder(m), w.decideur(m)) else { return vec![] };
        let nom = &w.lieux[l].nom;
        let mut v = vec![];
        if self.serment.is_some_and(|s| s.0 == m) && w.personnes[moi].metier == Metier::Chevalier && w.opinion(d, moi) >= 30 { v.push((format!("demander une terre, en échange de tes services : {nom}"), 0, Offre::Solliciter(l))); }
        // On ne parle pas de vendre un village à qui n'en a pas la moitié du prix.
        if w.vendrait(m) && w.opinion(d, moi) > -20 && w.personnes[moi].or() * 2 >= w.prix_d_une_terre(l) { v.push((format!("acheter {nom}, ses gens et son impôt"), w.prix_d_une_terre(l), Offre::Acquitter(l))); }
        v
    }

    /// Dans un village qui n'est pas à nous, avec des hommes derrière soi.
    pub(super) fn lorgner_sur_le_village(&mut self) {
        let l = self.lieu;
        let m = self.w.lieux[l].proprietaire;
        let hameau = self.w.lieux[l].hameau.is_some();
        if hameau || self.bande.len() < 2 || self.mon_fief().is_some() || self.w.maisons[m].siege == l { 
            return self.noter(match (self.bande.len() < 2 || hameau, self.mon_fief()) {
                (true, _) => "Cette terre n'est pas à toi. Le long d'une route, personne ne dirait rien.",
                (_, Some(_)) => "Tu as déjà un village. On n'est pas à deux endroits à la fois.",
                _ => "La maison vit ici, derrière de vrais murs. Pas avec ce que tu as.",
            }.into());
        }
        if self.bataille.is_some() || self.duel.is_some() || self.menace().is_some() { return self.noter("Ce n'est pas le moment.".into()); }
        let x = &self.w.lieux[l];
        let a_qui = match x.maitre() { Some(q) => format!("{} tient ce village pour la maison {}.", self.w.nom(q), self.w.nom_maison(m)), None => format!("Ce village paie la maison {}.", self.w.nom_maison(m)) };
        let mots = format!("{a_qui} {}", if x.colere > 50 { "On y serre les dents. Certains te suivraient." } else { "On n'y a pas demandé à être délivré." });
        let trahir = self.serment.is_some_and(|s| s.0 == m);
        self.proposer(x.nom.clone(), mots, vec![(if trahir { "prendre ce village, et trahir ton serment" } else { "prendre ce village par la force" }.into(), 0, Offre::Prendre)]);
    }

    fn prendre_ce_village(&mut self) {
        let (l, siens) = (self.lieu, self.les_miens());
        let Some(champ) = self.w.marcher_sur(self.moi, l, &siens) else { return self.noter("Personne ne se met en travers. Personne ne te suit non plus. Ce n'est pas ainsi qu'on prend un village.".into()) };
        if self.serment.is_some_and(|s| s.0 == champ.maisons[1]) { self.serment = None; }
        let (n, avec) = (champ.camps[1].len(), champ.camps[0].len());
        self.deployer(champ, siens);
        self.noter(format!("Vous vous comptez sur la route. {} En face, ils sont {n}.", match avec { 0 => "Personne d'ici ne s'est joint à toi.".into(), 1 => "Quelqu'un d'ici t'a rejoint, une fourche à la main.".into(), n => format!("{n} villageois t'ont rejoint, avec ce qu'ils ont trouvé.") }));
    }

    // ---------- Juger ----------

    fn tenir_audience(&mut self, c: Pid) {
        let w = &self.w;
        let Some(a) = w.audiences.iter().find(|a| a.accuse == c) else { return };
        let n = w.temoins_de(a).len();
        let sait = a.rumeur.is_some_and(|r| w.personnes[self.moi].croyances.contains_key(&r));
        let mots = format!("{} l'accuse {}. {} {}", w.nom(a.plaignant), a.pourquoi, match n { 0 => "Personne d'autre n'est venu.".into(), 1 => "Quelqu'un est venu le répéter.".into(), n => format!("Ils sont {n} à le répéter.") },
            if sait { "Toi aussi, tu l'as entendu dire." } else { "Toi, tu n'en sais rien." });
        let v = vec![("la corde".to_string(), 0, Offre::Sentence(c, Verdict::Mort)), (if w.femme(c) { "qu'on la chasse" } else { "qu'on le chasse" }.into(), 0, Offre::Sentence(c, Verdict::Exil)), ("il n'y a rien à juger".into(), 0, Offre::Sentence(c, Verdict::Grace))];
        self.proposer(format!("{} devant toi", self.w.nom(c)), mots, v);
    }

    fn entendre_le_litige(&mut self) {
        let w = &self.w;
        let Some(k) = w.litiges.iter().find(|k| k.lieu == self.lieu).copied() else { return };
        let (a, b) = k.entre;
        let (ha, hb) = (w.personnes[a].traits.honneur, w.personnes[b].traits.honneur);
        // Un témoin, s'il en reste. Sinon, ce qu'on dit d'eux ne prouve rien, mais c'est tout ce qu'on a.
        let d = w.droits.iter().find(|d| Some(d.evt) == k.sur);
        let vu = d.map(|d| w.temoins(d)).unwrap_or_default();
        let dit = if let (Some(&t), Some(d)) = (vu.first(), d) { format!("{} s'en souvient : c'est à {}.", w.nom(t), w.nom(d.qui)) } else if let Some(d) = d.filter(|d| d.ecrit) { format!("Il y a une feuille, dans le coffre. Elle dit {}.", w.nom(d.qui)) } else if (ha - hb).abs() < 15 { "Au village, on hausse les épaules : l'un vaut l'autre.".into() } else { let (x, y) = if ha > hb { (a, b) } else { (b, a) }; format!("Au village, on prend plutôt {} au sérieux que {}.", w.nom(x), w.nom(y)) };
        let mut v: Choses = vec![(format!("donner raison à {}", w.nom(a)), 0, Offre::Raison(Some(true), 0)), (format!("donner raison à {}", w.nom(b)), 0, Offre::Raison(Some(false), 0)), ("couper la poire en deux".into(), 0, Offre::Raison(None, 0))];
        let riche = w.personnes[a].or() >= w.personnes[b].or();
        let r = if riche { a } else { b };
        if w.personnes[r].or() >= 8 && w.personnes[r].traits.honneur < 60 { v.push((format!("donner raison à {}, qui a posé 6 pièces sur le banc", w.nom(r)), 0, Offre::Raison(Some(riche), 6))); }
        self.proposer("Deux villageois, une histoire".into(), format!("{} et {} parlent en même temps. Il s'agit d'{}. {dit}", w.nom(a), w.nom(b), k.quoi), v);
    }

    // ---------- Quand le village vient à nous ----------

    /// Le meneur dit ce qu'il a à dire. La suite dépend de l'impôt.
    pub(super) fn recevoir_les_doleances(&mut self, q: Pid) {
        self.parole = Some((q, "« On ne mangera pas cet hiver, si tu prends autant. Baisse l'impôt. Sinon, ce ne sera pas moi tout seul, devant ta porte. »".into(), self.tic));
        if let Some(l) = self.mon_fief() { self.noter(format!("{} te donne deux mois.", self.w.lieux[l].nom)); }
    }

    /// À l'automne, et quand une affaire attend.
    pub(super) fn tenir_son_rang_de_seigneur(&mut self) {
        let Some(l) = self.mon_fief() else { return };
        let nom = self.w.lieux[l].nom.clone();
        if self.w.date.rem_euclid(12) == 9 { let n = self.w.ten(l).rente; self.noter(format!("L'impôt {} : {} pour toi.", de(&nom), pieces(n.max(0)))); }
        if self.w.litiges.iter().any(|k| k.lieu == l && k.depuis == self.w.date) { self.noter(format!("Deux villageois {} attendent que tu tranches.", de(&nom))); }
        let juger = self.w.audiences.iter().any(|a| a.lieu == l && a.quand == self.w.date && self.w.juge_de(a) == Some(self.moi));
        if juger { self.noter(format!("On attend ton jugement, à {nom}.")); }
    }

    // ---------- Choisir ----------

    pub(super) fn seigneurier(&mut self, o: Offre, prix: i64) {
        let (moi, l) = (self.moi, self.lieu);
        if matches!(o, Offre::Taille(_) | Offre::Moeurs | Offre::Edicter(..) | Offre::Lever | Offre::Juger(_) | Offre::Sentence(..) | Offre::Entendre | Offre::Raison(..)) && !self.dans_mon_fief() && !(self.ma_maison().is_some() && matches!(o, Offre::Juger(_) | Offre::Sentence(..))) { return; }
        match o {
            Offre::Moeurs => {
                let l = self.lieu;
                let v: Choses = Usance::TOUTES.into_iter().map(|u| { let sens = if self.w.coutume(l, u) > 0 { -1 } else { 1 }; (format!("désormais, {}", u.dit(sens)), 0, Offre::Edicter(u, sens)) }).collect();
                let ici: Vec<&str> = Usance::TOUTES.into_iter().filter(|&u| self.w.coutume(l, u) != 0).map(|u| u.dit(self.w.coutume(l, u))).collect();
                self.proposer("Les usages".into(), if ici.is_empty() { "Ici, chacun fait à son idée.".into() } else { format!("Ici, {}.", ici.join(" ; ")) }, v);
            }
            Offre::Edicter(u, sens) => { self.w.imposer_un_usage(self.moi, self.lieu, u, sens); self.noter("Tu l'as dit une fois, sur la place. On a hoché la tête sans te regarder.".into()); }
            Offre::Travaux(None) => {
                let (w, v) = (&self.w, &self.w.lieux[l].visage);
                let n = |n: usize| match n { 0 => "aucun".to_string(), 1 => "un".into(), n => n.to_string() };
                let murs = match v.murs { None => "Pas de murs.".into(), Some(_) if w.emmure(l).is_some() => "Des murs tout autour.".to_string(), Some(m) => format!("{} pans de mur sur quatre.", m.pans) };
                let mots = format!("Pris sur les arbres : {}. Laissés aux ronces : {}. {murs}", n(v.defriches.len()), n(v.ronces.len()));
                let v = self.choix_des_travaux();
                self.proposer(format!("Le pays autour {}", de(&self.w.lieux[l].nom)), mots, v);
            }
            Offre::Travaux(Some(t)) => {
                if !self.w.peut_travailler(l, t) || self.w.lieux[l].maitre() != Some(moi) { return; }
                self.w.ordonner_des_travaux(moi, l, t);
                self.remodeler();
                self.noter(match t {
                    Travaux::Defricher => "Les haches sont parties avant le jour. Le soir, on voit plus loin.", Travaux::Arracher => "Sous les ronces, il y avait encore les sillons.",
                    Travaux::Murer => "On a posé le premier pan. Vu de dehors, il fait déjà réfléchir.", Travaux::Ponter => "De la pierre d'une rive à l'autre. L'eau devra faire avec.",
                }.into());
            }
            Offre::Taille(n) => {
                let emeute = self.w.ten(l).emeute;
                let baisse = n < self.w.ten(l).taille;
                self.w.fixer_la_taille(l, n);
                self.noter(match (baisse, emeute) { (true, true) => "On te remercie du bout des lèvres. Les fourches retournent au foin.", (true, false) => "La nouvelle fait le tour du village avant toi.", _ => "Personne ne dit rien. C'est mauvais signe." }.into());
            }
            Offre::Solliciter(x) | Offre::Acquitter(x) => {
                let m = self.w.lieux[l].proprietaire;
                self.w.payer(Bourse::Lieu(l), Bourse::Maison(m), prix);
                let (titre, causes) = if matches!(o, Offre::Solliciter(_)) { (Titre::Recu, self.w.personnes[moi].evts.iter().rev().copied().find(|&e| self.w.evts[e].genre == Genre::Anoblissement).into_iter().collect()) } else { (Titre::Achete, vec![]) };
                self.w.infeoder(moi, x, titre, causes);
                self.noter(format!("Un parchemin, un sceau, une clé trop grosse. {} est à toi. Il faudra encore que {0} le sache.", self.w.lieux[x].nom));
            }
            Offre::Prendre => self.prendre_ce_village(),
            Offre::Lever => for q in self.mes_hommes() {
                self.w.accompagner(q, moi, l);
                self.bande.push(q);
                self.repas.insert(q, self.tic);
                self.noter(format!("{} prend sa pique et te suit.", self.w.nom(q)));
            },
            Offre::Juger(c) => self.tenir_audience(c),
            Offre::Sentence(c, v) => {
                self.w.juger_chez_soi(c, v);
                self.noter(match v { Verdict::Mort => "Tu l'as dit à voix basse. Tout le monde a entendu.", Verdict::Exil => "On lui laisse jusqu'au soir pour partir.", Verdict::Grace => "La salle se vide. Quelqu'un claque la porte." }.into());
                if v == Verdict::Mort && self.w.vivant(c) { return; }
                let w = &self.w;
                self.corps.retain(|c| w.vivant(c.qui));
            }
            Offre::Entendre => self.entendre_le_litige(),
            Offre::Raison(pour, or) => {
                self.w.trancher_le_litige(l, pour, or);
                self.noter(match (pour, or) { (None, _) => "Ils repartent chacun de leur côté, aussi mécontents l'un que l'autre.", (_, 0) => "L'un sourit. L'autre te regarde longtemps.", _ => "Six pièces, encore tièdes. L'autre les a vues." }.into());
            }
            _ => {}
        }
    }

    /// Le but de la bataille en cours, s'il n'y a pas de guerre derrière.
    pub(super) fn coup_de_main(&self) -> Option<Motif> { self.bataille.as_ref().map(|b| b.champ.motif).filter(|b| !matches!(b, Motif::Guerre(_))) }
}
