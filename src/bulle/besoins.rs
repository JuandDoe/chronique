//! Manger, dormir, gagner son pain : les comptoirs, le travail, les primes.

use super::*;

pub(super) const SAC: usize = 8;

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Objet { Arme(Arme), Armure(Morceau, Armure), Jet(Jet), Manteau }

impl Objet {
    pub fn nom(self) -> &'static str { match self { Objet::Arme(a) => a.nom(), Objet::Armure(m, a) => m.nom(a), Objet::Jet(j) => j.nom(), Objet::Manteau => "manteau fourré" } }
    pub(super) fn prix(self) -> i64 {
        match self {
            Objet::Arme(a) => match a { Arme::Poings => 0, Arme::Gourdin => 3, Arme::Couteau => 8, Arme::Fourche => 12, Arme::Marteau => 15, Arme::Epee => 45 },
            Objet::Armure(m, a) => m.prix(a),
            Objet::Jet(j) => j.prix(),
            Objet::Manteau => crate::sim::hiver::MANTEAU,
        }
    }
}

/// Ce qui se range à part, derrière une seule ligne : on n'étale pas tout devant celui qui vient manger.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Rayonnage { Table(usize), Fond, Betes, Paris }

/// Ce qu'on peut choisir à un comptoir.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub(super) enum Offre { Suite, Rapporter(Eid, bool), Voir(Rayonnage), Manger, Vouloir(Envie), Relayer(Pid), Renoncer, Carquois, Dormir, Aumone, Soigner, Acheter(Objet), Vendre, Forger, Prime(Lid), Toucher, Greffer(Membre), Racheter, Purger, Evader, Defier, Esperer, Trancher(Pid, Pid), Separer(Pid, Pid), Accompagner(Pid, Pid), Retenir(Pid, Pid), Escorter(Escorte),
    Departager(Pid, Pid), Ignorer(Pid), Jurer(Pid, Eid), Dedommager(Pid, Eid), Garder(Pid),
    Promettre(Demande, Pid, Pid), Ecouter(Cid, Pid), Chantage(Pid, Cid), Denoncer(Pid, Cid), Haranguer(bool), Servir(Mid), Quitter, Adouber, Combattre,
    Acquerir(usize), Defricher, Soiree(Pid), Epouser(Pid),
    Marche(bool), Charger(Denree), Ceder(Denree), Mule, Betail(Betail), Sentir(Pid), Habit(Tenue), Vetir(Tenue), Demasquer(Pid, bool),
    Forcer(usize), Coffre(usize), Camper, Enterrer, Deterrer, Chasser, Terrer, Rallier(Pid), Laver, Barrer, Debarrer, Prelever,
    Etudier(Pid, Savoir), Embarquer(Lid, bool), Barque, Ramer, Chaine, Plonger(Pid), Main(Pid),
    Chemin(Pid), Copier(Pid), VendreCarte(bool), Crier(Cri), Ranger(Tactique),
    Guider(Pid), Attendu(Pid), Grimper, Bivouac, Emporter(Pid), Depouiller(Pid), Boire, Paume, Bache, Souffle,
    Fureter(Pid), Chercher(Pid), Interroger(Pid, Pid), Insister(Pid, Pid), Confronter(Pid, Pid), Designer(Pid, Pid, Pid), Deposer(Pid, Option<Pid>), Avouer(Pid),
    Quai, Tribut, Cacher, Aborder, Large(Pid), Demeurer,
    Etal(Eid), Receler(Eid), Besogne(Eid, Eid), Livraison(Eid, Eid), Payer(Eid, Pid), Projet(Eid), Partie(Eid), Grille(Eid, Pid), Moucharder(Eid), Chandelle,
    Montrer(Pid), Poteau(Pid), Raconter(Pid), Envoyer(Pid), Gronder(Pid), ToutLaisser(Pid), Ramener(Pid, bool), Laisser(Pid), Partage(Pid, i64),
    Eclats(Pid), Refermeture,
    Peindre, Clouer(usize), Tresor(Option<i64>), Imposer(i32), Declarer(Option<(Mid, Enjeu)>), Treve, Lames, Doter(Option<(Pid, Lid)>), Regner(Option<bool>), Marier(Pid), Pacter(Pid), Repondre(bool),
    Sciure, Empoigner(u8), Course, Rene(u8), Theriaque, Cotte, Joli, Offrir(Pid), Couteau, Visages, Etals(bool),
    Murs, Escalade(Voie), Charpenter, Creuser, Siffler, Attendre, Tenir, Brider, Partager, Verrou, Redescendre,
    Plomb, Table(Pid), Jeter(Pid, i64, bool), Bride(Pid, bool), Toit(Pid), Dessous(Pid), Debout, Coude(Pid), Serrer(Pid, i64), Pousser(u8),
    Piocher, Etayer, Botte(bool), Comploter(Pid), Signal, Degager(Pid), Reculer, Descendre, Lime(Pid),
    Former(Pid, Matiere), Entrainer, Leguer(Pid), Escrime(Pid), Taches(Pid), Confier(Pid, Option<Emploi>), Rester(Pid), Reprendre(Pid), Vider, Veiller(Pid), Seuil(usize), Passer, Fabriquer(usize), Relever, Reclamer(Pid), Marchander(Pid), Commander(Pid),
    Fonder, Elever(Edifice), Loger(Pid), Poster(Pid, bool), Refuser, Soumettre,
    Fiole(Option<Pid>), Verser(Pid), Maquiller(Pid), Accuser(Pid, Pid, i32), Taire, Souffler(Pid, Pid), Nommer(Pid, Pid, Pid),
    Provoquer(Pid), Croiser(Pid, bool, i64), Ramasser(Pid, bool), Decliner, Epargner(Pid), Achever(Pid), Lice, Jouter(bool), Sortir, Saluer(Pid, Eid, bool), Parier(Pid, i64),
    Comparaitre, Plaider(proces::Defense), Temoigner(Pid, bool), Museler(Pid, Pid, i64), Requerir(Pid),
    Armures(bool), Reparer(bool), Rapiecer, Ressouder, Veine, Meule, Fondre,
    Travaux(Option<crate::sim::pays::Travaux>), Taille(i32), Moeurs, Edicter(Usance, i32), Solliciter(Lid), Acquitter(Lid), Prendre, Lever, Juger(Pid), Sentence(Pid, Verdict), Entendre, Raison(Option<bool>, i64),
    Emprunter(Pid, i64, bool), Preter(Pid, i64), Financer(Mid), Rembourser(Eid), Delai(Eid), Effacer(Eid), Exiger(Eid), Saisir(Eid), Absoudre(Eid),
    Asile(Pid), Intercession(i64), Prier(Voeu), Abjurer, Croire(Pid), Precher(Pid), Livrer(Pid),
    Louer(Mid), Retourner(Mid), Rompre, Sac, Butin(Lid, Eid, bool), Fidele(Pid),
    Refrain(usize), Composer(Pid, Option<Pid>), Silence,
    Torche(usize), Seaux(usize), Flammes(Pid), Sauver(usize, bool), Charpente,
    Foudroyer(Pid), Refermer(Pid), Rendre(Pid, Membre), Maudire, Implorer(Pid, Option<Membre>), Apprendre(Pid) }

