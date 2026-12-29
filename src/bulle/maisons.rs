//! Notre maison, si l'on a eu l'audace d'en fonder une : le coffre, les vassaux, les pactes, les guerres qu'on déclare, et le fauteuil où il ne fait pas bon s'asseoir. Les autres maisons font de même dans `sim/maisons.rs`.
//!
//! Repères : Fonder sa maison (`peut_fonder()`, `Blason`), les pactes, les appels d'alliés (`Appel`), les guerres que déclare le joueur, l'héritier d'une maison. Un manoir bâti après coup est dans `Monde.manoirs` : le
//! plan du village n'en bouge pas. Aussi : `src/sim/maisons.rs`, `jeu/src/bannieres.rs`.

use super::*;
use crate::sim::{maisons::{FONDER, MARCHER}, seigneurie::{Titre, JUSTE, LEGERE, LOURDE}};

impl Bulle {
    /// La maison que nous menons.
    pub fn ma_maison(&self) -> Option<Mid> { self.w.maison_de(self.moi) }
    pub(super) fn au_siege(&self) -> Option<Mid> { self.ma_maison().filter(|&m| self.route.is_none() && self.w.maisons[m].siege == self.lieu) }

    pub(super) fn oser_fonder(&self) -> Option<(String, i64, Offre)> {
        self.w.peut_fonder(self.moi).filter(|&l| l == self.lieu).map(|_| (format!("fonder ta maison : {FONDER} pièces au coffre, un drap peint, et des ennemis"), 0, Offre::Peindre))
    }

    // ---------- Chez nous ----------

    pub(super) fn choix_de_ma_maison(&self, m: Mid) -> (String, Choses) {
        let (w, moi) = (&self.w, self.moi);
        let q = &w.maisons[m];
        let mut v: Choses = vec![];
        let guerre = w.guerres.iter().find(|g| !g.finie && (g.attaque.contains(&m) || g.defense.contains(&m)));
        if let Some(g) = guerre {
            v.push(("partir te battre, à la tête des tiens".into(), 0, Offre::Combattre));
            if g.attaque[0] == m || g.defense[0] == m { v.push(("envoyer un drap blanc".into(), 0, Offre::Treve)); }
            if q.or() >= 45 && !w.contrats.iter().any(|c| c.pour == m) { v.push(("chercher des lames à louer".into(), 0, Offre::Lames)); }
        } else if !w.guerres_possibles(m).is_empty() { v.push(("déclarer une guerre".into(), 0, Offre::Declarer(None))); }
        if let Some(a) = w.audiences.iter().find(|a| w.vivant(a.accuse) && w.juge_de(a) == Some(moi)) { v.push((format!("juger {}, qu'on accuse {}", w.nom(a.accuse), a.pourquoi), 0, Offre::Juger(a.accuse))); }
        v.push(("ouvrir le coffre".into(), 0, Offre::Tresor(None)));
        let taux = q.taux.unwrap_or(JUSTE);
        let (n, quoi) = match taux { LEGERE => (JUSTE, "revenir à l'impôt d'usage"), JUSTE => (LOURDE, "presser tes villages"), _ => (LEGERE, "alléger l'impôt") };
        v.push((format!("{quoi} : {n} pièces sur cent"), 0, Offre::Imposer(n)));
        if !self.a_doter().is_empty() { v.push(("donner une terre à l'un des tiens".into(), 0, Offre::Doter(None))); }
        if w.trone == m && self.decret != Some(w.date.div_euclid(12)) { v.push(("t'asseoir dans le fauteuil du Haut-Siège".into(), 0, Offre::Regner(None))); }
        v.push(("dormir dans ton lit, et te remettre".into(), 0, Offre::Dormir));
        if self.demarche != Some(w.date) { if let Some(x) = self.a_marier(m) { v.push((format!("chercher un parti pour {}", w.personnes[x].prenom), 0, Offre::Marier(x))); } }
        let t = w.terres(m);
        let humeur = t.iter().map(|&l| w.lieux[l].colere).max().unwrap_or(0);
        let mut mots = format!("Maison {}, {}. {}, {} dans le coffre. Tu prends {taux} pièces sur cent. {}", w.nom_maison(m), q.blason.dit(), match t.len() { 1 => "Un seul village".into(), n => format!("{n} villages") }, pieces(q.or()),
            match humeur { ..=20 => "On te salue bas.", 21..=60 => "On te salue.", _ => "Quelque part, on aiguise des faux." });
        if let Some(g) = guerre { mots += &format!(" C'est la {}.", g.nom); }
        (mots, v)
    }

