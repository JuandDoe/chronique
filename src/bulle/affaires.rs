//! Les affaires des autres : porter leurs lettres, venger leurs morts, garder ou vendre leurs secrets, servir leur maison.
//! Rien n'est inventé : chaque demande vient de ce que la chronique sait déjà de celui qui parle.

use super::*;

pub(super) const PROMESSES: usize = 5;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Demande { Lettre, Venger, Avertir,
    /// Un paquet, payé à l'arrivée.
    Paquet }

/// Ce qu'on a promis à `de`, et qui concerne `vers`.
#[derive(Clone, Copy, Debug)]
pub struct Mission { pub quoi: Demande, pub de: Pid, pub vers: Pid, evt: Option<Eid>, pub faite: Option<Eid>,
    /// Ce qu'on nous donnera, si c'était dit d'avance.
    pub somme: i64 }

type Proposition = (String, Choses);

impl Bulle {
    /// Tout ce qu'on a promis, une ligne par promesse.
    pub fn promesses(&self) -> Vec<String> {
        let (w, pl) = (&self.w, Plume::new(&self.w));
        let ou = |p: Pid| w.lieux[w.personnes[p].lieu].nom.clone();
        let mut v = vec![];
        if let Some(p) = self.prime { v.push(pl.texte(&match p.faite { Some(_) => format!("Toucher ta prime {}", crate::sim::al(p.de)), None => format!("Chasser les brigands de la route {}", crate::sim::dl(p.vers)) }, false)); }
        if let Some(x) = self.escorte { v.push(pl.texte(&format!("Mener {} jusqu'{}", w.nom(x.qui), crate::sim::al(x.vers)), false)); }
        for m in &self.missions {
            v.push(match (m.quoi, m.faite) {
                (_, Some(_)) => format!("Retrouver {}, à {} : c'est fait", w.nom(m.de), ou(m.de)),
                (Demande::Lettre, _) => format!("Porter une lettre à {}, à {}", w.nom(m.vers), ou(m.vers)),
                (Demande::Paquet, _) => format!("Porter le paquet {} à {}, à {}, pour {}", de(&w.nom(m.de)), w.nom(m.vers), ou(m.vers), pieces(m.somme)),
                (Demande::Venger, _) => format!("Mettre {} à terre, à {}, pour {}", w.nom(m.vers), ou(m.vers), w.nom(m.de)),
                (Demande::Avertir, _) => format!("Prévenir {}, à {}", w.nom(m.vers), ou(m.vers)),
            });
        }
        v.extend(self.comptes());
        v.extend(self.mon_contrat());
        v.extend(self.mon_serment());
        if let Some((m, _)) = self.serment { v.push(format!("Au service de la maison {}", w.nom_maison(m))); }
        v
    }

    fn promettre(&mut self, quoi: Demande, de: Pid, vers: Pid, evt: Option<Eid>) {
        let somme = if quoi == Demande::Paquet { self.w.prix_du_port(self.lieu, self.w.personnes[vers].lieu) } else { 0 };
        self.missions.push(Mission { quoi, de, vers, evt, faite: None, somme });
        self.noter(match quoi {
            Demande::Lettre => format!("Tu glisses la lettre dans ta chemise. {} vit à {}.", self.w.nom(vers), self.w.lieux[self.w.personnes[vers].lieu].nom),
            Demande::Paquet => format!("Ficelé serré, et plus lourd qu'il n'en a l'air. {} vit à {}.", self.w.nom(vers), self.w.lieux[self.w.personnes[vers].lieu].nom),
            Demande::Venger => format!("C'est promis. {} vit à {}.", self.w.nom(vers), self.w.lieux[self.w.personnes[vers].lieu].nom),
            Demande::Avertir => format!("Tu ne dis ni oui ni non. {}, à {}, sera content{} de savoir.", self.w.nom(vers), self.w.lieux[self.w.personnes[vers].lieu].nom, self.w.e(vers)),
        });
    }

    // ---------- En parlant ----------