#[derive(Clone, Debug)]
pub struct Choix { pub mots: String, pub prix: i64, pub(super) offre: Offre }

impl Choix {
    /// La sorte de choix, sans ses détails : `Manger`, `Defier`… Pour compter ce qui sert.
    pub fn genre(&self) -> String { if let Offre::Voir(r) = self.offre { return format!("Voir{}", format!("{r:?}").split('(').next().unwrap_or_default()); } format!("{:?}", self.offre).split(|c: char| !c.is_alphanumeric()).next().unwrap_or_default().to_string() }
}

/// Des choix numérotés, tant qu'on reste devant.
#[derive(Clone, Debug)]
pub struct Comptoir { pub titre: String, pub mots: String, pub choix: Vec<Choix>,
    /// Ce qui ne tient pas sur neuf lignes, dans l'ordre où cela viendra.
    pub(super) reste: Vec<Choix>,
    /// C'est au don qu'on parle : les coups n'interrompent pas.
    pub(super) don: bool,
    /// Celui qui est venu demander n'attendra pas plus longtemps que ce tic.
    pub(super) patience: Option<u64>,
    /// C'est un étal : on y achète et on y vend.
    pub marche: bool }

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Poste { Forge, Champ(usize), Chantier(usize) }

/// Un travail à la journée. `fait` compte les tics déjà donnés.
#[derive(Clone, Copy, Debug)]
pub(super) struct Labeur { poste: Poste, fait: u64 }

/// Des brigands à chasser d'une route.
#[derive(Clone, Copy, Debug)]
pub struct Prime { pub de: Lid, pub vers: Lid, pub somme: i64, pub faite: Option<Eid>, pub depuis: Date }

pub(super) fn pieces(n: i64) -> String { match n { 0 => "rien".into(), 1 => "1 pièce".into(), n => format!("{n} pièces") } }

impl Bulle {
    // ---------- La faim ----------

    /// 0 : le ventre plein. 1 : faim. 2 : affamé, on perd ses forces. 3 : on tombe.
    pub fn faim(&self, p: Pid) -> u8 {
        let Some(&t) = self.repas.get(&p) else { return 0 };
        match self.tic.saturating_sub(t) / HEURE { 0..22 => 0, 22..46 => 1, 46..90 => 2, _ => 3 }
    }

    /// À chaque heure : la faim rattrape ceux qu'on dirige.
    pub(super) fn avoir_faim(&mut self) {
        let moi = self.moi;
        if self.captif.is_some() { return self.rassasier(); }
        self.entamer_les_vivres();
        if let Some(i) = self.indice(moi).filter(|&i| self.tranquille(i) && self.faim(moi) == 3) {
            // Personne ne meurt de faim ici : il se trouve toujours quelqu'un pour un quignon. Mais on y perd une journée.
            self.repas.insert(moi, self.tic - 26 * HEURE);
            self.corps[i].dedans = None;
            self.s_evanouir(i, "Le ventre vide depuis des jours, tu t'écroules.");
            return;
        }
        for q in self.bande.clone() {
            if self.faim(q) < 3 || !self.indice(q).is_some_and(|i| self.tranquille(i)) { continue; }
            let t = format!("{} ne se bat pas le ventre vide, et s'en va.", self.w.nom(q));
            self.noter(t);
            self.quitter_la_bande(q);
        }
        for q in self.les_miens() {
            let t = self.tic - self.repas.get(&q).copied().unwrap_or(self.tic);
            if t / HEURE == 22 { self.noter(if q == moi { "Tu as faim.".into() } else { format!("{} a faim.", self.w.nom(q)) }); }
            if t / HEURE == 46 { self.noter(if q == moi { "La faim te coupe les jambes. Il faut manger.".into() } else { format!("{} tient à peine debout, faute de manger.", self.w.nom(q)) }); }
        }
    }

    pub(super) fn rassasier(&mut self) {
        let tic = self.tic;
        for q in self.les_miens() { self.repas.insert(q, tic); }
    }

    /// Le pain vaut ce que valent les greniers.
    fn pain(&self) -> i64 {
        let l = &self.w.lieux[self.lieu];
        if l.malheur.is_some_and(|e| self.w.evts[e].genre == Genre::Famine && self.w.date - self.w.evts[e].date < 12) { 3 } else if l.grenier * 4 < l.peuple { 2 } else { 1 }
    }

    // ---------- Les comptoirs ----------

    pub(super) fn aller_au_comptoir(&mut self, i: usize, b: usize) {
        let Some(t) = self.plan.batiments.get(b) else { return };
        let porte = self.devant(b).filter(|_| self.acces(b)).unwrap_or(t.porte);
        self.seuil = Some(b);
        self.diriger(i, porte);
    }

    /// Là où l'on parle affaires, à l'intérieur.
    fn devant(&self, b: usize) -> Option<Case> { self.plan.batiments[b].piece.as_ref().map(|p| p.service) }

    /// Arrivé devant la porte, on voit ce qui s'y propose. Dès qu'on s'éloigne, c'est fini.
    pub(super) fn tenir_comptoir(&mut self) {
        let Some(i) = self.indice(self.moi) else { (self.seuil, self.comptoir) = (None, None); return };
        if self.captif.is_some() { return; }
        if self.comptoir.as_ref().is_some_and(|c| !c.don) && (!self.tranquille(i) || self.menace().is_some()) { self.comptoir = None; }
        if self.comptoir.as_ref().is_some_and(|c| c.patience.is_some_and(|t| t < self.tic)) { self.comptoir = None; self.noter("Pas de réponse. On n'insiste pas.".into()); }
        let Some(b) = self.seuil.filter(|_| self.corps[i].chemin.is_empty()) else { return };
        self.seuil = None;
        let ici = self.case(i);
        if carre(ici, self.plan.batiments[b].porte) <= 2 || self.devant(b).is_some_and(|c| carre(ici, c) <= 2) { self.ouvrir_comptoir(b); }
    }

