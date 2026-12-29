//! Ce qu'un village fait d'un inconnu : on lui confie un paquet, on le prend pour juge, on le soupçonne, on l'enrôle.
//!
//! Rien n'est inventé pour l'occuper : une demande, une brouille, un vol, une guerre que la chronique connaît déjà.
//! Seulement, au lieu d'attendre qu'il pose la question, quelqu'un vient à lui. Une fois par jour, pas plus.
//!
//! Repères : Ce qu'un village fait d'un inconnu : quelqu'un vient à lui une fois par jour (`Solliciteur`, `qui_a_a_dire()`) avec un paquet, une brouille, un soupçon, un enrôlement ; la journée de travail qui nourrit et
//! loge (`Journee`) ; où l'on arrive (`lieu_d_arrivee()`). Aussi : `src/sim/voisinage.rs`.

use super::*;

/// Ce qui amène quelqu'un vers nous.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Objet { Demande, Paquet(Pid), Brouille(Pid), Soupcon(Eid), Enrolement(Mid) }

/// Quelqu'un marche vers nous, jusqu'à `fin`.
#[derive(Clone, Copy, Debug)]
pub(super) struct Solliciteur { qui: Pid, objet: Objet, fin: u64 }

/// La patience de celui qui nous cherche, et le temps avant qu'il revienne avec la même chose, en jours.
const PATIENCE: u64 = 150 * TICS_PAR_SECONDE;
const RETOUR: i32 = 12;

/// Ce qu'on a vécu aujourd'hui.
#[derive(Clone, Default, Debug)]
pub(super) struct Journee { jour: u64, sollicite: bool, peine: u64, nourri: bool, service: (Lid, i64), vus: BTreeMap<Pid, Date> }

impl Bulle {
    fn aujourd_hui(&mut self) -> &mut Journee {
        let jour = self.tic / JOUR;
        if self.journee.jour != jour { self.journee = Journee { jour, vus: std::mem::take(&mut self.journee.vus), ..Default::default() }; }
        &mut self.journee
    }
    /// Quelqu'un est venu : la journée a eu son histoire.
    pub(super) fn journee_remplie(&mut self) { self.aujourd_hui().sollicite = true; }
    pub(super) fn sollicite(&self, p: Pid) -> bool { self.solliciteur.is_some_and(|s| s.qui == p) }

    // ---------- On vient à nous ----------

    /// Une fois par seconde : quelqu'un vient-il nous parler ?
    pub(super) fn etre_sollicite(&mut self) {
        let Some(i) = self.indice(self.moi) else { self.solliciteur = None; return };
        let libre = self.debout(i) && self.tranquille(i) && self.captif.is_none() && self.route.is_none() && self.groupe.is_none();
        if let Some(s) = self.solliciteur {
            let venu = self.indice(s.qui).filter(|&k| libre && self.debout(k) && self.tranquille(k) && self.tic < s.fin && !self.guide(s.qui));
            let Some(k) = venu else { return self.renvoyer(s.qui) };
            // Derrière une porte, en pleine conversation, ou en route vers un comptoir : on attend.
            if self.comptoir.is_some() || self.interlocuteur.is_some() || self.seuil.is_some() || self.plan.dans(self.case(i)).is_some() { self.corps[k].chemin.clear(); return; }
            let ici = self.ou(i);
            if self.ecart(k, ici) > 3 * CASE { let c = self.case(i); return self.diriger(k, c); }
            self.renvoyer(s.qui);
            self.corps[k].chemin.clear();
            self.tourner(k, ici);
            self.corps[k].pause = self.tic + 25 * TICS_PAR_SECONDE;
            return self.ecouter(s);
        }
        if !libre || !(9..18).contains(&self.heure().0) || !self.w.visites.is_empty() || !self.tic.is_multiple_of(HEURE / 2) || self.w.lieux[self.lieu].hameau.is_some() || self.plan.dans(self.case(i)).is_some() { return; }
        if self.aujourd_hui().sollicite || !self.alea.pct(30) { return; }
        let Some((qui, objet)) = self.qui_a_a_dire() else { return };
        self.journee_remplie();
        let date = self.w.date;
        self.journee.vus.insert(qui, date);
        let k = self.indice(qui).unwrap();
        self.cesser(k);
        (self.corps[k].dedans, self.corps[k].fait, self.corps[k].pause) = (None, Fait::Vient, 0);
        self.solliciteur = Some(Solliciteur { qui, objet, fin: self.tic + PATIENCE });
    }
    fn renvoyer(&mut self, p: Pid) {
        self.solliciteur = None;
        if let Some(k) = self.indice(p) { if self.corps[k].fait == Fait::Vient { self.corps[k].fait = Fait::Attend; } }
    }

