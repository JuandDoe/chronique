//! L'intérieur des bâtiments, une fois le toit levé : le mur du fond en entier, les autres coupés au ras du plancher, et les meubles.
//!
//! On regarde toujours du sud. On ne dessine donc que ce qui est tourné vers nous et le dessus des choses, dans les quatre sens où une pièce peut s'ouvrir.

use super::{batiments, decor::{lieu, Bati}, flore, glaise::*, lueurs::{Lampe, Sorte}, saison::Saison, terre};
use bevy::prelude::*;
use chronique::bulle::{pieces::{Cellule, Meuble, Piece}, plan::*};
use std::f32::consts::{FRAC_PI_2, TAU};

const BOIS: Teinte = rvb(0x5d3f2b);
const CLAIR: Teinte = rvb(0x94704e);
const SOMBRE: Teinte = rvb(0x37241c);
const PIERRE: Teinte = rvb(0x8c8580);
const FER: Teinte = rvb(0x565d70);
const LIN: Teinte = rvb(0xe2d8c2);
const POURPRE: Teinte = rvb(0x96302a);
const OR: Teinte = rvb(0xe2b452);
/// La tranche des murs coupés, et le trait clair qui la borde. Leur opacité dit à `matiere.wesl` de les laisser tels quels : aucune lampe ne les change.
const TRANCHE: Teinte = [0.105, 0.095, 0.135, 1.9];
const BORD: Teinte = [0.42, 0.37, 0.40, 1.9];
/// À quelle hauteur on les coupe.
const RAS: f32 = 0.34;
/// Le jour, vu du dedans par une vitre : `matiere.wesl` lui donne la couleur du ciel.
const JOUR: f32 = 1.5;

fn cases(z: Zone) -> impl Iterator<Item = Case> { (z.y..z.y + z.h).flat_map(move |y| (z.x..z.x + z.l).map(move |x| (x, y))) }
fn hauteur(u: Usage) -> f32 { match u { Usage::Manoir | Usage::Chapelle => 3.3, Usage::Taverne => 2.75, Usage::Mine => 2.3, _ => 2.5 } }

/// Les lettres des dessins : le clair, le plein et l'ombre de la teinte donnée, puis ce qui ne change jamais.
fn ton(c: Teinte) -> impl Fn(char) -> Teinte {
    move |k| match k {
        'o' => eclairer(c, 1.32), 'x' => eclairer(c, 0.66), 'k' => rvb(0x2a1a17), 'n' => rvb(0x17121a), 'w' => rvb(0xe6dcc6), 'W' => rvb(0xb9ad98),
        'f' => rvb(0x8f97a8), 'F' => rvb(0xc4ccd6), 'd' => rvb(0x4a5064), 'b' => CLAIR, 'B' => BOIS, 'g' => rvb(0x66853f), 'G' => rvb(0x3a5830),
        'r' => rvb(0xb0432f), 'R' => rvb(0x732723), 'j' => OR, 'J' => rvb(0xa87a30), 's' => rvb(0xd9a884), _ => c,
    }
}

const JARRE: &[&str] = &[".kk.", "oXXx", "oXXx", "oXXx", ".xx."];
const CRUCHE: &[&str] = &[".oXx..", ".oXxx.", "oXXx.x", "oXXXxx", "oXXXx.", ".xxx.."];
const BOUTEILLE: &[&str] = &[".k.", ".X.", "oXx", "oXx", "oXx", "xxx"];
const ASSIETTE: &[&str] = &[".ooo.", "oXwXx", "oXXXx", ".xxx."];
const BOL: &[&str] = &["oXXXx", "oXXXx", ".xxx."];
const MICHE: &[&str] = &[".oXo..", "oXxXx.", "xxxxxx"];
const CHOPE: &[&str] = &["ww..", "oXxx", "oXx.", "xxx."];
const COUPE: &[&str] = &["oXx", ".X.", "xxx"];
const ROTI: &[&str] = &["..oXXo...", ".oXXXXxw.", "oXXXXXxWw", "gGxxxxGg."];
const LIVRES: &[&str] = &["rRgG.jJ", "rRgGbjJ", "rRgGbjJ", "rRgGbjJ"];
const BOTTE: &[&str] = &["..k..", "..k..", ".GgG.", "GgGgG", "gGgGg", ".GgG.", ".g.G.", "..g.."];
const AIL: &[&str] = &[".k.", "owo", "wWw", "owo", "wWw", ".w.", ".W."];
const JAMBON: &[&str] = &["..k..", "..w..", ".oX..", "oXXx.", "oXXXx", "oXXxx", ".XXx.", "..x.."];
const CROIX: &[&str] = &["..o..", "..X..", "ooXXx", "..X..", "..X..", "..X..", "..x.."];
const CRUCIFIX: &[&str] = &["...j...", "...j...", "...J...", "jjJjjjJ", "...j...", "...j...", "...J...", "...j...", "...j...", "..jJj..", ".jjJJJ."];
const TENAILLE: &[&str] = &["f.f", "f.d", ".f.", ".d.", "f.d", "f.d", "f.d", "f.d", "f.d"];
const MASSE: &[&str] = &["FffFf", "Ffffd", "..b..", "..b..", "..b..", "..b..", "..B.."];
const SCIE: &[&str] = &["bb.........", "bBFFFFFFFF.", "bbffffffffF", "B..d.d.d.d."];
const HACHE: &[&str] = &[".bff", ".bfF", ".bff", ".b..", ".b..", ".b..", ".B.."];
const FAUCILLE: &[&str] = &[".Ff..", "...f.", "....f", "....d", "...d.", "..b..", ".B..."];
const EPEE: &[&str] = &[".j.", ".b.", "jjj", ".F.", "Ff.", "Ff.", "Ff.", "Ff.", "Ff.", "Ff.", "Ff.", ".f."];
const FER_A_CHEVAL: &[&str] = &[".fff.", "f...d", "f...d", "f...d", "ff.dd"];
const CORDE: &[&str] = &[".oXXx.", "oX..Xx", "X....X", "X....X", "xX..Xx", ".xXXx."];
const POISSON: &[&str] = &["..F..", ".Fff.", ".Fkf.", "Fffff", "Ffffd", "Ffffd", ".ffd.", "..d..", ".ddd."];
const CERF: &[&str] = &["W..W...W..W", "W.WW...WW.W", ".WW.....WW.", "..W.....W..", "..WW.b.WW..", "..BbbbbbB..", ".xbbbbbbbx.", "..bnbbbnb..", "...bbbbb...", "...Bbbb....", "....nn.....", "...BBBB....", "..kkkkkk..."];
const FLEUR: &[&str] = &["....o....", "...oXx...", "...oXx...", ".o.oXx.x.", "oXo.X.xXx", "X.XoXxX.x", "..xXXXx..", "...oXx...", "..x.X.x..", "....x...."];
const SAINT: &[&str] = &["..jjj..", ".jsssj.", "..sns..", "..wws..", ".oXXx..", ".oXXxw.", "wXXXxw.", ".oXXx..", ".oXXx..", ".oXXx..", "oXXXxx.", "oXXXxx."];
const CHAUDRON: &[&str] = &["kkkkkkkkk", "ndddddddn", "nfddddddn", "nfddddddn", ".nddddnn.", "..nnnnn.."];

/// Ce qu'on accroche au mur du fond.
#[derive(Clone, Copy, PartialEq)]
enum Pendu { Fenetre, Vaisselier, Bottes, Salaison, Croix, Tenture, Ecu, Applique, Outils, Fers, Lames, Trophee, Bouteilles, Vitrail, Niche, Rames, Poissons, Cordes }
impl Pendu {
    fn large(self) -> f32 {
        match self { Pendu::Fenetre => 1.15, Pendu::Vaisselier => 1.45, Pendu::Bottes => 1.05, Pendu::Salaison => 0.95, Pendu::Croix => 0.45, Pendu::Tenture => 1.30, Pendu::Ecu => 1.05, Pendu::Applique => 0.40, Pendu::Outils => 1.55, Pendu::Fers => 0.85, Pendu::Lames => 0.95,
            Pendu::Trophee => 0.80, Pendu::Bouteilles => 1.75, Pendu::Vitrail => 1.0, Pendu::Niche => 0.75, Pendu::Rames => 0.70, Pendu::Poissons => 1.05, Pendu::Cordes => 1.0 }
    }
}

struct Salle<'a> { g: &'a mut Glaise, rais: &'a mut Glaise, lampes: &'a mut Vec<Lampe>, plan: &'a Plan, b: &'a Batiment, p: &'a Piece, maison: Teinte, o: Vec3, l: f32, h: f32, haut: f32, graine: i32 }

/// `nu` : le lieu est tombé en ruine. Il y reste des pans de murs, des meubles, et aucun feu.
pub fn meubler(s: &mut Bati, plan: &Plan, n: usize, maison: Teinte, saison: Saison, nu: bool) {
    let b = &plan.batiments[n];
    let z = b.zone;
    if nu { for c in cases(z).filter(|&c| plan.sol(c) == Sol::Mur) { ruine(&mut s.bas, plan, c, saison, if b.usage == Usage::Ruine { Reste::Fort } else { Reste::Maison }); } }
    let Some(p) = &b.piece else { return };
    s.bas.eteint = nu;
    let mut v = Salle { g: &mut s.bas, rais: &mut s.rais, lampes: &mut s.lampes, plan, b, p, maison, o: lieu(z.x as f32, z.y as f32), l: z.l as f32, h: z.h as f32, haut: hauteur(b.usage), graine: z.x * 7 + z.y * 13 };
    v.g.aller(v.o, Quat::IDENTITY);
    v.rais.aller(v.o, Quat::IDENTITY);
    if !nu { v.murs(); v.sols(); v.decorer(); }
    if let Some(c) = &p.cellule { v.cage(c); }
    for &(c, m) in &p.meubles { v.meuble(c, m); }
    v.g.aller(Vec3::ZERO, Quat::IDENTITY);
    v.rais.aller(Vec3::ZERO, Quat::IDENTITY);
}

