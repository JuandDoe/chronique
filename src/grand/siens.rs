//! Les siens : choisir quelqu'un parmi tous ceux qui ont jamais vécu, savoir où il est vraiment à une date, retrouver les siens, et exporter le lieu où il vit.
//!
//! Idées D (choisir une personne parmi des millions, pas seulement dans un instantané exporté) et 92 (chercher les siens).
//! Repères : `Loupe::choisir_quelqu_un()` trouve une personne dans TOUT le registre par `#Aid` ou par nom entier ; `Loupe::ou_est()` dit où
//! elle est vraiment à une date, bornée au dernier jour complet ; `Loupe::les_siens()` rend père, mère, conjoint, enfants et fratrie, d'une
//! seule lecture bornée du registre ; `Loupe::instantane_de()` exporte le lieu où elle vit, pour jouer sa vie. Rien ici n'écrit dans le monde :
//! tout se lit, et ce que le monde ne sait pas, on ne l'invente pas.

use super::ames::{an, Aid, Date, DEBARQUEMENT};
use super::chercher::plier;
use super::descendre::Instantane;
use super::foyers::au_loin;
use super::loupe::Loupe;
use super::registre::Vie;
use super::traces::Traces;
use super::Ou;
use std::collections::BTreeSet;

/// Un lieu du monde, sous son nom.
#[derive(Clone, PartialEq, Debug)]
pub struct LieuVu {
    pub lieu: u16,
    pub nom: String,
}

/// Où quelqu'un est vraiment à une date, tel que le monde le sait. Rien n'est inventé : un soldat dit avec quelle armée
/// il marche, pas où elle est ; un mort n'a plus de lieu.
#[derive(Clone, PartialEq, Debug)]
pub enum OuVu {
    /// Pas encore né à cette date.
    PasNe,
    /// Mort à cette date. Le lieu de sa mort ne se donne que s'il est mort chez lui : tué à la guerre ou noyé,
    /// ce lieu ne dit pas où il vivait (`au_loin`).
    Mort(Option<LieuVu>),
    /// Vivant, dans ce lieu.
    Lieu(LieuVu),
    /// Vivant, avec cette armée : on sait sous qui il marche, pas où elle est.
    Armee(usize),
    /// Vivant, avec cette troupe.
    Troupe(usize),
    /// Vivant, retenu prisonnier par ce fief — le `chez` d'un captif est un fief, pas un lieu — sous le nom que portait ce fief à la date.
    Prison(u16, String),
    /// Vivant, dans ce creux hors du temps.
    Creux(usize),
    /// Vivant à cette date, mais on ne sait pas où : une date passée (le registre ne note que le mois de naître et celui de mourir),
    /// ou parti sans laisser d'adresse.
    Inconnu,
}

/// Un des siens, tel qu'on le sait à une date.
#[derive(Clone, PartialEq, Debug)]
pub struct ProcheVu {
    pub id: Aid,
    /// Le nom que le monde lui donne (`nom_su`).
    pub nom: String,
    /// Sa vie entière, telle que la loupe la sait (`Loupe::vie()`).
    pub vie: Vie,
    /// L'âge qu'il a vécu jusqu'à cette date — jusqu'à sa mort s'il est mort avant ; pour lui, le brouillard n'a pas duré (`Loupe::vecu()`).
    pub age: i32,
    /// Vivant à cette date.
    pub vivant: bool,
    /// Où il est vraiment à cette date, quand on le sait.
    pub ou: OuVu,
}