    /// Ceux de la bande qui pourraient tenir une terre, et les terres que personne ne tient.
    fn a_doter(&self) -> Vec<(Pid, Lid)> {
        let Some(m) = self.ma_maison() else { return vec![] };
        let w = &self.w;
        let terres: Vec<Lid> = w.terres(m).into_iter().filter(|&l| l != w.maisons[m].siege && w.lieux[l].tenure.is_none() && w.lieux[l].hameau.is_none()).collect();
        self.bande.iter().copied().filter(|&q| w.adulte(q) && w.personnes[q].maison.is_none() && w.fief_de(q).is_none()).flat_map(|q| terres.iter().take(3).map(move |&l| (q, l))).collect()
    }

    fn a_marier(&self, m: Mid) -> Option<Pid> {
        let w = &self.w;
        w.membres(m).into_iter().filter(|&x| x != self.moi && w.adulte(x) && w.age(x) < 45 && w.personnes[x].conjoint.is_none() && w.promis(x).is_none() && w.captif(x).is_none() && w.proche(x, self.moi) >= 2).max_by_key(|&x| (w.age(x), x))
    }

    // ---------- Les autres maisons ----------

    pub(super) fn parler_d_alliance(&self, q: Pid) -> Option<Choses> {
        let (w, m, n) = (&self.w, self.ma_maison()?, self.w.maison_de(q)?);
        if m == n || w.pacte(m, n).is_some() || w.guerres.iter().any(|g| !g.finie && [m, n].iter().all(|x| g.attaque.contains(x) || g.defense.contains(x))) { return None; }
        Some(vec![(format!("proposer un pacte aux {}", w.nom_maison(n)), 0, Offre::Pacter(q))])
    }

    /// Un chef a fait la route pour nous parler.
    pub(super) fn recevoir_un_pair(&mut self, q: Pid, affaire: Affaire) {
        let (Some(n), Some(m)) = (self.w.personnes[q].maison, self.ma_maison()) else { self.parole = Some((q, "« J'étais venu parler à une maison. Je ne vois qu'un manteau. »".replace("venu", if self.w.femme(q) { "venue" } else { "venu" }), self.tic)); return };
        let nom = self.w.nom_maison(n).to_string();
        if affaire == Affaire::Appel {
            let Some(a) = self.w.appels.iter().find(|a| a.allie == m && a.par == n).copied() else { return };
            let g = self.w.guerres[a.guerre].nom.clone();
            self.noter(format!("Les {nom} sont attaqués. Tu avais juré."));
            return self.proposer(self.w.nom(q), format!("« On nous attaque. C'est la {g}, si tu veux un nom. Le pacte porte ton sceau. »"), vec![("faire sonner la cloche, et venir".into(), 0, Offre::Repondre(true)), ("dire que les routes sont mauvaises".into(), 0, Offre::Repondre(false))]);
        }
        if !self.w.signerait(m, self.moi, n) { return; }
        self.proposer(self.w.nom(q), format!("« Les {nom} se souviennent de qui les aide. Et toi, qui viendra, le jour où ce sera ton tour ? »"), vec![("signer".into(), 0, Offre::Pacter(q)), ("répondre que tu y penseras".into(), 0, Offre::Repondre(false))]);
    }

    // ---------- Choisir ----------