    /// Ce qu'on règle avec q rien qu'en se présentant : une lettre à remettre, une promesse tenue.
    pub(super) fn tenir_parole(&mut self, q: Pid) -> Option<String> {
        let moi = self.moi;
        let n = self.missions.iter().position(|m| m.de == q && m.faite.is_some() || m.vers == q && matches!(m.quoi, Demande::Lettre | Demande::Avertir | Demande::Paquet))?;
        let m = self.missions.remove(n);
        let bourse = self.w.personnes[q].or;
        Some(match (m.quoi, m.faite) {
            (_, Some(e)) => {
                let n = self.w.payer(Bourse::Personne(q), Bourse::Personne(moi), (bourse / 2).min(15));
                self.w.retenir(q, moi, 45, e, "une vengeance accomplie".into());
                format!("« On me l'a déjà raconté. Je dormirai, maintenant. »{}", if n > 0 { format!(" {} changent de main.", majuscule(&pieces(n))).replace("1 pièce changent", "1 pièce change") } else { String::new() })
            }
            (Demande::Lettre, _) => {
                self.w.porter_une_lettre(moi, m.de, q, self.lieu, m.evt);
                let n = self.w.payer(Bourse::Personne(q), Bourse::Personne(moi), (bourse / 4).min(4));
                format!("{} lit deux fois la lettre {}, puis la plie. « Merci. Tu ne sais pas ce que cela change. »{}", self.w.personnes[q].prenom, de(&self.w.personnes[m.de].prenom), if n > 0 { format!(" On te glisse {}.", pieces(n)) } else { String::new() })
            }
            (Demande::Paquet, _) => {
                let n = self.w.livrer_un_paquet(moi, m.de, q, self.lieu, m.somme);
                self.rendre_service(1);
                format!("« Enfin. » {} vérifie la ficelle. {}", self.w.personnes[q].prenom, if n >= m.somme { format!("{}, comme convenu.", majuscule(&pieces(n))) } else { format!("« Il me reste {}. Je n'ai pas mieux. »", pieces(n)) })
            }
            _ => {
                self.w.trahir_un_projet(moi, m.de, q, self.lieu, m.evt);
                let n = self.w.payer(Bourse::Personne(q), Bourse::Personne(moi), (bourse / 3).min(12));
                format!("« {} ? Alors c'est comme ça. » {}", self.w.nom(m.de), if n > 0 { format!("Ton silence valait {}, ta langue aussi.", pieces(n)) } else { "Pas un sou, mais un regard qui te remercie.".into() })
            }
        })
    }