    fn ouvrir_comptoir(&mut self, b: usize) {
        let usage = self.plan.batiments[b].usage;
        if self.en_feu(b) { return self.devant_le_feu(b); }
        if self.brule(b) { return self.devant_les_cendres(b); }
        if self.marquee(b) { return self.devant_la_croix(b); }
        if usage == Usage::Logis { if let Some((mots, v)) = self.choix_du_logis(b) { return self.proposer("Une maison".into(), mots, v); } }
        // Celui qui est à l'intérieur tient la boutique.
        let hote = self.corps.iter().filter(|c| self.est_dans(c, b) && self.w.adulte(c.qui) && !self.guide(c.qui) && c.sante.sonne == 0).map(|c| c.qui).max_by_key(|&q| (matches!(self.w.personnes[q].metier, Metier::Artisan | Metier::Marchand | Metier::Pretre), q));
        let titre = match usage {
            Usage::Taverne => "La taverne",
            Usage::Forge => "La forge",
            Usage::Atelier => "L'atelier",
            Usage::Chapelle => "La chapelle",
            Usage::Manoir => "Le manoir",
            Usage::Grenier => "Le grenier",
            Usage::Logis => "Une maison",
            Usage::Ruine => "Des ruines",
            Usage::Camp => "Le camp",
            Usage::Foire => "La foire",
            Usage::Mine => "La mine",
            Usage::Port => "Au bord de l'eau",
        };
        if !self.acces(b) { return self.porte_fermee(b); }
        // Au manoir, c'est le maître qui reçoit, où qu'il soit.
        let hote = if usage == Usage::Manoir { self.w.lieux[self.lieu].maitre().filter(|&q| !self.guide(q)).or(self.w.decideur(self.w.lieux[self.lieu].proprietaire)).filter(|&q| self.w.personnes[q].lieu == self.lieu) } else { hote };
        if let Some(q) = hote.filter(|&q| usage != Usage::Chapelle && !(usage == Usage::Manoir && self.attendu_au_tribunal()) && self.w.opinion(q, self.moi) <= -40) {
            self.parole = Some((q, "« Pas pour toi. Va-t'en. »".into(), self.tic));
            return;
        }
        let mut v: Choses = vec![];
        let mut mots = String::new();
        match usage {
            Usage::Taverne => (mots, v) = self.a_la_taverne(b),
            Usage::Forge => (mots, v) = self.a_la_forge(),
            Usage::Atelier => (mots, v) = self.a_l_atelier(),
            Usage::Chapelle => (mots, v) = self.a_la_chapelle(),
            Usage::Manoir => { (mots, v) = self.choix_du_manoir(); v.splice(0..0, self.porte_des_murs()); }
            Usage::Grenier => {
                mots = match self.w.lieux[self.lieu].grenier { 0 | 1 => "Vide. Même les souris sont parties.".into(), n => format!("{n} mesures de grain, au sec.") };
                v = self.choix_du_sac();
            }
            Usage::Camp if self.route.is_none() && self.w.siege_devant(self.lieu).is_some() => return self.devant_les_pieux(String::new()),
            Usage::Foire => return self.faire_la_foire(String::new()),
            Usage::Camp => v = self.choix_du_camp(),
            Usage::Port => (mots, v) = self.choix_du_port(),
            Usage::Mine => (mots, v) = self.choix_de_la_mine(),
            Usage::Ruine => return self.devant_la_tombe(),
            Usage::Logis => {}
        }
        let t = self.parler_du_manque(usage);
        if !t.is_empty() { mots = format!("{mots} {t}").trim().into(); }
        if matches!(usage, Usage::Forge | Usage::Atelier) { v.extend(self.ouvrages_possibles(usage)); }
        // Le bois à l'atelier, le fer à la forge.
        if let Some(s) = self.corps_de(self.moi).map(|c| c.sante.clone()) {
            for m in MEMBRES.into_iter().filter(|&m| s.perdu(m) && usage == if m.jambe() { Usage::Atelier } else { Usage::Forge }) { v.push((format!("faire tailler : {} de {}", m.nom(), if m.jambe() { "bois" } else { "fer" }), 14, Offre::Greffer(m))); }
        }
        if matches!(usage, Usage::Forge | Usage::Atelier) && !self.sac.is_empty() {
            let n: i64 = self.sac.iter().map(|&t| self.reprise_usee(t)).sum();
            v.push((format!("vendre ton butin ({}) pour {}", self.sac.iter().map(|t| t.quoi.nom()).collect::<Vec<_>>().join(", "), pieces(n)), 0, Offre::Vendre));
        }
        self.proposer(match hote { Some(q) => format!("{titre} : {}", self.w.nom(q)), None => titre.into() }, mots, v);
    }

    /// Le pain, le lit, et tout ce qui se dit entre deux chopes.
    fn a_la_taverne(&self, b: usize) -> (String, Choses) {
        let bouches = 1 + self.bande.len() as i64;
        let mut v: Choses = vec![];
        let mut mots = String::new();
        let pain = self.pain();
        if pain > 1 { mots = "Le pain est cher : les greniers sont bas.".into(); }
        v.push((if bouches > 1 { "manger, pour vous tous".into() } else { "manger".into() }, pain * bouches, Offre::Manger));
        v.push(if self.a_gagne_son_lit() { ("dormir dans la paille avec ceux d'ici, et te remettre".into(), if self.a_rendu_service() { 0 } else { 2 * (bouches - 1) }, Offre::Dormir) } else { ("dormir au chaud jusqu'au matin, et te remettre".into(), 2 * bouches, Offre::Dormir) });
        v.extend(self.nouvelle_a_dire());
        v.extend(self.paquet_a_porter());
        if let Some(x) = self.marchand_inquiet() { v.push((Plume::new(&self.w).texte(&format!("escorter {} jusqu'{}, pour {}", self.w.nom(x.qui), crate::sim::al(x.vers), pieces(x.somme)), false), 0, Offre::Escorter(x))); }
        let t = self.parler_du_tournoi();
        if !t.is_empty() { mots = format!("{mots} {t}").trim().into(); }
        v.extend(self.a_part("parier sur le tournoi", Rayonnage::Paris));
        v.extend(self.a_part("t'asseoir à la table où l'on joue", Rayonnage::Table(b)));
        let (t, vielle) = self.choix_de_la_vielle();
        if !t.is_empty() { mots = format!("{mots} {t}").trim().into(); }
        match self.prime {
            Some(p) if p.faite.is_some() && p.de == self.lieu => v.push((format!("toucher ta prime : {}", pieces(p.somme)), 0, Offre::Toucher)),
            Some(p) => { let t = Plume::new(&self.w).texte(&format!("Tu as promis de chasser les brigands de la route {}.", crate::sim::dl(p.vers)), false); mots = format!("{mots} {t}").trim().into(); }
            None => if let Some(l) = self.route_infestee() { v.push((Plume::new(&self.w).texte(&format!("chasser les brigands de la route {}, pour {}", crate::sim::dl(l), pieces(self.w.prix_d_une_prime(self.lieu))), false), 0, Offre::Prime(l))); },
        }
        v.extend(vielle);
        (mots, v)
    }