impl Salle<'_> {
    fn s(&self, k: i32) -> f32 { sort(self.graine, k, 61) }
    /// Le milieu d'une case, en mètres depuis le coin du bâtiment.
    fn la(&self, c: Case) -> Vec3 { Vec3::new((c.0 - self.b.zone.x) as f32 + 0.5, 0.0, (c.1 - self.b.zone.y) as f32 + 0.5) }
    fn y_a(&self, c: Case, m: Meuble) -> bool { self.p.meubles.iter().any(|&(k, q)| k == c && q == m) }
    fn mur_au_nord(&self, c: Case) -> bool { self.plan.sol((c.0, c.1 - 1)) == Sol::Mur }
    fn lampe(&mut self, ou: Vec3, force: f32) { if !self.g.eteint { self.lampes.push(Lampe { ou: self.o + ou, force, sorte: Sorte::Foyer }); } }

    /// De quoi sont faits les murs : dedans, puis dehors.
    fn parois(&self) -> (Peau, Teinte, Peau, Teinte) {
        match self.b.usage {
            Usage::Manoir => (Peau::Taillee, rvb(0x8b8691), Peau::Taillee, rvb(0x8f8a90)), Usage::Chapelle => (Peau::Taillee, rvb(0xb3a894), Peau::Taillee, rvb(0xa79c8c)), Usage::Forge => (Peau::Moellons, rvb(0x7b7577), Peau::Moellons, rvb(0x7f7a7c)),
            Usage::Mine => (Peau::Moellons, rvb(0x4e4a5c), Peau::Moellons, rvb(0x55515f)), Usage::Atelier => (Peau::BoisDebout, rvb(0x8a6241), Peau::BoisDebout, rvb(0x80563a)), Usage::Grenier => (Peau::BoisDebout, rvb(0x7d5b3d), Peau::BoisDebout, rvb(0x8a6240)),
            Usage::Port => (Peau::BoisDebout, rvb(0x7b7566), Peau::BoisDebout, rvb(0x747a72)), Usage::Taverne => (Peau::Crepi, rvb(0xb3987a), Peau::Crepi, rvb(0xc09a70)), _ => (Peau::Crepi, rvb(0xc2ab8a), Peau::Crepi, rvb(0xc4a57c)),
        }
    }

    /// En combien de travées les poteaux, ou les pilastres, partagent le mur du fond.
    fn travees(&self) -> i32 { ((self.l - 2.0) / if matches!(self.parois().0, Peau::Taillee | Peau::Moellons) { 2.6 } else { 2.3 }).round().max(1.0) as i32 }

    fn murs(&mut self) {
        let n = self.travees();
        let (l, h, haut) = (self.l, self.h, self.haut);
        let (peau, c, peau_dehors, dehors) = self.parois();
        let (su, sv) = ((self.p.seuil.0 - self.b.zone.x) as f32, (self.p.seuil.1 - self.b.zone.y) as f32);
        let vers = self.p.vers;
        let pierre = matches!(peau, Peau::Taillee | Peau::Moellons);
        let (lampes, o) = (&mut *self.lampes, self.o);
        let g = &mut *self.g;
        let v = Vec3::new;
        let face = |g: &mut Glaise, x0: f32, x1: f32, y0: f32, y1: f32, z: f32, c: Teinte| if x1 - x0 > 0.01 { g.quad(v(x0, y0, z), v(x1, y0, z), v(x1, y1, z), v(x0, y1, z), c); };
        let dessus = |g: &mut Glaise, x0: f32, x1: f32, z0: f32, z1: f32, y: f32| if x1 - x0 > 0.01 && z1 - z0 > 0.01 { g.quad(v(x0, y, z1), v(x1, y, z1), v(x1, y, z0), v(x0, y, z0), TRANCHE); };
        // Le mur du fond, percé si la porte y est, et l'ombre du plafond en haut.
        g.en(peau);
        if vers == (0, 1) { face(g, 1.0, su, 0.0, haut, 1.0, c); face(g, su + 1.0, l - 1.0, 0.0, haut, 1.0, c); face(g, su, su + 1.0, 2.05, haut, 1.0, c); } else { face(g, 1.0, l - 1.0, 0.0, haut, 1.0, c); }
        g.en(Peau::Unie);
        dessus(g, 0.25, l - 0.25, 0.25, 1.0, haut);
        for x in [0.25, l - 1.0] { face(g, x, x + 0.75, 0.0, haut, 1.0, TRANCHE); }
        face(g, 1.0 - PX, l - 1.0 + PX, haut, haut + PY, 1.002, BORD);
        for x in [1.0 - PX, l - 1.0] { face(g, x, x + PX, RAS, haut, 1.004, BORD); }
        // Les trois autres, coupés : la tranche, puis ce qu'on voit du dehors sur celui du sud.
        for (x, porte) in [(0.25, vers == (1, 0)), (l - 1.0, vers == (-1, 0))] {
            for (z0, z1) in if porte { [(1.0, sv), (sv + 1.0, h - 0.25)] } else { [(1.0, h - 0.25), (0.0, 0.0)] } {
                dessus(g, x, x + 0.75, z0, z1, RAS); if z1 > z0 { face(g, x, x + 0.75, 0.0, RAS, z1, TRANCHE); let b = if x < 1.0 { 1.0 - PX } else { x }; g.quad(v(b, RAS + 0.004, z1), v(b + PX, RAS + 0.004, z1), v(b + PX, RAS + 0.004, z0), v(b, RAS + 0.004, z0), BORD); }
            }
            // Un seul montant, celui du fond : l'autre cacherait le seuil.
            if porte { g.boite(v(x + 0.375, 0.36, sv + 0.04), v(0.80, 0.72, 0.14), BOIS); }
        }
        for (x0, x1) in if vers == (0, -1) { [(1.0, su), (su + 1.0, l - 1.0)] } else { [(1.0, l - 1.0), (0.0, 0.0)] } {
            dessus(g, x0, x1, h - 1.0, h - 0.25, RAS); if x1 > x0 { g.quad(v(x0, RAS + 0.004, h - 1.0 + PZ), v(x1, RAS + 0.004, h - 1.0 + PZ), v(x1, RAS + 0.004, h - 1.0), v(x0, RAS + 0.004, h - 1.0), BORD); }
        }
        for (x0, x1) in if vers == (0, -1) { [(0.25, su), (su + 1.0, l - 0.25)] } else { [(0.25, l - 0.25), (0.0, 0.0)] } { g.en(peau_dehors); face(g, x0, x1, 0.0, RAS, h - 0.23, dehors); g.en(Peau::Unie); face(g, x0, x1, RAS - PY, RAS, h - 0.225, eclairer(dehors, 1.2)); }
        if vers == (0, -1) { for x in [su, su + 1.0] { g.boite(v(x, 0.34, h - 0.62), v(0.14, 0.68, 0.80), BOIS); } }
        // Le jour entre par la porte.
        let entree = v(su + 0.5, 1.0, sv + 0.5) - v(vers.0 as f32, 0.0, vers.1 as f32) * 0.25;
        let (tl, th) = if vers.0 == 0 { (15, 8) } else { (12, 9) };
        g.nappe(v(su + 0.5, 0.02, sv + 0.5 - th as f32 * PZ / 2.0), (tl, th), |i, j| Some(if i == 0 || j == 0 { rvb(0xb4aca2) } else if i == tl - 1 || j == th - 1 { rvb(0x6b6561) } else { rvb(0x958d85) }));
        lampes.push(Lampe { ou: o + entree, force: 0.8, sorte: Sorte::Jour(-Vec2::new(vers.0 as f32, vers.1 as f32)) });

        // Ce qui tient le mur du fond : une plinthe, des poteaux, une sablière et les bouts des solives. Dans la pierre, des pilastres et une corniche.
        let ouvert = |x: f32| vers == (0, 1) && (x - su - 0.5).abs() < 0.62;
        let lw = l - 2.0;
        if pierre {
            let clair = eclairer(c, 1.12);
            g.en(Peau::Taillee);
            let mut x = 1.0; while x < l - 1.0 { if !ouvert(x + 0.25) { g.plaque(v(x + 0.25, 0.17, 1.03), v(0.5, 0.34, 0.10), eclairer(c, 0.72)); } x += 0.5; }
            g.plaque(v(l / 2.0, haut - 0.12, 1.06), v(lw, 0.24, 0.16), clair);
            if self.b.usage != Usage::Mine { for k in 0..=n { let x = 1.0 + lw * k as f32 / n as f32; let x = x.clamp(1.14, l - 1.14); if !ouvert(x) { g.plaque(v(x, haut / 2.0, 1.05), v(0.28, haut, 0.12), eclairer(c, 1.05)); g.plaque(v(x, haut - 0.34, 1.08), v(0.42, 0.20, 0.18), clair); } } }
            g.en(Peau::Unie);
        } else {
            let poutre = eclairer(BOIS, if self.b.usage == Usage::Port { 0.85 } else { 1.0 });
            if self.b.usage == Usage::Taverne {
                // Un lambris jusqu'à la taille.
                let mut x = 1.0; while x < l - 1.0 - 0.01 { if !ouvert(x + 0.125) { let k = 0.86 + 0.24 * sort(self.graine, (x * 8.0) as i32, 62); face(g, x, x + 0.25 - PX, 0.0, 0.94, 1.02, eclairer(rvb(0x6f4a30), k)); face(g, x + 0.25 - PX, x + 0.25, 0.0, 0.94, 1.02, SOMBRE); } x += 0.25; }
                let mut x = 1.0; while x < l - 1.0 - 0.01 { if !ouvert(x + 0.25) { g.plaque(v(x + 0.25, 0.97, 1.05), v(0.5, 0.10, 0.10), CLAIR); } x += 0.5; }
            } else { let mut x = 1.0; while x < l - 1.0 - 0.01 { if !ouvert(x + 0.25) { g.plaque(v(x + 0.25, 0.10, 1.03), v(0.5, 0.20, 0.07), eclairer(poutre, 0.80)); } x += 0.5; } }
            for k in 0..=n { let x = (1.0 + lw * k as f32 / n as f32).clamp(1.10, l - 1.10); if !ouvert(x) { g.plaque(v(x, haut / 2.0, 1.04), v(0.19, haut, 0.10), poutre); face(g, x + 0.095, x + 0.095 + PX, 0.2, haut - 0.2, 1.012, eclairer(c, 0.62)); } }
            face(g, 1.0, l - 1.0, haut - 0.36, haut - 0.22, 1.045, eclairer(c, 0.55));
            g.plaque(v(l / 2.0, haut - 0.11, 1.08), v(lw, 0.22, 0.18), poutre);
            let mut x = 1.45; while x < l - 1.2 { g.plaque(v(x, haut - 0.31, 1.13), v(0.17, 0.19, 0.26), CLAIR); x += 0.875; }
        }
        if vers == (0, 1) {
            // L'encadrement, et le battant replié contre le mur.
            for x in [su, su + 1.0] { g.plaque(v(x, 1.05, 1.06), v(0.15, 2.10, 0.14), BOIS); }
            g.plaque(v(su + 0.5, 2.12, 1.07), v(1.3, 0.17, 0.16), CLAIR);
            let cote = if su + 2.0 < l - 1.0 { 1.52 } else { -0.52 };
            batiments::battant(g, v(su + cote, 0.02, 1.10), (14, 25), rvb(0x7a5236), BOIS, false);
        }
    }

    /// Ce qu'on a mis par terre : un tapis, de la paille, les rails de la mine.
    fn sols(&mut self) {
        let (vx, vz) = (self.p.vers.0 as f32, self.p.vers.1 as f32);
        let fond = self.la(self.p.service);
        let entree = self.la(self.p.seuil) + Vec3::new(vx, 0.0, vz) * 0.5;
        let debout = self.p.vers.0 == 0;
        match self.b.usage {
            Usage::Chapelle | Usage::Manoir => {
                // Un long tapis, de la porte à l'autel ou au trône.
                let c = if self.b.usage == Usage::Manoir { eclairer(self.maison, 0.82) } else { POURPRE };
                let bout = fond + Vec3::new(vx, 0.0, vz) * 0.45;
                let (a, b) = if debout { (Vec2::new(fond.x, entree.z.min(bout.z)), Vec2::new(fond.x, entree.z.max(bout.z))) } else { (Vec2::new(entree.x.min(bout.x), fond.z), Vec2::new(entree.x.max(bout.x), fond.z)) };
                let (l, h) = if debout { (20, ((b.y - a.y) / PZ).round() as i32) } else { (((b.x - a.x) / PX).round() as i32, 12) };
                let ou = Vec3::new((a.x + b.x) / 2.0, 0.025, if debout { a.y } else { a.y - 6.0 * PZ });
                tapis(self.g, ou, (l, h), c, debout);
            }
            Usage::Logis => {
                let c = [rvb(0x8a4a36), rvb(0x4a6478), rvb(0x6a7444), rvb(0x8a6a3c)][(self.s(2) * 3.99) as usize];
                let ou = (fond + Vec3::new(-vx, 0.0, -vz) * 0.2).with_y(0.025);
                tresse(self.g, ou, 15 + (self.s(3) * 4.0) as i32, c);
            }
            Usage::Mine => {
                // Deux rails sur leurs traverses, jusqu'au front de taille.
                let n = if debout { ((self.h - 2.6) / PZ) as i32 } else { ((self.l - 2.6) / PX) as i32 };
                let bois = [rvb(0x4d392c), rvb(0x5c4434), rvb(0x35261f)];
                let rail = |k: i32, cote: i32| if cote == 0 { Some(rvb(0x9aa0ae)) } else if cote == 1 { Some(rvb(0x3a3d4c)) } else if k % 7 < 3 { Some(bois[(k % 7) as usize]) } else { None };
                if debout { self.g.nappe(Vec3::new(self.la(self.p.seuil).x, 0.02, 1.4), (14, n), |i, j| rail(j, if i == 3 || i == 10 { 0 } else if i == 4 || i == 11 { 1 } else { 9 })); }
                else { self.g.nappe(Vec3::new(self.l / 2.0, 0.02, self.la(self.p.seuil).z - 4.0 * PZ), (n, 8), |i, j| rail(i, if j == 1 || j == 6 { 0 } else if j == 2 || j == 7 { 1 } else { 9 })); }
            }
            _ => {}
        }
        // De la paille et des copeaux, là où l'on travaille.
        if let Some(c) = match self.b.usage { Usage::Atelier => Some([rvb(0xd8b27a), rvb(0xc49a62), rvb(0xe8cc98)]), Usage::Grenier | Usage::Taverne => Some([rvb(0xc9a04e), rvb(0xa8823c), rvb(0xe0bc6c)]), Usage::Forge => Some([rvb(0x2a262e), rvb(0x37323a), rvb(0x1f1b22)]), _ => None } {
            let n = ((self.l - 2.0) * (self.h - 2.0) * if self.b.usage == Usage::Taverne { 0.7 } else { 1.8 }) as i32;
            for k in 0..n {
                let e = |i: i32| sort(self.graine + k, i, 63);
                let ou = Vec3::new(1.2 + e(1) * (self.l - 2.4), 0.02, 1.2 + e(2) * (self.h - 2.4));
                let c = c[(e(3) * 2.99) as usize];
                let m: &[&str] = [&["aa"][..], &["a.", ".a"], &[".a", "a."], &["aaa"], &["a"]][(e(4) * 4.99) as usize];
                let l: Vec<Vec<char>> = m.iter().map(|l| l.chars().collect()).collect();
                self.g.nappe(ou, (l[0].len() as i32, l.len() as i32), |i, j| (l[j as usize][i as usize] == 'a').then_some(c));
            }
        }
    }

    /// Le mur du fond se remplit de gauche à droite, selon le métier, en laissant la place aux grands meubles.
    fn decorer(&mut self) {
        use Pendu::*;
        let u = self.b.usage;
        if u == Usage::Mine { return self.roc(); }
        let quoi: &[Pendu] = match u {
            Usage::Taverne => &[Bouteilles, Applique, Fenetre, Trophee, Applique, Salaison, Vaisselier, Applique], Usage::Forge => &[Outils, Applique, Fers, Lames, Fenetre, Outils, Applique, Fers], Usage::Atelier => &[Outils, Fenetre, Cordes, Vaisselier, Outils, Fenetre],
            Usage::Chapelle => &[Vitrail, Niche, Applique], Usage::Manoir => &[Tenture, Applique, Ecu, Fenetre, Tenture, Applique, Trophee, Fenetre], Usage::Grenier => &[Bottes, Fenetre, Cordes, Bottes, Salaison], Usage::Port => &[Poissons, Fenetre, Rames, Cordes, Applique, Poissons],
            _ => if self.s(4) > 0.5 { &[Fenetre, Vaisselier, Bottes, Croix, Fenetre, Salaison] } else { &[Vaisselier, Fenetre, Croix, Salaison, Bottes, Fenetre] },
        };
        let z = self.b.zone;
        let mut pris: Vec<(f32, f32)> = self.p.meubles.iter().filter(|m| m.0.1 == z.y + 1).filter_map(|&((x, _), m)| { let u = (x - z.x) as f32 + 0.5; let r = match m { Meuble::Foyer => 1.10, Meuble::Trone => 0.80, Meuble::Autel => 1.05, _ => return None }; Some((u - r, u + r)) }).collect();
        if self.p.vers == (0, 1) { let u = (self.p.seuil.0 - z.x) as f32 + 0.5; let cote = if u + 1.5 < self.l - 1.0 { 0.0 } else { 1.0 }; pris.push((u - 0.62 - cote, u + 1.62 - cote)); }
        // Rien ne passe devant ce qui tient le mur.
        let n = self.travees();
        for k in 0..=n { let x = 1.0 + (self.l - 2.0) * k as f32 / n as f32; pris.push((x - 0.17, x + 0.17)); }
        if let Some(c) = self.p.cellule && c.fond.1 <= z.y + 3 { let u = (c.fond.0 - z.x) as f32 + 0.5; pris.push((u - 2.0, u + 2.5)); }
        let (mut x, mut k, mut avant) = (1.0, 0, None);
        while x < self.l - 1.4 {
            if let Some(p) = pris.iter().find(|p| x < p.1 && x + 0.05 > p.0) { x = p.1; continue; }
            let place = pris.iter().map(|p| p.0).filter(|&a| a > x).fold(self.l - 1.0, f32::min) - x;
            // Ce qui tient dans cette travée, un ou deux objets, jamais deux fois de suite le même ; s'il n'y a rien, on laisse le mur nu.
            let choisir = |k: usize, place: f32, avant: Option<Pendu>| (0..quoi.len()).map(|n| k + n).find(|&n| { let q = quoi[n % quoi.len()]; q.large() <= place && Some(q) != avant });
            let Some(a) = choisir(k, place, avant) else { x += place.max(0.1); continue };
            let qa = quoi[a % quoi.len()];
            let b = choisir(a + 1, place - qa.large() - 0.12, Some(qa));
            let jeu = place - qa.large() - b.map_or(0.0, |b| quoi[b % quoi.len()].large());
            let ecart = jeu / if b.is_some() { 3.0 } else { 2.0 };
            self.accrocher(qa, x + ecart + qa.large() / 2.0, a as i32);
            if let Some(b) = b { let q = quoi[b % quoi.len()]; self.accrocher(q, x + 2.0 * ecart + qa.large() + q.large() / 2.0, b as i32); }
            (k, avant) = (b.unwrap_or(a) + 1, Some(quoi[b.unwrap_or(a) % quoi.len()]));
            x += place;
        }
    }

    fn accrocher(&mut self, q: Pendu, x: f32, n: i32) {
        let e = |k: i32| sort(self.graine + n * 17, k, 64);
        let haut = self.haut;
        let noble = matches!(self.b.usage, Usage::Manoir | Usage::Chapelle);
        let ou = |y: f32, d: f32| Vec3::new(x, y, 1.0 + d);
        let (o, usage, maison) = (self.o, self.b.usage, self.maison);
        let g = &mut *self.g;
        match q {
            Pendu::Fenetre => {
                let (l, h, y) = if noble { (15, 22, 1.15) } else if usage == Usage::Grenier { (11, 9, 1.35) } else { (15, 14, 1.02) };
                vitre(g, ou(y, 0.03), (l, h), if noble { rvb(0x9c96a0) } else { BOIS }, noble);
                if usage == Usage::Logis {
                    // Deux rideaux tirés, et un pot sur l'appui.
                    let c = [rvb(0xa8493a), rvb(0x55738a), rvb(0x7d8a4c), rvb(0xb98a48)][(self.graine.rem_euclid(97) as f32 / 97.0 * 3.99) as usize];
                    for s in [-1.0, 1.0] { g.dessin(ou(y - 0.06, 0.06) + Vec3::X * s * 0.52, (4, h + 2), |i, j| if j > h - 2 && (i == 0) == (s > 0.0) { None } else { Some(if j == 0 { eclairer(c, 1.3) } else if (i + (s < 0.0) as i32) % 2 == 0 { c } else { eclairer(c, 0.72) }) }); }
                    g.plaque(ou(y + h as f32 * PY + 0.08, 0.10), Vec3::new(1.35, 0.06, 0.06), SOMBRE);
                    if e(1) > 0.4 { g.motif(ou(y, 0.14) + Vec3::X * 0.12, &["g.gg", "ggGg", ".Gg.", "oXXx", ".Xx."], ton(rvb(0xb0603c))); }
                }
                self.lampes.push(Lampe { ou: o + ou(1.4, 0.0), force: if noble { 0.75 } else { 0.62 }, sorte: Sorte::Jour(Vec2::NEG_Y) });
            }
            Pendu::Vaisselier => {
                for (y, r) in [(1.08, 0), (1.62, 1)] {
                    g.plaque(ou(y, 0.13), Vec3::new(1.38, 0.08, 0.26), CLAIR);
                    for s in [-1.0, 1.0] { g.plaque(ou(y - 0.10, 0.08) + Vec3::X * s * 0.52, Vec3::new(0.07, 0.16, 0.14), BOIS); }
                    let mut p = -10;
                    while p < 8 {
                        let v = sort(self.graine + n * 5 + p, r, 65);
                        let c = [rvb(0xb0603c), rvb(0x8a6a4a), rvb(0x5f7d8c), rvb(0xc9a56a), rvb(0x6f7f4e)][(sort(self.graine + p, r + n, 66) * 4.99) as usize];
                        let (m, w): (&[&str], i32) = if r == 1 && v < 0.6 { (ASSIETTE, 5) } else if v < 0.22 { (CRUCHE, 6) } else if v < 0.5 { (JARRE, 4) } else if v < 0.7 { (BOL, 5) } else if v < 0.82 { (BOUTEILLE, 3) } else { (LIVRES, 7) };
                        if p + w > 10 { break; }
                        g.motif(ou(y + 0.04, 0.17) + Vec3::X * (p as f32 + w as f32 / 2.0) * PX, m, ton(c));
                        p += w + 1;
                    }
                }
            }
            Pendu::Bouteilles => {
                // Le mur du tavernier : trois rangs de bouteilles, de chopes et de petits fûts.
                g.dessin(ou(1.04, 0.02), (28, 18), |i, _| Some(if i % 5 == 4 { rvb(0x2a1a15) } else { rvb(0x442d20) }));
                for (r, y) in [1.04, 1.50, 1.96].into_iter().enumerate() {
                    if y + 0.4 > haut - 0.2 { continue; }
                    g.plaque(ou(y, 0.13), Vec3::new(1.75, 0.07, 0.26), CLAIR);
                    let mut p = -13;
                    while p < 11 {
                        let v = sort(self.graine + p, r as i32 + n, 67);
                        let c = [rvb(0x4f7a4a), rvb(0x7a3a2c), rvb(0x3f6478), rvb(0xb98a3c), rvb(0x5a4a7a)][(sort(self.graine + p * 3, r as i32, 68) * 4.99) as usize];
                        let (m, w): (&[&str], i32) = if v < 0.62 { (BOUTEILLE, 3) } else if v < 0.84 { (CHOPE, 4) } else { (JARRE, 4) };
                        g.motif(ou(y + 0.035, 0.17) + Vec3::X * (p as f32 + w as f32 / 2.0) * PX, m, ton(if m == CHOPE { rvb(0xa87c4c) } else { c }));
                        p += w + 1;
                    }
                }
            }
            Pendu::Bottes | Pendu::Salaison => {
                g.plaque(ou(haut - 0.52, 0.08), Vec3::new(q.large(), 0.05, 0.05), SOMBRE);
                for k in 0..3 {
                    let v = sort(self.graine + n, k, 69);
                    let (m, h): (&[&str], i32) = if q == Pendu::Bottes { if v < 0.7 { (BOTTE, 8) } else { (AIL, 7) } } else if v < 0.55 { (JAMBON, 8) } else { (AIL, 7) };
                    g.motif(ou(haut - 0.50 - h as f32 * PY, 0.10) + Vec3::X * (k as f32 - 1.0) * 0.32, m, ton(if m == JAMBON { rvb(0x9c5a50) } else { rvb(0x8a7a4a) }));
                }
            }
            Pendu::Croix => g.motif(ou(1.38, 0.05), CROIX, ton(CLAIR)),
            Pendu::Cordes => { g.motif(ou(1.30, 0.06) - Vec3::X * 0.22, CORDE, ton(rvb(0xc9a56a))); g.motif(ou(1.02, 0.06) + Vec3::X * 0.20, FAUCILLE, ton(CLAIR)); g.motif(ou(1.70, 0.06) + Vec3::X * 0.22, CORDE, ton(rvb(0xa8844e))); }
            Pendu::Outils => {
                g.dessin(ou(0.98, 0.03), (25, 16), |i, j| Some(if j == 0 { CLAIR } else if j == 15 || i == 24 { SOMBRE } else if j % 5 == 0 { rvb(0x47301f) } else { rvb(0x6a4830) }));
                let m: [&[&str]; 4] = if usage == Usage::Forge { [TENAILLE, MASSE, TENAILLE, HACHE] } else { [HACHE, MASSE, FAUCILLE, TENAILLE] };
                for (k, m) in m.into_iter().enumerate() { g.motif(ou(1.98 - m.len() as f32 * PY, 0.05) + Vec3::X * (k as f32 * 0.36 - 0.54), m, ton(FER)); }
                if usage != Usage::Forge { g.motif(ou(1.02, 0.06), SCIE, ton(FER)); }
            }
            Pendu::Fers => for k in 0..4 { g.motif(ou(1.72 - 0.50 * (k / 2) as f32, 0.04) + Vec3::X * ((k % 2) as f32 * 0.40 - 0.20), FER_A_CHEVAL, ton(FER)); },
            Pendu::Lames => {
                g.plaque(ou(1.98, 0.05), Vec3::new(0.94, 0.09, 0.09), BOIS);
                for k in 0..3 { g.motif(ou(1.00, 0.06) + Vec3::X * (k as f32 - 1.0) * 0.30, EPEE, ton(FER)); }
            }
            Pendu::Trophee => g.motif(ou(1.42, 0.08), CERF, ton(CLAIR)),
            Pendu::Applique => {
                let y = if noble { 1.75 } else { 1.55 };
                g.motif(ou(y - 0.42, 0.10), &["dfd", ".d.", ".d.", "dfd", ".d."], ton(FER));
                g.flamme(ou(y, 0.14), (6, 9), false);
                self.lampe(ou(y, 0.5), if noble { 0.85 } else { 0.62 });
            }
            Pendu::Tenture => {
                // Une tapisserie aux couleurs de la maison, qui fait des plis.
                let (w, h) = (20, 29);
                let c = maison;
                g.plaque(ou(haut - 0.62, 0.10), Vec3::new(1.42, 0.07, 0.07), OR);
                g.dessin(ou(haut - 0.60 - h as f32 * PY, 0.06), (w, h), |i, j| {
                    let pli = if i % 5 == 4 { 0.70 } else if i % 5 == 0 { 1.18 } else { 1.0 };
                    if j >= h - 2 { return (i % 2 == 0).then(|| eclairer(OR, pli)); }
                    Some(eclairer(if i == 0 || i == w - 1 || j == 0 || j == h - 3 { rvb(0x4a2a1e) } else if i == 1 || i == w - 2 || j == 1 || j == h - 4 { OR } else if !(5..h - 8).contains(&j) && (i / 2 + j) % 3 == 0 { eclairer(OR, 0.8) } else { c }, pli))
                });
                g.motif(ou(haut - 0.60 - 19.0 * PY, 0.07), FLEUR, ton(OR));
            }
            Pendu::Ecu => {
                // Un écu sur deux épées croisées.
                for s in [-1i32, 1] {
                    g.dessin(ou(1.12, 0.05), (17, 17), |i, j| { let i = if s > 0 { i } else { 16 - i }; let d = i - (16 - j); if j > 12 && d.abs() < 4 && (i + j) % 2 == 0 && i + j < 20 { Some(OR) } else if d == 0 { Some(rvb(0xc4ccd6)) } else if d == 1 { Some(rvb(0x7d8598)) } else { None } });
                }
                g.dessin(ou(1.20, 0.08), (11, 13), |i, j| {
                    let x = (i - 5).abs();
                    let w = if j < 7 { 5 } else { 5 - (j - 6) * (j - 5) / 8 };
                    if x > w { None } else if x == w || j == 0 || j == 12 { Some(rvb(0xb9a068)) } else if (j - x).rem_euclid(6) < 2 { Some(OR) } else { Some(if i < 5 { eclairer(maison, 1.15) } else { eclairer(maison, 0.85) }) }
                });
            }
            Pendu::Vitrail => {
                batiments::vitrail(g, ou(0.86, 0.04), (14, 29), rvb(0x8a8274), self.graine + n, JOUR);
                self.lampes.push(Lampe { ou: o + ou(1.4, 0.0), force: 0.95, sorte: Sorte::Jour(Vec2::NEG_Y) });
                // Le rai qui en tombe : il éclaircit ce qu'il traverse, et se teinte aux couleurs du verre.
                let r = &mut *self.rais;
                let clair = |c: [f32; 3]| [c[0], c[1], c[2], 2.0];
                let (a, b, c, d) = (ou(3.0, 0.08) - Vec3::X * 0.36, ou(3.0, 0.08) + Vec3::X * 0.36, Vec3::new(x + 1.15, 0.05, 4.1), Vec3::new(x + 0.15, 0.05, 4.1));
                r.quad(d, c, b, a, clair([1.12, 1.10, 1.04]));
                for (k, t) in [[1.30, 1.02, 0.98], [1.02, 1.08, 1.30], [1.28, 1.20, 0.98], [1.02, 1.24, 1.06]].into_iter().enumerate() {
                    let (u, w) = (x + 0.10 + 0.24 * k as f32, 0.24);
                    for j in 0..3 {
                        let z = 2.75 + 0.42 * j as f32; let t = if (k + j) % 2 == 0 { t } else { [t[2], t[0], t[1]] };
                        r.quad(Vec3::new(u + 0.05 * j as f32, 0.045, z + 0.40), Vec3::new(u + w + 0.05 * j as f32, 0.045, z + 0.40), Vec3::new(u + w + 0.05 * j as f32, 0.045, z), Vec3::new(u + 0.05 * j as f32, 0.045, z), clair(t));
                    }
                }
            }
            Pendu::Niche => {
                g.dessin(ou(1.0, 0.02), (11, 20), |i, j| {
                    let x = (i as f32 - 5.0).abs(); let r = if j < 6 { x.hypot(6.0 - j as f32) } else { x }; if r > 5.6 { None } else if r > 4.2 { Some(if i < 5 { rvb(0xcabfa9) } else { rvb(0x8a8070) }) } else { Some(if j < 9 { rvb(0x4b4552) } else { rvb(0x5a5360) }) }
                });
                g.motif(ou(1.06, 0.05), SAINT, ton([rvb(0x4a6aa8), rvb(0x9a3a34), rvb(0x5a7a4a)][(e(3) * 2.99) as usize]));
                g.plaque(ou(0.97, 0.10), Vec3::new(0.80, 0.08, 0.22), rvb(0xb5aa96));
            }
            Pendu::Rames => for s in [-1.0, 1.0] { g.dessin(ou(0.05, 0.10) + Vec3::X * s * 0.18, (5, 27), |i, j| if j < 8 { (1..=3).contains(&i).then(|| if i == 1 { rvb(0xc49a62) } else { rvb(0x9a7044) }) } else { (i == 2).then_some(CLAIR) }); },
            Pendu::Poissons => { g.plaque(ou(1.98, 0.08), Vec3::new(1.05, 0.05, 0.05), SOMBRE); for k in 0..3 { g.motif(ou(1.24 + 0.06 * (k % 2) as f32, 0.10) + Vec3::X * (k as f32 - 1.0) * 0.36, POISSON, ton(FER)); } }
        }
    }

    /// Au fond de la mine, la roche telle qu'on l'a laissée.
    fn roc(&mut self) {
        let n = ((self.l - 2.0) / 0.62) as i32;
        for r in 0..3 { for k in 0..=n {
            let e = |i: i32| sort(self.graine + k, r * 5 + i, 70);
            let x = 1.0 + (k as f32 + 0.5 * (r % 2) as f32) * 0.62;
            if self.p.vers == (0, 1) && (x - (self.p.seuil.0 - self.b.zone.x) as f32 - 0.5).abs() < 0.95 { continue; }
            flore::roche(self.g, Vec3::new(x.min(self.l - 1.0), 0.72 * r as f32, 0.95 + 0.10 * e(1)), 0.42 + 0.22 * e(2), self.graine + k * 7 + r, false, Some(eclairer(rvb(0x565164), 0.80 + 0.35 * e(3))));
        } }
    }

    /// La cage : des barreaux, de la paille, une chaîne et un seau.
    fn cage(&mut self, c: &Cellule) {
        let fond = self.la(c.fond);
        for z in cases(self.b.zone) {
            if self.plan.sol(z) != Sol::Grille { continue; }
            let m = self.la(z);
            let grille = |a: Case| matches!(self.plan.sol(a), Sol::Grille | Sol::Mur);
            let couche = grille((z.0 - 1, z.1)) || grille((z.0 + 1, z.1));
            for k in 0..4 {
                let e = k as f32 * 0.25 - 0.375;
                let q = m + if couche { Vec3::new(e, 0.0, 0.0) } else { Vec3::new(0.0, 0.0, e) };
                self.g.boite(q + Vec3::Y * 0.95, Vec3::new(0.085, 1.9, 0.085), if k % 2 == 0 { rvb(0x7a7f90) } else { rvb(0x626778) });
            }
            for y in [0.22, 1.10, 1.84] { self.g.boite(m + Vec3::Y * y, if couche { Vec3::new(1.0, 0.09, 0.10) } else { Vec3::new(0.10, 0.09, 1.0) }, rvb(0x4a4d5e)); }
            if z == c.grille { self.g.boite(m + if couche { Vec3::new(0.3, 1.0, 0.07) } else { Vec3::new(0.07, 1.0, 0.3) }, Vec3::new(0.26, 0.30, 0.10), rvb(0x8a7440)); }
        }
        for k in 0..60 {
            let e = |i: i32| sort(k, c.fond.0 + i, 81);
            let ou = fond + Vec3::new(-0.9 + e(1) * 2.2, 0.03 + 0.05 * e(4), -0.75 + e(2) * 1.6);
            let p = [rvb(0xc9a168), rvb(0xad814e), rvb(0xe2c48c)][k as usize % 3];
            self.g.nappe(ou, (if e(3) > 0.5 { 4 } else { 2 }, 1), |_, _| Some(p));
        }
        let ou = fond + Vec3::new(1.15, 0.0, -0.45);
        self.g.fut(ou, 0.15, 0.20, 0.30, 9, CLAIR); self.g.fut(ou + Vec3::Y * 0.10, 0.18, 0.19, 0.05, 9, FER);
        if self.b.zone.y + 2 >= c.fond.1 { for x in [-0.9, -0.5] { self.g.motif(Vec3::new(fond.x + x, 0.75, 1.04), &["dfd", ".d.", ".f.", ".d.", ".f.", "ddd", "f.f", "ddd"], ton(FER)); } }
    }

    fn meuble(&mut self, c: Case, m: Meuble) {
        let o = self.la(c);
        let e = |k: i32| sort(c.0 * 7 + c.1, k, 72);
        let vers = self.p.vers;
        let debout = vers.0 == 0;
        match m {
            Meuble::Table => self.table(c, o),
            Meuble::Banc if self.b.usage == Usage::Chapelle => self.stalle(c, o),
            Meuble::Banc => {
                let (l, h) = if debout { (6, 9) } else { (14, 5) };
                self.g.nappe(o + Vec3::new(0.0, 0.46, -h as f32 * PZ / 2.0), (l, h), |i, j| Some(if i == 0 || j == 0 { eclairer(CLAIR, 1.25) } else if i == l - 1 { eclairer(CLAIR, 0.8) } else { CLAIR }));
                let z = h as f32 * PZ / 2.0;
                self.g.plaque(o + Vec3::new(0.0, 0.42, z - 0.02), Vec3::new(l as f32 * PX, 0.09, 0.04), BOIS);
                for s in [-1.0, 1.0] { self.g.plaque(o + Vec3::new(s * (l as f32 * PX / 2.0 - 0.08), 0.20, z - 0.05), Vec3::new(0.10, 0.40, 0.06), SOMBRE); }
                self.g.nappe(o + Vec3::new(0.0, 0.015, -z), (l, h), |_, _| Some(rvb(0x2a1b17)));
            }
            Meuble::Lit => self.lit(o, [rvb(0x9a3a2e), rvb(0x44648c), rvb(0x5f7a48), rvb(0xa8803c), rvb(0x70507e)][(e(1) * 4.99) as usize]),
            Meuble::Coffre => coffre(self.g, o, vers.1 <= 0),
            Meuble::Comptoir => self.comptoir(c, o),
            Meuble::Tonneau if self.b.usage == Usage::Grenier && e(2) < 0.66 => if e(2) < 0.36 { sacs(self.g, o, c.0 + c.1 * 3) } else { caisses(self.g, o, c.0 * 5 + c.1) },
            Meuble::Tonneau => {
                tonneau(self.g, o, 1.0, if e(3) > 0.5 { rvb(0x8c6c4c) } else { rvb(0x7a5c42) });
                if self.b.usage == Usage::Taverne { self.g.plaque(o + Vec3::new(0.0, 0.34, 0.44), Vec3::new(0.09, 0.09, 0.12), OR); self.g.motif(o + Vec3::new(0.0, 0.92, 0.05), CHOPE, ton(rvb(0xa87c4c))); }
                if self.b.usage == Usage::Mine { self.g.motif(o + Vec3::new(0.0, 0.90, 0.05), &["..FffF..", ".F.bb.f.", "F..bb..f", "...bb...", "...bb...", "...bb..."], ton(FER)); }
            }
            Meuble::Foyer => self.foyer(c, o),
            Meuble::Enclume => {
                self.g.fut(o, 0.34, 0.30, 0.46, 9, BOIS); self.g.fut(o + Vec3::Y * 0.12, 0.345, 0.34, 0.06, 9, FER); self.g.fut(o + Vec3::Y * 0.44, 0.30, 0.30, 0.03, 9, CLAIR);
                self.g.motif(o + Vec3::new(0.02, 0.46, 0.12), &["..oFFFFFFFFFF..", "FFfffffffffffd", ".ffffffffffdd.", "...ddfffffd...", "....dffffd....", "....dffffd....", "...dfffffdd...", "..ddddddddddd."], ton(FER));
                self.g.nappe(o + Vec3::new(0.03, 1.06, -0.12), (13, 3), |i, j| (i > 1 || j == 1).then(|| if j == 0 { rvb(0xe2e8ee) } else { rvb(0xb4bcc8) }));
                self.g.motif(o + Vec3::new(-0.10, 1.08, 0.02), &["fF......", "Fffbbbbb", "ff......"], ton(FER));
                // Le fer qu'on vient de poser, encore rouge.
                if !self.g.eteint { self.g.plaque(o + Vec3::new(0.26, 1.12, 0.05), Vec3::new(0.32, 0.07, 0.10), [1.0, 0.42, 0.12, 4.6]); }
            }
            Meuble::Etabli => self.etabli(c, o),
            Meuble::Autel => self.autel(o),
            Meuble::Trone => self.trone(o),
            Meuble::Filon => {
                for k in 0..4 { let q = |i: i32| sort(c.0 * 7 + k, c.1 * 5 + i, 73); flore::roche(self.g, o + Vec3::new((q(1) - 0.5) * 0.7, 0.25 * k as f32 * q(4), (q(2) - 0.5) * 0.6), 0.42 + 0.22 * q(3), c.0 * 11 + c.1 * 3 + k, false, Some(eclairer(rvb(0x5a5568), 0.80 + 0.4 * q(4)))); }
                for k in 0..3 { let q = |i: i32| sort(c.0 * 3 + k, c.1 * 3 + i, 74); self.g.motif(o + Vec3::new((q(1) - 0.5) * 0.8, 0.35 + 0.65 * q(2), 0.42 + 0.2 * q(3)), [&[".j.", "jwj", "JjJ"][..], &["jw", "Jj"], &["wj.", "jjJ"]][(q(4) * 2.99) as usize], ton(OR)); }
            }
            Meuble::Etai => {
                for s in [-1.0, 1.0] { self.g.en(Peau::BoisCouche).boite(o + Vec3::new(s * 0.42, 1.86, 0.0), Vec3::new(0.62, 0.12, 0.16), BOIS); }
                self.g.en(Peau::BoisDebout).boite(o + Vec3::Y * 1.0, Vec3::new(0.30, 2.0, 0.28), CLAIR);
                self.g.en(Peau::BoisCouche).boite(o + Vec3::Y * 2.10, Vec3::new(2.0, 0.24, 0.30), rvb(0x7a5638));
                self.g.en(Peau::Unie).boite(o + Vec3::new(0.0, 1.34, 0.22), Vec3::new(0.20, 0.07, 0.18), FER);
                chandelle(self.g, o + Vec3::new(0.0, 1.38, 0.26));
                self.lampe(o + Vec3::Y * 1.7, 0.70);
            }
            Meuble::Tombe => self.tombe(o),
        }
    }

    fn table(&mut self, c: Case, o: Vec3) {
        let noble = self.b.usage == Usage::Manoir;
        let e = |k: i32| sort(c.0 * 5 + 1, c.1 * 3 + k, 75);
        let pareille = |d: i32| self.y_a((c.0 + d, c.1), Meuble::Table);
        let (g_, d_) = (pareille(-1), pareille(1));
        let g = &mut *self.g;
        const Y: f32 = 0.78;
        g.nappe(o + Vec3::new(0.0, 0.015, -0.42), (16, 9), |_, _| Some(rvb(0x2a1b17)));
        g.nappe(o + Vec3::new(0.0, Y, -0.48), (16, 9), |i, j| {
            if !g_ && i == 0 && matches!(j, 0 | 8) || !d_ && i == 15 && matches!(j, 0 | 8) { return None; }
            Some(if noble { if j == 0 || (!g_ && i == 0) { rvb(0xf4ecd8) } else if (3..6).contains(&j) { if j == 4 && i % 4 == 1 { OR } else { POURPRE } } else { rvb(0xded3bd) } }
                else if j == 0 || (!g_ && i == 0) { eclairer(CLAIR, 1.30) } else if j % 3 == 2 { eclairer(CLAIR, 0.70) } else if sort(c.0 * 16 + i / 3, j + c.1, 76) > 0.84 { eclairer(CLAIR, 0.86) } else { CLAIR })
        });
        for (s, seul) in [(-1.0, !g_), (1.0, !d_)] { if seul { for z in [-0.34, 0.34] { g.plaque(o + Vec3::new(s * 0.40, Y / 2.0, z), Vec3::new(0.12, Y, 0.10), BOIS); } } }
        if noble { g.dessin(o + Vec3::new(0.0, Y - 6.0 * PY, 0.385), (16, 6), |i, j| if j == 5 { (i % 2 == 0).then_some(OR) } else { Some(match (i + c.0 * 3) % 5 { 0 => rvb(0xf0e6d0), 4 => rvb(0xa3967f), _ => rvb(0xcfc3ab) }) }); }
        else { g.dessin(o + Vec3::new(0.0, Y - 2.0 * PY, 0.385), (16, 2), |i, j| (!(i == 0 && !g_ || i == 15 && !d_)).then_some(if j == 0 { BOIS } else { SOMBRE })); }
        // Ce qu'on y a laissé.
        let pose = |x: f32, z: f32| o + Vec3::new(x, Y, z);
        if noble {
            if !g_ || !d_ {
                g.motif(pose(0.0, 0.02), ROTI, ton(rvb(0xb0663a))); g.motif(pose(-0.36, 0.16), COUPE, ton(OR)); g.motif(pose(0.36, 0.18), COUPE, ton(OR)); g.motif(pose(0.34, -0.26), MICHE, ton(rvb(0xc08a4a)));
            } else {
                g.motif(pose(0.0, -0.02), &["j..j..j", "J..j..J", ".jjJjj.", "...j...", "...J...", "..jJj.."], ton(OR));
                for x in [-3.0, 0.0, 3.0] { g.flamme(pose(x * PX, -0.02) + Vec3::Y * 6.0 * PY, (3, 5), false); }
                g.motif(pose(-0.34, 0.20), COUPE, ton(OR)); g.motif(pose(0.34, 0.22), BOL, ton(rvb(0x9a5a3a)));
                self.lampe(o + Vec3::Y * 1.4, 0.95);
            }
            return;
        }
        let v = e(1);
        if v < 0.55 { chandelle(g, pose(0.02, -0.14)); g.motif(pose(-0.24, 0.18), CHOPE, ton(rvb(0xa87c4c))); g.motif(pose(0.26, 0.14), ASSIETTE, ton(rvb(0xb8ab98))); self.lampe(o + Vec3::Y * 1.2, 0.52); }
        else if v < 0.80 { g.motif(pose(0.18, -0.14), CRUCHE, ton(rvb(0xb0603c))); g.motif(pose(-0.18, 0.10), MICHE, ton(rvb(0xc08a4a))); g.motif(pose(0.24, 0.24), BOL, ton(rvb(0x7d5a3c))); }
        else { g.motif(pose(-0.20, -0.12), CHOPE, ton(rvb(0xa87c4c))); g.motif(pose(0.16, 0.0), CHOPE, ton(rvb(0x8a6440))); g.nappe(pose(0.04, 0.16) + Vec3::Y * 0.004, (5, 2), |i, j| ((i + j) % 2 == 0).then_some(LIN)); }
    }

    /// Un banc d'église, tourné vers l'autel.
    fn stalle(&mut self, c: Case, o: Vec3) {
        let (dx, dz) = self.p.vers;
        let g_ = self.y_a((c.0 - 1, c.1), Meuble::Banc);
        let d_ = self.y_a((c.0 + 1, c.1), Meuble::Banc);
        let (n_, s_) = (self.y_a((c.0, c.1 - 1), Meuble::Banc), self.y_a((c.0, c.1 + 1), Meuble::Banc));
        let g = &mut *self.g;
        if dz != 0 {
            g.nappe(o + Vec3::new(0.0, 0.46, -0.16), (16, 4), |_, j| Some(if j == 0 { eclairer(CLAIR, 1.2) } else { CLAIR }));
            g.plaque(o + Vec3::new(0.0, 0.22, 0.20), Vec3::new(1.0, 0.44, 0.04), SOMBRE);
            // Le dossier : devant nous si l'on prie vers le fond, derrière le siège sinon.
            let z = if dz < 0 { 0.28 } else { -0.22 };
            g.nappe(o + Vec3::new(0.0, 0.92, z - 0.08), (16, 1), |_, _| Some(eclairer(CLAIR, 1.35)));
            g.dessin(o + Vec3::new(0.0, 0.92 - 11.0 * PY, z), (16, 11), |i, j|
                Some(if (i == 0 && !g_) || (i == 15 && !d_) { SOMBRE } else if j == 0 { CLAIR } else if j == 1 || j == 9 { SOMBRE } else if j == 10 { BOIS } else if i % 8 == 0 { eclairer(BOIS, 0.7) } else if i % 8 == 1 { eclairer(BOIS, 1.3) } else { BOIS }));
        } else {
            // De profil : l'ombre du siège, deux planches, un dossier, et une joue sculptée au bout de chaque rang.
            let x = -0.24 * dx as f32;
            g.nappe(o + Vec3::new(0.10, 0.015, -0.5), (11, 10), |_, _| Some(rvb(0x2b2633)));
            g.nappe(o + Vec3::new(0.05 * dx as f32, 0.46, -0.5), (7, 10), |i, j| Some(if i == 3 || j == 9 { SOMBRE } else if j == 0 { eclairer(BOIS, 1.35) } else { eclairer(BOIS, if i < 3 { 1.18 } else { 1.0 }) }));
            g.boite(o + Vec3::new(x, 0.46, 0.0), Vec3::new(0.12, 0.92, 1.0), BOIS); g.nappe(o + Vec3::new(x, 0.925, -0.5), (2, 10), |i, j| Some(if j == 9 { BOIS } else { eclairer(CLAIR, if i == 0 { 1.25 } else { 0.95 }) }));
            for z in [(!n_).then_some(-0.46), (!s_).then_some(0.49)].into_iter().flatten() {
                g.dessin(o + Vec3::new(0.0, 0.0, z), (10, 13), |i, j| {
                    let i = if dx > 0 { i } else { 9 - i };
                    (j > 4 || i < 3 + j / 2).then(|| if i == 0 || j == 12 { SOMBRE } else if j == 0 || i == 1 || j == 5 && i > 3 { eclairer(CLAIR, 1.15) } else if (3..8).contains(&i) && (7..11).contains(&j) { SOMBRE } else { CLAIR })
                });
            }
        }
    }

    /// Un lit, la tête au mur du fond, dans les quatre sens. Celui qui y dort n'a que la tête dehors.
    fn lit(&mut self, o: Vec3, c: Teinte) {
        let (dx, dz) = self.p.vers;
        let g = &mut *self.g;
        const Y: f32 = 0.52;
        // Ce que vaut un point du lit : de la tête (0) au pied (1), et d'un bord à l'autre.
        let drap = move |t: f32, u: f32, i: i32, j: i32| -> Teinte {
            if t < 0.23 { if !(0.13..0.87).contains(&u) || t < 0.05 { eclairer(LIN, 0.62) } else if t > 0.19 || u > 0.80 { eclairer(LIN, 0.80) } else { rvb(0xf4ecd8) } }
            else if t < 0.31 { if t < 0.27 { rvb(0xf0e8d4) } else { eclairer(LIN, 0.78) } }
            else {
                let bosse = if (0.30..0.62).contains(&u) { 1.12 } else if u > 0.88 || u < 0.08 { 0.74 } else { 0.94 }; let motif = if (i / 3 + j / 3) % 2 == 0 { 1.0 } else { 0.84 }; let ourlet = if (0.36..0.40).contains(&t) || t > 0.94 { return eclairer(meler(c, OR, 0.55), bosse); } else { 1.0 };
                eclairer(c, bosse * motif * ourlet)
            }
        };
        if dz != 0 {
            let (z0, n) = if dz < 0 { (-0.44, 20) } else { (0.44 - 20.0 * PZ, 20) };
            g.nappe(o + Vec3::new(0.0, Y, z0), (14, n), |i, j| { let j = if dz < 0 { j } else { n - 1 - j }; Some(drap((j as f32 + 0.5) / n as f32, (i as f32 + 0.5) / 14.0, i, j)) });
            let bas = z0 + n as f32 * PZ;
            if dz < 0 {
                g.dessin(o + Vec3::new(0.0, 0.0, bas), (14, 7), |i, j| Some(if j < 3 { if i % 4 == 3 { eclairer(c, 0.55) } else { eclairer(c, 0.76) } } else if j == 3 { SOMBRE } else if !(2..12).contains(&i) { BOIS } else { return None }));
                g.dessin(o + Vec3::new(0.0, Y - 0.2, z0 - 0.03), (16, 10), |i, j| if j == 0 && !(3..13).contains(&i) { None } else { Some(if j <= 1 { eclairer(CLAIR, 1.2) } else if !(2..14).contains(&i) { BOIS } else if i % 4 == 0 { SOMBRE } else { eclairer(BOIS, 1.15) }) });
            } else {
                g.dessin(o + Vec3::new(0.0, 0.0, bas + 0.04), (16, 11), |i, j| if j == 0 && !(3..13).contains(&i) { None } else { Some(if j <= 1 { eclairer(CLAIR, 1.15) } else if !(2..14).contains(&i) { BOIS } else if i % 4 == 0 { SOMBRE } else { eclairer(BOIS, 1.1) }) });
            }
        } else {
            let n = 33;
            let x0 = if dx > 0 { 0.44 - n as f32 * PX / 2.0 } else { -0.44 + n as f32 * PX / 2.0 };
            g.nappe(o + Vec3::new(x0, Y, -0.46), (n, 9), |i, j| { let t = (i as f32 + 0.5) / n as f32; Some(drap(if dx > 0 { 1.0 - t } else { t }, (j as f32 + 0.5) / 9.0, i, j)) });
            g.dessin(o + Vec3::new(x0, 0.0, 9.0 * PZ - 0.46), (n, 7), |i, j| { let t = if dx > 0 { n - 1 - i } else { i }; Some(if j < 3 && t > 8 { if i % 5 == 4 { eclairer(c, 0.55) } else { eclairer(c, 0.76) } } else if j < 4 { SOMBRE } else if i < 2 || i > n - 3 { BOIS } else { return None }) });
            for (s, h) in [(if dx > 0 { 1.0 } else { -1.0 }, 0.95), (if dx > 0 { -1.0 } else { 1.0 }, 0.66)] { g.boite(o + Vec3::new(x0 + s * (n as f32 * PX / 2.0 + 0.03), h / 2.0, 0.0), Vec3::new(0.10, h, 0.96), eclairer(BOIS, 1.1)); }
        }
    }

    fn comptoir(&mut self, c: Case, o: Vec3) {
        let e = |k: i32| sort(c.0 * 3 + 2, c.1 * 3 + k, 77);
        let pareil = |d: Case| self.y_a((c.0 + d.0, c.1 + d.1), Meuble::Comptoir);
        let (ga, dr, sud) = (pareil((-1, 0)), pareil((1, 0)), pareil((0, 1)));
        let en_long = ga || dr;
        let g = &mut *self.g;
        let poli = rvb(0x9a7450);
        let (l, h, z0) = if en_long { (16, 7, -0.36) } else { (12, 10, -0.5) };
        g.nappe(o + Vec3::new(0.0, 1.02, z0), (l, h), |i, j| Some(if en_long { if j == 0 { eclairer(poli, 1.35) } else if j == h - 1 { eclairer(poli, 0.75) } else if j == 2 { eclairer(poli, 1.14) } else { poli } } else if i == 0 { eclairer(poli, 1.35) } else if i == l - 1 { eclairer(poli, 0.75) }
            else if i == 3 { eclairer(poli, 1.14) } else { poli }));
        if en_long || !sud {
            let z = z0 + h as f32 * PZ;
            g.dessin(o + Vec3::new(0.0, 0.0, z - 0.02), (l, 13), |i, j|
                Some(if j == 0 { CLAIR } else if j == 1 { SOMBRE } else if j == 12 { rvb(0x2a1b17) } else if i % 8 == 0 { SOMBRE } else if i % 8 == 1 || j == 2 { eclairer(BOIS, 1.35) } else if i % 8 == 7 || j == 11 { eclairer(BOIS, 0.75) } else { BOIS }));
        }
        let pose = |x: f32, z: f32| o + Vec3::new(x, 1.02, z);
        let v = e(1);
        if v < 0.30 { chandelle(g, pose(0.0, -0.05)); self.lampe(o + Vec3::Y * 1.5, 0.50); }
        else if v < 0.55 { g.motif(pose(-0.14, 0.0), CHOPE, ton(rvb(0xa87c4c))); g.motif(pose(0.18, 0.08), CHOPE, ton(rvb(0x8a6440))); }
        else if v < 0.75 { g.motif(pose(0.05, 0.02), CRUCHE, ton(rvb(0x5f7d8c))); }
        else if v < 0.88 { tonneau(g, pose(0.0, 0.0), 0.42, rvb(0x8c6c4c)); }
    }

    /// Le feu. Contre le mur du fond, une cheminée et son manteau ; ailleurs, un foyer ouvert au ras du sol, comme on en faisait.
    fn foyer(&mut self, c: Case, o: Vec3) {
        let forge = self.b.usage == Usage::Forge;
        let haut = self.haut;
        // Plus large que sa case, elle s'écarte du mur d'à côté au lieu d'y entrer.
        let (gauche, droite) = if forge { (1.25, 0.80) } else if self.mur_au_nord(c) { (1.04, 1.04) } else { (0.5, 0.5) };
        let (a, b) = (1.0 + gauche, self.b.zone.l as f32 - 1.0 - droite);
        let o = if a < b { o.with_x(o.x.clamp(a, b)) } else { o };
        self.lampe(o + Vec3::new(0.0, 1.1, 0.35), if forge { 2.2 } else { 1.9 });
        let adosse = self.mur_au_nord(c);
        let g = &mut *self.g;
        let froid = g.eteint;
        let braise = |i: i32, j: i32| { let s = sort(i + c.0 * 5, j + c.1, 78); if froid { eclairer(rvb(0x3a3438), 0.7 + 0.6 * s) } else if s < 0.30 { [1.0, 0.72, 0.30, 4.4] } else if s < 0.62 { [1.0, 0.36, 0.10, 4.2] } else { rvb(0x3a1a16) } };
        if forge {
            // Une table de briques, un lit de charbons, et le soufflet à côté.
            g.en(Peau::Moellons).boite(o + Vec3::Y * 0.40, Vec3::new(1.30, 0.80, 0.94), rvb(0x8a5a48)); g.en(Peau::Unie);
            g.nappe(o + Vec3::new(0.0, 0.815, -0.44), (20, 9), |i, j| { let r = ((i as f32 - 9.5) / 8.0).hypot((j as f32 - 4.0) / 3.6); Some(if r < 1.0 { braise(i, j) } else if j == 0 || i == 0 { rvb(0xb0806a) } else { rvb(0x7a4e40) }) });
            g.flamme(o + Vec3::new(-0.05, 0.84, -0.10), (13, 12), false); g.flamme(o + Vec3::new(0.24, 0.84, 0.04), (8, 8), false);
            g.boite(o + Vec3::new(-0.98, 0.52, 0.10), Vec3::new(0.50, 0.16, 0.42), BOIS); g.boite(o + Vec3::new(-0.98, 0.68, 0.10), Vec3::new(0.46, 0.18, 0.38), rvb(0x7a3f2c)); g.boite(o + Vec3::new(-0.98, 0.82, 0.10), Vec3::new(0.50, 0.08, 0.42), CLAIR);
            g.boite(o + Vec3::new(-0.70, 0.66, 0.10), Vec3::new(0.16, 0.08, 0.08), FER);
            if adosse { hotte(g, o, haut, 0.78, 1.72, rvb(0x7b7577)); }
        } else if adosse {
            for s in [-1.0, 1.0] { g.en(Peau::Moellons).boite(o + Vec3::new(s * 0.80, 0.66, -0.22), Vec3::new(0.28, 1.32, 0.56), PIERRE); }
            g.boite(o + Vec3::new(0.0, 0.06, -0.02), Vec3::new(1.90, 0.12, 0.96), eclairer(PIERRE, 0.80)); g.en(Peau::Unie);
            // La gueule, noire de suie, rougie d'en bas.
            g.dessin(o + Vec3::new(0.0, 0.12, -0.46), (21, 16), |i, j| { let d = (i as f32 - 10.0).hypot((j as f32 - 17.0) * 1.1); Some(if d < 6.0 { rvb(0x8a3a20) } else if d < 9.0 { rvb(0x4d2219) } else if (i + (j / 3) * 3) % 7 == 0 || j % 3 == 2 { rvb(0x1a1115) } else { rvb(0x2a1b1c) }) });
            buches(g, o + Vec3::new(0.0, 0.12, 0.02), braise);
            g.flamme(o + Vec3::new(0.02, 0.22, 0.02), (15, 15), false); g.flamme(o + Vec3::new(-0.26, 0.20, 0.08), (8, 9), false); g.flamme(o + Vec3::new(0.30, 0.20, 0.10), (7, 8), false);
            if self.b.usage != Usage::Manoir { g.plaque(o + Vec3::new(0.0, 1.10, 0.0), Vec3::new(PX, 0.42, 0.03), FER); g.motif(o + Vec3::new(0.0, 0.62, 0.06), CHAUDRON, ton(FER)); }
            // Le manteau, et ce qu'on y pose.
            let bois = self.b.usage != Usage::Manoir;
            g.boite(o + Vec3::new(0.0, 1.42, -0.18), Vec3::new(2.06, 0.22, 0.66), if bois { CLAIR } else { rvb(0xa8a0a4) });
            g.plaque(o + Vec3::new(0.0, 1.35, 0.13), Vec3::new(2.0, 0.07, 0.08), if bois { BOIS } else { PIERRE });
            hotte(g, o, haut, 1.53, 1.62, if self.b.usage == Usage::Manoir { rvb(0x8b8691) } else { rvb(0xb59570) });
            g.motif(o + Vec3::new(-0.72, 1.53, 0.06), CRUCHE, ton(rvb(0x5f7d8c))); g.motif(o + Vec3::new(0.74, 1.53, 0.06), JARRE, ton(rvb(0xb0603c)));
            chandelle(g, o + Vec3::new(0.46, 1.53, 0.08));
            if self.b.usage == Usage::Manoir { g.motif(o + Vec3::new(0.0, 1.95, 0.0), FLEUR, ton(OR)); }
        } else {
            // Un cercle de pierres noircies, des bûches, et de quoi pendre la marmite.
            g.nappe(o + Vec3::new(0.0, 0.03, -0.44), (17, 9), |i, j| { let r = ((i as f32 - 8.0) / 8.0).hypot((j as f32 - 4.0) / 4.0); (r < 1.0).then(|| if r < 0.72 { braise(i, j) } else { rvb(0x2a2126) }) });
            for k in 0..11 { let a = k as f32 / 11.0 * TAU; flore::roche(g, o + Vec3::new(a.sin() * 0.56, 0.0, a.cos() * 0.50), 0.13 + 0.05 * sort(k, c.0, 79), k * 3 + c.1, false, Some(eclairer(PIERRE, 0.70 + 0.35 * sort(k, c.1, 80)))); }
            buches(g, o + Vec3::new(0.0, 0.05, 0.02), braise);
            g.flamme(o + Vec3::new(0.0, 0.14, 0.02), (14, 15), false); g.flamme(o + Vec3::new(-0.20, 0.12, 0.10), (8, 9), false); g.flamme(o + Vec3::new(0.22, 0.12, 0.08), (7, 10), false);
            if self.b.usage == Usage::Taverne {
                // Une broche, et ce qui rôtit dessus.
                for s in [-1.0, 1.0] { g.motif(o + Vec3::new(s * 0.66, 0.0, 0.0), &["f.f", ".f.", ".f.", ".d.", ".f.", ".d.", ".f.", ".d.", ".f.", ".d.", ".d."], ton(FER)); }
                g.plaque(o + Vec3::new(0.0, 0.82, 0.0), Vec3::new(1.50, 0.06, 0.05), rvb(0x8f97a8)); g.motif(o + Vec3::new(0.0, 0.66, 0.05), &["...oooo....", ".oXXXXXXo..", "oXXXXXXXXXx", ".xXXxXXxxx.", "..x....x..."], ton(rvb(0xa9643a)));
            } else {
                for (x, z) in [(-0.52f32, 0.30f32), (0.52, 0.30), (0.0, -0.52)] {
                    let (a, b) = (o + Vec3::new(x, 0.0, z), o + Vec3::new(x * 0.06, 1.52, z * 0.06)); let d = b - a; g.sous(a, Quat::from_rotation_arc(Vec3::Y, d.normalize()), |g| g.fut(Vec3::ZERO, 0.035, 0.03, d.length(), 5, rvb(0x4a3a34)));
                }
                g.plaque(o + Vec3::new(0.0, 1.22, 0.02), Vec3::new(PX, 0.50, 0.03), FER); g.motif(o + Vec3::new(0.0, 0.58, 0.10), CHAUDRON, ton(FER));
            }
        }
    }

    fn etabli(&mut self, c: Case, o: Vec3) {
        let e = |k: i32| sort(c.0 * 3, c.1 * 7 + k, 82);
        let peche = self.b.usage == Usage::Port;
        let g = &mut *self.g;
        g.nappe(o + Vec3::new(0.0, 0.015, -0.42), (15, 9), |_, _| Some(rvb(0x2a1b17)));
        g.nappe(o + Vec3::new(0.0, 0.84, -0.46), (16, 9), |i, j| Some(if j == 0 || i == 0 { eclairer(CLAIR, 1.3) } else if j % 4 == 3 { eclairer(CLAIR, 0.7) } else if sort(i / 2 + c.0, j + c.1, 83) > 0.86 { eclairer(CLAIR, 0.78) } else { CLAIR }));
        g.dessin(o + Vec3::new(0.0, 0.84 - 4.0 * PY, 9.0 * PZ - 0.46), (16, 4), |i, j| Some(if j == 0 { BOIS } else if j == 3 || i == 7 || i == 8 { SOMBRE } else if (i == 4 || i == 11) && j == 2 { rvb(0x9aa0ae) } else { eclairer(BOIS, 1.2) }));
        for x in [-0.42, 0.42] { g.plaque(o + Vec3::new(x, 0.32, 0.36), Vec3::new(0.13, 0.64, 0.06), BOIS); }
        g.plaque(o + Vec3::new(0.0, 0.22, 0.30), Vec3::new(0.80, 0.06, 0.50), SOMBRE);
        let pose = |x: f32, z: f32| o + Vec3::new(x, 0.845, z);
        if peche { g.nappe(pose(-0.05, -0.10), (9, 3), |i, j| if j == 1 { Some(if i == 1 { rvb(0x17121a) } else if i < 7 { rvb(0xb8c4cc) } else { rvb(0x8a96a2) }) } else if (1..6).contains(&i) || i == 8 { Some(rvb(0x8a96a2)) } else { None }); return; }
        if e(1) < 0.5 { g.nappe(pose(-0.04, -0.12), (11, 2), |i, j| Some(if i < 2 { BOIS } else if j == 0 { rvb(0xd2d8e0) } else { rvb(0x8f97a8) })); g.motif(pose(0.28, 0.12), JARRE, ton(rvb(0x8a6a4a))); }
        else { g.motif(pose(-0.20, 0.0), &["..b...", ".bBb..", "bbbbbb", "BBBBBB"], ton(CLAIR)); g.nappe(pose(0.20, 0.10), (5, 3), |i, j| ((i * 2 + j) % 3 != 0).then_some(rvb(0xe8cc98))); }
        if self.b.usage == Usage::Forge { g.motif(pose(0.10, 0.20), &["FfffffffF.", ".dddddddfb"], ton(FER)); }
        if e(2) > 0.55 { chandelle(g, pose(0.38, -0.18)); self.lampe(o + Vec3::Y * 1.4, 0.45); }
    }

    fn autel(&mut self, o: Vec3) {
        let g = &mut *self.g;
        let dos = self.p.vers.1 > 0;
        g.en(Peau::Taillee).boite(o + Vec3::new(0.0, 0.07, 0.10), Vec3::new(2.7, 0.14, 1.36), rvb(0xb8ad9a)); g.en(Peau::Unie);
        g.nappe(o + Vec3::new(0.0, 1.04, -0.40), (28, 8), |i, j| Some(if j == 0 || i == 0 { rvb(0xfaf2de) } else if j == 7 { OR } else if (i + j) % 9 == 0 { eclairer(LIN, 0.86) } else { LIN }));
        g.dessin(o + Vec3::new(0.0, 0.14, 8.0 * PZ - 0.40), (28, 12), |i, j| Some(
            if j == 0 { OR } else if dos || !(7..21).contains(&i) { if j < 9 { match i % 5 { 0 => rvb(0xf4ecd8), 4 => rvb(0xa3967f), _ => rvb(0xd6cab2) } } else if j == 9 { OR } else { rvb(0x8a8274) } }
            else if i == 7 || i == 20 || j == 10 { OR } else if j == 11 { rvb(0x8a8274) } else if (13..15).contains(&i) && (2..10).contains(&j) || (11..17).contains(&i) && (4..6).contains(&j) { OR } else if i % 4 == 0 { eclairer(POURPRE, 0.76) } else { POURPRE }));
        let pose = |x: f32, z: f32| o + Vec3::new(x, 1.045, z);
        g.motif(pose(0.0, -0.20), CRUCIFIX, ton(OR));
        for x in [-0.70, -0.44, 0.44, 0.70] { g.motif(pose(x, -0.14), &[".w.", ".w.", ".W.", ".j.", "jJj"], ton(OR)); g.flamme(pose(x, -0.14) + Vec3::Y * 5.0 * PY, (3, 6), false); }
        g.nappe(pose(0.0, 0.08), (7, 3), |i, _| Some(if i == 3 { rvb(0xb9ad98) } else { rvb(0xf4ecd8) }));
        g.motif(pose(0.32, 0.16), COUPE, ton(OR));
        self.lampe(o + Vec3::new(0.0, 1.7, 0.3), 1.45);
        // Au-dessus, la rose : elle éclaire le chœur.
        if self.p.vers == (0, -1) { batiments::rosace(self.g, Vec3::new(o.x, 1.76, 1.05), 23, JOUR); }
    }

    fn trone(&mut self, o: Vec3) {
        let (dx, dz) = self.p.vers;
        let velours = meler(self.maison, POURPRE, 0.45);
        let g = &mut *self.g;
        // Deux marches, sous un tapis.
        g.en(Peau::Taillee).boite(o + Vec3::new(0.0, 0.05, 0.05), Vec3::new(1.9, 0.10, 1.5), rvb(0xa39ca4)); g.en(Peau::Unie);
        let panneau = |g: &mut Glaise, z: f32, face: bool| g.dessin(o + Vec3::new(0.0, 0.10, z), (15, 27), |i, j| {
            let x = (i - 7).abs();
            if j < 4 { return if x == 7 && j > 0 { Some(OR) } else if x * 2 <= j * 3 && j > 0 || x == 0 { Some(if x == 0 { rvb(0xf4d98a) } else { OR }) } else { None }; }
            Some(if x == 7 { if i == 0 { rvb(0xf0c96a) } else { rvb(0xa87a30) } } else if x == 6 { rvb(0x5a3a24) } else if !face { if i % 4 == 0 { SOMBRE } else { BOIS } } else if (i + j) % 6 == 0 && (i - j).rem_euclid(6) == 0 { OR } else if (i + j) % 6 == 0
                || (i - j).rem_euclid(6) == 0 { eclairer(velours, 0.72) } else { velours })
        });
        let assise = |g: &mut Glaise| {
            g.boite(o + Vec3::new(0.0, 0.34, 0.06), Vec3::new(0.82, 0.48, 0.66), rvb(0x6a4428)); g.boite(o + Vec3::new(0.0, 0.62, 0.08), Vec3::new(0.66, 0.12, 0.60), velours);
            if dx == 0 { for s in [-1.0, 1.0] { g.boite(o + Vec3::new(s * 0.42, 0.62, 0.06), Vec3::new(0.12, 0.44, 0.64), rvb(0x7a5230)); g.boite(o + Vec3::new(s * 0.42, 0.88, 0.10), Vec3::new(0.16, 0.10, 0.70), OR); } }
        };
        if dz != 0 { let z = if dz < 0 { -0.30 } else { 0.42 }; assise(g); panneau(g, z, dz < 0); }
        else {
            assise(g); let x = 0.40 * dx as f32; g.boite(o + Vec3::new(x, 1.05, 0.06), Vec3::new(0.14, 1.9, 0.78), rvb(0x6a4428)); g.boite(o + Vec3::new(x, 2.04, 0.06), Vec3::new(0.18, 0.12, 0.84), OR); g.boite(o + Vec3::new(x - 0.09 * dx as f32, 1.15, 0.06), Vec3::new(0.06, 1.3, 0.62), velours);
        }
    }

    /// Une dalle, un gisant, son épée sur le ventre.
    fn tombe(&mut self, o: Vec3) {
        let g = &mut *self.g;
        g.en(Peau::Taillee).boite(o + Vec3::new(0.0, 0.20, 0.30), Vec3::new(1.62, 0.40, 2.10), eclairer(PIERRE, 0.80)); g.en(Peau::Unie);
        const CORPS: &[&str] = &["......ooo......", ".....oXXXx.....", ".....oXXXx.....", "......xxx......", "....oXXdXXx....", "...oXXddXXXx...", "...oX.dFd.Xx...", "...oXxxFxxXx...", "....XXdFdXx....", "....oXXFXXx....", "....oXXFXXx....", "....oXXFXXx....", ".....oXdXx.....", ".....oXxXx.....",
            ".....oXxXx.....", "......X.X......"];
        g.nappe(o + Vec3::new(0.0, 0.41, -0.70), (24, 19), |i, j| Some(if i == 0 || j == 0 { eclairer(PIERRE, 1.25) } else if i == 23 || j == 18 { eclairer(PIERRE, 0.62) } else if i == 1 || j == 1 || i == 22 || j == 17 { eclairer(PIERRE, 0.78) } else {
            match CORPS.get(j as usize - 1).and_then(|l| l.as_bytes().get((i as usize).wrapping_sub(4))) { Some(b'.') | None => if sort(i / 2, j, 84) > 0.84 { rvb(0x6a7a52) } else { PIERRE }, Some(&k) => ton(rvb(0xa79f98))(k as char) }
        }));
    }
}