    /// Ce que q a à nous demander, s'il y a quelque chose. `n` : combien de fois on lui a déjà parlé.
    pub(super) fn demander(&mut self, q: Pid, n: usize) -> Option<Proposition> {
        let (w, moi) = (&self.w, self.moi);
        if !w.adulte(q) || self.guide(q) || w.opinion(q, moi) <= -15 { return None; }
        let x = &w.personnes[q];
        let mut v: Vec<Proposition> = vec![];
        // Il a du sang sur les mains, et nous le savons.
        let secret = w.personnes[moi].croyances.keys().copied().find(|&c| matches!(w.rumeurs[c].sujet, Sujet::Meurtre { tueur, .. } if tueur == q));
        if let Some(Sujet::Meurtre { victime, .. }) = secret.map(|c| w.rumeurs[c].sujet) {
            if !w.a_paye_son_silence(q, moi) { return Some((format!("Tu sais, pour {}.", w.nom(victime)), vec![("monnayer ton silence".into(), 0, Offre::Chantage(q, secret.unwrap()))])); }
        }
        let place = self.missions.len() < PROMESSES && !self.missions.iter().any(|m| m.de == q);
        if place {
            let ailleurs = |y: Pid| w.vivant(y) && w.adulte(y) && w.personnes[y].lieu != self.lieu && !w.joue(y);
            let cher = x.amour.filter(|&y| ailleurs(y)).or_else(|| w.parente(q).into_iter().filter(|&y| w.proche(q, y) >= 2 && ailleurs(y)).max_by_key(|&y| (w.proche(q, y), y))).or_else(|| x.liens.iter().find(|k| k.ami && ailleurs(k.avec)).map(|k| k.avec));
            // Une lettre par an : on n'écrit pas tous les jours.
            let ecrit = x.souvenirs.iter().any(|s| s.cible == moi && s.motif == "une lettre portée" && w.date - s.date < 12);
            if let Some(y) = cher.filter(|_| !ecrit) {
                let qui = if x.amour == Some(y) { "Ne la montre à personne".into() } else { w.lien(q, y).map_or("Un vieil ami".to_string(), |l| majuscule(&l.replacen("sa ", "c'est ma ", 1).replacen("son ", "c'est mon ", 1))) };
                v.push((format!("« Tu voyages, toi. J'ai une lettre pour {}, à {}. {qui}. »", w.nom(y), w.lieux[w.personnes[y].lieu].nom), vec![("porter la lettre".into(), 0, Offre::Promettre(Demande::Lettre, q, y))]));
            }
            // Ceux qui n'osent pas se venger eux-mêmes cherchent quelqu'un pour le faire.
            let haine = x.souvenirs.iter().filter(|s| w.poids_actuel(s) <= -45 && s.cible != moi && w.vivant(s.cible) && w.adulte(s.cible) && !self.guide(s.cible) && w.proche(q, s.cible) < 2).min_by_key(|s| (w.poids_actuel(s), s.cible));
            if let Some(s) = haine.filter(|s| x.traits.courage < 60 || w.rang(s.cible) > w.rang(q)) {
                let z = s.cible;
                v.push((format!("« {}. {}, à {}, dort tranquille, et moi non. Mets-{} à terre, que tout le monde le voie. »", majuscule(&Plume::new(w).texte(&s.motif, false)), w.nom(z), w.lieux[w.personnes[z].lieu].nom, if w.femme(z) { "la" } else { "le" }),
                    vec![("le promettre".into(), 0, Offre::Promettre(Demande::Venger, q, z)), (format!("aller plutôt prévenir {}", w.nom(z)), 0, Offre::Promettre(Demande::Avertir, q, z))]));
            }
        }
        // Un secret, à qui sait écouter.
        let su = |c: &Cid| w.personnes[moi].croyances.contains_key(c);
        let bruit = x.croyances.keys().rev().copied().find(|c| {
            !su(c)
                && match w.rumeurs[*c].sujet {
                    Sujet::Meurtre { tueur, victime } => {
                        tueur != q && victime != q && tueur != moi && w.vivant(tueur) && !self.guide(tueur) && w.proche(q, tueur) < 3
                    }
                    Sujet::Mage { qui } => qui != q && qui != moi && w.vivant(qui) && w.proche(q, qui) < 3,
                    _ => false,
                }
        });
        if let Some((c, Sujet::Mage { qui })) = bruit.map(|c| (c, w.rumeurs[c].sujet)) {
            v.push((format!("« {}, à {}. Les chandelles s'allument quand {} entre. Tu vois ce que je veux dire. »", w.nom(qui), w.lieux[w.personnes[qui].lieu].nom, w.il(qui)), vec![("retenir ce nom".into(), 0, Offre::Ecouter(c, q))]));
        }
        if let Some((c, Sujet::Meurtre { tueur, victime })) = bruit.map(|c| (c, w.rumeurs[c].sujet)) {
            v.push((format!("« Entre nous ? La mort {}, c'est {}. Je ne l'ai pas dit. »", de(&w.nom(victime)), w.nom(tueur)), vec![("retenir ce nom".into(), 0, Offre::Ecouter(c, q))]));
        }
        let l = &w.lieux[self.lieu];
        if self.route.is_none() && l.colere >= 40 && x.maison.is_none() && self.harangue.is_none_or(|h| w.date - h >= 2) {
            v.push((format!("« Les impôts {} nous étranglent. Un de ces jours… »", de(&format!("la maison {}", w.nom_maison(l.proprietaire)))), vec![("souffler sur les braises".into(), 0, Offre::Haranguer(true)), ("calmer les esprits".into(), 0, Offre::Haranguer(false))]));
        }
        if v.is_empty() { None } else { let k = n % v.len(); Some(v.swap_remove(k)) }
    }

    // ---------- Au manoir ----------