    /// Les lames et le travail au soufflet.
    fn a_la_forge(&self) -> (String, Choses) {
        let manque = |j: Jet| self.les_miens().iter().any(|&q| self.jet_de(q) < j);
        let mut v: Choses = vec![];
        v.extend(self.choix_de_l_armurier(Usage::Forge));
        for a in [Arme::Gourdin, Arme::Couteau, Arme::Marteau, Arme::Epee] { if a.vaut() > self.arme_de(self.moi).vaut() && self.en_reste_t_il(Objet::Arme(a)) { v.push((format!("acheter : {}", a.nom()), self.prix_ici(Objet::Arme(a)), Offre::Acheter(Objet::Arme(a)))); } }
        if manque(Jet::Arbalete) && self.en_reste_t_il(Objet::Jet(Jet::Arbalete)) { v.push((format!("acheter : {}, avec un carquois", Jet::Arbalete.nom()), self.prix_ici(Objet::Jet(Jet::Arbalete)), Offre::Acheter(Objet::Jet(Jet::Arbalete)))); }
        v.push(("travailler au soufflet, une pièce toutes les deux heures".into(), 0, Offre::Forger));
        (String::new(), v)
    }

    /// Le bois, le cuir, la laine, et l'étal.
    fn a_l_atelier(&self) -> (String, Choses) {
        let manque = |j: Jet| self.les_miens().iter().any(|&q| self.jet_de(q) < j);
        let mut v: Choses = vec![];
        v.extend(self.choix_de_l_armurier(Usage::Atelier));
        v.extend(self.paquets_a_vendre());
        if manque(Jet::Arc) { v.push((format!("acheter : {}, avec un carquois", Jet::Arc.nom()), Jet::Arc.prix(), Offre::Acheter(Objet::Jet(Jet::Arc)))); }
        let n = self.carquois_entames();
        if n > 0 { v.push(("remplir les carquois".into(), PLEIN * n, Offre::Carquois)); }
        if self.les_miens().iter().any(|&q| !self.w.personnes[q].manteau) && self.en_reste_t_il(Objet::Manteau) { v.push(("acheter : un manteau fourré".into(), self.prix_ici(Objet::Manteau), Offre::Acheter(Objet::Manteau))); }
        v.push(("voir ce qui s'achète et se vend".into(), 0, Offre::Marche(false)));
        v.extend(self.a_part("demander ce qu'on garde au fond de l'échoppe", Rayonnage::Fond));
        (String::new(), v)
    }

    /// Des soins, du pain pour qui n'a plus rien, et ce que demandent les prêtres.
    fn a_la_chapelle(&self) -> (String, Choses) {
        let mut v: Choses = vec![];
        if self.w.malade(self.moi) || self.corps_de(self.moi).is_some_and(|c| !c.sante.intacte()) { v.push(("faire soigner tes plaies".into(), 3, Offre::Soigner)); }
        if self.w.personnes[self.moi].or() == 0 && self.faim(self.moi) > 0 { v.push(("demander du pain".into(), 0, Offre::Aumone)); }
        let (mots, x) = self.choix_de_la_chapelle();
        v.extend(x);
        (mots, v)
    }

    /// Ce qu'il y a sur ce rayon.
    fn rayonnage(&self, r: Rayonnage) -> Choses {
        match r {
            Rayonnage::Table(b) => self.choix_de_la_table(b),
            Rayonnage::Fond => self.vestiaire().into_iter().chain(self.des_a_vendre()).collect(),
            Rayonnage::Betes => self.betes_a_vendre(),
            Rayonnage::Paris => self.paris_ouverts(),
        }
    }
    /// Une ligne pour tout un rayon ; s'il n'y a qu'une chose dessus, autant la dire.
    pub(super) fn a_part(&self, mots: &str, r: Rayonnage) -> Choses {
        let v = self.rayonnage(r);
        if v.len() < 2 { v } else { vec![(mots.into(), 0, Offre::Voir(r))] }
    }

    pub(super) fn proposer(&mut self, titre: String, mots: String, v: Choses) {
        self.parole = None;
        self.etaler(titre, mots, v.into_iter().map(|(mots, prix, offre)| Choix { mots, prix, offre }).collect());
    }
    /// Neuf touches, pas une de plus : le reste vient à la page suivante, et la dernière ramène à la première.
    fn etaler(&mut self, titre: String, mots: String, mut choix: Vec<Choix>) {
        let mut reste = vec![];
        if choix.len() > 9 {
            reste = choix.split_off(8);
            reste.extend(choix.iter().cloned());
            choix.push(Choix { mots: "voir le reste".into(), prix: 0, offre: Offre::Suite });
        }
        self.comptoir = Some(Comptoir { titre, mots, choix, reste, don: false, patience: None, marche: false });
    }

    fn arme_de(&self, p: Pid) -> Arme { self.corps_de(p).map_or(Arme::Poings, |c| c.arme) }