/// Une hotte qui se resserre en montant, jusqu'en haut du mur.
fn hotte(g: &mut Glaise, o: Vec3, haut: f32, bas: f32, large: f32, c: Teinte) {
    let (z0, z1) = (o.z + 0.05, 1.10);
    let v = |x: f32, y: f32, z: f32| Vec3::new(o.x + x, y, z);
    let (w0, w1) = (large / 2.0, large * 0.30);
    g.en(Peau::Taillee).quad(v(-w0, bas, z0), v(w0, bas, z0), v(w1, haut, z1), v(-w1, haut, z1), c);
    g.en(Peau::Unie).quad(v(-w0, bas, z0 + 0.01), v(w0, bas, z0 + 0.01), v(w0, bas + 0.08, z0), v(-w0, bas + 0.08, z0), eclairer(c, 0.66));
    g.quad(v(-w1, haut, 0.25), v(-w1, haut, z1), v(w1, haut, z1), v(w1, haut, 0.25), TRANCHE);
}
/// Trois bûches qui se croisent, et la braise dessous.
fn buches(g: &mut Glaise, o: Vec3, braise: impl Fn(i32, i32) -> Teinte) {
    g.nappe(o + Vec3::new(0.0, 0.02, -0.20), (13, 5), |i, j| Some(braise(i, j)));
    for (a, y) in [(0.35f32, 0.05), (-0.40, 0.08), (1.45, 0.12)] { g.sous(o + Vec3::Y * y, Quat::from_rotation_y(a) * Quat::from_rotation_z(FRAC_PI_2), |g| { g.fut(Vec3::Y * -0.36, 0.065, 0.06, 0.72, 6, rvb(0x4a2c20)); g.fut(Vec3::Y * 0.35, 0.05, 0.05, 0.02, 6, rvb(0xc08a50)); }); }
}
/// Une chandelle dans son bougeoir.
fn chandelle(g: &mut Glaise, o: Vec3) {
    g.motif(o, &[".w.", ".w.", ".W.", "JjJ"], ton(OR));
    g.flamme(o + Vec3::Y * 4.0 * PY, (3, 6), false);
}
/// Une fenêtre vue du dedans : c'est elle qui est claire.
fn vitre(g: &mut Glaise, ou: Vec3, (l, h): (i32, i32), cadre: Teinte, noble: bool) {
    let ciel = [[0.70, 0.84, 1.0, JOUR], [0.86, 0.94, 1.0, JOUR], [0.55, 0.70, 0.90, JOUR]];
    g.dessin(ou, (l, h), |i, j| {
        let (mi, mj) = (l / 2, if noble { h * 2 / 5 } else { h / 2 });
        Some(if i == 0 || j == 0 { eclairer(cadre, 0.70) } else if i == l - 1 || j == h - 1 { eclairer(cadre, 1.35) } else if i == 1 || j == 1 || i == l - 2 || i == mi || j == mj { cadre }
            else if noble && ((i + j) % 4 == 0 || (i - j).rem_euclid(4) == 0) { ciel[2] } else if (i + 2 * j) % 9 < 2 { ciel[1] } else { ciel[0] })
    });
    g.plaque(ou + Vec3::new(0.0, -PY / 2.0, 0.06), Vec3::new(l as f32 * PX + 0.16, PY * 1.4, 0.18), eclairer(cadre, 1.45));
}
/// Un long tapis bordé, avec ses franges aux deux bouts.
fn tapis(g: &mut Glaise, ou: Vec3, (l, h): (i32, i32), c: Teinte, debout: bool) {
    g.nappe(ou, (l, h), |i, j| {
        let (u, v, bout) = if debout { (i, j, h) } else { (j, i, l) };
        let large = if debout { l } else { h };
        let bord = u.min(large - 1 - u);
        if v == 0 || v == bout - 1 { return (u % 2 == 0).then_some(OR); }
        Some(match bord { 0 => eclairer(c, 0.62), 1 => OR, 2 => eclairer(c, 0.80), _ => { let d = (u - large / 2).abs() + (v % 14 - 7).abs(); if d == 5 { eclairer(OR, 0.80) } else if d < 2 { eclairer(c, 1.40) } else if (u + v) % 2 == 0 { c } else { eclairer(c, 0.92) } } })
    });
}
/// Un rond de laine tressée, une couleur par tour.
fn tresse(g: &mut Glaise, ou: Vec3, l: i32, c: Teinte) {
    let h = l * 3 / 5;
    g.nappe(ou - Vec3::Z * h as f32 * PZ / 2.0, (l * 2, h), |i, j| {
        let r = ((i as f32 + 0.5) / l as f32 - 1.0).hypot((j as f32 + 0.5) * 2.0 / h as f32 - 1.0);
        if r > 1.0 { return None; }
        let tour = (r * 5.0) as usize;
        Some(eclairer([rvb(0xd8c49c), c, meler(c, LIN, 0.55), eclairer(c, 0.72), rvb(0xcbb48a)][tour.min(4)], if (i + j) % 3 == 0 { 0.86 } else { 1.0 }))
    });
}
fn coffre(g: &mut Glaise, o: Vec3, devant: bool) {
    g.nappe(o + Vec3::new(0.0, 0.62, -0.30), (15, 6), |i, j| Some(if matches!(i, 3 | 4 | 10 | 11) { if j < 2 { rvb(0x9aa0ae) } else { FER } } else if j == 1 || j == 2 { eclairer(CLAIR, 1.25) } else if j == 5 { eclairer(CLAIR, 0.72) } else { CLAIR }));
    g.dessin(o + Vec3::new(0.0, 0.0, 6.0 * PZ - 0.30), (15, 8), |i, j| Some(
        if devant && (6..9).contains(&i) && (2..5).contains(&j) { if i == 7 && j == 3 { rvb(0x2a1a17) } else { OR } } else if matches!(i, 3 | 4 | 10 | 11) { if i % 7 == 3 { rvb(0x8f97a8) } else { FER } } else if j < 2 { eclairer(CLAIR, 0.86) } else if j == 2 { SOMBRE }
            else if i == 0 { eclairer(BOIS, 1.3) } else if j == 7 { eclairer(BOIS, 0.6) } else if j == 5 { eclairer(BOIS, 0.8) } else { BOIS }));
}
fn tonneau(g: &mut Glaise, o: Vec3, k: f32, c: Teinte) {
    g.en(Peau::BoisDebout).fut(o, 0.33 * k, 0.42 * k, 0.45 * k, 12, eclairer(c, 0.92)); g.fut(o + Vec3::Y * 0.45 * k, 0.42 * k, 0.33 * k, 0.45 * k, 12, c); g.en(Peau::Unie);
    for (y, r) in [(0.13, 0.375), (0.40, 0.425), (0.70, 0.385)] { g.fut(o + Vec3::Y * y * k, r * k, r * k, 0.08 * k, 12, FER); }
    g.fut(o + Vec3::Y * 0.885 * k, 0.30 * k, 0.30 * k, 0.02, 12, eclairer(c, 1.25));
}
/// Du grain en sacs, dont un ouvert.
fn sacs(g: &mut Glaise, o: Vec3, graine: i32) {
    for (k, (x, y, z)) in [(-0.22, 0.0, -0.12), (0.24, 0.0, 0.02), (-0.02, 0.0, 0.26), (0.0, 0.42, -0.04)].into_iter().enumerate() {
        batiments::sac(g, o + Vec3::new(x, y, z), batiments::jute(graine + k as i32), k == 2);
    }
}
fn caisses(g: &mut Glaise, o: Vec3, graine: i32) {
    let n = if sort(graine, 1, 86) > 0.5 { 2 } else { 1 };
    for k in 0..n {
        let (y, l) = (0.68 * k as f32, 14 - 3 * k);
        let x = 0.10 * k as f32;
        g.nappe(o + Vec3::new(x, y + 8.0 * PY, -0.36), (l, 7), |i, j| Some(if j == 0 || i == 0 { eclairer(CLAIR, 1.3) } else if j == 6 || i == l - 1 { eclairer(CLAIR, 0.8) } else if j % 3 == 0 { eclairer(CLAIR, 0.66) } else { CLAIR }));
        g.dessin(o + Vec3::new(x, y, 7.0 * PZ - 0.36), (l, 8), |i, j| Some(if i == 0 || j == 0 { CLAIR } else if i == l - 1 || j == 7 { SOMBRE } else if i == 1 || i == l - 2 || (i - j - 2).abs() < 1 { eclairer(BOIS, 1.4) } else if j % 3 == 0 { SOMBRE } else { BOIS }));
    }
}