/// Les siens de quelqu'un : les liens réels que le registre connaît à la fin du monde, et l'état de chaque proche à une date.
/// Le registre ne date pas les noces ordinaires : `conjoint` est le lien actuel, pas une reconstitution de l'état matrimonial à `date`.
#[derive(Clone, PartialEq, Debug)]
pub struct Siens {
    /// Celui dont on cherche les siens.
    pub qui: Aid,
    /// La date à laquelle on les regarde, bornée au dernier jour complet du monde.
    pub date: Date,
    pub pere: Option<ProcheVu>,
    pub mere: Option<ProcheVu>,
    pub conjoint: Option<ProcheVu>,
    /// Ses enfants, dans l'ordre des naissances.
    pub enfants: Vec<ProcheVu>,
    /// Les autres enfants de sa mère et de son père — demi-frères et demi-sœurs compris —, sans lui et sans doublon.
    pub fratrie: Vec<ProcheVu>,
}

impl Loupe {
    /// Choisit une personne dans TOUT le registre : par `#Aid`, ou par son nom entier, insensible à la casse et aux accents (`plier`).
    ///
    /// Le nom comparé est le nom actuel : pour qui vit encore, `Loupe::vie()` superpose à la vie du registre ce que l'âme vivante a
    /// aujourd'hui (famille, métier, conjoint, état) — et `nom_su` donne aux figures leurs titres et surnoms ; pour un mort, la vie
    /// du registre suffit. Comme `Loupe::homonymes()`, chercher par nom relit tout le registre en une passe, parallèle seau par seau.
    /// L'erreur est explicite : personne ne porte ce nom ou ce numéro, ou plusieurs s'appellent ainsi — la liste donne leurs `#Aid`.
    ///
    /// Coût du nom actuel — à mesurer en premier sur un grand monde, je ne l'ai pas mesuré ici (pas de build pendant la fusion) :
    /// par vivant, `Loupe::vie()` ajoute une lecture du registre (index direct : un vivant est toujours dans un seau ouvert), une
    /// dichotomie dans l'index des vivants et une dans la liste de son lieu, soit deux recherches de plus que la vie brute ; pour la
    /// minorité hors des lieux (armées, troupes, prison, creux), `trouver()` parcourt tout le monde. Tout reste parallèle, seau par
    /// seau, et l'exactitude ne se sacrifie pas : c'est le nom actuel qui est comparé, pas celui de la naissance.
    pub fn choisir_quelqu_un(&self, q: &str) -> Result<Aid, String> {
        let t = &self.t;
        let q = q.trim();
        if q.is_empty() { return Err("Le nom de la personne cherchée est vide : donne son nom entier, ou #Aid, par exemple #12.".into()); }
        if let Some(n) = q.strip_prefix('#') {
            let id = n.parse::<Aid>().map_err(|_| format!("« {q} » n'est pas un identifiant : écris # suivi d'un numéro, par exemple #12."))?;
            if id == 0 { return Err("Le numéro #0 est réservé à « personne » : choisis un autre #Aid.".into()); }
            let dernier = t.registre.suivant() - 1;
            return match t.registre.vie(id) {
                Some(_) => Ok(id),
                None => Err(format!("Personne ne porte le numéro #{id} dans ce registre : il compte {dernier} vies, de #1 à #{dernier}.")),
            };
        }
        let plu = plier(q);
        let trouves: Vec<(Aid, String, Vie)> = self.relire(0..t.registre.seaux(), |p, v, r| {
            // Vivant : le nom actuel, avec ce que `Loupe::vie` superpose. Mort : la vie du registre.
            let v = if v.vit() { self.vie(p).unwrap_or(*v) } else { *v };
            let nom = t.nom_su(p, &v);
            if plier(&nom) == plu { r.push((p, nom, v)); }
        });
        match trouves.len() {
            0 => Err(format!("Personne ne s'appelle « {q} » dans tout le registre. Donne le nom entier, ou #Aid, par exemple #12.")),
            1 => Ok(trouves[0].0),
            _ => {
                let ans = |v: &Vie| if v.vit() { format!("né{} en {}", if v.femme() { "e" } else { "" }, an(v.ne as i32)) } else { format!("{} – {}", an(v.ne as i32), an(v.mort as i32)) };
                let liste = trouves.iter().take(8).map(|(p, nom, v)| format!("{nom} (#{}, {})", p, ans(v))).collect::<Vec<_>>().join(", ");
                let suite = if trouves.len() > 8 { format!("… et {} autres", trouves.len() - 8) } else { String::new() };
                Err(format!("« {q} » désigne {} personnes : {liste}{suite}. Utilise #Aid, par exemple #{}, pour lever l'ambiguïté.", trouves.len(), trouves[0].0))
            }
        }
    }

