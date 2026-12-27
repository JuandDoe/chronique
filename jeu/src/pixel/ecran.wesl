// Du petit tableau à l'écran : reflets, contours, brume, pluie, puis la palette, pixel par pixel.
import bevy_sprite_render::mesh2d::vertex_output::VertexOutput;

struct Reglages {
    // Largeur et hauteur du petit tableau, mètres par pixel, temps.
    taille: vec4<f32>,
    // Le milieu de la vue dans le plan de l'écran, puis le cosinus et le sinus de l'inclinaison.
    vue: vec4<f32>,
    // Nuit, brouillard, pluie, neige qui tombe.
    ciel: vec4<f32>,
    // La couleur de la brume, et la brume basse.
    brume: vec4<f32>,
    // Le malaise, rien, l'exposition, rien ; puis celui qu'on suit, au milieu du brouillard.
    etat: vec4<f32>,
    heros: vec4<f32>,
    palette: array<vec4<f32>, 64>,
}
@group(constants::MATERIAL_BIND_GROUP) @binding(0) var<uniform> r: Reglages;
@group(constants::MATERIAL_BIND_GROUP) @binding(1) var tableau: texture_2d<f32>;

fn hachage(p: vec2<f32>) -> f32 {
    var q = fract(vec3(p.xyx) * 0.1031);
    q += dot(q, q.yzx + 33.33);
    return fract((q.x + q.y) * q.z);
}
fn bruit(p: vec2<f32>) -> f32 {
    let i = floor(p);
    let f = fract(p);
    let u = f * f * (3.0 - 2.0 * f);
    return mix(mix(hachage(i), hachage(i + vec2(1.0, 0.0)), u.x), mix(hachage(i + vec2(0.0, 1.0)), hachage(i + vec2(1.0, 1.0)), u.x), u.y);
}
fn lire(p: vec2<i32>) -> vec4<f32> { return textureLoad(tableau, clamp(p, vec2(0), vec2<i32>(r.taille.xy) - 1), 0); }
const EAU: f32 = -0.35;
fn haut(a: f32) -> f32 { return select(a - 1.0, EAU, a < 0.0); }
// La hauteur du pixel dans le plan de l'écran, en mètres, vers le haut.
fn montee(y: i32) -> f32 { return r.vue.y + (r.taille.y * 0.5 - f32(y) - 0.5) * r.taille.z; }
fn travers(x: i32) -> f32 { return r.vue.x + (f32(x) + 0.5 - r.taille.x * 0.5) * r.taille.z; }
// Combien ce pixel est proche de nous.
fn proche(p: vec2<i32>, a: f32) -> f32 { return (haut(a) - montee(p.y) * r.vue.z) / r.vue.w; }

fn oklab(c: vec3<f32>) -> vec3<f32> {
    let l = pow(max(vec3(0.4122214708 * c.r + 0.5363325363 * c.g + 0.0514459929 * c.b, 0.2119034982 * c.r + 0.6806995451 * c.g + 0.1073969566 * c.b, 0.0883024619 * c.r + 0.2817188376 * c.g + 0.6299787005 * c.b), vec3(0.0)), vec3(1.0 / 3.0));
    return vec3(0.2104542553 * l.x + 0.7936177850 * l.y - 0.0040720468 * l.z, 1.9779984951 * l.x - 2.4285922050 * l.y + 0.4505937099 * l.z, 0.0259040371 * l.x + 0.7827717662 * l.y - 0.8086757660 * l.z);
}
fn depuis_oklab(c: vec3<f32>) -> vec3<f32> {
    let a = vec3(c.x + 0.3963377774 * c.y + 0.2158037573 * c.z, c.x - 0.1055613458 * c.y - 0.0638541728 * c.z, c.x - 0.0894841775 * c.y - 1.2914855480 * c.z);
    let l = a * a * a;
    return max(vec3(4.0767416621 * l.x - 3.3077115913 * l.y + 0.2309699292 * l.z, -1.2684380046 * l.x + 2.6097574011 * l.y - 0.3413193965 * l.z, -0.0041960863 * l.x - 0.7034186147 * l.y + 1.7076147010 * l.z), vec3(0.0));
}

