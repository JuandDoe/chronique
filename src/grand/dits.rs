//! Les phrases. Un événement ne garde que des nombres ; ici on dit ce qui est arrivé, à qui, et pourquoi. Rien ici ne change l'histoire.
//!
//! Repères : `Terre::dire()` rend la phrase d'un événement, où chaque personne, lieu et pays est un `⟦jeton⟧` (`⟦p12|Raoul⟧`, `⟦l3|Orval⟧`, `⟦f4|le royaume d'Orval⟧`, `⟦e99|…⟧`) ; `clair()` les enlève, `relier()` les remplace. `nom()` dit comment on appelle quelqu'un, `etincelle()` remonte d'une hécatombe à la plus petite chose qui l'a causée.

use super::ames::*;
use super::evts::{Eid, Evt, Genre, RIEN};
use super::fiefs::{Titre, PERSONNE};
use super::registre::{Fin, Vie};
use super::{etincelles::AFFAIRES, noms, Terre};
use std::collections::BTreeSet;

/// Enlève les jetons : il reste le texte.
pub fn clair(s: &str) -> String { relier(s, |_, _, nom| nom.to_string()) }
/// Remplace chaque jeton. `f` reçoit la lettre, le numéro et le nom.
pub fn relier(s: &str, mut f: impl FnMut(char, u32, &str) -> String) -> String {
    let mut o = String::with_capacity(s.len());
    let mut r = s;
    while let Some(i) = r.find('⟦') {
        o.push_str(&r[..i]);
        let dedans = &r[i + '⟦'.len_utf8()..];
        let Some(j) = dedans.find('⟧') else { break };
        let (tete, nom) = dedans[..j].split_once('|').unwrap_or((&dedans[..j], ""));
        let mut c = tete.chars();
        let lettre = c.next().unwrap_or('?');
        o.push_str(&f(lettre, c.as_str().parse().unwrap_or(0), nom));
        r = &dedans[j + '⟧'.len_utf8()..];
    }
    o.push_str(r);
    o
}