    /// Où est quelqu'un à une date, sans rien inventer. `None` : personne ne porte ce numéro dans le registre.
    /// La date est bornée au dernier jour complet du monde (`t.date - 1`) : au-delà, on ne sait pas.
    pub fn ou_est(&self, p: Aid, d: Date) -> Option<OuVu> {
        let v = self.vie(p)?;
        Some(self.ou_est_su(p, &v, d))
    }

    /// Pareil, quand on a déjà sa vie en main.
    fn ou_est_su(&self, p: Aid, v: &Vie, d: Date) -> OuVu {
        let t = &self.t;
        let d = d.min(t.date - 1);
        if (v.ne as Date) > d { return OuVu::PasNe; }
        if !v.vit() && (v.mort as Date) <= d {
            // Mort chez lui, le lieu de sa mort est le sien ; mort loin de chez lui, on ne sait pas où il vivait.
            let lieu = if !au_loin(v.fin) && (v.lieu_mort as usize) < t.lieux.len() { Some(LieuVu { lieu: v.lieu_mort, nom: t.lieux[v.lieu_mort as usize].nom.clone() }) } else { None };
            return OuVu::Mort(lieu);
        }
        if d == v.ne as Date {
            // Le mois de naître, on sait où : le registre le note.
            return match t.lieux.get(v.lieu_ne as usize) { Some(l) => OuVu::Lieu(LieuVu { lieu: v.lieu_ne, nom: l.nom.clone() }), None => OuVu::Inconnu };
        }
        if d < t.date - 1 {
            // Une date passée : le registre ne note que le mois de naître et celui de mourir. Entre les deux, on ne sait pas où il était.
            return OuVu::Inconnu;
        }
        // Le dernier jour complet : `trouver` dit où il est vraiment.
        match t.trouver(p) {
            Some((Ou::Lieu(l), _)) => OuVu::Lieu(LieuVu { lieu: l as u16, nom: t.lieux[l].nom.clone() }),
            Some((Ou::Armee(k), _)) => OuVu::Armee(k),
            Some((Ou::Troupe(k), _)) => OuVu::Troupe(k),
            Some((Ou::Prison(f), _)) => {
                // Le `chez` d'un captif est le fief qui le retient, pas un lieu : on le nomme, sans inventer de lieu.
                let nom = if (f as usize) < t.fiefs.len() { t.nom_alors(f, d) } else { String::from("quelque part") };
                OuVu::Prison(f, nom)
            }
            Some((Ou::Creux(k), _)) => OuVu::Creux(k),
            None => OuVu::Inconnu,
        }
    }