    pub(super) fn choix_du_manoir(&self) -> Proposition {
        let (w, moi) = (&self.w, self.moi);
        let m = w.lieux[self.lieu].proprietaire;
        let mut v = vec![];
        let nom = w.nom_maison(m);
        if w.lieux[self.lieu].maitre() == Some(moi) {
            let (mots, mut v) = self.choix_du_seigneur();
            v.push(("dormir dans ton lit, et te remettre".into(), 0, Offre::Dormir));
            v.truncate(9);
            return (mots, v);
        }
        if w.maisons[m].siege == self.lieu && self.ma_maison() == Some(m) { return self.choix_de_ma_maison(m); }
        v.extend(self.choix_de_la_lice());
        v.extend(self.choix_du_tribunal());
        // Né dans cette maison, ou venu par l'anneau : on y dort, on s'y bat.
        if let Some(x) = w.personnes[moi].maison {
            if x == m { v.push(("dormir dans ton lit, et te remettre".into(), 0, Offre::Dormir)); if w.en_guerre(m) { v.push(("partir te battre pour la maison, avec les tiens".into(), 0, Offre::Combattre)); } }
            return (if x == m { "Tu es ici chez toi, à condition de ne pas t'asseoir n'importe où.".into() } else { format!("Tu es de la maison {}. On te sert à boire, et on te surveille.", w.nom_maison(x)) }, v);
        }
        match self.serment {
            Some((x, depuis)) if x == m => {
                if w.en_guerre(m) { v.push(("partir te battre pour la maison, avec les tiens".into(), 0, Offre::Combattre)); }
                if w.personnes[moi].metier != Metier::Chevalier && self.merite_l_epee(depuis) { v.push(("t'agenouiller, et te relever chevalier".replace("chevalier", if w.femme(moi) { "chevaleresse" } else { "chevalier" }), 0, Offre::Adouber)); }
                v.push(("reprendre ta parole, et partir".into(), 0, Offre::Quitter));
            }
            Some(_) => {}
            None if w.contrat_de(moi).is_some() => {}
            None => v.push((format!("te mettre au service de la maison {nom}, pour deux pièces par mois"), 0, Offre::Servir(m))),
        }
        if w.maisons[m].siege == self.lieu { v.extend(self.choix_de_la_terre(m)); }
        v.extend(self.choix_de_la_carte(m));
        v.extend(self.choix_du_contrat(m));
        v.extend(self.choix_du_creancier(m));
        v.extend(self.choix_du_mouchard(m));
        for &c in w.personnes[moi].croyances.keys().rev() {
            if let Sujet::Mage { qui } = w.rumeurs[c].sujet {
                if qui != moi && w.vivant(qui) && w.adulte(qui) && !self.guide(qui) && w.suzerain(qui) == m && v.len() < 6 && !w.deja_juge(qui, "de sorcellerie") { v.push((format!("dénoncer {} pour sorcellerie", w.nom(qui)), 0, Offre::Denoncer(qui, c))); }
            }
            if let Sujet::Meurtre { tueur, victime } = w.rumeurs[c].sujet {
                if tueur != moi && w.vivant(tueur) && w.adulte(tueur) && !self.guide(tueur) && w.suzerain(tueur) == m && v.len() < 6 && !w.deja_accuse(tueur, victime) { v.push((format!("dénoncer {} pour la mort {}", w.nom(tueur), de(&w.nom(victime))), 0, Offre::Denoncer(tueur, c))); }
            }
        }
        let tete = w.prix_de_sa_tete(moi);
        if tete > 0 { v.insert(0, ("payer le prix de ta tête, et qu'on n'en parle plus".into(), tete, Offre::Laver)); }
        let mots = match self.serment {
            Some((x, _)) if x != m => format!("Tu portes les couleurs de la maison {}. On te regarde de haut.", w.nom_maison(x)),
            Some((_, d)) if w.personnes[moi].metier != Metier::Chevalier && !self.merite_l_epee(d) => "L'épée se mérite : une année de service, savoir se battre, et l'estime du maître.".into(),
            _ => String::new(),
        };
        (mots, v)
    }

    fn merite_l_epee(&self, depuis: Date) -> bool {
        let (w, moi) = (&self.w, self.moi);
        let m = w.lieux[self.lieu].proprietaire;
        w.date - depuis >= 12 && w.personnes[moi].traits.armes >= 50 && w.decideur(m).is_some_and(|c| w.opinion(c, moi) >= 20)
    }

    // ---------- Choisir ----------