    /// Tous ceux d'ici qui ont une raison de nous parler, une raison par personne ; puis d'abord la sorte de raison, pour qu'un jour ne ressemble pas à l'autre.
    fn qui_a_a_dire(&mut self) -> Option<(Pid, Objet)> {
        let (moi, l) = (self.moi, self.lieu);
        let v: Vec<Pid> = self.corps.iter().map(|c| c.qui).filter(|&q| q != moi && self.habite_ici(q) && self.w.adulte(q) && !self.guide(q) && self.libre(q) && self.w.captif(q).is_none() && !self.w.malade(q)
            && self.journee.vus.get(&q).is_none_or(|d| self.w.date - d >= RETOUR)).collect();
        let mut sortes: [Vec<(Pid, Objet)>; 5] = Default::default();
        for &q in &v {
            if self.demander(q, 0).is_some() { sortes[0].push((q, Objet::Demande)); }
            if let Some(y) = self.paquet_de(q) { sortes[1].push((q, Objet::Paquet(y))); }
            if let Some(e) = self.soupcon_de(q) { sortes[3].push((q, Objet::Soupcon(e))); }
            if let Some(m) = self.enroleur(q) { sortes[4].push((q, Objet::Enrolement(m))); }
        }
        for (a, b) in self.w.brouilles(l) { if v.contains(&a) && self.indice(b).is_some() && !self.guide(b) && self.w.opinion(a, moi) > -15 { sortes[2].push((a, Objet::Brouille(b))); } }
        let mut sortes: Vec<Vec<(Pid, Objet)>> = sortes.into_iter().filter(|s| !s.is_empty()).collect();
        if sortes.is_empty() { return None; }
        let n = self.alea.entre(0, sortes.len() as i64 - 1) as usize;
        let s = sortes.swap_remove(n);
        Some(*self.alea.choix(&s))
    }

    /// Un voleur que personne n'a vu, et un inconnu arrivé depuis peu : le compte est vite fait.
    fn soupcon_de(&self, q: Pid) -> Option<Eid> {
        let w = &self.w;
        if w.opinion(q, self.moi) > 15 || w.personnes[self.moi].maison.is_some() { return None; }
        w.personnes[q].evts.iter().rev().copied().take_while(|&e| w.date - w.evts[e].date <= 6).find(|&e| {
            let v = &w.evts[e];
            v.lieu == self.lieu && v.titre.starts_with("Un vol") && v.acteurs.iter().any(|a| a.0 == Role::Victime && a.1 == q) && !w.personnes[q].souvenirs.iter().any(|s| s.evt == e)
        })
    }
    /// Une maison en guerre cherche des bras, et envoie quelqu'un qui porte ses couleurs.
    fn enroleur(&self, q: Pid) -> Option<Mid> {
        let (w, m) = (&self.w, self.w.lieux[self.lieu].proprietaire);
        let x = &w.personnes[q];
        (w.en_guerre(m) && self.serment.is_none() && w.contrat_de(self.moi).is_none() && w.personnes[self.moi].maison.is_none() && w.opinion(q, self.moi) > -20 && (x.maison == Some(m) || x.metier == Metier::Chevalier)).then_some(m)
    }