    /// Les siens de quelqu'un — père, mère, conjoint, enfants, fratrie — avec l'état et le lieu de chacun à une date.
    /// Les liens sont ceux que le registre connaît à la fin du monde ; en particulier, le conjoint n'est pas daté par les noces.
    /// `None` : personne ne porte ce numéro dans le registre. La date est bornée au dernier jour complet (`t.date - 1`).
    ///
    /// Enfants et fratrie se trouvent d'UNE seule lecture bornée du registre (`Loupe::enfants()`) : les seaux où ont pu naître
    /// les enfants de p, de sa mère et de son père — pas tout le registre une fois par parent. Si la vie d'un parent n'est plus
    /// lisible, ses enfants-là ne se trouvent pas. Chaque proche est annoté tel qu'il était à la date : pas encore né, vivant ou
    /// mort, avec le lieu réel quand on le sait.
    pub fn les_siens(&self, p: Aid, d: Date) -> Option<Siens> {
        let v = self.vie(p)?;
        let d = d.min(self.t.date - 1);
        let de: BTreeSet<Aid> = [p, v.mere, v.pere].into_iter().filter(|&q| q != 0).collect();
        let nes = self.enfants(&de);
        let de_q = |q: Aid| nes.get(&q).map_or(&[][..], Vec::as_slice);
        // La fratrie : les autres enfants de sa mère et de son père, sans lui ni doublon.
        let mut fratrie: Vec<Aid> = de_q(v.mere).iter().chain(de_q(v.pere)).copied().filter(|&q| q != p).collect();
        fratrie.sort_unstable();
        fratrie.dedup();
        let vu = |q: Aid| self.proche_vu(q, d);
        Some(Siens {
            qui: p,
            date: d,
            pere: if v.pere == 0 { None } else { vu(v.pere) },
            mere: if v.mere == 0 { None } else { vu(v.mere) },
            conjoint: if v.conjoint == 0 { None } else { vu(v.conjoint) },
            enfants: de_q(p).iter().filter_map(|&q| vu(q)).collect(),
            fratrie: fratrie.iter().filter_map(|&q| vu(q)).collect(),
        })
    }

    /// Où est quelqu'un pour une fiche ou un export : à une date passée, `residents()` peut retrouver
    /// son vrai lieu même si `ou_est()` doit dire que le registre ne le note pas directement.
    fn ou_est_retrouve(&self, p: Aid, v: &Vie, d: Date) -> OuVu {
        let ou = self.ou_est_su(p, v, d);
        if ou != OuVu::Inconnu { return ou; }
        self.lieu_des_residents(p, v, d).map_or(ou, |l| OuVu::Lieu(LieuVu { lieu: l as u16, nom: self.t.lieux[l].nom.clone() }))
    }

    /// Un des siens : sa vie, son nom, l'âge qu'il a vécu à la date, vivant ou mort, et où il est vraiment — quand on le sait.
    fn proche_vu(&self, q: Aid, d: Date) -> Option<ProcheVu> {
        let v = self.vie(q)?;
        let vivant = (v.ne as Date) <= d && (v.vit() || (v.mort as Date) > d);
        Some(ProcheVu { id: q, nom: self.t.nom_su(q, &v), vie: v, age: self.vecu(q, &v, d), vivant, ou: self.ou_est_retrouve(q, &v, d) })
    }