    pub(super) fn decider(&mut self, o: Offre) {
        let (moi, l) = (self.moi, self.lieu);
        let avant = self.w.evts.len();
        match o {
            Offre::Promettre(quoi, q, z) => {
                let evt = if matches!(quoi, Demande::Lettre | Demande::Paquet) { None } else { self.w.pire_contre(q, z).map(|s| s.evt) };
                self.promettre(quoi, q, z, evt);
            }
            Offre::Ecouter(c, q) => { self.w.confier_au_joueur(moi, c, q); self.noter("Un nom de plus à garder pour toi. Ou pas : le seigneur écoute, et le coupable paierait.".into()); }
            Offre::Chantage(q, c) => {
                let n = (self.w.personnes[q].or * 2 / 3).min(30);
                self.w.payer(Bourse::Personne(q), Bourse::Personne(moi), n);
                self.w.monnayer(moi, q, l, c);
                self.parole = Some((q, if n > 0 { format!("{} dans ta main. « Et ne reviens jamais. »", majuscule(&pieces(n))) } else { "« Je n'ai rien. Mais je me souviendrai de ton visage. »".into() }, self.tic));
            }
            Offre::Denoncer(t, c) => {
                self.w.denoncer(moi, t, c);
                let pl: Vec<String> = { let p = Plume::new(&self.w); (avant..self.w.evts.len()).map(|e| p.titre(e)).collect() };
                for t in pl { self.noter(t); }
                if !self.w.vivant(t) { let n = self.w.payer(Bourse::Maison(self.w.lieux[l].proprietaire), Bourse::Personne(moi), 10); self.noter(format!("La maison te paie pour ta franchise : {}.", pieces(n))); }
                let w = &self.w;
                self.corps.retain(|c| w.vivant(c.qui));
            }
            Offre::Haranguer(attiser) => {
                self.harangue = Some(self.w.date);
                self.w.haranguer(moi, l, attiser);
                self.noter(if attiser { "On t'écoute, les poings dans les poches. Il ne faudra plus grand-chose." } else { "Tu parles longtemps. Les épaules retombent, pour cette fois." }.into());
            }
            Offre::Servir(m) => { self.serment = Some((m, self.w.date)); self.w.servir(moi, m, l); self.noter(format!("Tu es au service de la maison {}. La solde tombe chaque mois.", self.w.nom_maison(m))); }
            Offre::Quitter => { self.serment = None; self.noter("Tu rends ton écusson. Personne ne te raccompagne.".into()); }
            Offre::Adouber => {
                self.w.adouber(moi, self.w.lieux[l].proprietaire, l);
                if let Some(i) = self.indice(moi) {
                    let c = &mut self.corps[i];
                    if c.arme.vaut() < Arme::Epee.vaut() { c.arme = Arme::Epee; }
                    c.harnois.au_moins(Armure::Mailles);
                }
                self.noter(format!("Une lame sur chaque épaule. Tu te relèves {}.", if self.w.femme(moi) { "chevaleresse" } else { "chevalier" }));
            }
            Offre::Combattre => self.partir_en_campagne(),
            _ => {}
        }
    }

    // ---------- Chaque mois ----------

    pub(super) fn tenir_ses_promesses(&mut self) {
        for m in std::mem::take(&mut self.missions) {
            let perdue = if !self.w.vivant(m.de) { Some(m.de) } else if m.faite.is_none() && !self.w.vivant(m.vers) { Some(m.vers) } else { None };
            match perdue { Some(p) => self.noter(format!("{} est mort{}. Ta promesse n'a plus d'objet.", self.w.nom(p), self.w.e(p))), None => self.missions.push(m) }
        }
        if self.captif.is_some() { return; }
        let Some((m, _)) = self.serment else { return };
        if !self.w.active(m) || self.w.decideur(m).is_some_and(|c| self.w.opinion(c, self.moi) < -30) {
            self.serment = None;
            return self.noter(format!("La maison {} n'a plus besoin de toi.", self.w.nom_maison(m)));
        }
        let solde = if self.w.personnes[self.moi].metier == Metier::Chevalier { 4 } else { 2 };
        self.w.payer(Bourse::Maison(m), Bourse::Personne(self.moi), solde);
    }

    /// x vient de tomber sous nos coups : l'avait-on promis à quelqu'un ?
    pub(super) fn accomplir(&mut self, x: Pid) {
        let rixe = self.les_miens().into_iter().find_map(|p| self.querelle(p, x)).map(|n| self.querelles[n].evt);
        for n in 0..self.missions.len() {
            let m = self.missions[n];
            if m.quoi != Demande::Venger || m.vers != x || m.faite.is_some() || !self.w.vivant(m.de) { continue; }
            let causes: Vec<Eid> = m.evt.into_iter().chain(rixe).collect();
            self.missions[n].faite = Some(self.w.venger_pour(self.moi, m.de, x, self.lieu, &causes));
            let t = format!("C'est fait. {}, à {}, voudra l'apprendre de ta bouche.", self.w.nom(m.de), self.w.lieux[self.w.personnes[m.de].lieu].nom);
            self.noter(t);
        }
    }
}