    fn ecouter(&mut self, s: Solliciteur) {
        let q = s.qui;
        let nom = self.w.nom(q);
        let passer = ("répondre que ce n'est pas ton affaire".to_string(), 0, Offre::Ignorer(q));
        let (mots, mut v) = match s.objet {
            Objet::Demande => { let Some(x) = self.demander(q, 0) else { return }; x }
            Objet::Paquet(y) => {
                if self.paquet_de(q) != Some(y) { return; }
                let l = self.w.personnes[y].lieu;
                let route = if self.w.bande_sur(self.lieu, l).is_some() { " On dit que la route n'est pas sûre, alors on paie mieux." } else { "" };
                (format!("« Tu as des jambes, et rien qui te retienne. {} attend ce paquet, à {}. Ne regarde pas dedans. »{route}", self.w.nom(y), self.w.lieux[l].nom), vec![self.offre_de_porter(q, y)])
            }
            Objet::Brouille(b) => {
                let Some(m) = self.w.pire_contre(q, b).map(|s| Plume::new(&self.w).texte(&s.motif, false)) else { return };
                let nb = self.w.nom(b);
                (format!("« Ici, tout le monde est le cousin de quelqu'un. Toi, non. Alors écoute : entre {nb} et moi, il y a {m}. Qui a raison ? »"),
                    vec![(format!("donner raison à {nom}"), 0, Offre::Departager(q, b)), (format!("donner raison à {nb}"), 0, Offre::Departager(b, q))])
            }
            Objet::Soupcon(e) => ("« Avant toi, personne ne touchait à ma porte. Tu es arrivé, et ma bourse est partie. Alors ? »".replace("arrivé", if self.w.femme(self.moi) { "arrivée" } else { "arrivé" }),
                vec![("jurer que ce n'est pas toi".into(), 0, Offre::Jurer(q, e)), ("payer, pour qu'on n'en parle plus".into(), 3, Offre::Dedommager(q, e))]),
            Objet::Enrolement(m) => {
                let Some(x) = self.w.ennemie_de(m) else { return };
                (format!("« Les {} sont en face, et il nous manque des bras. Deux pièces par mois, et tu manges avec nous. On ne demande pas d'où tu viens. »", self.w.nom_maison(x)), vec![(format!("te mettre au service de la maison {}", self.w.nom_maison(m)), 0, Offre::Servir(m))])
            }
        };
        v.push(passer);
        self.entendus.insert(q);
        self.noter(format!("{nom} vient vers toi."));
        self.proposer(nom, mots, v);
        if let Some(c) = &mut self.comptoir { c.patience = Some(self.tic + 40 * TICS_PAR_SECONDE); }
    }

