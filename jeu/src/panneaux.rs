//! Ce qui s'écrit à l'écran : le temps, la fiche, le journal, les paroles, les choix, les pages.

use super::*;

const TOUCHES: &str = "LES TOUCHES

Clic droit : aller, parler, entrer, ouvrir un coffre. Un bout de route mène ailleurs ; le reste du bord aussi, mais sans route.
Clic gauche : regarder.   1 à 9 : répondre, quand on te propose un choix.
F : attaquer, ou marcher sur la bête la plus proche ; morte, on la dépèce.   G : garde.   Y : l'arc au dos, ou en main.   B : panser.   E : fouiller, ou équiper un des tiens.
Q : choisir où frapper.   Z : appuyer le prochain coup.   Maj : un pas en arrière.   Ctrl : bousculer.   I : charger un blessé sur ton dos, ou le poser ; sans blessé à portée, ce que tu as entendu sur les morts.
En plein combat, un clic droit tout près change de place sans rompre.
K : détrousser.   R : recruter.   Tab : toi, puis chacun des tiens.   H : crier un ordre aux tiens, ou à la ligne que tu mènes.
V : travailler.   T : laisser passer une année.   P : payer.   X : s'arrêter.
N : la terre. Au bord d'une route, un hameau ou un camp ; hors des routes, grimper ou camper ; chez toi, bâtir ou gouverner ; ailleurs, prendre.
U : monter à cheval, ou en descendre. De loin, tu siffles le tien ; près de celui d'un autre, tu le voles.
O : changer d'habit et de nom, si tu as de quoi ; encore, reprendre les tiens.
J : le don, si tu le portes. Chaque fois, il te prend des années.
M : la carte.   L : le récit de ta vie.   F9 : les parties.
Espace : pause.   1 2 3 : vitesse.   C : revenir sur toi.   Molette : zoom.

Une maison vide s'achète : va frapper à sa porte.";

/// Ton corps, toujours sous les yeux : du vert au rouge ; vides quand le membre ne sert plus.
pub fn jauger(p: Res<Partie>, mut jauges: Query<(&Jauge, &mut Node, &mut BackgroundColor)>) {
    let corps = p.b.corps_de(p.b.mene);
    let s = corps.map(|c| &c.sante);
    for (j, mut n, mut f) in &mut jauges {
        let part = s.map_or(0.0, |s| match MEMBRES.get(j.0) { Some(&m) => s.vie(m) as f32 / m.plein() as f32, None if j.0 > MEMBRES.len() => corps.map_or(0.0, |c| c.souffle() as f32 / 1000.0), None => s.sang as f32 / 1000.0 }).clamp(0.0, 1.0);
        let large = percent(part * 100.0);
        if n.width != large { n.width = large; }
        let k = if j.0 == MEMBRES.len() { Color::srgb(0.72, 0.16, 0.14) } else if j.0 > MEMBRES.len() { Color::srgb(0.62, 0.70, 0.78) } else { Color::srgb(0.85 - 0.40 * part, 0.30 + 0.38 * part, 0.28) };
        if f.0 != k { f.0 = k; }
    }
}