    pub(super) fn choisir(&mut self, n: usize) {
        let Some(k) = self.comptoir.as_ref().and_then(|c| c.choix.get(n)).cloned() else { return };
        let (moi, ici) = (self.moi, Bourse::Lieu(self.lieu));
        let don = self.comptoir.as_ref().is_some_and(|c| c.don);
        let Some(i) = self.indice(moi).filter(|&i| self.tranquille(i) || don && !self.sonne(i)) else { return };
        if self.w.personnes[moi].or() < k.prix { return self.noter(format!("Il te faudrait {}.", pieces(k.prix))); }
        let ferme = self.comptoir.take();
        if k.offre == Offre::Soigner && self.corps[i].sante.intacte() && !self.w.malade(moi) { return self.noter("Tu n'as pas une égratignure.".into()); }
        self.w.payer(Bourse::Personne(moi), ici, k.prix);
        if self.captif.is_some() {
            // L'amende va au maître des lieux.
            self.w.payer(ici, Bourse::Maison(self.w.lieux[self.lieu].proprietaire), k.prix);
            return self.sortir_de_captivite(k.offre);
        }
        match k.offre {
            Offre::Suite => if let Some(c) = ferme { let marche = c.marche; self.etaler(c.titre, c.mots, c.reste); if let Some(c) = &mut self.comptoir { c.marche = marche; } },
            Offre::Voir(r) => { let v = self.rayonnage(r); if let Some(c) = ferme { self.proposer(c.titre, String::new(), v); } }
            Offre::Carquois => { self.remplir_les_carquois(); self.noter("Des flèches bien droites, empennées d'oie. De quoi voir venir.".into()); }
            Offre::Manger => { self.rassasier(); self.noter("Du pain, une soupe, et le monde va mieux.".into()); self.gouter(); }
            Offre::Dormir => self.dormir(i),
            Offre::Relever => self.relever(),
            Offre::Reclamer(_) | Offre::Marchander(_) | Offre::Commander(_) => self.marchander(k.offre, k.prix),
            Offre::Aumone => { self.repas.insert(moi, self.tic - 8 * HEURE); self.noter("On te tend un pain de la veille, sans rien demander.".into()); }
            Offre::Soigner => self.recoudre(i),
            Offre::Greffer(m) => self.greffer(i, m),
            Offre::Departager(..) | Offre::Ignorer(_) | Offre::Jurer(..) | Offre::Dedommager(..) | Offre::Garder(_) => self.repondre_au_voisin(k.offre),
            Offre::Vouloir(_) | Offre::Relayer(_) | Offre::Renoncer => self.se_lier(k.offre),
            Offre::Escorter(x) => self.promettre_d_escorter(x),
            Offre::Crier(_) | Offre::Ranger(_) => self.faire_passer(k.offre),
            Offre::Trancher(..) | Offre::Separer(..) | Offre::Accompagner(..) | Offre::Retenir(..) => self.trancher(k.offre),
            Offre::Acquerir(_) | Offre::Defricher | Offre::Soiree(_) | Offre::Epouser(_) => self.s_etablir(k.offre),
            Offre::Foudroyer(_) | Offre::Refermer(_) | Offre::Rendre(..) | Offre::Maudire => self.user_du_don(k.offre),
            Offre::Betail(e) => self.recevoir_une_bete(e),
            Offre::Habit(t) => self.acheter_un_habit(t),
            Offre::Vetir(t) => self.vetir(t),
            Offre::Demasquer(q, crier) => self.demasquer(q, crier),
            Offre::Sentir(q) => self.suivre_la_piste(q),
            Offre::Marche(_) | Offre::Charger(_) | Offre::Ceder(_) | Offre::Mule => self.commercer(k.offre, k.prix),
            Offre::Forcer(_) | Offre::Coffre(_) | Offre::Camper | Offre::Enterrer | Offre::Deterrer | Offre::Chasser | Offre::Terrer | Offre::Rallier(_) | Offre::Laver => self.vivre_en_marge(k.offre, k.prix),
            Offre::Embarquer(..) | Offre::Barque | Offre::Ramer | Offre::Chaine => self.aller_sur_l_eau(k.offre, k.prix),
            Offre::Plonger(q) => self.plonger(q),
            Offre::Main(q) => self.tendre_la_main(q),
            Offre::Plomb | Offre::Table(_) | Offre::Jeter(..) | Offre::Bride(..) | Offre::Toit(_) | Offre::Dessous(_) | Offre::Debout | Offre::Coude(_) | Offre::Serrer(..) | Offre::Pousser(_) => self.jouer_son_or(k.offre),
            Offre::Quai | Offre::Tribut | Offre::Cacher | Offre::Aborder | Offre::Large(_) | Offre::Demeurer => self.repondre_aux_voiles(k.offre),
            Offre::Etal(_) | Offre::Receler(_) | Offre::Besogne(..) | Offre::Livraison(..) | Offre::Payer(..) | Offre::Projet(_) | Offre::Partie(_) | Offre::Grille(..) | Offre::Moucharder(_) | Offre::Chandelle => self.trafiquer(k.offre, k.prix),
            Offre::Montrer(_) | Offre::Poteau(_) | Offre::Raconter(_) | Offre::Envoyer(_) | Offre::Gronder(_) | Offre::ToutLaisser(_) | Offre::Ramener(..) | Offre::Laisser(_) | Offre::Partage(..) => self.elever(k.offre),
            Offre::Peindre | Offre::Clouer(_) | Offre::Tresor(_) | Offre::Imposer(_) | Offre::Declarer(_) | Offre::Treve | Offre::Lames | Offre::Doter(_) | Offre::Regner(_) | Offre::Marier(_) | Offre::Pacter(_) | Offre::Repondre(_) => self.gouverner(k.offre),
            Offre::Eclats(_) | Offre::Refermeture => self.trafiquer_du_verre(k.offre),
            Offre::Sciure | Offre::Empoigner(_) | Offre::Course | Offre::Rene(_) | Offre::Theriaque | Offre::Cotte | Offre::Joli | Offre::Offrir(_) | Offre::Couteau | Offre::Visages | Offre::Etals(_) => self.flaner(k.offre),
            Offre::Murs | Offre::Escalade(_) | Offre::Charpenter | Offre::Creuser | Offre::Siffler | Offre::Attendre | Offre::Tenir | Offre::Brider | Offre::Partager | Offre::Verrou | Offre::Redescendre => self.tenir_un_siege(k.offre),
            Offre::Descendre | Offre::Lime(_) => self.descendre(k.offre),
            Offre::Piocher | Offre::Etayer | Offre::Botte(_) | Offre::Comploter(_) | Offre::Signal | Offre::Degager(_) | Offre::Reculer => self.trimer(k.offre),
            Offre::Former(..) | Offre::Entrainer | Offre::Leguer(_) | Offre::Escrime(_) => self.transmettre_ou_apprendre(k.offre, k.prix),
            Offre::Etudier(..) | Offre::Fabriquer(_) => self.exercer(k.offre, k.prix),
            Offre::Fonder | Offre::Elever(_) => self.batir(k.offre, k.prix),
            Offre::Poster(..) | Offre::Refuser | Offre::Soumettre => self.commander(k.offre, k.prix),
            Offre::Veiller(_) | Offre::Seuil(_) | Offre::Passer => self.affronter_la_peste(k.offre),
            Offre::Guider(_) | Offre::Attendu(_) | Offre::Grimper | Offre::Bivouac | Offre::Emporter(_) | Offre::Depouiller(_) | Offre::Boire | Offre::Paume | Offre::Bache | Offre::Souffle => self.vivre_dehors(k.offre),
            Offre::Chemin(_) | Offre::Copier(_) | Offre::VendreCarte(_) => self.tracer(k.offre, k.prix),
            Offre::Fureter(_) | Offre::Chercher(_) | Offre::Interroger(..) | Offre::Insister(..) | Offre::Confronter(..) | Offre::Designer(..) | Offre::Deposer(..) | Offre::Avouer(_) => self.enqueter(k.offre),
            Offre::Fiole(_) | Offre::Verser(_) | Offre::Maquiller(_) | Offre::Accuser(..) | Offre::Taire | Offre::Souffler(..) | Offre::Nommer(..) => self.faire_un_coup_bas(k.offre, k.prix),
            Offre::Provoquer(_) | Offre::Croiser(..) | Offre::Ramasser(..) | Offre::Decliner | Offre::Epargner(_) | Offre::Achever(_) => self.tenir_son_rang(k.offre),
            Offre::Lice | Offre::Jouter(_) | Offre::Sortir | Offre::Saluer(..) | Offre::Parier(..) => self.tenir_son_rang(k.offre),
            Offre::Comparaitre | Offre::Plaider(_) | Offre::Temoigner(..) | Offre::Museler(..) | Offre::Requerir(_) => self.passer_en_justice(k.offre),
            Offre::Taches(_) | Offre::Confier(..) | Offre::Rester(_) | Offre::Reprendre(_) | Offre::Vider => self.organiser(k.offre),
            Offre::Travaux(_) | Offre::Taille(_) | Offre::Moeurs | Offre::Edicter(..) | Offre::Solliciter(_) | Offre::Acquitter(_) | Offre::Prendre | Offre::Lever | Offre::Juger(_) | Offre::Sentence(..) | Offre::Entendre | Offre::Raison(..) => self.seigneurier(k.offre, k.prix),
            Offre::Emprunter(..) | Offre::Preter(..) | Offre::Financer(_) | Offre::Rembourser(_) | Offre::Delai(_) | Offre::Effacer(_) | Offre::Exiger(_) | Offre::Saisir(_) | Offre::Absoudre(_) => self.compter(k.offre),
            Offre::Asile(_) | Offre::Intercession(_) | Offre::Prier(_) | Offre::Abjurer | Offre::Croire(_) | Offre::Precher(_) | Offre::Livrer(_) => self.vivre_sa_foi(k.offre, k.prix),
            Offre::Louer(_) | Offre::Retourner(_) | Offre::Rompre | Offre::Sac | Offre::Butin(..) | Offre::Fidele(_) => self.vendre_ses_lames(k.offre),
            Offre::Refrain(_) | Offre::Composer(..) | Offre::Silence => self.chanter(k.offre, k.prix),
            Offre::Torche(_) | Offre::Seaux(_) | Offre::Flammes(_) | Offre::Sauver(..) | Offre::Charpente => self.jouer_avec_le_feu(k.offre),
            Offre::Armures(_) | Offre::Reparer(_) | Offre::Rapiecer | Offre::Ressouder | Offre::Veine | Offre::Meule | Offre::Fondre => self.s_equiper(k.offre, k.prix),
            Offre::Barrer | Offre::Debarrer | Offre::Prelever => self.tenir_la_route(k.offre),
            Offre::Loger(q) => self.loger(q, k.prix),
            Offre::Rapporter(e, enfle) => self.dire_la_nouvelle(e, enfle),
            Offre::Implorer(..) | Offre::Apprendre(_) => self.implorer(k.offre),
            Offre::Promettre(..) | Offre::Ecouter(..) | Offre::Chantage(..) | Offre::Denoncer(..) | Offre::Haranguer(_) | Offre::Servir(_) | Offre::Quitter | Offre::Adouber | Offre::Combattre => self.decider(k.offre),
            Offre::Racheter | Offre::Purger | Offre::Evader | Offre::Defier | Offre::Esperer => {}
            Offre::Acheter(o) => self.acheter(i, o, k.prix),
            Offre::Vendre => self.vendre_le_butin(),
            Offre::Forger => self.travailler(i, true),
            Offre::Prime(vers) => {
                self.prime = Some(Prime { de: self.lieu, vers, somme: self.w.prix_d_une_prime(self.lieu), faite: None, depuis: self.w.date });
                self.noter(Plume::new(&self.w).texte(&format!("Tu promets de nettoyer la route {}. Reviens {} pour la prime.", crate::sim::dl(vers), crate::sim::al(self.lieu)), false));
            }
            Offre::Toucher => self.toucher_la_prime(),
        }
    }