    pub(super) fn repondre_au_voisin(&mut self, o: Offre) {
        let (moi, l) = (self.moi, self.lieu);
        match o {
            // Le temps de répondre, l'un des deux est mort.
            Offre::Departager(a, b) if !self.w.vivant(a) || !self.w.vivant(b) => self.noter("Il n'y a plus rien à trancher.".into()),
            Offre::Departager(a, b) => {
                self.w.departager(moi, a, b, l);
                self.noter(format!("Tu donnes raison à {}. Ce soir, {} racontera autre chose.", self.w.nom(a), self.w.nom(b)));
            }
            Offre::Ignorer(q) => {
                // Une brouille que personne ne tranche se règle parfois sous nos yeux.
                let autre = self.w.brouilles(l).into_iter().find(|x| x.0 == q).map(|x| x.1);
                if let (Some(b), Some(i)) = (autre, self.indice(q)) {
                    if self.w.opinion(q, b) <= -35 && self.w.personnes[q].traits.courage > 50 && self.indice(b).is_some_and(|j| self.debout(j) && self.tranquille(j)) && self.alea.pct(35) {
                        self.noter(format!("« Très bien. » {} traverse la place et marche droit sur {}.", self.w.nom(q), self.w.nom(b)));
                        return self.engager(i, b, false);
                    }
                }
                self.parole = Some((q, "« Je m'en souviendrai. »".into(), self.tic));
            }
            Offre::Jurer(q, e) => {
                let coupable = self.w.evts[e].acteurs.iter().any(|a| a.1 == moi && a.0 == Role::Acteur);
                let cru = self.alea.pct(if coupable { 25 } else { 45 } + self.w.opinion(q, moi) + self.w.personnes[q].traits.compassion / 4);
                if !cru { self.w.retenir(q, moi, -18, e, "une bourse disparue le jour où il est arrivé".replace("il est arrivé", if self.w.femme(moi) { "elle est arrivée" } else { "il est arrivé" })); }
                self.parole = Some((q, if cru { "« Tu me regardes dans les yeux. Bon. Je chercherai ailleurs. »" } else { "« C'est ce qu'ils disent tous. On te surveille. »" }.into(), self.tic));
            }
            Offre::Dedommager(q, e) => {
                // Le comptoir a versé au village ce qui revient à q.
                self.w.payer(Bourse::Lieu(l), Bourse::Personne(q), 3);
                self.w.retenir(q, moi, 6, e, "une bourse rendue sans discuter".into());
                self.parole = Some((q, "« On ne paie pas ce qu'on n'a pas pris. Mais je prends. »".into(), self.tic));
            }
            Offre::Garder(q) => self.garder_le_paquet(q),
            _ => {}
        }
    }

    // ---------- Les paquets ----------