@fragment
fn fragment(in: VertexOutput) -> @location(0) vec4<f32> {
    let p = vec2<i32>(floor(in.uv * r.taille.xy));
    let t = r.taille.w;
    let ici = lire(p);
    var c = ici.rgb;
    let fumee = ici.a > 50.0;
    let h = select(haut(ici.a), 3.0, fumee);
    let k = r.vue.z / r.vue.w;

    if ici.a < 0.0 {
        // Ce qui dépasse de l'eau plus haut dans l'image s'y mire, la tête en bas.
        let ride = i32(round(1.4 * sin(f32(p.y) * 0.9 + t * 3.0) * bruit(vec2(f32(p.y) * 0.3, t * 0.8))));
        var mire = vec3(0.0);
        var vu = 0.0;
        for (var i = 1; i < 90; i++) {
            let q = p + vec2(ride, -i);
            if q.y < 0 { break; }
            let a = lire(q);
            if a.a < 0.0 { continue; }
            let monte = f32(i) * r.taille.z / (2.0 * r.vue.z);
            if abs((a.a - 1.0 - EAU) - monte) < r.taille.z * 0.9 { mire = a.rgb; vu = 1.0; break; }
        }
        c = mix(c, mire * vec3(0.60, 0.74, 0.80), vu * 0.62);
    } else if !fumee {
        // Les contours : plus sombres là où l'on passe devant autre chose, plus clairs sur les arêtes.
        let d = proche(p, ici.a);
        let pente = r.taille.z * k;
        let g = lire(p + vec2(-1, 0)); let dr = lire(p + vec2(1, 0)); let ha = lire(p + vec2(0, -1)); let ba = lire(p + vec2(0, 1));
        let brut = vec4(proche(p + vec2(-1, 0), g.a), proche(p + vec2(1, 0), dr.a), proche(p + vec2(0, -1), ha.a), proche(p + vec2(0, 1), ba.a));
        let v = select(brut, vec4(d), vec4(g.a, dr.a, ha.a, ba.a) > vec4(50.0));
        let saut = max(max(d - v.x, d - v.y), max(d - v.z, d - v.w - pente));
        if h > 0.12 && saut > 0.55 { c *= 0.42; }
        else if h > 0.45 && saut < 0.4 {
            let arete = max(2.0 * d - v.x - v.y, 2.0 * d - v.z - v.w);
            if arete > r.taille.z * 0.75 && arete < 0.5 { c *= 1.35; }
        }
    }
    // Où l'on est dans le monde.
    let sud = (h * r.vue.z - montee(p.y)) / r.vue.w;
    let monde = vec2(travers(p.x), sud);
    // La brume du soir traîne au ras du sol, en écharpes.
    let echarpe = bruit(monde * vec2(0.07, 0.16) + vec2(t * 0.05, 0.0)) * 0.65 + bruit(monde * vec2(0.22, 0.5) + vec2(t * 0.09, 3.0)) * 0.35;
    let basse = r.brume.w * smoothstep(0.42, 0.80, echarpe) * clamp(1.0 - h / 2.4, 0.0, 1.0);
    c = mix(c, r.brume.rgb, basse * select(1.0, 0.35, ici.a < 0.0));
    let loin = length(monde - r.heros.xz);
    // Le brouillard a du relief : des bancs plus denses, qui dérivent.
    let banc = r.brume.rgb * (0.72 + 0.56 * echarpe);
    let voile = r.ciel.y * smoothstep(2.5, 15.0, loin + 5.0 * (echarpe - 0.5));
    // Il boit la couleur avant la lumière : sans cela, un toit bleu y resterait bleu vif, seule teinte de la palette à portée. Les lampes percent.
    let clarte = dot(c, vec3(0.3, 0.6, 0.1));
    c = mix(mix(c, vec3(clarte), voile * (1.0 - smoothstep(0.15, 0.5, clarte))), banc, voile);

    // Ce qui tombe du ciel.
    if r.ciel.z > 0.0 {
        let x = f32(p.x) + f32(p.y) * 0.22;
        let col = floor(x);
        let chute = f32(p.y) - floor(t * 30.0) / 30.0 * (260.0 + 120.0 * hachage(vec2(col, 1.0))) + hachage(vec2(col, 7.0)) * 400.0;
        let rang = floor(chute / 90.0);
        if hachage(vec2(col, rang)) < 0.13 * r.ciel.z && fract(chute / 90.0) < 0.09 { c = c * 0.7 + (vec3(0.16, 0.20, 0.26) + r.brume.rgb) * 0.4; }
    }
    if r.ciel.w > 0.0 {
        for (var n = 0; n < 3; n++) {
            let s = 1.0 + f32(n) * 0.5;
            let q = vec2(f32(p.x) + 14.0 * sin(t * 0.7 + f32(n)) + t * 14.0 * s, f32(p.y) - t * 24.0 * s) / (11.0 + 5.0 * f32(n));
            let o = vec2(hachage(floor(q) + f32(n) * 17.0), hachage(floor(q) + 91.0 + f32(n)));
            let e = abs(fract(q) - o) * (11.0 + 5.0 * f32(n));
            if max(e.x, e.y) < 0.75 && o.x + o.y < 0.55 + 0.6 * r.ciel.w { c = mix(c, vec3(0.80, 0.86, 0.95) * (0.35 + 0.65 * (1.0 - r.ciel.x)), 0.85); }
        }
    }

    // La pellicule : exposition, épaule douce, coins assombris.
    c *= r.etat.z;
    c = clamp(c * (2.51 * c + 0.03) / (c * (2.43 * c + 0.59) + 0.14), vec3(0.0), vec3(1.0));
    let coin = length((vec2<f32>(p) / r.taille.xy - 0.5) * vec2(1.0, 0.85));
    c *= 1.0 - 0.55 * smoothstep(0.42, 0.78, coin);
    // Sans connaissance : du rouge sombre, qui se referme.
    let lum = dot(c, vec3(0.3, 0.6, 0.1));
    c = mix(c, vec3(0.30, 0.045, 0.04) * lum * lum * (1.0 - 0.8 * smoothstep(0.15, 0.6, coin)), r.etat.x);

    // La palette : la teinte la plus proche, avec un tramage de Bayer entre deux.
    let b = vec2<u32>(p) & vec2(3u);
    let x = b.x ^ b.y;
    let trame = (f32(((x & 1u) << 3u) | ((b.y & 1u) << 2u) | ((x & 2u)) | ((b.y & 2u) >> 1u)) + 0.5) / 16.0 - 0.5;
    var lab = oklab(c);
    lab.x += trame * 0.028;
    var pres = 1e9;
    var choix = vec3(0.0);
    for (var i = 0; i < 64; i++) {
        let q = r.palette[i].xyz;
        let e = (q - lab) * vec3(1.0, 2.3, 2.3);
        let d = dot(e, e);
        if d < pres { pres = d; choix = q; }
    }
    // Un peu de la vraie teinte reste, pour que les lumières gardent leur chaleur.
    return vec4(depuis_oklab(mix(lab, choix, 0.82)), 1.0);
}