/// Un grand nombre, avec une espace pour respirer.
pub fn milliers(n: i64) -> String {
    let s = n.unsigned_abs().to_string();
    let mut o = String::new();
    for (i, c) in s.chars().enumerate() { if i > 0 && (s.len() - i) % 3 == 0 { o.push('\u{202f}'); } o.push(c); }
    if n < 0 { format!("-{o}") } else { o }
}
pub fn romain(n: u8) -> String {
    let mut n = n as i32; let mut s = String::new();
    for (v, r) in [(100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")] { while n >= v { s.push_str(r); n -= v; } }
    s
}
/// Un nombre qu'on dit à voix haute, quand il est petit.
pub fn lettres(n: i32) -> String {
    const N: [&str; 21] = ["zéro", "un", "deux", "trois", "quatre", "cinq", "six", "sept", "huit", "neuf", "dix", "onze", "douze", "treize", "quatorze", "quinze", "seize", "dix-sept", "dix-huit", "dix-neuf", "vingt"];
    if (0..=20).contains(&n) { N[n as usize].into() } else { milliers(n as i64) }
}
/// « premier », « huitième », « 23e ».
pub fn ordinal(n: i32) -> String {
    const N: [&str; 21] = ["zéroième", "premier", "deuxième", "troisième", "quatrième", "cinquième", "sixième", "septième", "huitième", "neuvième", "dixième", "onzième", "douzième", "treizième", "quatorzième", "quinzième", "seizième", "dix-septième", "dix-huitième", "dix-neuvième", "vingtième"];
    if (0..=20).contains(&n) { N[n as usize].into() } else { format!("{}e", milliers(n as i64)) }
}
fn pluriel(n: i32) -> &'static str { if n > 1 { "s" } else { "" } }
pub fn minuscule(s: &str) -> String { let mut c = s.chars(); match c.next() { Some('⟦') | None => s.into(), Some(x) => x.to_lowercase().collect::<String>() + c.as_str() } }
pub fn majuscule(s: &str) -> String { let mut c = s.chars(); match c.next() { Some('⟦') => { let Some(i) = s.find('|') else { return s.into() }; format!("{}{}", &s[..=i], majuscule(&s[i + 1..])) } Some(x) => x.to_uppercase().collect::<String>() + c.as_str(), None => String::new() } }

impl Terre {
    // ---------- Nommer ----------

    /// Comment on appelle quelqu'un : « Raoul Boiteux », « Aude II la Rouge », « Sigurd Eiriksson ».
    pub fn nom(&self, p: Aid) -> String {
        if p == 0 { return "quelqu'un".into(); }
        if let Some(x) = self.figures.get(&p) {
            let prenom = noms::prenom(x.prenom);
            let regne = x.fief != PERSONNE && x.titre >= Titre::Comte;
            let mut s = if regne { if x.rang > 1 { format!("{prenom} {}", romain(x.rang)) } else { prenom.to_string() } } else { format!("{prenom} {}", noms::famille(x.famille, x.femme)) };
            if let Some(q) = x.surnom { s = format!("{s} {}", q.dire(x.femme)); }
            return s;
        }
        let Some(v) = self.registre.vie(p) else { return "quelqu'un dont le nom s'est perdu".into() };
        nom_de(&v)
    }
    /// Pareil, quand on a déjà sa vie en main. Rouvrir le registre pour un seul nom coûte trente millisecondes, et une ville en a dix mille.
    pub fn nom_su(&self, p: Aid, v: &Vie) -> String { if self.figures.contains_key(&p) { self.nom(p) } else { nom_de(v) } }
    pub fn jp(&self, p: Aid) -> String { if p == 0 { return "quelqu'un".into(); } format!("⟦p{p}|{}⟧", self.nom(p)) }
    fn femme(&self, p: Aid) -> bool { self.figures.get(&p).map(|x| x.femme).or_else(|| self.registre.vie(p).map(|v| v.femme())).unwrap_or(false) }
    /// De quoi il est mort, accordé. Celui que des soldats ont tué chez lui n'était pas à la bataille.
    pub fn finit(&self, v: &Vie) -> String {
        let f = v.femme();
        let chez = v.fin == Fin::Guerre && v.evt > 0 && matches!(self.evts[v.evt as usize - 1].genre, Genre::Ravage | Genre::Condottiere);
        if chez { format!("tué{} par des soldats", if f { "e" } else { "" }) } else { super::fiches::accorder(v.fin.dire(f), f) }
    }
    /// « le roi Raoul II », « Aude, comtesse d'Orval ».
    pub fn titre_et_nom(&self, p: Aid) -> String {
        match self.figures.get(&p) { Some(x) if x.fief != PERSONNE && x.titre >= Titre::Comte => format!("{} {}", if x.femme { if x.titre == Titre::Empereur { "l'".to_string() + x.titre.dire(true) } else { format!("la {}", x.titre.dire(true)) } } else if x.titre == Titre::Empereur { "l'empereur".into() } else { format!("le {}", x.titre.dire(false)) }, self.jp(p)), _ => self.jp(p) }
    }
    pub fn jl(&self, l: u16) -> String { if l as usize >= self.lieux.len() { return "nulle part".into(); } format!("⟦l{l}|{}⟧", self.lieux[l as usize].nom) }
    /// « à Orval », « au Clos », avec le jeton au bon endroit.
    pub fn a_l(&self, l: u16) -> String { self.avec(l, noms::a) }
    pub fn de_l(&self, l: u16) -> String { self.avec(l, noms::de) }
    fn avec(&self, l: u16, f: fn(&str) -> String) -> String {
        if l as usize >= self.lieux.len() { return "quelque part".into(); }
        let nom = &self.lieux[l as usize].nom;
        let s = f(nom);
        // « au Clos » : le nom a perdu son article.
        let reste = if s.ends_with(nom.as_str()) { nom.as_str() } else { nom.strip_prefix("Le ").or(nom.strip_prefix("Les ")).unwrap_or(nom) };
        format!("{}⟦l{l}|{reste}⟧", &s[..s.len() - reste.len()])
    }
    pub fn jf(&self, f: u16) -> String { self.jf_en(f, self.date) }
    /// Le pays, sous le nom qu'il portait alors.
    pub fn jf_en(&self, f: u16, d: Date) -> String { if f as usize >= self.fiefs.len() { return "personne".into(); } format!("⟦f{f}|{}⟧", self.nom_alors(f, d)) }
    pub(super) fn de_f(&self, f: u16, d: Date) -> String {
        if f as usize >= self.fiefs.len() { return "de personne".into(); }
        let n = self.nom_alors(f, d);
        if let Some(r) = n.strip_prefix("le ") { format!("du ⟦f{f}|{r}⟧") } else { format!("de ⟦f{f}|{n}⟧") }
    }
    pub fn gens(&self, p: u16) -> &str { self.peuples.get(p as usize).map_or("gens", |p| &p.nom) }

    // ---------- Dire ----------

    /// Ce qui est arrivé, en une phrase ou deux.
    pub fn dire(&self, e: Eid) -> String {
        let Some(x) = self.evts.get(e as usize) else { return String::new() };
        let k = |n: u32| (super::des::brasser(self.cle_evt(e) ^ self.graine) % n as u64) as usize;
        let (p, q) = (x.qui[0], x.qui[1]);
        let jf = |f: u16| self.jf_en(f, x.date);
        let (a, b) = (x.n[0], x.n[1]);
        let (al, dl, l) = (self.a_l(x.lieu), self.de_l(x.lieu), self.jl(x.lieu));
        let m = |n: i32| milliers(n as i64);
        let fem = |p: Aid| self.femme(p);
        let e_ = |p: Aid| if fem(p) { "e" } else { "" };
        let il = |p: Aid| if fem(p) { "elle" } else { "il" };
        let s = match x.genre {
            Genre::Debarquement => format!(
                "{} personnes descendent de quarante bateaux et mettent le pied sur une terre où d'autres ont vécu avant eux : il en reste des ruines, et les arrivants ne savent pas les nommer. {} marche devant. Ils appellent l'endroit {l}. D'où ils venaient, ils ne l'ont dit à personne.",
                m(a), self.jp(p),
            ),
            Genre::Fondation => match self.lieux.get(x.lieu as usize).map(|l| l.pourquoi) {
                Some(super::lieux::Pourquoi::Neuf(m)) => format!("{} familles {} s'arrêtent là. Elles donnent à l'endroit le nom de chez elles.", lettres((a / 5).max(2)), self.de_l(m)),
                Some(super::lieux::Pourquoi::Fondateur(_)) => format!("{} emmène {} personnes {}. On donnera son nom à l'endroit : {l}.", self.jp(p), lettres(a), loin_de(self, x)),
                _ => [format!("{} et {} autres quittent {} et bâtissent {l}.", self.jp(p), lettres(a - 1), self.jl(x.autre)), format!("Il n'y a plus de place {}. {} personnes partent avec {}, et fondent {l}.", self.a_l(x.autre), majuscule(&lettres(a)), self.jp(p))][k(2)].clone(),
            },
            Genre::Abandon => [format!("Il ne reste personne {al}. {} ferme sa porte en dernier, par habitude. Il y avait eu là jusqu'à {} personnes.", self.jp(p), m(a)), format!("{} s'en va {} avec ceux qui restaient. {l} avait {} ans.", self.jp(p), self.a_l(x.autre), an(x.date) - b)][k(2)].clone(),
            Genre::Peuple => format!("On s'aperçoit {al} qu'on ne comprend plus les voisins. Ceux d'ici se disent {}. Ils sont {}.", self.gens(a as u16), m(b)),
            Genre::Famine => format!("Les greniers sont vides {}. {}", if x.trones[0] != PERSONNE { format!("dans {}", jf(x.trones[0])) } else { format!("autour {dl}") }, match a { 0 => "On se serre.".into(), 1..=9 => format!("{} personnes en meurent.", majuscule(&lettres(a))), _ => format!("{} personnes meurent de faim, les petits et les vieux d'abord.", m(a)) }),
            Genre::Chef => [format!("{al}, on se dispute l'eau et les bornes. {} parle plus fort que les autres, et on l'écoute.", self.jp(p)), format!("Il faut quelqu'un pour trancher. {l} choisit {}, qui ne rendra pas la place.", self.jp(p))][k(2)].clone(),
            Genre::Soumission => if b > 0 { format!("{l} a sorti les fourches contre {}. {} morts, et {l} paie l'impôt.", self.jp(p), majuscule(&lettres(a))) } else { format!("{l} plie devant {} sans se battre.", self.jp(p)) },
            Genre::Hommage if b == 1 => format!("{} n'attend pas qu'on vienne. {} sort {dl} à pied, sans arme, et donne les clés à {}. {} gens changent de maître.", self.jp(p), majuscule(il(p)), self.titre_et_nom(q), m(a)),
            Genre::Hommage => format!("{} s'agenouille devant {} et jure. {} gens changent de maître.", self.jp(p), self.titre_et_nom(q), m(a)),
            Genre::Rupture => format!("{} {al} ne jure plus à personne{}.", self.jp(p), match a { 0 => String::new(), 1 => ", et un autre seigneur fait pareil".into(), n => format!(", et {} autres seigneurs font pareil", lettres(n)) }),
            Genre::Titre => format!("{} se fait appeler {}. {} personnes vivent sur ses terres. On ne rit pas.", self.jp(p), self.titre_dit(p, x), m(b)),
            Genre::Couronne => format!("On pose une couronne sur la tête {} {al}. {} personnes ont désormais {}.", de(&self.jp(p)), m(b), if fem(p) { "une reine" } else { "un roi" }),
            Genre::Empire => format!("{} se fait {} {al}. Plusieurs peuples, {} personnes, et une seule main.", self.jp(p), if fem(p) { "impératrice" } else { "empereur" }, m(b)),
            Genre::Heritage => { let t = x.trones[0]; let quoi = if (t as usize) < self.fiefs.len() { jf(t) } else { l.clone() }; if b < 16 { format!("{} a {} ans. {} lui revient.", self.jp(p), lettres(b), majuscule(&quoi)) } else { format!("{} succède à {}, et {quoi} est à {}.", self.jp(p), self.jp(q), if fem(p) { "elle" } else { "lui" }) } }
            Genre::Regence => format!("Un enfant de {} ans règne {al}. D'autres décident à sa place, et ne sont pas d'accord.", lettres(b)),
            Genre::Partage => format!("Chacun sa part, dit l'usage. {} prend {l} et s'en va.", self.jp(p)),
            Genre::Extinction => format!("{} meurt sans personne derrière {}. La maison {} finit là{}.", self.jp(p), if fem(p) { "elle" } else { "lui" }, self.maisons.get(a as usize).map_or(String::new(), |m| noms::de(&m.nom)), if b > 60 { format!(", après {} ans", m(b)) } else { String::new() }),
            Genre::Usurpation => format!("Le siège est vide {al}. {} s'assied dessus, et personne ne dit rien.", self.jp(p)),
            Genre::Eclatement => format!("{} n'a plus de tête. {} seigneurs reprennent leur parole le même hiver.", majuscule(&jf(x.trones[0])), majuscule(&lettres(a))),
            Genre::Noces => format!("{} épouse {} {al}. Deux maisons mangent à la même table.", self.titre_et_nom(p), self.titre_et_nom(q)),
            Genre::Union if !fem(p) => format!("{} meurt sans personne au logis. {} est marié au loin : {} passe à la maison de sa femme.", self.jp(q), self.jp(p), jf(x.trones[0])),
            Genre::Union => format!("{} meurt sans fils au logis. {} est mariée au loin : {} passe à la maison de son mari.", self.jp(q), self.jp(p), jf(x.trones[0])),
            Genre::Querelle => { let quoi = AFFAIRES.get(a as usize).copied().unwrap_or("un rien"); [format!("{} : {} et {} en viennent aux mains, au bord des champs. {} ne se relève pas.", majuscule(quoi), self.jp(p), self.jp(q), self.jp(p)), format!("{al}, {} meurt pour {quoi}. C'est {} {} qui a frappé.", self.jp(p), self.jp(q), self.de_l(x.autre))][k(2)].clone() }
            Genre::Represailles => format!("Ceux {} passent la limite la nuit et brûlent des granges {al}. {} morts. C'était pour {}.", self.de_l(x.autre), majuscule(&lettres(a)), AFFAIRES.get(b as usize).copied().unwrap_or("un rien")),
            Genre::Guerre => { let (f, g) = (jf(x.trones[0]), jf(x.trones[1])); let dit = match a { 0 => format!("{} veut une terre que tient {g}, et le fait dire.", majuscule(&f)), 1 => format!("{} exige qu{} plie le genou. {} refuse.", self.titre_et_nom(p), que(&self.titre_et_nom(q)), majuscule(il(q))), 2 => format!("Deux prétendants, un seul siège : {f} et {g} prennent les armes."), 3 => format!("Trop de morts entre {f} et {g}. Cette fois, on y va tous."), 4 => format!("L'hiver a été maigre. {} part prendre son pain chez les autres : {g}.", majuscule(&f)),
                5 => format!("{} part délivrer une ville où presque personne n'est jamais allé. {} se trouve devant.", majuscule(&f), majuscule(&g)),
                6 => format!("On voit d'abord la poussière. Puis on comprend qu'elle vient vers {g}."),
                7 => format!("{} fait dire aux gueux de rentrer chez eux. Ils répondent qu'ils y sont.", majuscule(&self.titre_et_nom(p))),
                8 => format!("Contre {g}, tous les autres. {} parle pour eux : cela a assez duré.", self.titre_et_nom(p)),
                _ => format!("{} part en guerre contre {g}.", majuscule(&f)) };
                // Un tort plus vieux que tous ceux qui partent.
                match x.pourquoi().find(|&c| x.date - self.evts[c as usize].date > 70 * 12) { Some(c) => format!("{dit} On n'a pas oublié {}, il y a {} ans.", self.appeler(c), (x.date - self.evts[c as usize].date) / 12), None => dit } }
            Genre::Ralliement if b > 1 => format!("{} n'avait rien promis à personne. {} regarde de quel côté cela penche, et rejoint {}.", self.titre_et_nom(p), majuscule(il(p)), jf(x.trones[1])),
            Genre::Ralliement => format!("{} tient parole et rejoint {}.", self.titre_et_nom(p), jf(x.trones[1])),
            Genre::Rassemblement => format!("{} bannières plantées l'une à côté de l'autre, {al}. {} hommes. La nuit, il y a plus de feux dans la plaine que d'étoiles au-dessus.", majuscule(&lettres(b)), m(a)),
            Genre::Ligue => format!("{} et {} autres se détestaient depuis toujours. Ils s'assoient à la même table, {al}. Ils ont plus peur {} que les uns des autres.", self.titre_et_nom(p), lettres(a - 1), self.de_f(x.trones[1], x.date)),
            Genre::Levee => format!("On sonne les cloches dans {} village{}. {} hommes partent avec {}.", lettres(b), pluriel(b), m(a), jf(x.trones[0])),
            Genre::Croisement => format!("Près {dl}, deux armées passent à une vallée l'une de l'autre et ne se voient pas : {} hommes d'un côté, {} de l'autre. Chacune marche sur la ville de l'autre.", m(a), m(b)),
            Genre::Ravage => format!("Les hommes {} traversent le pays autour {dl}. {} village{} brûlé{}, {} morts qui n'avaient rien demandé.", self.de_f(x.trones[0], x.date), majuscule(&lettres(b)), pluriel(b), pluriel(b), m(a)),
            Genre::Fievre => format!("La fièvre est dans le camp, près {dl}. Personne ne pense à l'eau. {} hommes en meurent sans avoir vu l'ennemi.", m(a)),
            Genre::Tempete => format!("Le vent tourne au large {dl}. Sur {} bateaux, on ne compte plus. {} noyés.", m(b), m(a)),
            Genre::Bataille => self.dire_la_bataille(e, x),
            Genre::ChefTue => { let quand = lettres(b); if a == 1 { format!("{}, à la {}e minute, tue {}. {} ne savait pas qui c'était.", if q != 0 { self.jp(q) } else { "Quelqu'un".into() }, quand, self.titre_et_nom(p), majuscule(il(q))) } else { format!("{} menait les hommes. {} l'abat au bout de {quand} minutes.", self.jp(p), if q != 0 { self.jp(q) } else { "Une flèche".into() }) } }
            Genre::Pris => format!("{} est pris{} vivant{}, près {dl}. On discutera du prix.", self.titre_et_nom(p), e_(p), e_(p)),
            Genre::Sortilege => format!("{} lève la main, et {} hommes brûlent debout. Quand {} la baisse, {} a l'air d'un vieillard.", self.jp(p), m(a), il(p), il(p)),
            Genre::Genie => format!("Personne ne regardait {}, {}. Ce soir-là, dans la boue {dl}, on lui a demandé quoi faire. Depuis, on le lui demande toujours.", self.jp(p), Metier::TOUS[(b as usize).min(15)].nom(fem(p))),
            Genre::Siege => format!("{} ferme les routes autour {dl}. Dedans, {} personnes comptent le grain.{}", self.jp(p), m(a), if b > 0 { format!(" {} n'en sortiront pas.", m(b)) } else { String::new() }),
            Genre::SiegeLeve => format!("Au bout de {} jours, on s'en va {dl} sans y être entré{}.", m(a), if b > 50 { format!(", en laissant {} hommes sous l'herbe", m(b)) } else { String::new() }),
            Genre::Bouches => if b == 1 { format!("Il n'y a plus de pain {al}. {} fait sortir {} vieux et enfants. En face, {} les laisse passer.", self.jp(p), m(a), self.jp(q)) } else { format!("Il n'y a plus de pain {al}. {} fait sortir {} vieux et enfants. En face, {} ne les laisse pas passer. Ils restent entre les deux murs, et cela dure une semaine.", self.jp(p), m(a), self.jp(q)) },
            Genre::Trahison => format!("Au {}e jour, {} ouvre une porte {al}. On ne sait pas si c'était la faim ou l'or.", m(a), self.jp(p)),
            Genre::Assaut => if b == 1 { format!("Les échelles, puis la brèche. {} hommes tombent devant {l}, et les autres passent.", m(a)) } else { format!("{} hommes tombent sous les murs {dl}. Le mur tient.", m(a)) },
            Genre::Chute => if b > 5 { format!("{l} tombe au bout de {} jours. {} entre à cheval.", m(b), self.jp(p)) } else { format!("{} entre {al} sans qu'on ferme la porte.", self.jp(p)) },
            Genre::Sac => if a * 100 > b * 78 { format!("{l} avait {} habitants. {} y passe trois jours. {}", m(b), self.jp(p), if b > a { format!("Il en reste {}.", m(b - a)) } else { "Il n'en reste pas un.".into() }) } else { format!("Trois jours {al}. {} regarde ailleurs. {} morts, sur {} qui vivaient là.", self.jp(p), m(a), m(b)) },
            Genre::Deportation => format!("On emmène {} habitants {dl}, attachés deux par deux, jusqu'{}. Leurs petits-enfants en auront l'accent.", m(a), self.a_l(x.autre)),
            Genre::Deuil => format!("{l} : {} partis, {} revenu{}.{}", m(a), m(b), pluriel(b), if self.memoire.pierres.iter().any(|p| p.deuil == e) { " On fait graver les noms." } else { "" }),
            Genre::Lettre => format!("La lettre arrive {al} avec {} mois de retard. {} mettait encore deux assiettes. {} était mort depuis tout ce temps.", lettres(a), self.jp(p), self.jp(q)),
            Genre::Revenant => format!("{} pousse la porte, {al}, {} après. {} s'est remariée. Il reste un moment dans la cour.", self.jp(p), match a { 0 => "quelques mois".into(), 1 => "un an".into(), n => format!("{} ans", lettres(n)) }, self.jp(q)),
            Genre::Paix => { let (f, g) = (jf(x.trones[0]), jf(x.trones[1])); let morts = if b > 0 { format!(" {} morts.", m(b)) } else { String::new() }; match a { -1 => format!("{} et {g} signent {al}. Personne n'a rien gagné.{morts}", majuscule(&f)), _ => format!("{} dicte, {g} signe, {al}.{morts}", majuscule(&f)) } }
            Genre::Execution => format!("On coupe la tête {} {al}. {} n'a pas voulu regarder, ou bien a dit qu'il ne regardait pas.", de(&self.jp(p)), self.jp(q)),
            Genre::Rancon if a == 0 || b == 0 => format!("On laisse rentrer {}. Il n'y avait rien à en tirer.", self.jp(p)),
            Genre::Rancon => format!("{} rentre après {} mois. Il en a coûté {} pièces.", self.jp(p), lettres(b), m(a)),
            Genre::Pretendant => format!("{} dit que la place {} lui revenait. {} seigneur{} {} de son avis.", self.jp(p), de(&self.jp(q)), majuscule(&lettres(a)), pluriel(a), if a > 1 { "sont" } else { "est" }),
            Genre::Signe => { let q = self.jp(p); let fin = if b == 1 { " On l'écoute, pour une fois." } else { "" }; match a {
                0 => format!("{q} descend de la montagne et dit que les sources sont chaudes. On lui offre à boire.{fin}"),
                1 => format!("Les chiens {dl} hurlent trois nuits de suite. {q} dort dehors, et l'on rit.{fin}"),
                2 => format!("{q} regarde la digue {dl} et demande qui l'a faite. On lui répond que c'était un homme bien.{fin}"),
                3 => format!("Un matin, des oiseaux flottent sur le lac, près {dl}. {q} les ramasse et les fait cuire.{fin}"),
                4 => format!("Une lampe est restée au fond de la mine, {al}. {q} en parle le soir. On ira voir demain.{fin}"),
                _ => format!("Il n'a pas plu {al} depuis la fin mai. {q} trouve que les toits sentent le pain.{fin}"),
            } }
            Genre::Eruption => format!("La montagne s'ouvre, près {dl}. {} morts sous la cendre.{}", if a > 0 { m(a) } else { "Pas de".into() }, if b > 34 { " Le soleil est rouge, et le blé ne lèvera pas." } else { "" }),
            Genre::Tremblement => format!("La terre bouge le temps de dire trois phrases. Autour {dl}, {} personnes n'ont pas fini la leur.", m(a)),
            Genre::Vague => format!("La mer se retire {al} plus loin que jamais. On envoie les enfants ramasser les poissons. Puis elle revient. {} morts dans {} port{}.", m(a), lettres(b), pluriel(b)),
            Genre::Incendie => format!("Le feu prend {al} et mange {b} maisons sur cent. {} morts.{}", if a > 0 { m(a) } else { "Pas de".into() }, if p != 0 { format!(" On cherche d'où c'est parti. Le four {} était chaud.", de(&self.jp(p))) } else { String::new() }),
            Genre::Coupable => {
                let cause = x.causes.iter().copied().find(|&c| c != RIEN).and_then(|c| self.evts.get(c as usize)).map(|e| e.genre);
                let quoi = match cause {
                    Some(Genre::Famine | Genre::Secheresse | Genre::Sauterelles | Genre::Boeufs) => "pour la faim. Le ciel n'avait pas de cou.",
                    Some(Genre::Peste) => "pour la peste. La mer n'avait pas de cou.",
                    Some(Genre::Crue | Genre::Vague | Genre::DigueRompue) => "pour l'eau. Le fleuve n'avait pas de cou.",
                    _ => "pour le feu. L'orage n'avait pas de cou.",
                };
                format!("On pend {} {al}, {quoi}", self.jp(p))
            }
            Genre::GrandHiver => "La mer gèle. Des loups traversent les ports. On brûle les portes, puis les lits.".to_string(),
            Genre::Glace => if b > 0 { format!("{} hommes passent la mer à pied, sans parler. Près {dl}, la glace chante, puis s'ouvre. {} ne passent pas.", m(a), m(b)) } else { format!("{} hommes passent la mer à pied, sans parler, et arrivent {al} par où personne n'arrive jamais.", m(a)) },
            Genre::Secheresse => format!("Il ne pleut plus autour {dl}. Cela dure {} ans. {b} villages regardent le ciel.", lettres(a)),
            Genre::VilleNoyee => format!("Le lac a tellement baissé qu'on voit un clocher. C'est {l}, noyé{} depuis {} ans. On entre dans les maisons. Les assiettes sont sur les tables.", "", m(a)),
            Genre::Digue => format!("{} finit la digue {dl}. {} personnes dorment derrière. On lui serre la main.", self.jp(p), m(b)),
            Genre::DigueRompue => format!("La digue {dl} cède dans la nuit. {} morts.{}", m(a), if p != 0 { format!(" Dedans, il y avait du sable. {} l'avait bâtie, et s'était fait payer la pierre.", self.jp(p)) } else { String::new() }),
            Genre::Crue => format!("Le fleuve entre {al} et s'assied dans les maisons. {} noyés.", m(a)),
            Genre::Fleuve => format!("Au printemps, le fleuve passe ailleurs. {l} se réveille au bord d'un fossé. Les bateaux attendent dans les roseaux."),
            Genre::LacSouffle => format!("Une nuit sans vent, le lac a respiré. Au matin, {al}, tout est à sa place : le pain sur la table, les chiens devant les portes. {} personnes ne se réveillent pas. {} revenait des hauteurs.", m(a), self.jp(p)),
            Genre::MineBrule => format!("Le charbon a pris sous {l}. {} mineurs n'en remontent pas. On bouche l'entrée. Cela brûle toujours.", lettres(a)),
            Genre::Effondrement => format!("Une rue {dl} s'enfonce avec {} personnes. La mine brûle dessous depuis {} ans. La neige n'y tient plus.", lettres(a), m(b)),
            Genre::Eclipse => format!("À midi, il fait nuit {al}. Les poules rentrent. Cela dure le temps de penser à tout ce qu'on a fait."),
            Genre::Prophete => format!("La veille, {}, {}, avait dit « demain il fera noir ». C'était pour rire. Maintenant, il y a cent personnes devant sa porte.", self.jp(p), Metier::TOUS[(a as usize).min(15)].nom(fem(p))),
            Genre::Ile => format!("Une île sort de la mer, au large {dl}. Elle fume. {a} pas de large, et {} la réclame. {} aussi.", jf(x.trones[0]), majuscule(&jf(x.trones[1]))),
            Genre::IleCoule => if a == 1 { "L'île redescend sous l'eau. Ceux qui se battaient pour elle ne l'apprennent pas tout de suite.".to_string() } else { format!("L'île redescend sous l'eau, {} mois après. On signe le lendemain le traité qui la partage.", lettres(b)) },
            Genre::Filon => format!("{} ramasse un caillou jaune, pas loin {}, et le montre à trop de monde.{}", self.jp(p), self.de_l(x.autre), if b > 30 { format!(" Au printemps, ils sont {} à creuser, {al}.", m(b)) } else { String::new() }),
            Genre::FilonEpuise => format!("La mine d'or {dl} ne donne plus rien, après {} ans. {} personnes vivent encore autour.", m(a), m(b)),
            Genre::CriseOr => format!("Il y a de l'or partout, et tout coûte {},{} fois plus cher. Un soldat achète un pain avec sa semaine.", a / 10, a % 10),
            Genre::Peste => { let ou = if b % 2 == 1 { format!("Un navire entre dans le port {dl} sans que personne réponde. {} monte à bord.", self.jp(p)) } else { format!("Dans {l} assiégée, {} se réveille avec une bosse sous le bras.", self.jp(p)) }; if a > 0 { format!("{ou} {} morts, dans {} lieux.", m(a), m(b / 2)) } else { ou } }
            Genre::Epargnee => format!("La peste n'est jamais venue {al}. {} personnes n'ont rien vu, et personne ne sait pourquoi. On les regarde de travers.", m(a)),
            Genre::Salaires => format!("On manque de bras. {}, {al}, demande le triple pour la moisson, et l'obtient. Les seigneurs font une loi contre cela.", self.jp(p)),
            Genre::Boeufs => format!("Les bœufs se couchent {al} et ne se relèvent pas. {} villages labourent à la main, pendant {} ans.", m(a), lettres(b)),
            Genre::Sauterelles => format!("Un nuage arrive {al}, et il fait du bruit. {} villages n'ont plus une feuille.", m(a)),
            Genre::Proces => format!("On fait un procès aux sauterelles. {} lit la sentence dans un champ : elles ont {} jours pour quitter le pays. Elles partent le lendemain du dernier.", self.jp(p), lettres(a)),
            Genre::Danse => format!("{} se met à danser sur la place {dl} et ne s'arrête pas. Au bout de deux semaines, ils sont {}.{} {} en meurent.", self.jp(p), m(b / 2), if b % 2 == 1 { " Le médecin dit que cela passera en dansant : on paie des musiciens." } else { "" }, m(a)),
            Genre::Horde => format!("{} les a réunis. {} personnes attellent leurs chariots et quittent l'herbe, avec les vieux, les brebis et les morts qu'on n'a pas voulu laisser. {} hommes à cheval marchent devant. Ils vont là où il pleut.", self.jp(p), m(a), m(b)),
            Genre::Installation => format!("Ils descendent de cheval {al}. {} personnes se partagent {} villages, et ne savent pas encore à quoi sert un verger. {} s'assied dans une chaise trop haute.", m(a), m(b), self.jp(p)),
            Genre::HordeBrisee => format!("La horde n'existe plus. Ils étaient {} au départ ; près {dl}, il en restait {}, et il y avait des enfants dans les chariots.", m(b), m(a)),
            Genre::Compagnie => format!("La guerre est finie, et {} hommes ne rentrent pas. Ils n'ont pas d'autre métier. {} parle pour eux.", m(a), self.jp(p)),
            Genre::Embauche => format!("{} loue {} hommes à {}, moitié tout de suite, moitié après.{}", majuscule(&self.titre_et_nom(q)), m(a), self.jp(p), if b > 0 { format!(" {} pièces.", m(b)) } else { String::new() }),
            Genre::Mutinerie => format!("{} pièces : c'est ce que {} doit encore à {} et à ses {} hommes. Ils viennent les chercher.", m(b), self.titre_et_nom(q), self.jp(p), m(a)),
            Genre::Condottiere => format!("{} hommes entrent {al} sans que personne les ait invités. {} s'assied dans la grande salle et demande ce qu'on mange. {} personnes ont un nouveau seigneur.", m(a), self.jp(p), m(b)),
            Genre::Gueux => format!("{}, {al}, monte sur une charrette et compte tout haut : tant de pains cuits, tant de pains mangés ici. Le soir, {} villages ont décroché les faux.", self.jp(p), m(a)),
            Genre::RoiDesGueux => format!("Les portes {dl} s'ouvrent toutes seules. {} dort dans le lit {}. Au matin, on lui demande quoi faire pour l'impôt.", self.jp(p), de(&self.titre_et_nom(q))),
            Genre::Pendus => if b == 1 { format!("On leur a tout promis, et ils sont rentrés chez eux. En novembre, on vient les chercher un par un. {} pendus le long de la route {dl}.", m(a)) } else { format!("{} pendus entre {l} et la capitale. {} les a fait compter, et n'a pas trouvé que c'était beaucoup.", m(a), majuscule(&self.titre_et_nom(p))) },
            Genre::Culte => format!("{} a parlé {al}, et ils sont revenus le lendemain. Ils se disent {}. Ils croient que {}.", self.jp(p), self.foi.cultes.get(a as usize).map_or("autrement", |c| &c.nom), super::foi::DOGMES[b as usize % 24].0),
            Genre::Conversion => format!("{} se met à prier comme {}. {} personnes apprennent qu'elles se trompaient depuis toujours.", majuscule(&self.titre_et_nom(p)), self.foi.cultes.get(a as usize).map_or("les autres", |c| &c.nom), m(b)),
            Genre::Schisme => format!("On ne s'entend plus sur un point : {}. {}, {al}, dit que c'est grave. {} villages ne saluent plus {}.", super::foi::MOTS[b as usize % 12], self.jp(p), m(a), self.jl(x.autre)),
            Genre::Croisade => format!("{} pleure sur la place {dl} : {} est aux mains des autres. {} personnes cousent un signe sur leur manteau et partent.{}", self.jp(p), self.jl(x.autre), m(a), if b > 0 { format!(" {} arrivent.", majuscule(&m(b))) } else { String::new() }),
            Genre::VilleSainte => format!("{} entre {al} à pied, tête nue. C'est plus petit qu'on ne le disait.", majuscule(&self.titre_et_nom(p))),
            Genre::Noyee => format!("On retrouve {} dans les roseaux, près {dl}. Elle avait {} ans et cherchait {}.", self.jp(p), lettres(a), super::foi::CHERCHAIT[b as usize % 10]),
            Genre::Source => if fem(p) { format!("On dit que l'eau {dl} guérit les yeux. C'est à cause de {}, qui s'y serait jetée pour échapper à un seigneur, il y a longtemps.", self.jp(p)) } else { format!("On laisse du pain, le soir, là où l'on a pendu {}. On dit que la corde a cassé deux fois.", self.jp(p)) },
            Genre::Sainte => format!("On bâtit une chapelle à {}, {al}. On a retrouvé trois de ses mains.", self.jp(p)),
            Genre::Deesse => format!("{} a maintenant un temple {al}. {}", self.jp(p), if fem(p) { { let v = self.remonter(e, Genre::Noyee); format!("On la dit fille de la lune et mère des fleuves. Il y a {} ans, elle avait {} ans et cherchait {}.", m(self.depuis_la_mort(p, x.date)), lettres(v.map_or(7, |v| v.n[0])), super::foi::CHERCHAIT[v.map_or(0, |v| v.n[1]) as usize % 10]) } } else { format!("On le dit né sans père, et maître du feu. Il y a {} ans qu'il est mort, et il n'avait rien fait.", m(self.depuis_la_mort(p, x.date))) }),
            Genre::FinAnnoncee => format!("{} a fait le calcul trois fois, {al}. Le monde finit en mars {b}. Dans {} villages, on n'achète plus de semences.", self.jp(p), m(a)),
            Genre::Avril => format!("Le premier avril, il a fallu se lever. Dans {} villages, personne n'avait semé. {} dit qu'il y avait une erreur, et que c'est pour plus tard.", m(a), self.jp(p)),
            Genre::Savoir => { let y = &super::savoirs::SAVOIRS[a as usize % 24]; let t = y.trouve.replacen("{q}", &self.jp(p), 1).replace("{q}", if fem(p) { "la" } else { "le" }); if b > 0 { format!("{t} Des vieux disent que leurs grands-pères savaient déjà le faire. C'était il y a {} ans.", m(b)) } else { format!("{al}, {}", minuscule(&t)) } }
            Genre::SavoirPerdu => format!("Plus personne ne sait faire {}. {} s'en souvient à moitié, {al}, et l'on n'a pas le temps de l'écouter. On savait depuis {} ans.", super::savoirs::SAVOIRS[a as usize % 24].nom, majuscule(&self.jp(p)), m(b)),
            Genre::Emeute => format!("{} demande le prix du pain, {al}, et le répète plus fort. Le soir, le grenier est ouvert, et {} n'aura plus besoin de la clé. {} morts. Il y a des rues où le guet ne va plus.", self.jp(p), if q != 0 { self.jp(q) } else { "le gardien".into() }, m(a)),
            Genre::Chantier => format!("On pose la première pierre, {al} : {}. {} a fait les plans, et sait qu'{} n'en verra pas la fin.", super::villes::OEUVRES[a as usize % 6], self.jp(p), il(p)),
            Genre::ChantierFini => format!("C'est fini, {al} : {}. Il a fallu {} ans. {} pose la dernière pierre. {} avait posé la première, et prévu autre chose.", super::villes::OEUVRES[a as usize % 6], m(b), self.jp(p), self.jp(q)),
            Genre::VouteTombee => format!("La voûte {dl} tombe pendant l'office. {} morts. {} la pensait solide. Les {} maîtres d'avant n'avaient laissé que des dessins.", m(a), self.jp(p), lettres((b - 1).max(1))),
            Genre::Charte => format!("{} vend {l} à ceux qui l'habitent, pour {} pièces. {} compte l'or devant lui, puis lui tient la porte. {} personnes n'ont plus de seigneur.", majuscule(&self.titre_et_nom(q)), m(a), self.jp(p), m(b)),
            Genre::Maire => format!("{l} vote avec des fèves. {} l'emporte. On recompte, parce qu'il y a plus de fèves que de gens.", self.jp(p)),
            Genre::Banque => format!("{} met un banc sur la place {dl}, et des papiers dessus. On lui confie son or, et {} le prête à d'autres.", self.jp(p), il(p)),
            Genre::Pret => format!("{} emprunte {} pièces aux gens {dl}, et signe sans lire.", majuscule(&self.titre_et_nom(p)), m(a)),
            Genre::Banqueroute => format!("{} ne paiera pas ses {} pièces. Un matin, il y a une queue devant une porte, {al}. À midi, elle fait le tour de la ville. {} familles ferment boutique.", majuscule(&if p != 0 { self.titre_et_nom(p) } else { self.nom_du_pays(x.trones[0] as usize) }), m(a), m(b)),
            Genre::PierreTrouvee => format!("On refait une porcherie, {al}. Une dalle du sol est à l'envers. Dessous, {} noms. {}", lettres(a), if b > 0 { format!("{} les lit tout haut, et s'arrête au {} : c'est le sien.", self.jp(p), ordinal(b)) } else { format!("{} les lit tout haut. Personne ne les connaît.", self.jp(p)) }),
            Genre::Os => { let o = x.pourquoi().next().map(|c| self.fosse(c)).unwrap_or_default(); let t = o.tous().max(1); let suite = if o.enfants * 4 > t { format!("{} n'avaient pas douze ans.", majuscule(&m(o.enfants as i32))) } else if o.femmes * 20 < t { "Il n'y a que des hommes, et presque aucun n'est vieux.".into() } else { format!("Des hommes, {} femmes, {} enfants.", m(o.femmes as i32), m(o.enfants as i32)) }; format!("{} creuse une cave, {al}, et tombe sur un crâne. On en compte {}. {suite} Cela a {} ans, et personne ne sait plus ce que c'était{}.", self.jp(p), m(a), m(b), x.pourquoi().next().map_or(String::new(), |c| format!(" : {}", self.appeler(c)))) }
            Genre::Pot => format!("{} retourne un champ, {al}, et casse un pot. {} pièces{}.{}", self.jp(p), m(a), if q != 0 { format!(", avec une tête que personne ne reconnaît : c'est {}", self.jp(q)) } else { String::new() }, if b == 1 { format!(" On retrouve {} dans le puits avant la fin du mois.", self.jp(p)) } else { format!(" {} n'en parle à personne, et tout le village le sait.", majuscule(il(p))) }),
            Genre::Arme => match a { 5 => format!("{} ne s'est jamais battu{}. À deux cents pas, avec une arbalète, {} tue {}, qui s'y préparait depuis l'enfance. {} meurent comme cela, ce jour-là.", self.jp(p), e_(p), il(p), self.jp(q), m(b)), 2 => format!("Les chevaux refusent. {} et les siens n'ont que des bâtons de six pas, et ne bougent pas. {} meurt dessus, avec {} autres.", self.jp(p), self.jp(q), m(b)), _ => format!("Un bruit, de la fumée, et {} tombe de cheval. Personne ne l'a touché{}. {} regarde ce qu'{} a dans les mains.", self.jp(q), e_(q), self.jp(p), il(p)) },
            Genre::Hantise => format!("Un an après, jour pour jour, ils se battent encore {al}. On les voit, on les entend, et les charrettes leur passent au travers. {} femmes viennent chaque année en regarder un.", majuscule(&m(a))),
            Genre::DerniereVeuve => format!("{} est morte{}. Elle venait depuis {} ans regarder {} tomber. Cette année, {al}, le champ est vide.", self.jp(p), if b > 60 { format!(", à {} ans", m(b)) } else { String::new() }, m(a), self.jp(q)),
            Genre::Creux => format!("{} hommes {} passent entre deux collines, près {dl}. {} est devant. Le brouillard se lève. De l'autre côté, il n'y a personne.", m(a), self.de_f(x.trones[0], x.date), self.jp(p)),
            Genre::Ressortis => format!("Ils ressortent du brouillard, près {dl}, à {}, en bon ordre, et demandent si la guerre est finie. Ils sont entrés il y a {} ans. {}", m(a), m(b), if p == q { format!("{} demande pourquoi quelqu'un est assis sur sa chaise.", majuscule(&self.titre_et_nom(p))) } else { format!("{} demande où est {}.", self.jp(p), if q != 0 { self.titre_et_nom(q) } else { "le roi".into() }) }),
            Genre::PetiteFille => format!("{} a {} ans. {}, l'enfant de son enfant, en a {}. C'est {} qui lui fait à manger.", self.jp(p), lettres(a), self.jp(q), lettres(b), if fem(q) { "elle" } else { "lui" }),
            Genre::AnneesVolees => format!("Au matin, les enfants {dl} ont les cheveux gris. Ils jouent encore à la balle, un moment. {} personnes ont pris quarante ans dans la nuit. {} monte l'escalier en courant. {} ne regarde personne.", m(a), majuscule(&self.titre_et_nom(p)), self.jp(q)),
            Genre::Dragon => format!("{} cherche ses bêtes dans la montagne, au-dessus {dl}, et trouve des os très propres. La pierre est chaude. Plus loin, quelque chose respire.", self.jp(p)),
            Genre::Raid => if p != 0 { format!("Une ombre passe sur {l} en plein midi. Il cherche quelqu'un. {} morts. {} porte le nom d'un voleur, et {}.", m(a), self.jp(p), match x.pourquoi().find(|&c| self.evts[c as usize].genre == Genre::Coupe) { Some(c) if x.date - self.evts[c as usize].date > 900 => format!("ce voleur est mort depuis longtemps : la coupe a disparu il y a {} ans", (x.date - self.evts[c as usize].date) / 12), _ => "sait pourquoi".into() }) } else { format!("Une ombre passe sur {l} en plein midi, et les cloches fondent. {} morts. Il repart avec {} pièces, sans en laisser tomber une.", m(a), m(b)) },
            Genre::Coupe => format!("{} entre dans la montagne pieds nus, et en ressort avec une coupe qui vaut {} pièces. Derrière, le souffle s'est arrêté.", self.jp(p), lettres(a)),
            Genre::DragonTue => format!("Tout le monde court. {} reste. Il lui manquait une écaille, sous l'aile. Il met deux jours à mourir, et on l'entend de très loin. {} autres n'ont pas eu le temps de voir. Sous lui, {} pièces : on commence à se battre pour elles avant qu'il ait fini.", self.jp(p), m(b), m(a)),
            Genre::Verre => format!("Là où {} a levé la main, près {dl}, l'herbe est en verre. Elle casse sous les pieds. On met une barrière. Au printemps, la barrière aussi est en verre.", if p != 0 { self.jp(p) } else { "quelqu'un".into() }),
            Genre::PrisDansLeVerre => format!("{l} se réveille en verre jusqu'aux fenêtres. {} personnes s'en vont {} avec ce qu'elles portent.{}", m(b - a), self.a_l(x.autre), if a > 0 { format!(" {} sont restées, et on les voit très bien.", majuscule(&lettres(a))) } else { String::new() }),
            Genre::Mur => format!("{} fait bâtir un mur contre le Verre : {} kilomètres. {} travaillent ensemble, et ne se parlent que de pierre. On met les morts dedans.", majuscule(&self.titre_et_nom(p)), m(a), if b > 1 { format!("{} pays", majuscule(&lettres(b))) } else { "Tous".into() }),
            Genre::MurPasse => format!("On a mis {} ans à finir le mur. Au matin, le mur est en verre.", lettres(b)),
            Genre::VerreArrete => format!("Un matin, le Verre n'a pas avancé. On attend le lendemain pour le dire. Il aura mis {} ans, et pris {} villages.", m(a), m(b)),
            Genre::Oubli => format!("{} demande à {} ce qu'il fait dans sa maison, {al}. Il ne sait pas. En un été, cela arrive dans {} villages. Personne n'en meurt. {} personnes ne savent plus qui elles ont juré de tuer.", self.jp(p), self.jp(q), m(a), m(b)),
            Genre::VilleDesMages => format!("Ils sont {}, et ils ont peur. Ils arrivent {al} par toutes les routes, de nuit. {} ouvre la porte. On ne changera plus de trottoir en les voyant : ils sont chez eux.", m(a), self.jp(p)),
            Genre::DernierSort => format!("Le mur {dl} est tombé. {} n'a plus personne à garder, et ouvre les mains. {} morts, dont {} qu'il fallait défendre. On l'a vu de trois pays.", self.jp(p), m(a), m(b)),
            Genre::RoiDeVerre => format!("Un matin, {} est en verre. {} l'a compris en se levant. On coud des barres de fer dans ses manteaux, et personne ne doit lui serrer la main.", self.titre_et_nom(p).replace(" de Verre⟧", "⟧"), majuscule(il(p))),
            Genre::ProcesDuMort => format!("On déterre {}, mort{} {}. On l'habille, on l'assoit, {al}, et un clerc répond pour {}. {} l'accuse {}. Coupable. On lui coupe trois doigts, et ce qu'ils avaient signé ne vaut plus rien.", self.jp(q), e_(q), if a > 0 { format!("depuis {} an{}", lettres(a), pluriel(a)) } else { "cet hiver".into() }, if fem(q) { "elle" } else { "lui" }, majuscule(&self.titre_et_nom(p)), ["d'avoir régné", "d'avoir menti sous serment", "d'avoir pris une place qui n'était pas la sienne", "d'avoir parlé à une chèvre", "d'être mort trop tôt"][b as usize % 5]),
            Genre::Poisson => format!("{} est mort{}, près {dl}, à {} kilomètres de son lit. On ne le dit à personne. Pendant {} mois, une charrette de poisson roule devant la sienne, à cause de l'odeur, et on lui monte ses repas.", majuscule(&self.titre_et_nom(p)), e_(p), m(b), lettres(a)),
            Genre::FausseLettre => format!("Une lettre passe de main en main, {al}. Elle est signée {}, et dit des choses qu'on ne pardonne pas. {} jure ne l'avoir jamais écrite. Personne ne le croit, et c'est dommage.", self.jp(p), majuscule(il(p))),
            Genre::Disparu => format!("{} sort chercher du bois, {al}, et ne revient pas.{} On lui donnait {} ans. On trouvait que cela ne se voyait pas.", self.jp(p), if q != 0 { format!(" {} laisse la porte ouverte jusqu'à l'hiver.", self.jp(q)) } else { String::new() }, m(b)),
            Genre::FinDuMonde => format!("Il n'y a plus personne. {} personnes ont vécu ici. La dernière a fermé la porte.", m(a)),
            Genre::Prince => format!("{} devait rendre la clé {dl} au printemps. {} la garde. On l'appelle {}, d'abord pour rire.", self.jp(p), majuscule(il(p)), if fem(p) { "princesse" } else { "prince" }),
            Genre::Rempart => format!("{l} a maintenant un mur assez haut pour qu'on dorme derrière. {} l'a voulu.", self.jp(p)),
        };
        majuscule(&s)
    }
    fn titre_dit(&self, p: Aid, x: &Evt) -> String {
        let f = x.trones[0] as usize;
        if f >= self.fiefs.len() { return "seigneur".into(); }
        let g = x.n[1] as i64 * 100 / self.taille.mesure();
        let t = if g >= 130 { Titre::Duc } else { Titre::Comte };
        format!("{} {}", t.dire(self.femme(p)), self.de_l(x.lieu))
    }

    fn dire_la_bataille(&self, e: Eid, x: &Evt) -> String {
        let (l, dl) = (self.jl(x.lieu), self.de_l(x.lieu));
        let m = |n: u32| milliers(n as i64);
        let Some(b) = self.batailles.binary_search_by_key(&e, |b| b.evt).ok().map(|k| &self.batailles[k]) else { return format!("On se bat {}. {} morts.", self.a_l(x.lieu), m(x.n[0] as u32)) };
        let (g, p) = (&b.camps[b.gagnant as usize], &b.camps[1 - b.gagnant as usize]);
        let mut s = format!("Bataille ⟦e{e}|{}⟧. {} hommes {} contre {} {}. ", clair(&dl), m(g.hommes), self.de_f(g.tete, x.date), m(p.hommes), self.de_f(p.tete, x.date));
        use super::melee::Moment as M;
        // Le moment où tout s'est joué.
        let dit = b.forts.iter().find_map(|f| match f.quoi {
            M::AileImmobile => Some(format!("À la {}e minute, une aile entière, {} hommes, regarde mourir l'autre et ne bouge pas. ", f.minute, m(f.n))),
            M::MessagerTue if f.camp as usize != b.gagnant as usize => Some(format!("Le messager est mort en route : {} hommes ont attendu un ordre toute la journée. ", m(f.n))),
            M::FauxBruit if f.camp as usize != b.gagnant as usize => Some("On a crié que le chef était mort. Il ne l'était pas. ".into()),
            M::ParDerriere if f.camp == b.gagnant => Some(format!("{} hommes sont arrivés par derrière. ", m(f.n))),
            _ => None,
        });
        if let Some(d) = dit { s += &d; }
        if p.noyes > 60 { s += &format!("La rivière en a pris {}. ", m(p.noyes)); }
        let morts = b.morts();
        if morts > 1500 { let (haut, bas, vrai) = self.versions(b); return s + &format!("Chez les vainqueurs, on écrit {} ennemis morts. Chez les vaincus, on en avoue {}. En tout, il y en a eu {}.", m(haut), m(bas), m(vrai)); }
        s += &if morts * 100 > (g.hommes + p.hommes) * 34 { format!("{} morts. À {l}, on n'en parle toujours pas.", m(morts)) } else { format!("{} morts.", m(morts)) };
        s
    }

    // ---------- Remonter ----------

    /// La plus petite chose dont celle-ci vient : le chemin, de l'étincelle à l'hécatombe. Entre deux petites choses, la plus proche.
    pub fn etincelle(&self, e: Eid) -> Vec<Eid> {
        let mut vient: std::collections::BTreeMap<Eid, (Eid, i32)> = Default::default();
        let mut file = std::collections::VecDeque::from([(e, 0)]);
        let fin = self.evts[e as usize].date;
        let mut mieux = (i32::MAX, e);
        while let Some((x, pas)) = file.pop_front() {
            if vient.len() > 4000 { break; }
            let v = &self.evts[x as usize];
            // Une étincelle, c'est petit, et c'est quelqu'un. Un village fondé n'explique rien.
            if x != e && v.qui[0] != 0 && !matches!(v.genre, Genre::Fondation | Genre::Debarquement | Genre::Chef | Genre::Peuple | Genre::Titre | Genre::Levee | Genre::Heritage) {
                let note = v.poids as i32 * 3 + pas * 5 + (fin - v.date) / 60;
                if note < mieux.0 { mieux = (note, x); }
            }
            if pas > 14 { continue; }
            for c in v.pourquoi() { if !matches!(self.evts[c as usize].genre, Genre::Debarquement | Genre::Fondation) && !vient.contains_key(&c) && c != e { vient.insert(c, (x, pas)); file.push_back((c, pas + 1)); } }
        }
        let mut r = vec![mieux.1];
        while *r.last().unwrap() != e { r.push(vient[r.last().unwrap()].0); }
        r
    }
    /// Tout ce qui est venu de là. Rend les événements, et combien de gens y sont morts.
    pub fn suites(&self, e: Eid) -> (Vec<Eid>, i64) {
        let mut vus = BTreeSet::from([e]);
        let mut morts = self.morts_de(e);
        for (i, x) in self.evts.iter().enumerate().skip(e as usize + 1) { if x.causes[0] != RIEN && x.pourquoi().any(|c| vus.contains(&c)) { vus.insert(i as Eid); morts += self.morts_de(i as Eid); } }
        (vus.into_iter().collect(), morts)
    }
    /// Combien de gens cet événement a tués, lui et pas ses suites.
    pub fn morts_de(&self, e: Eid) -> i64 {
        let x = &self.evts[e as usize];
        (match x.genre { Genre::Famine | Genre::Ravage | Genre::Fievre | Genre::Tempete | Genre::Bataille | Genre::Sac | Genre::Assaut | Genre::Represailles | Genre::Soumission | Genre::Eruption | Genre::Tremblement | Genre::Vague | Genre::Incendie | Genre::DigueRompue | Genre::Crue | Genre::LacSouffle | Genre::MineBrule | Genre::Effondrement | Genre::Peste | Genre::Danse | Genre::Pendus | Genre::Emeute | Genre::VouteTombee | Genre::Raid | Genre::DernierSort | Genre::PrisDansLeVerre => x.n[0], Genre::Glace => x.n[1], Genre::Bouches => if x.n[1] == 0 { x.n[0] } else { 0 }, Genre::Querelle | Genre::Execution | Genre::Coupable => 1, Genre::Siege => x.n[1], _ => 0 }) as i64
    }
    /// Remonte la première cause, et la première de celle-là, jusqu'à ce genre de chose.
    pub fn remonter(&self, e: Eid, genre: Genre) -> Option<&Evt> { let mut x = &self.evts[e as usize]; for _ in 0..24 { if x.genre == genre { return Some(x); } x = &self.evts[x.pourquoi().next()? as usize]; } None }
    fn depuis_la_mort(&self, p: Aid, d: Date) -> i32 { self.figures.get(&p).and_then(|x| x.mort).map_or(0, |m| (d - m) / 12) }
    /// Tout ce que quelqu'un a laissé dans l'histoire.
    pub fn traces(&self, p: Aid) -> Vec<Eid> { (0..self.evts.len() as Eid).filter(|&e| self.evts[e as usize].qui.contains(&p)).collect() }
    pub fn quand(&self, e: Eid) -> String { en_toutes_lettres(self.evts[e as usize].date) }
}

/// « que Raoul », « qu'Aude », sans le « qu ».
fn que(jeton: &str) -> String { let d = de(jeton); if d.starts_with("d'") { format!("'{jeton}") } else { format!("e {jeton}") } }
/// « de Raoul », « d'Aude » : la lettre d'après compte, même derrière un jeton.
pub fn de(jeton: &str) -> String { let n = clair(jeton); let c = n.chars().next().unwrap_or(' '); if "AEIOUÉÈÊÂÎÔÛŒaeiouéèêâîôûœ".contains(c) { format!("d'{jeton}") } else { format!("de {jeton}") } }
fn loin_de(t: &Terre, x: &Evt) -> String { let (a, b) = (t.lieux[x.lieu as usize].case as usize, t.lieux[x.autre as usize].case as usize); let km = t.carte.distance(a, b); if km > 60 { format!("à {km} kilomètres {}", t.de_l(x.autre)) } else { format!("un peu plus loin que {}", t.jl(x.autre)) } }
pub fn nom_de(v: &Vie) -> String { format!("{} {}", noms::prenom(v.prenom), noms::famille(v.famille, v.femme())) }

#[cfg(test)]
mod essais {
    use super::*;

    #[test]
    fn les_jetons_s_enlevent_et_se_relient() {
        let s = "⟦p12|Aude⟧ quitte ⟦l3|Orval⟧.";
        assert_eq!(clair(s), "Aude quitte Orval.");
        assert_eq!(relier(s, |c, n, x| format!("<{c}{n}:{x}>")), "<p12:Aude> quitte <l3:Orval>.");
        assert_eq!((milliers(1_234_567), romain(14), lettres(3)), ("1\u{202f}234\u{202f}567".into(), "XIV".into(), "trois".into()));
        assert_eq!((de("⟦p1|Aude⟧"), de("⟦p1|Raoul⟧")), ("d'⟦p1|Aude⟧".into(), "de ⟦p1|Raoul⟧".into()));
        assert_eq!(majuscule("⟦l3|le Clos⟧ tombe"), "⟦l3|Le Clos⟧ tombe");
    }
}