    /// L'instantané du lieu où vit quelqu'un, pour jouer sa vie dans le petit monde (`descendre.rs`).
    /// Le lieu se résout par `ou_est` — ici `ou_est_su`, la vie déjà en main. À une date passée, où `ou_est` vaut `Inconnu`,
    /// on le retrouve par `residents(l, d)`, le même chemin que l'export de rue, parmi les lieux que le registre nomme pour lui.
    /// La date est bornée comme `instantane` : entre le premier jour du monde et le dernier jour complet (`t.date - 1`).
    /// Refus explicites, sans fichier : mort, pas né, armée, troupe, prison, creux — ce chemin ne joue qu'un vivant dans son lieu.
    /// Dans tous les cas, on vérifie que p figure dans les `foyers.gens` de l'instantané produit ; sinon erreur explicite, sans fichier.
    pub fn instantane_de(&self, traces: &Traces, p: Aid, d: Date) -> Result<Instantane, String> {
        let t = &self.t;
        let premier = t.evts.first().map_or(DEBARQUEMENT, |e| e.date);
        let d = d.clamp(premier, (t.date - 1).max(premier));
        let v = self.vie(p).ok_or_else(|| format!("Personne ne porte le numéro #{p} dans ce registre : rien à exporter."))?;
        let nom = t.nom_su(p, &v);
        let l = match self.ou_est_retrouve(p, &v, d) {
            OuVu::Lieu(o) => o.lieu as usize,
            OuVu::Inconnu => self.lieu_des_residents(p, &v, d).ok_or_else(|| format!("{} (#{}) vivait à cette date, mais aucun lieu ne le compte parmi ses résidents : sans lieu sûr, pas de fichier.", nom, p))?,
            OuVu::PasNe => return Err(format!("{} (#{}) n'est pas encore né à cette date : on ne joue que quelqu'un de vivant dans son lieu.", nom, p)),
            OuVu::Mort(_) => return Err(format!("{} (#{}) est mort à cette date : on ne joue pas un mort.", nom, p)),
            OuVu::Armee(k) => return Err(format!("{} (#{}) marche avec l'armée n°{} : on ne joue que quelqu'un dans son lieu.", nom, p, k)),
            OuVu::Troupe(k) => return Err(format!("{} (#{}) est avec la troupe n°{} : on ne joue que quelqu'un dans son lieu.", nom, p, k)),
            OuVu::Prison(f, _) => return Err(format!("{} (#{}) est prisonnier (fief n°{}) : on ne joue que quelqu'un dans son lieu.", nom, p, f)),
            OuVu::Creux(k) => return Err(format!("{} (#{}) est dans le creux n°{}, hors du temps : on ne joue que quelqu'un dans son lieu.", nom, p, k)),
        };
        let x = self.instantane(traces, l, d).ok_or_else(|| format!("Le lieu n°{} de {} (#{}) n'existe pas.", l, nom, p))?;
        if !x.foyers.iter().any(|f| f.gens.iter().any(|g| g.id == p)) {
            return Err(format!("{} (#{}) ne figure pas dans les foyers de {} à l'an {} : sans lui, pas de fichier.", nom, p, x.nom, an(x.date)));
        }
        Ok(x)
    }

    /// À une date passée, les lieux où p a pu vivre : ceux que le registre nomme pour lui — naissance, mort (s'il est mort
    /// chez lui), lieu d'aujourd'hui — et ceux où sont nés ses enfants déjà nés à la date. Puis `residents(l, d)`, comme
    /// l'export de rue, dit lequel le contient vraiment. Coût : une lecture bornée pour les enfants, puis un `residents(l, d)`
    /// par lieu candidat — quelques-uns en général, jamais tout le registre une fois par lieu.
    fn lieu_des_residents(&self, p: Aid, v: &Vie, d: Date) -> Option<usize> {
        let t = &self.t;
        let mut candidats: BTreeSet<usize> = BTreeSet::new();
        candidats.insert(v.lieu_ne as usize);
        if !v.vit() && !au_loin(v.fin) { candidats.insert(v.lieu_mort as usize); }
        if let Some(l) = self.chez(p) { candidats.insert(l as usize); }
        for &c in &self.enfants_de(p) {
            if let Some(x) = t.registre.vie(c) { if (x.ne as Date) <= d { candidats.insert(x.lieu_ne as usize); } }
        }
        candidats.into_iter().filter(|&l| l < t.lieux.len()).find(|&l| self.residents(l, d).contains_key(&p))
    }
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::{Taille, Terre};
    use std::collections::BTreeMap;

    /// Un petit monde où l'on est né, marié et mort depuis longtemps.
    fn petit_monde() -> Loupe {
        let mut t = Terre::creer(11, Taille::Royaume, None).unwrap();
        for _ in 0..120 { t.passer_un_an(); }
        Loupe::new(t)
    }