/// Ce qui reste d'une maison brûlée : un pied de mur noirci, des poteaux, l'âtre debout tout seul, des poutres en travers de la cendre, et l'herbe roussie autour.
pub fn calciner(plan: &Plan, n: usize, saison: Saison) -> Glaise {
    let b = &plan.batiments[n];
    let z = b.zone;
    let o = lieu(z.x as f32, z.y as f32);
    let mut s = Bati::default();
    if let Some(p) = &b.piece {
        s.bas.eteint = true;
        let mut v = Salle { g: &mut s.bas, rais: &mut s.rais, lampes: &mut s.lampes, plan, b, p, maison: LIN, o, l: z.l as f32, h: z.h as f32, haut: hauteur(b.usage), graine: z.x * 7 + z.y * 13 };
        v.g.aller(o, Quat::IDENTITY);
        for &(c, m) in &p.meubles { v.meuble(c, m); }
        s.bas.noircir();
        for &(c, _) in p.meubles.iter().filter(|m| m.1 == Meuble::Foyer) {
            let m = Vec3::new((c.0 - z.x) as f32 + 0.5, 0.0, (c.1 - z.y) as f32 + 0.05);
            s.bas.en(Peau::Moellons).boite(m + Vec3::Y * 1.47, Vec3::new(0.92, 2.94, 0.62), rvb(0x6a6166));
            s.bas.en(Peau::Unie).boite(m + Vec3::new(-0.22, 3.03, 0.0), Vec3::new(0.44, 0.18, 0.60), rvb(0x4b454c));
        }
    }
    let mut g = s.bas;
    g.aller(Vec3::ZERO, Quat::IDENTITY);
    for c in cases(z).filter(|&c| plan.sol(c) == Sol::Mur) { ruine(&mut g, plan, c, saison, Reste::Cendre); }
    // La cendre sur le plancher, et la terre cuite à un pas des murs.
    let (l, h, marge) = (z.l as f32, z.h as f32, 1.4);
    let (i0, j0) = ((o.x / PX) as i32, (o.z / PZ) as i32);
    g.aller(o, Quat::IDENTITY).nappe(Vec3::new(l / 2.0, 0.02, -marge), (((l + 2.0 * marge) / PX) as i32, ((h + 2.0 * marge) / PZ) as i32), |i, j| {
        let (x, y) = ((i as f32 + 0.5) * PX - marge, (j as f32 + 0.5) * PZ - marge);
        let (u, v) = (o.x + x + 300.0, o.z + y + 300.0);
        let k = terre::bruit(u, v * 1.3, 1.5) * 0.58 + terre::bruit(u, v * 1.6, 0.45) * 0.30 + sort(i0 + i, j0 + j, 83) * 0.12;
        let dehors = (0.3 - x).max(x - l + 0.3).max(0.3 - y).max(y - h + 0.3).max(0.0);
        if dehors > 0.0 {
            let cuit = 1.0 - dehors / (marge + 0.3) + (k - 0.5) * 0.9;
            return if cuit < 0.52 || saison.neige && k > 0.42 { None } else { Some(rvb(if cuit < 0.66 { 0x4d3d2b } else if cuit < 0.86 { 0x362b26 } else { 0x211c20 })) };
        }
        if saison.neige && k > 0.52 { return Some(if k > 0.66 { rvb(0xc4d6ea) } else { rvb(0x9fb5d6) }); }
        // Quelques lames ont tenu ; le reste est de la suie, et de la cendre par tas.
        Some(if k < 0.36 { if (j0 + j).rem_euclid(4) == 3 { rvb(0x1b1619) } else { rvb(0x4d3a2d) } } else if k < 0.50 { rvb(0x241e23) } else if k < 0.59 { rvb(0x3a3337) } else if k < 0.68 { rvb(0x625b5f) } else { rvb(0x8c8588) })
    });
    for (k, (x, y, tour, long)) in [(-0.22, 0.10, 0.5, 0.80), (0.15, -0.18, -0.9, 0.65), (0.24, 0.20, 1.9, 0.60), (-0.10, -0.28, 0.1, 0.75), (-0.30, -0.05, 1.3, 0.50), (0.05, 0.24, -0.35, 0.55), (0.30, -0.02, 0.8, 0.45)].into_iter().enumerate() {
        let (gros, long) = (if k < 4 { 0.24 } else { 0.13 }, (l - 2.0).min(h - 2.0) * long);
        g.aller(o + Vec3::new(l * (0.5 + 0.8 * x), 0.30 + 0.05 * k as f32, h * (0.5 + 0.8 * y)), Quat::from_rotation_y(tour) * Quat::from_rotation_z(0.18 - 0.07 * k as f32));
        g.boite(Vec3::ZERO, Vec3::new(long, gros, gros), rvb(0x2c2426));
        // Le bois brûlé se fend en écailles, et la cendre reste dessus.
        g.boite(Vec3::new(long * 0.10, gros / 2.0, 0.0), Vec3::new(long * 0.42, 0.02, gros * 0.9), rvb(if saison.neige { 0xc4d6ea } else { 0x6e676b }));
    }
    g
}