    /// Le prêtre lave et recoud. Un malade y gagne quelques jours.
    fn recoudre(&mut self, i: usize) {
        let s = &mut self.corps[i].sante;
        s.saigne = 0;
        s.guerir(35);
        if let Some(m) = self.w.malades.iter_mut().find(|m| m.qui == self.moi) { m.forces = (m.forces + 20).min(99); }
        self.noter("On lave tes plaies et on les recoud. Tu serres les dents.".into());
    }

    /// Un bras de fer, une jambe de bois.
    fn greffer(&mut self, i: usize, m: Membre) {
        self.corps[i].sante.greffer(m);
        if let Some(k) = MEMBRES_PERDABLES.iter().position(|&x| x == m.nom()) {
            self.w.personnes[self.moi].membres[k] = Moignon::Remplace;
        }
        self.noter(
            format!("Des sangles, du cuir, et l'on s'habitue. Tu as une {} de {}.", m.nom(), if m.jambe() { "bois" } else { "fer" })
                .replace("une bras", "un bras"),
        );
    }

    /// Ce qu'on achète se met sur soi. Ce qu'on portait va dans le sac, ou l'argent revient s'il est plein.
    fn acheter(&mut self, i: usize, o: Objet, prix: i64) {
        let (moi, ici) = (self.moi, Bourse::Lieu(self.lieu));
        match o {
            Objet::Manteau if self.w.personnes[moi].manteau => if !self.ranger(Objet::Manteau) { self.w.payer(ici, Bourse::Personne(moi), prix); self.noter("Ton sac est plein.".into()); },
            Objet::Manteau => { self.entamer(Objet::Manteau); self.w.personnes[moi].manteau = true; self.noter("Il pèse, il gratte, et il tient chaud.".into()); }
            Objet::Jet(j) if self.jet_de(moi) >= j => if !self.ranger(Objet::Jet(j)) { self.w.payer(ici, Bourse::Personne(moi), prix); self.noter("Ton sac est plein.".into()); },
            Objet::Jet(j) => {
                self.entamer(Objet::Jet(j));
                let vieux = self.prendre_un_jet(moi, j);
                self.ranger(Objet::Jet(vieux));
                self.noter(
                    match j {
                        Jet::Arbalete => "Il faut le pied et les deux bras pour la tendre. Après, elle passe la maille.",
                        _ => "La corde chante un peu. Le reste, ce sera de la pratique.",
                    }
                    .into(),
                );
            }
            _ => {
                self.entamer(o);
                if let Some(vieux) = self.endosser(i, EnSac { quoi: o, etat: 100 }) { self.ranger_use(vieux); }
                self.noter(format!("Tu portes maintenant : {}.", o.nom()));
            }
        }
    }