    #[test]
    fn choisir_puis_situer_dans_tout_le_registre() {
        let w = petit_monde();
        let d = w.date - 1;
        let morts = w.relire(0..w.registre.seaux(), |p, v, r| if !v.vit() { r.push((p, *v)) });
        assert!(!morts.is_empty(), "un petit monde de 120 ans a des morts");
        // Le nom comparé est le nom actuel : `Loupe::vie` pour les vivants, la vie du registre pour les morts.
        let nom_actuel = |id: Aid| { let v = w.vie(id).unwrap(); w.t.nom_su(id, &v) };
        // Par #Aid, n'importe qui : vivant ou mort.
        let a = w.lieux.iter().find(|l| l.vivant() && !l.ames.is_empty()).unwrap().ames[0];
        assert_eq!(w.choisir_quelqu_un(&format!("#{}", a.id)), Ok(a.id));
        assert_eq!(w.choisir_quelqu_un(&format!("#{}", morts[0].0)), Ok(morts[0].0));
        // Les erreurs sont explicites.
        assert!(w.choisir_quelqu_un("").is_err() && w.choisir_quelqu_un("  ").is_err());
        assert!(w.choisir_quelqu_un("#0").unwrap_err().contains("#0"));
        assert!(w.choisir_quelqu_un("#abc").unwrap_err().contains("identifiant"));
        assert!(w.choisir_quelqu_un(&format!("#{}", w.registre.suivant() + 1000)).unwrap_err().contains("Personne ne porte"));
        assert!(w.choisir_quelqu_un("Zzzz Qqqq").unwrap_err().contains("Personne ne s'appelle"));
        // Par nom entier, insensible à la casse : seul à le porter, on le trouve ; homonyme, l'erreur le liste avec son #Aid.
        for id in [a.id, morts[0].0] {
            let nom = nom_actuel(id);
            match w.choisir_quelqu_un(&nom.to_uppercase()) {
                Ok(x) => assert_eq!(x, id, "« {nom} » ne devrait désigner que #{id}"),
                Err(e) => assert!(e.contains(&format!("(#{id}")), "l'homonymie doit lister #{id} : {e}"),
            }
        }
        // Une vraie homonymie, si le petit monde en a une : les deux #Aid sont dans le message.
        let mut vus: BTreeMap<String, Aid> = BTreeMap::new();
        let mut paire = None;
        'lieux: for l in &w.lieux {
            for x in &l.ames {
                let n = plier(&nom_actuel(x.id));
                if let Some(&q) = vus.get(&n) { paire = Some((q, x.id, n)); break 'lieux; }
                vus.insert(n, x.id);
            }
        }
        if let Some((q, r, n)) = paire {
            let e = w.choisir_quelqu_un(&n).unwrap_err();
            assert!(e.contains(&format!("(#{q}")) && e.contains(&format!("(#{r}")), "{e}");
            assert!(e.contains("Utilise #Aid"), "{e}");
        }
        // Où est un adulte vivant, au dernier jour complet : le lieu où il est vraiment.
        let (k, x) = w.lieux.iter().enumerate().filter(|(_, l)| l.vivant()).flat_map(|(k, l)| l.ames.iter().map(move |a| (k, *a))).find(|(_, a)| a.age(d) >= 20).expect("un petit monde a des adultes");
        match w.ou_est(x.id, d) {
            Some(OuVu::Lieu(o)) => { assert_eq!(o.lieu as usize, k); assert_eq!(o.nom, w.lieux[k].nom); }
            autre => panic!("#{} devrait être dans le lieu #{k}, pas {autre:?}", x.id),
        }
        // Au-delà du dernier jour complet, on ne sait pas : la date est bornée à lui.
        assert_eq!(w.ou_est(x.id, d + 500), w.ou_est(x.id, d));
        // Pas encore né ; et le mois de naître, où le registre le note.
        let v = w.vie(x.id).unwrap();
        assert_eq!(w.ou_est(x.id, v.ne as Date - 12), Some(OuVu::PasNe));
        assert_eq!(w.ou_est(x.id, v.ne as Date), Some(OuVu::Lieu(LieuVu { lieu: v.lieu_ne, nom: w.lieux[v.lieu_ne as usize].nom.clone() })));
        // Une date passée, pour qui vivait alors : le registre ne note que naître et mourir, on ne sait pas où.
        let hier = v.ne as Date + 12;
        assert!(hier < d);
        assert_eq!(w.ou_est(x.id, hier), Some(OuVu::Inconnu));
        // Les morts : plus de lieu ; celui de leur mort seulement s'ils sont morts chez eux.
        for (p, v) in morts.iter().take(200) {
            match w.ou_est(*p, d) {
                Some(OuVu::Mort(lieu)) => {
                    let chez_eux = !au_loin(v.fin) && (v.lieu_mort as usize) < w.lieux.len();
                    assert_eq!(lieu.is_some(), chez_eux, "#{p} : le lieu de sa mort ne se dit que s'il est mort chez lui");
                    if let Some(o) = lieu { assert_eq!((o.lieu, o.nom.as_str()), (v.lieu_mort, w.lieux[v.lieu_mort as usize].nom.as_str())); }
                }
                autre => panic!("#{p} est mort et ne devrait plus avoir de lieu, pas {autre:?}"),
            }
        }
        // Un soldat : on sait avec quelle armée, pas où elle est — aucun lieu inventé.
        for (k, armee) in w.armees.iter().enumerate() {
            if let Some(h) = armee.hommes.first() {
                assert_eq!(w.ou_est(h.ame.id, d), Some(OuVu::Armee(k)));
                break;
            }
        }
        // Personne ne porte ce numéro : pas de lieu du tout.
        assert!(w.ou_est(w.registre.suivant() + 1000, d).is_none());
    }