/// Ce dont un mur tombé est le reste.
#[derive(Clone, Copy, PartialEq)]
enum Reste { Fort, Maison, Cendre }
/// Un mur tombé : ce qu'il en reste, la mousse, la neige ou la cendre qui le prend, et les pierres à son pied. Il descend par assises, et les angles tiennent les derniers. D'une maison, il reste aussi des poteaux.
fn ruine(g: &mut Glaise, plan: &Plan, (x, y): Case, saison: Saison, reste: Reste) {
    const ASSISE: f32 = 0.42;
    let mur = |a: i32, b: i32| plan.sol((x + a, y + b)) == Sol::Mur;
    let (en_long, en_travers) = (mur(-1, 0) || mur(1, 0), mur(0, -1) || mur(0, 1));
    let (angle, debout) = (en_long && en_travers, en_travers && !en_long);
    let o = lieu(x as f32 + 0.5, y as f32 + 0.5);
    let brule = reste == Reste::Cendre;
    let c = rvb(if brule { 0x595054 } else { 0x857f7c });
    let couverte = if saison.neige { [rvb(0x9fb5d6), rvb(0xc4d6ea), rvb(0xdfeaf5)] } else if brule { [rvb(0x2a2429), rvb(0x443c41), rvb(0x7d7679)] } else { [rvb(0x43603a), rvb(0x5f7c3f), rvb(0x82984a)] };
    // Ce qui s'est posé sur une pierre, et qui déborde devant : par touches, jamais jusqu'au bord partout.
    let coiffer = |g: &mut Glaise, m: Vec3, l: f32, p: f32, prise: f32| {
        let (a, b) = ((l / PX).round() as i32, (p / PZ).round() as i32);
        let la = |i: i32, j: i32| ((m.x / PX) as i32 + i, (m.z / PZ) as i32 + j);
        let tient = |i: i32, j: i32| { let q = la(i, j); prise + 0.70 * (terre::bruit(q.0 as f32, q.1 as f32 * 1.4, 4.5) - 0.5) + 0.14 * (sort(q.0, q.1, 78) - 0.5) - if i == 0 || i == a - 1 { 0.05 } else { 0.0 } > 0.5 };
        let teinte = |i: i32, j: i32| { let q = la(i, j); let k = terre::bruit(q.0 as f32 + 9.0, q.1 as f32 * 1.5, 4.0); couverte[if k > 0.60 { 2 } else if k > 0.26 { 1 } else { 0 }] };
        g.nappe(m + Vec3::new(0.0, 0.006, -p / 2.0), (a, b), |i, j| tient(i, j).then(|| teinte(i, j)));
        g.dessin(m + Vec3::new(0.0, -3.0 * PY, p / 2.0 + 0.006), (a, 3), |i, j| (tient(i, b - 1) && sort(la(i, 0).0, la(0, b).1, 79) * 3.4 > j as f32 + 0.6).then(|| if j == 0 { couverte[1] } else { couverte[0] }));
    };
    for k in 0..2 {
        let e = |i: i32| sort(x * 2 + k, y * 2 + k, 87 + i);
        let m = o + if debout { Vec3::Z } else { Vec3::X } * (k as f32 * 0.5 - 0.25);
        let (l, p) = if debout { (0.92, 0.5) } else { (0.5, 0.92) };
        let tient = terre::bruit(m.x + 40.0, m.z + 7.0, 2.6) * 0.72 + e(0) * 0.28 + if angle { 0.26 } else { 0.0 };
        let h = ASSISE * (1.0 + (tient * tient * if brule { 2.2 } else { 5.0 }).floor()).min(5.0);
        let prise = if saison.neige { 0.86 } else { 0.16 + 0.62 * terre::bruit(m.x + 3.0, m.z, 1.9) };
        g.en(Peau::Moellons).boite(m + Vec3::Y * h / 2.0, Vec3::new(l, h, p), c);
        g.en(Peau::Unie);
        coiffer(g, m + Vec3::Y * h, l, p, prise);
        // La dernière assise s'est descellée : il n'en tient plus que quelques pierres.
        for b in 0..if debout { 1 } else { 2 } {
            let r = |i: i32| sort(x * 4 + k * 2 + b, y, 110 + i);
            if r(0) < 0.40 { continue; }
            let t = Vec3::new((0.26 + 0.24 * r(1)).min(l), (2.0 + (2.99 * r(2)).floor()) * PY, p * if debout { 0.9 } else { 0.40 + 0.10 * r(3) });
            let ou = m + Vec3::new((r(5) - 0.5) * (l - t.x), h, if debout { 0.0 } else { (b as f32 - 0.5) * (p - t.z) });
            g.plaque(ou + Vec3::Y * t.y / 2.0, t, eclairer(c, 0.92 + 0.24 * r(4)));
            coiffer(g, ou + Vec3::Y * t.y, t.x, t.z, prise);
        }
        if !brule && !debout && e(3) > 0.70 && h > 0.8 { batiments::lierre(g, m + Vec3::new(0.0, 0.0, 0.48), (9, (h / PY) as i32), saison, x * 3 + y + k); }
        let tombe = 0.66 + 0.4 * e(6);
        if e(4) > 0.45 { flore::roche(g, m + if debout { Vec3::new(if e(5) > 0.5 { tombe } else { -tombe }, 0.0, 0.0) } else { Vec3::new(0.3 * (e(5) - 0.5), 0.0, tombe) }, 0.15 + 0.14 * e(7), x * 5 + y + k, !saison.neige && !brule, Some(c)); }
        if reste != Reste::Fort && k == 0 && (angle || (x + y) % if brule { 2 } else { 3 } == 0) {
            // Un poteau noirci par la pluie ou par le feu, cassé où il a pu.
            let haut = h + 0.35 + 1.25 * e(8) * if brule { 1.0 } else { e(8) };
            g.sous(m + Vec3::new(0.25, 0.0, 0.0), Quat::from_rotation_z(0.16 * (e(9) - 0.5)), |g| {
                g.en(Peau::BoisDebout).boite(Vec3::Y * haut / 2.0, Vec3::new(0.19, haut, 0.19), rvb(if brule { 0x2c2427 } else { 0x5b4a40 }));
                g.en(Peau::Unie).boite(Vec3::new(if e(9) > 0.5 { 0.05 } else { -0.05 }, haut + 0.08, 0.0), Vec3::new(0.09, 0.18, 0.12), rvb(if brule { 0x4a4046 } else { 0x7a6552 }));
            });
        }
    }
}