    fn vendre_le_butin(&mut self) {
        let mut n = 0;
        for t in std::mem::take(&mut self.sac) { self.refondre(t.quoi); let k = self.reprise_usee(t); n += self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(self.moi), k); }
        self.noter(format!("Tu vends ton butin : {}.", pieces(n)));
    }

    fn toucher_la_prime(&mut self) {
        let Some(Prime { vers, somme, faite: Some(e), .. }) = self.prime.take() else { return };
        let n = self.w.payer(Bourse::Lieu(self.lieu), Bourse::Personne(self.moi), somme);
        self.w.nettoyer_la_route(self.moi, self.lieu, vers, e);
        self.noter(format!("On te compte {} sur la table. Les gens te regardent autrement.", pieces(n)));
        self.partager_la_prime(n);
        self.rendre_service(1);
    }

    /// Met un objet dans le sac, s'il vaut quelque chose et s'il reste de la place.
    pub(super) fn ranger(&mut self, o: Objet) -> bool { self.ranger_use(EnSac { quoi: o, etat: 100 }) }
    pub(super) fn ranger_use(&mut self, t: EnSac) -> bool {
        let place = t.quoi.prix() > 0 && self.sac.len() < SAC;
        if place { self.sac.push(t); }
        place
    }
    /// Ce qu'on nous en donne, dans l'état où c'est.
    fn reprise_usee(&self, t: EnSac) -> i64 { (self.reprise(t.quoi) * (30 + 70 * t.etat as i64 / 100) / 100).max(1) }

    /// Une nuit derrière une porte. Le monde continue, tic après tic, mais personne ne vient nous y chercher.
    pub(super) fn dormir(&mut self, i: usize) {
        let b = self.plan.batiments.iter().position(|b| carre(b.porte, self.case(i)) <= 2).or(self.plan.dans(self.case(i)));
        let gens = self.les_miens();
        for &p in &gens { if let Some(k) = self.indice(p) { self.cesser(k); self.corps[k].dedans = b; } }
        for _ in 0..JOUR {
            self.tic();
            for &p in &gens { if let Some(k) = self.indice(p) { self.corps[k].dedans = b; if self.tic.is_multiple_of(HEURE) { self.corps[k].sante.guerir(4); } } }
            if self.tic % JOUR == 7 * HEURE || self.indice(self.moi).is_none() { break; }
        }
        for &p in &gens { if let Some(k) = self.indice(p) { self.corps[k].dedans = None; } }
        self.noter("Tu as dormi. Le jour se lève.".into());
    }

    // ---------- Travailler ----------

    /// Louer ses bras : au champ le plus proche, ou à la forge.
    pub(super) fn travailler(&mut self, i: usize, forge: bool) {
        if !(6..20).contains(&self.heure().0) { return self.noter("Il fait nuit. On n'embauche qu'au matin, de six heures à vingt heures.".into()); }
        if self.corps[i].sante.bras_perdus() == 2 { return self.noter("Avec quels bras ?".into()); }
        if forge {
            let b = self.plan.premier(Usage::Forge);
            let patron = b.and_then(|b| self.corps.iter().find(|c| self.est_dans(c, b) && self.w.personnes[c.qui].metier == Metier::Artisan).map(|c| c.qui));
            if let Some(q) = patron.filter(|&q| self.w.opinion(q, self.moi) < 0) { self.parole = Some((q, "« Je ne te connais pas assez pour te laisser près du feu. »".into(), self.tic)); return; }
            self.labeur = Some(Labeur { poste: Poste::Forge, fait: 0 });
            if let Some(c) = b.and_then(|b| self.devant(b)) { self.diriger(i, c); }
            return self.noter("Tu actionnes le soufflet.".into());
        }
        let ici = self.case(i);
        let pres = |z: Zone| carre((z.x + z.l / 2, z.y + z.h / 2), ici);
        let champs = self.plan.champs.iter().enumerate().map(|(k, &z)| (pres(z), k, Poste::Champ(k)));
        let Some((_, _, poste)) = champs.chain(self.plan.chantiers.iter().enumerate().map(|(k, c)| (pres(c.1), k, Poste::Chantier(k)))).min_by_key(|x| (x.0, x.1)) else { return self.noter("Il n'y a rien à faire par ici.".into()) };
        self.labeur = Some(Labeur { poste, fait: 0 });
        self.noter(
            if let Poste::Chantier(_) = poste {
                "Tu retrousses tes manches."
            } else {
                match self.w.date.rem_euclid(12) {
                    6..=8 => "C'est la moisson : une pièce toutes les deux heures.",
                    10 | 11 | 0 | 1 => "L'hiver, on répare et on coupe du bois : une pièce toutes les quatre heures.",
                    _ => "Tu loues tes bras : une pièce toutes les trois heures.",
                }
            }
            .into(),
        );
        let c = self.au_hasard(self.ou_travailler(poste).unwrap());
        self.diriger(i, c);
    }

    fn ou_travailler(&self, p: Poste) -> Option<Zone> { match p { Poste::Forge => None, Poste::Champ(k) => Some(self.plan.champs[k]), Poste::Chantier(k) => Some(self.plan.chantiers[k].1) } }

    pub fn au_travail(&self) -> bool { self.labeur.is_some() }

    pub(super) fn suer(&mut self) {
        let Some(mut t) = self.labeur else { return };
        let Some(i) = self.indice(self.moi).filter(|&i| self.tranquille(i) && self.menace().is_none()) else { self.labeur = None; return };
        if !(6..20).contains(&self.heure().0) { self.labeur = None; self.corps[i].dedans = None; return self.noter("La journée est finie.".into()); }
        let duree = match self.ou_travailler(t.poste) {
            None => 2,
            Some(z) => {
                if !z.contient(self.case(i)) && !self.corps[i].chemin.is_empty() { return; }
                if self.tic.is_multiple_of(9 * TICS_PAR_SECONDE) {
                    let c = self.au_hasard(z);
                    self.diriger(i, c);
                    // Un champ que l'eau coupe en deux se travaille d'une seule rive.
                    if self.corps[i].chemin.len() as i32 > 2 * (z.l + z.h) { self.corps[i].chemin.clear(); }
                }
                match self.w.date.rem_euclid(12) { 6..=8 => 2, 10 | 11 | 0 | 1 => 4, _ => 3 }
            }
        };
        t.fait += 1;
        self.peiner();
        self.labeur = Some(t);
        if let Poste::Chantier(k) = t.poste { if t.fait.is_multiple_of(HEURE) { self.bucher(k); } return; }
        let savoir = if t.poste == Poste::Forge { Savoir::Forge } else { Savoir::Champs };
        if t.fait.is_multiple_of(HEURE) { self.pratiquer(self.moi, savoir, 22); }
        if t.fait < self.a_son_rythme(duree * HEURE, savoir) { return; }
        if let Some(l) = &mut self.labeur { l.fait = 0; }
        let n = self.qui_paie().map_or(0, |b| { let n = self.gages(savoir); self.w.payer(b, Bourse::Personne(self.moi), n) });
        if n == 0 {
            // Plus une pièce au village, mais il reste du grain : on paie en soupe.
            if self.w.lieux[self.lieu].grenier > self.w.lieux[self.lieu].peuple / 4 && self.faim(self.moi) > 0 {
                self.w.lieux[self.lieu].grenier -= 1;
                self.repas.insert(self.moi, self.tic);
                return self.noter("Personne n'a plus une pièce ici. On te paie d'une écuelle.".into());
            }
            (self.labeur, self.corps[i].dedans) = (None, None);
            return self.noter(match self.ou_l_on_paie() { Some(v) => format!("Le village n'a plus de quoi te payer. On embauche encore à {}, à ce qu'on dit.", self.w.lieux[v].nom), None => "Le village n'a plus de quoi te payer.".into() });
        }
        self.noter(match n { 1 => "On te donne une pièce.".into(), n => format!("On te donne {n} pièces. Tu les vaux, maintenant.") });
    }

    // ---------- Les primes ----------

    /// Une route dont on se plaint ce mois-ci, et d'où des brigands peuvent vraiment venir.
    fn route_infestee(&self) -> Option<Lid> {
        let v = &self.plan.sorties;
        if self.w.lieux[self.lieu].or() < 20 || v.is_empty() { return None; }
        // Une vraie bande passe avant les racontars.
        if let Some(s) = v.iter().find(|s| self.w.bande_sur(self.lieu, s.0).is_some()) { return Some(s.0); }
        if (self.w.date as usize / 2 + self.lieu).is_multiple_of(3) { return None; }
        let l = v[(self.w.date as usize / 2 + self.lieu * 5) % v.len()].0;
        (self.brigands(l).len() >= 2).then_some(l)
    }
    /// La route où l'on marche est-elle celle qu'on a promis de nettoyer ?
    pub(super) fn sur_la_piste(&self) -> Option<Lid> {
        let (p, (a, b)) = (self.prime.filter(|p| p.faite.is_none())?, self.en_chemin()?);
        // Un hameau peut couper la route qu'on a promis de nettoyer.
        let vers = self.w.etape(p.de, p.vers);
        ((p.de, vers) == (a, b) || (vers, p.de) == (a, b)).then_some(p.vers)
    }
    /// Ils sont partis, morts ou rangés : il n'y a plus rien à chasser.
    pub(super) fn route_deserte(&mut self) {
        self.prime = None;
        self.noter("Un feu froid, des os de lièvre, des pas qui s'en vont. Ils ne sont plus là, et personne ne paie pour un feu froid.".into());
        for (q, _) in std::mem::take(&mut self.a_part) { if self.bande.contains(&q) { self.congedier(q); } }
    }
    pub(super) fn bande_defaite(&mut self, e: Eid) {
        if self.sur_la_piste().is_none() { return; }
        let Some(p) = &mut self.prime else { return };
        p.faite = Some(e);
        let r = (p.de.min(p.vers), p.de.max(p.vers));
        let gens: Vec<Pid> = self.w.bandes.iter().filter(|b| b.entre == r).flat_map(|b| b.gens.iter().copied()).collect();
        let n = self.w.vider_la_cachette(self.moi, &gens);
        self.w.bandes.retain(|b| b.entre != r);
        if n > 0 { self.noter(format!("Sous une souche, ce qu'ils avaient mis de côté : {}.", pieces(n))); }
        self.noter("La route est libre. Ta prime t'attend à la taverne.".into());
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Une liste trop longue tourne ses pages, et rien ne s'y perd.
    #[test]
    fn rien_ne_se_perd_au_dela_de_neuf() {
        let mut b = Bulle::new(partie::Depart::monde(1, 5), 0);
        for n in [3, 9, 10, 20] {
            let v = || (0..n).map(|i| (format!("choix {i}"), 0, Offre::Refrain(i))).collect();
            b.proposer("Une longue liste".into(), String::new(), v());
            let mut vus = std::collections::BTreeSet::new();
            for _ in 0..4 {
                let c = b.comptoir.clone().unwrap();
                assert!(c.choix.len() <= 9);
                vus.extend(c.choix.iter().filter(|k| k.offre != Offre::Suite).map(|k| k.mots.clone()));
                let Some(k) = c.choix.iter().position(|k| k.offre == Offre::Suite) else { break };
                b.choisir(k);
            }
            assert_eq!(vus.len(), n);
        }
    }

    /// On ne propose de recoudre que ce qui saigne, et la table de jeu ne prend qu'une ligne.
    #[test]
    fn on_ne_propose_que_ce_qui_sert() {
        let mut b = Bulle::new(partie::Depart::monde(1, 5), 0);
        let soigne = |b: &Bulle| b.a_la_chapelle().1.iter().any(|x| x.2 == Offre::Soigner);
        assert!(!soigne(&b));
        let i = b.indice(b.moi).unwrap();
        b.corps[i].sante.saigne = 3;
        assert!(soigne(&b));
        let v = b.a_l_atelier().1;
        assert!(v.iter().any(|x| x.2 == Offre::Voir(Rayonnage::Fond)) && !v.iter().any(|x| matches!(x.2, Offre::Habit(_) | Offre::Plomb)));
    }
}