    #[test]
    fn les_siens_sont_la_vraie_parente() {
        let w = petit_monde();
        let d = w.date - 1;
        // Un adulte vivant, né de parents connus et lisibles, qui a déjà des enfants.
        let a = w.lieux.iter().filter(|l| l.vivant()).flat_map(|l| l.ames.iter()).find(|a| {
            a.age(d) >= 18 && a.enfants > 0 && w.registre.vie(a.id).is_some_and(|v| v.mere != 0 && v.pere != 0 && w.registre.vie(v.mere).is_some() && w.registre.vie(v.pere).is_some())
        }).expect("un petit monde de 120 ans a des adultes nés de parents connus").id;
        let v = w.vie(a).unwrap();
        let s = w.les_siens(a, d).unwrap();
        assert_eq!(s.clone(), s);
        assert_eq!((s.qui, s.date), (a, d));
        // Père et mère : les vrais, avec leur #Aid.
        assert_eq!(s.pere.as_ref().map(|p| p.id), Some(v.pere));
        assert_eq!(s.mere.as_ref().map(|p| p.id), Some(v.mere));
        // Le conjoint, si le registre en connaît un lisible.
        let conjoint = (v.conjoint != 0 && w.registre.vie(v.conjoint).is_some()).then_some(v.conjoint);
        assert_eq!(s.conjoint.as_ref().map(|p| p.id), conjoint);
        // Chaque proche porte sa vie, son nom, l'âge vécu, le vivant/mort et le lieu réel à la date.
        for p in s.pere.iter().chain(&s.mere).chain(&s.conjoint).chain(&s.enfants).chain(&s.fratrie) {
            let x = w.vie(p.id).unwrap();
            assert_eq!(p.vie, x, "#{} : la vie n'est pas celle que la loupe sait", p.id);
            assert_eq!(p.nom, w.t.nom_su(p.id, &x));
            assert_eq!(p.age, w.vecu(p.id, &x, d));
            assert_eq!(p.vivant, (x.ne as Date) <= d && (x.vit() || (x.mort as Date) > d));
            assert_eq!(p.ou, w.ou_est(p.id, d).unwrap());
        }
        // Les enfants : ceux que la loupe trouve déjà, dans le même ordre.
        assert_eq!(s.enfants.iter().map(|p| p.id).collect::<Vec<_>>(), w.enfants_de(a));
        // La fratrie : les autres enfants de la mère et du père, sans lui ni doublon.
        let attendus: BTreeSet<Aid> = w.enfants_de(v.mere).into_iter().chain(w.enfants_de(v.pere)).filter(|&q| q != a).collect();
        let obtenus: BTreeSet<Aid> = s.fratrie.iter().map(|p| p.id).collect();
        assert_eq!(obtenus, attendus);
        assert_eq!(s.fratrie.len(), obtenus.len(), "pas de doublon dans la fratrie");
        // À une date passée, chacun est annoté tel qu'il était : à sa première année, aucun de ses enfants n'est né.
        let avant = v.ne as Date + 12;
        if avant < d {
            let s2 = w.les_siens(a, avant).unwrap();
            assert_eq!(s2.date, avant);
            assert!(s2.enfants.iter().all(|p| !p.vivant && p.ou == OuVu::PasNe), "personne n'est vivant avant de naître");
            // Un lieu retrouvé à une date passée est bien un lieu où le registre compte ce proche.
            for p in s2.pere.iter().chain(&s2.mere).chain(&s2.conjoint).chain(&s2.enfants).chain(&s2.fratrie) {
                if let OuVu::Lieu(o) = &p.ou { assert!(w.residents(o.lieu as usize, avant).contains_key(&p.id), "#{} n'est pas à {}", p.id, o.nom); }
            }
        }
        // Un inconnu n'a pas de siens.
        assert!(w.les_siens(w.registre.suivant() + 1000, d).is_none());
    }