    pub(super) fn gouverner(&mut self, o: Offre) {
        let moi = self.moi;
        match o {
            Offre::Peindre => {
                if self.w.personnes[moi].or() < FONDER { return self.noter(format!("Un coffre vide, cela s'entend. Il faut {FONDER} pièces.")); }
                let v = self.w.blasons_libres(self.w.maisons.len()).into_iter().enumerate().map(|(k, (b, d))| (format!("{} : « {d} »", b.dit()), 0, Offre::Clouer(k))).collect();
                return self.proposer("Le peintre attend".into(), "Après cela, la maison à qui tu dois ce village ne sera plus ta maison. Elle le prendra mal.".into(), v);
            }
            Offre::Clouer(k) => {
                let Some(l) = self.w.peut_fonder(moi).filter(|&l| l == self.lieu && self.w.personnes[moi].or() >= FONDER) else { return };
                let Some(&(b, d)) = self.w.blasons_libres(self.w.maisons.len()).get(k) else { return };
                let m = self.w.fonder_sa_maison(moi, l, b, d);
                self.serment = None;
                self.scene += 1;
                self.noter(format!("Le drap sèche au vent. Maison {}. Quelqu'un, en bas, a enlevé son chapeau.", self.w.nom_maison(m)));
            }
            _ => {}
        }
        let Some(m) = self.ma_maison() else { return };
        match o {
            Offre::Pacter(q) => {
                let Some(n) = self.w.maison_de(q) else { return };
                if !self.w.signerait(m, moi, n) {
                    let parjure = self.w.personnes[moi].renom == Some(Renom::Parjure);
                    self.parole = Some((q, if parjure { "« Ta parole ? Tout le monde sait ce qu'elle pèse. »" } else if self.w.opinion(q, moi) <= 4 { "« Un pacte, c'est pour les gens en qui j'ai confiance. »" } else { "« Pas maintenant. J'ai déjà juré assez de choses. »" }.into(), self.tic));
                    return;
                }
                self.w.jurer_un_pacte(m, n, String::new());
                self.noter(format!("Deux sceaux, encore chauds. Si l'on attaque les {}, on viendra te chercher.", self.w.nom_maison(n)));
            }
            Offre::Repondre(vient) => {
                if !self.w.appels.iter().any(|a| a.allie == m) { return; }
                self.w.repondre_a_l_appel(m, vient);
                self.noter(if vient { "La cloche sonne. On rentre les bêtes, on sort les piques. C'est ta guerre aussi." } else { "On a rechargé les chevaux sans te regarder. Un pacte de moins." }.into());
            }
            _ => {}
        }
        if self.au_siege() != Some(m) { return; }
        match o {
            Offre::Tresor(None) => {
                let (c, or) = (self.w.maisons[m].or(), self.w.personnes[moi].or());
                let v = [(20, c), (100, c), (-20, or), (-100, or)].into_iter().filter(|x| x.1 >= x.0.max(-x.0)).map(|(n, _)| (if n > 0 { format!("prendre {n} pièces") } else { format!("verser {} pièces", -n) }, 0, Offre::Tresor(Some(n)))).collect();
                self.proposer("Le coffre".into(), format!("{} dedans, {} sur toi. Ce coffre paie tes guerres, tes hommes et ton toit.", majuscule(&pieces(c)), pieces(or)), v);
            }
            Offre::Tresor(Some(n)) => {
                let (a, b) = (Bourse::Maison(m), Bourse::Personne(moi));
                if n > 0 { self.w.payer(a, b, n); } else { self.w.payer(b, a, -n); }
                self.noter(if n > 0 { "Personne ne compte derrière toi. C'est cela, être chez soi." } else { "Le couvercle retombe. Le bruit est meilleur qu'hier." }.into());
            }
            Offre::Imposer(n) => {
                let avant = self.w.maisons[m].taux.unwrap_or(JUSTE);
                self.w.fixer_l_impot(m, n);
                self.noter(if n < avant { "On ne te remercie pas. On respire, c'est tout." } else { "Le crieur l'a lu deux fois. La seconde, il y avait moins de monde." }.into());
            }
            Offre::Declarer(None) => {
                let w = &self.w;
                let v = w.guerres_possibles(m).into_iter().map(|(n, e)| {
                    let (f, g) = (w.force(m).max(1), w.force(n));
                    let avis = if g * 2 < f { "ils sont peu" } else if g < f * 5 / 4 { "vous vous valez" } else if g < f * 3 { "ils sont plus nombreux" } else { "c'est de la folie" };
                    let but = match e { Enjeu::Trone => "le Haut-Siège".into(), Enjeu::Terre(l) => w.lieux[l].nom.clone() };
                    (format!("aux {}, pour {but} : {avis}{}", w.nom_maison(n), if w.pacte(m, n).is_some() { ", et tu as juré la paix" } else { "" }), 0, Offre::Declarer(Some((n, e))))
                }).collect();
                self.proposer("À qui ?".into(), format!("Il faut {MARCHER} pièces au coffre, et des gens qui te croient. Tes alliés viendront s'ils t'aiment assez."), v);
            }
            Offre::Declarer(Some((n, e))) => {
                self.w.marcher_contre(moi, n, e);
                self.noter(format!("Un cavalier part vers les {}. Il n'aura pas besoin de parler.", self.w.nom_maison(n)));
            }
            Offre::Treve => {
                let trone = self.w.trone;
                let t = if !self.w.demander_la_paix(moi) { "Ton messager revient à pied. Ils n'ont pas fini." } else if self.w.trone == m && trone != m { "Ils ont signé. Le Haut-Siège est vide, et tout le monde te regarde." } else { "On a signé. Personne n'a serré de main." };
                self.noter(t.into());
            }
            Offre::Lames => { let t = if self.w.engager_des_lames(moi) { "Des gens que tu ne connais pas dorment dans ta cour. Ils se battront pour toi tant que tu paieras." } else { "Personne ne veut de ton or, ou de ta guerre." }; self.noter(t.into()); }
            Offre::Doter(None) => {
                let v = self.a_doter().into_iter().map(|(q, l)| (format!("{} à {}", self.w.lieux[l].nom, self.w.nom(q)), 0, Offre::Doter(Some((q, l))))).collect();
                self.proposer("Une terre".into(), "Qui la reçoit te versera une pièce sur trois, et répondra du reste. Tu n'auras plus son bras à côté du tien.".into(), v);
            }
            Offre::Doter(Some((q, l))) => {
                if !self.a_doter().contains(&(q, l)) { return; }
                self.quitter_la_bande(q);
                self.w.suite.retain(|&x| x != q);
                let causes = self.w.dernier_evt(q, Genre::Amitie).into_iter().collect();
                self.w.infeoder(q, l, Titre::Recu, causes);
                self.noter(format!("{} regarde la clé, puis toi. {} est à {} tant que tu tiens debout.", self.w.nom(q), self.w.lieux[l].nom, if self.w.femme(q) { "elle" } else { "lui" }));
            }
            Offre::Regner(None) => {
                let v = vec![("lever un impôt sur toutes les maisons".into(), 0, Offre::Regner(Some(true))), ("annoncer un tournoi".into(), 0, Offre::Regner(Some(false)))];
                self.proposer("Le Haut-Siège".into(), "Le bois est dur, et le dossier penche. Tous ceux qui s'y sont assis regardaient la porte.".into(), v);
            }
            Offre::Regner(Some(impot)) => {
                if self.w.trone != m { return; }
                self.decret = Some(self.w.date.div_euclid(12));
                if impot { self.w.impot_nouveau(moi); } else { self.w.annoncer_un_tournoi(moi); }
                self.noter(if impot { "Les coffres arrivent un par un. Les visages aussi." } else { "On plante des piquets dans le pré. Les armuriers te bénissent." }.into());
            }
            Offre::Marier(x) => {
                self.demarche = Some(self.w.date);
                let nom = self.w.personnes[x].prenom.clone();
                let t = match self.w.chercher_un_parti(x, m, moi) { Some(q) => format!("{nom} épouse {}. On a dansé, et compté les invités.", self.w.nom(q)), None => format!("Personne ne veut encore de {nom}, ou de toi.") };
                self.noter(t);
            }
            _ => {}
        }
    }

    /// Le trône change de mains, et ces mains sont les nôtres.
    pub(super) fn suivre_sa_maison(&mut self, trone: Mid) {
        let Some(m) = self.ma_maison() else { return };
        if self.w.trone == m && trone != m { self.noter("Le Haut-Siège est à toi. On a posé la couronne sur la table, et personne n'a osé te la mettre.".into()); }
        else if trone == m && self.w.trone != m { self.noter("Quelqu'un d'autre s'assoit dans ton fauteuil. Il est encore tiède.".into()); }
    }
}