    /// À qui q voudrait faire porter quelque chose, s'il nous fait assez confiance.
    fn paquet_de(&self, q: Pid) -> Option<Pid> {
        if self.guide(q) || self.w.opinion(q, self.moi) <= -10 || self.missions.len() >= affaires::PROMESSES || self.missions.iter().any(|m| m.de == q) { return None; }
        self.w.destinataire(q).filter(|&y| !self.guide(y))
    }
    fn offre_de_porter(&self, q: Pid, y: Pid) -> (String, i64, Offre) {
        let l = self.w.personnes[y].lieu;
        (format!("porter un paquet {} à {}, à {} : {} à l'arrivée", de(&self.w.nom(q)), self.w.nom(y), self.w.lieux[l].nom, pieces(self.w.prix_du_port(self.lieu, l))), 0, Offre::Promettre(Demande::Paquet, q, y))
    }
    /// À la taverne, on sait toujours qui cherche des jambes. Pas le même tous les jours.
    pub(super) fn paquet_a_porter(&self) -> Option<(String, i64, Offre)> {
        if self.missions.iter().any(|m| m.quoi == Demande::Paquet) { return None; }
        let v: Vec<(Pid, Pid)> = self.w.par_lieu[self.lieu].iter().filter_map(|&q| Some((q, self.paquet_de(q)?))).collect();
        (!v.is_empty()).then(|| { let (q, y) = v[(self.w.date as usize * 7 + self.lieu) % v.len()]; self.offre_de_porter(q, y) })
    }
    /// À l'atelier, on ne demande pas d'où vient ce qu'on achète. Le village, lui, finira par savoir.
    pub(super) fn paquets_a_vendre(&self) -> Choses {
        self.missions.iter().filter(|m| m.quoi == Demande::Paquet).map(|m| (format!("ouvrir le paquet {}, et le vendre pour {}", de(&self.w.nom(m.de)), pieces(2 * m.somme + 2)), 0, Offre::Garder(m.de))).collect()
    }
    fn garder_le_paquet(&mut self, q: Pid) {
        let Some(n) = self.missions.iter().position(|m| m.quoi == Demande::Paquet && m.de == q) else { return };
        let m = self.missions.remove(n);
        let or = self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(self.moi), 2 * m.somme + 2);
        self.w.perdre_un_paquet(self.moi, q, m.vers, self.lieu, true);
        self.noter(format!("Des rubans, un couteau, trois cuillers. {}. {} attendra des nouvelles longtemps.", majuscule(&pieces(or)), self.w.nom(q)));
    }
    /// Des brigands ont vidé nos poches : ce qu'on nous avait confié part avec.
    pub(super) fn se_faire_prendre_les_paquets(&mut self) {
        let (pris, reste): (Vec<Mission>, Vec<Mission>) = std::mem::take(&mut self.missions).into_iter().partition(|m| m.quoi == Demande::Paquet);
        self.missions = reste;
        for m in pris {
            self.w.perdre_un_paquet(self.moi, m.de, m.vers, self.lieu, false);
            self.noter(format!("Ils prennent aussi le paquet {}.", de(&self.w.nom(m.de))));
        }
    }

    // ---------- Une journée de travail ----------

    /// Un tic de plus à travailler. À mi-journée, celui qui travaille mange avec les autres.
    pub(super) fn peiner(&mut self) {
        let (moi, l, tic) = (self.moi, self.lieu, self.tic);
        let j = self.aujourd_hui();
        j.peine += 1;
        if j.peine < 5 * HEURE || j.nourri { return; }
        j.nourri = true;
        if self.w.lieux[l].grenier == 0 { return; }
        self.w.lieux[l].grenier -= 1;
        self.repas.insert(moi, tic);
        self.noter("On fait passer la marmite. Tu as travaillé, tu manges.".into());
    }
    /// Un ballot vendu, un paquet livré, une route libre : qui apporte quelque chose au village y mange, lui et les siens.
    pub(super) fn rendre_service(&mut self, n: i64) {
        let (l, tic) = (self.lieu, self.tic);
        let j = self.aujourd_hui();
        if j.service.0 != l { j.service = (l, 0); }
        j.service.1 += n;
        if j.service.1 < 1 || j.nourri { return; }
        let bouches = self.les_miens();
        if self.w.lieux[l].grenier < bouches.len() as i64 { return; }
        self.aujourd_hui().nourri = true;
        self.w.lieux[l].grenier -= bouches.len() as i64;
        for q in bouches { self.repas.insert(q, tic); }
        self.noter("On te fait une place à table. Ce soir, la paille est pour toi aussi.".into());
    }
    pub(super) fn a_rendu_service(&self) -> bool { self.journee.jour == self.tic / JOUR && self.journee.service.0 == self.lieu && self.journee.service.1 >= 1 }
    /// Qui a donné sa journée au village, ou lui a rendu service, y dort sans payer.
    pub(super) fn a_gagne_son_lit(&self) -> bool { self.journee.jour == self.tic / JOUR && self.journee.peine >= 5 * HEURE || self.a_rendu_service() }
    /// Ce qu'on paie d'un coup, selon ce que savent les mains.
    pub(super) fn gages(&self, s: Savoir) -> i64 { match self.w.savoir(self.moi, s) { ..40 => 1, 40..75 => 2, _ => 3 } }
    /// Le village, tant qu'il a de quoi. Ensuite, celui d'ici qui a le plus de côté : lui aussi a des champs à finir.
    pub(super) fn qui_paie(&self) -> Option<Bourse> {
        let w = &self.w;
        if w.lieux[self.lieu].or() > 30 { return Some(Bourse::Lieu(self.lieu)); }
        let q = w.par_lieu[self.lieu].iter().copied().filter(|&q| w.adulte(q) && !self.guide(q) && w.personnes[q].maison.is_none() && w.personnes[q].or() >= 12 && w.opinion(q, self.moi) > -20).max_by_key(|&q| (w.personnes[q].or(), q));
        q.map(Bourse::Personne).or((w.lieux[self.lieu].or() > 5).then_some(Bourse::Lieu(self.lieu)))
    }
    /// Le voisin où il reste de quoi payer des bras.
    pub(super) fn ou_l_on_paie(&self) -> Option<Lid> { let w = &self.w; w.lieux[self.lieu].voisins.iter().copied().filter(|&v| w.lieux[v].or() > 25).max_by_key(|&v| (w.lieux[v].or(), v)) }
}