pub fn ecrire(p: Res<Partie>, coffre: Res<Coffre>, manette: Res<Manette>, temps: Res<Time>, mut attente: Local<f32>, mut vu: Local<Option<Option<Pid>>>, mut lue: Local<Option<usize>>, mut textes: Query<(&Ecrit, &mut Text, &ChildOf)>, mut cadres: Query<&mut Visibility>) {
    // La fiche se relit quatre fois par seconde, ou dès qu'on choisit quelqu'un d'autre.
    *attente -= temps.delta_secs();
    let relire = *attente <= 0.0 || *vu != Some(p.choisi);
    if relire { *attente = 0.25; *vu = Some(p.choisi); }
    let b = &p.b;
    for (e, mut t, parent) in &mut textes {
        let neuf = match e {
            Ecrit::Temps => {
                let (h, m) = b.heure();
                let allure = if p.pause { "En pause" } else { ["Vitesse 1", "Vitesse 2", "Vitesse 3"][p.vitesse] };
                // Les tiens, et comment ils vont.
                let siens: String = b.bande.iter().filter_map(|&q| b.corps_de(q).map(|c| (q, c))).map(|(q, c)| {
                    let etat = if b.a_terre(q) {
                        "à terre"
                    } else if c.sante.saigne > 0 {
                        "saigne"
                    } else if c.sante.mal_en_point() {
                        "mal en point"
                    } else if c.en_combat() {
                        "se bat"
                    } else if let Some(t) = b.consigne(q) {
                        t
                    } else if b.faim(q) > 0 {
                        "a faim"
                    } else if b.tiennent.contains(&q) {
                        "attend"
                    } else {
                        b.occupation(q).unwrap_or("Te suit")
                    }
                    .to_lowercase();
                    format!("\n{}{} : {etat}", if b.mene == q { "> " } else { "" }, b.w.personnes[q].prenom)
                }).collect();
                let siens = siens + &match b.maisonnee.vivres { 0 => String::new(), n => format!("\n{n} repas d'avance") } + &b.maisonnee.restes.iter().map(|&q| format!("\n{} garde la maison", b.w.personnes[q].prenom)).collect::<String>();
                let promis: String = b.promesses().iter().map(|t| format!("\n— {t}")).collect();
                let lignes = b.forces().map_or(String::new(), |(n, e)| format!("\nDebout : {n} avec toi, {e} en face"));
                format!("{}\n{h} h {m:02}   {}\n{}\n{allure}{}{lignes}{siens}{promis}", b.endroit(), date_txt(b.w.date + 1), b.ciel().nom(), coffre.etat(b))
            }
            Ecrit::Menu => match (&coffre.menu, p.page) {
                (Some(m), _) => manette.marquer(manette.traduire(m.clone())),
                (_, None) if manette.gestes => manette.marquer(manette.liste(p.choisi.filter(|&q| q != b.mene).map(|q| b.w.nom(q)))),
                (_, Some(Page::Aide)) if manette.active => manette::TOUCHES.into(),
                (_, Some(Page::Aide)) => TOUCHES.into(),
                (_, Some(Page::Ailleurs)) => manette.traduire(format!("{}\nTab : revenir au récit.   L : fermer", p.ailleurs.as_ref().map_or("", |a| a.1.recit.as_str()))),
                (_, Some(Page::Carnet)) => manette.traduire(format!("{}\nI : fermer", b.carnet())),
                // Relu quand on tourne la page, pas à chaque image.
                (_, Some(Page::Vie(n))) if *lue != Some(n) || t.0.is_empty() => {
                    *lue = Some(n);
                    let vies = if b.vies.len() > 1 { format!("Vie {} sur {}, flèches gauche et droite.   ", n + 1, b.vies.len()) } else { String::new() };
                    manette.traduire(format!("{}\n{vies}Tab : le même monde, sans toi (quelques secondes).   L : fermer", b.recit(n)))
                }
                (_, Some(Page::Vie(_))) => continue,
                _ => String::new(),
            },
            Ecrit::Fiche if relire => {
                let q = p.choisi.unwrap_or(b.mene);
                let mut v = b.fiche(q);
                if q != b.mene && b.w.vivant(b.moi) && manette.active {
                    v.push(if !b.w.vivant(q) { "\nA : fouiller   Y : le reste" } else if b.a_terre(q) { "\nX : achever   Y : le reste" } else if b.w.adulte(q) { "\nX : attaquer   Y : le reste" } else { "\nY : le reste" }.into());
                } else if q != b.mene && b.w.vivant(b.moi) {
                    v.push(if !b.w.vivant(q) { "\nE : fouiller" } else if b.a_terre(q) { "\nB : panser   E : fouiller   F : achever" } else if b.w.adulte(q) { "\nF : attaquer   B : panser" } else { "\nB : panser" }.into());
                    if b.w.vivant(q) && b.w.adulte(q) && !b.a_terre(q) && q != b.moi { v.push(if b.bande.contains(&q) { "Tab : le diriger   E : l'équiper   R : le laisser partir" } else { "R : proposer de te suivre" }.replace("le ", if b.w.femme(q) { "la " } else { "le " })); }
                } else if let Some(c) = b.corps_de(q) {
                    if c.garde { v.push("En garde".into()); }
                    if let Some(m) = c.mire() { v.push(format!("Vise : {}", m.nom())); }
                    if c.appuie() { v.push("Appuie son coup".into()); }
                    if let Some(x) = c.porte() { v.push(format!("Porte {}", b.w.nom(x))); }
                }
                v.join("\n")
            }
            Ecrit::Fiche => continue,
            Ecrit::Journal => {
                let mut v: Vec<&str> = b.journal.iter().rev().take(6).map(|x| x.1.as_str()).collect();
                v.reverse();
                format!("{}\n\n{}", v.join("\n"), if manette.active { "A : parler, entrer.   Y : tout le reste" } else { "Clic droit : aller, parler, entrer.   F1 : toutes les touches" })
            }
            Ecrit::Parole if !b.w.vivant(b.moi) => manette.marquer(format!(
                "{} est mort{}. Le monde continue.\nL : le récit de cette vie.   R : {}.{}",
                b.w.nom(b.moi),
                b.w.e(b.moi),
                match b.bande.iter().copied().find(|&q| b.w.vivant(q) && b.corps_de(q).is_some()) {
                    Some(q) => format!("continuer avec {}", b.w.nom(q)),
                    None => match b.heritier() {
                        Some(q) => format!("continuer avec {}{}", b.w.nom(q), if b.w.adulte(q) { "" } else { ", quand viendront ses dix-huit ans" }),
                        None => "un autre inconnu arrive".into(),
                    },
                },
                b.autres_vies().iter().enumerate().map(|(i, s)| format!("\n{} : {}, {} ({})", i + 1, b.w.nom(s.qui), s.destin.nom(b.w.femme(s.qui)).to_lowercase(), b.w.lieux[b.w.personnes[s.qui].lieu].nom)).collect::<String>()
            )),
            Ecrit::Parole if b.exigence().is_some() => {
                let x = b.exigence().unwrap();
                manette.marquer(format!("{}\n{}\nP : {}.   F : te battre.   {} s", b.w.nom(x.qui), x.mots, match x.somme { 0 => "céder".into(), 1 => "donner 1 pièce d'or".into(), n => format!("donner {n} pièces d'or") }, x.secondes))
            }
            Ecrit::Parole if b.a_terre(b.moi) => if manette.active { "Sans connaissance… (stick gauche enfoncé : laisser passer le temps)" } else { "Sans connaissance… (3 : laisser passer le temps)" }.into(),
            Ecrit::Parole if b.comptoir.is_some() => {
                let c = b.comptoir.as_ref().unwrap();
                let or = b.w.personnes[b.moi].or;
                let lignes: Vec<String> = c.choix.iter().enumerate().map(|(i, k)| format!("{} : {}{}", i + 1, k.mots, match k.prix { 0 => String::new(), n => format!("   ({n} pièce{}{})", if n > 1 { "s" } else { "" }, if n > or { ", trop cher" } else { "" }) })).collect();
                manette.marquer(format!("{}\n{}{}{}", c.titre, c.mots, if c.mots.is_empty() { "" } else { "\n" }, if lignes.is_empty() { "Rien pour toi ici.".into() } else { lignes.join("\n") }))
            }
            Ecrit::Parole => b.parole.as_ref().filter(|x| b.tic - x.2 < 7 * TICS_PAR_SECONDE * VITESSES[p.vitesse] as u64).map_or(String::new(), |x| format!("{}\n{}", b.w.nom(x.0), x.1)),
        };
        if let Ok(mut v) = cadres.get_mut(parent.parent()) { v.set_if_neq(if neuf.is_empty() { Visibility::Hidden } else { Visibility::Inherited }); }
        if t.0 != neuf { t.0 = neuf; }
    }
}