    #[test]
    fn instantane_de_trouve_le_lieu_d_un_vivant_et_refuse_les_autres() {
        let w = petit_monde();
        let traces = Traces::faire(&w.t);
        let d = w.date - 1;
        // Un jeune adulte du plus grand lieu vivant : l'instantané est celui de ce lieu, au dernier jour complet, et il y figure.
        let k = w.lieux.iter().enumerate().filter(|(_, l)| l.vivant()).max_by_key(|(_, l)| l.ames.len()).map(|(k, _)| k).expect("un petit monde a un lieu vivant");
        let a = w.lieux[k].ames.iter().find(|a| (18..=40).contains(&a.age(d))).expect("un grand lieu a des jeunes adultes");
        let x = w.instantane_de(&traces, a.id, d).unwrap();
        assert_eq!((x.lieu as usize, x.date), (k, d));
        assert!(x.foyers.iter().any(|f| f.gens.iter().any(|g| g.id == a.id)), "#{} doit figurer dans les foyers de son lieu", a.id);
        // Une date passée récente : `ou_est` dit Inconnu, et les résidents retrouvent le lieu.
        let hier = d - 6;
        let y = w.instantane_de(&traces, a.id, hier).unwrap();
        assert_eq!((y.lieu as usize, y.date), (k, hier));
        assert!(y.foyers.iter().any(|f| f.gens.iter().any(|g| g.id == a.id)), "#{} doit figurer dans les foyers retrouvés", a.id);
        // Les refus sont explicites : un mort, un pas né, un absent — et un soldat s'il y en a un.
        let morts = w.relire(0..w.registre.seaux(), |p, v, r| if !v.vit() { r.push(p) });
        assert!(!morts.is_empty(), "un petit monde de 120 ans a des morts");
        assert!(w.instantane_de(&traces, morts[0], d).unwrap_err().contains("mort"));
        let v = w.vie(a.id).unwrap();
        assert!(w.instantane_de(&traces, a.id, v.ne as Date - 12).unwrap_err().contains("pas encore né"));
        assert!(w.instantane_de(&traces, w.registre.suivant() + 1000, d).unwrap_err().contains("Personne ne porte"));
        for armee in &w.armees {
            if let Some(h) = armee.hommes.first() {
                assert!(w.instantane_de(&traces, h.ame.id, d).unwrap_err().contains("armée"));
                break;
            }
        }
    }
}
