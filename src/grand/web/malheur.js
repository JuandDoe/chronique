// Le malheur, vu dans la rue : le feu passe de toit en toit, l'eau entre par la digue, la mer se retire avant de revenir.
//
// Repères : `Malheur.suivre()` choisit ce qui arrive sous nos yeux (le film le dit ; sinon, ce qui vient de tomber sur la ville qu'on regarde). `ordre()` décide dans quel ordre les maisons sont prises : le même toute la vie de la ville, si bien qu'on rebâtit le quartier qui a brûlé et non des toits au hasard. `dessous()` peint ce qui passe sous les gens, `dessus()` ce qui passe au-dessus : la nuit et la lueur, les flammes, la fumée.
// Le registre dit combien de gens sont morts, et de quoi ; il ne dit pas par quelle maison le feu a commencé. Cela, la page l'invente, toujours pareil.

/// Ce qu'on voit pour chaque sorte d'événement.
const FLEAUX = { Incendie: "feu", Sac: "feu", Raid: "feu", DigueRompue: "eau", Vague: "vague", Tremblement: "secousse", Eruption: "cendre", DernierSort: "sort", LacSouffle: "souffle" };
/// La part des maisons, au plus, et ce qu'il en reste : des poutres noires, des pierres, ou de la boue.
const DEGATS = { Sac: [.75, 0], Incendie: [.6, 0], Raid: [.4, 0], Eruption: [.8, 0], Tremblement: [.5, 1], Vague: [.7, 2], DigueRompue: [.3, 2] };
const EN_FLAMMES = 12, CHALEUR = 128;

const CIEL_V = COMMUN + `out vec2 vF; void main() { vec2 q = vec2(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1.); vF = uFr + vec2(q.x, -q.y) * uEcran * .5 * uPx; gl_Position = vec4(q, 0., 1.); }`;
// La nuit tombe sur la ville, et le feu l'éclaire. On multiplie ce qui est déjà peint : la moitié ne change rien, un double.
const BRASIER_F = COMMUN + `uniform sampler2D uChamp; uniform vec3 uBoite; uniform float uNuit, uT; in vec2 vF; out vec4 sortie;
void main() {
  vec2 q = (vF - uBoite.xy) / uBoite.z, b = smoothstep(0., .08, q) * smoothstep(1., .92, q);
  float g = (textureLod(uChamp, q, 2.).r * .8 + textureLod(uChamp, q, 3.5).r * 1.5 + textureLod(uChamp, q, 5.).r * 1.6) * b.x * b.y * (.92 + .05 * sin(uT * 17.) + .04 * sin(uT * 29.3));
  vec3 c = mix(vec3(1.), vec3(.40, .45, .60), uNuit) + (1. - exp(-g * 2.6)) * vec3(1.35, .66, .20) * mix(.45, 1., uNuit);
  sortie = vec4(min(c, 2.) * .5, 1.);
}`;
// La fumée remonte le vent pour savoir d'où elle vient, et se tord d'autant plus qu'elle est vieille.
const FUMEE_F = COMMUN + SOL + `uniform sampler2D uChamp; uniform vec3 uBoite; uniform vec4 uFumee; uniform vec2 uVent; uniform float uT, uLong, uForce; in vec2 vF; out vec4 sortie;
float source(vec2 p, float l) { vec2 q = (p - uBoite.xy) / uBoite.z, b = smoothstep(0., .04, q) * smoothstep(1., .96, q); return textureLod(uChamp, q, l).g * b.x * b.y; }
void main() {
  vec2 v = uVent * uT * .020;
  vec2 tord = vec2(grain(vF - v, 2, 301).x, grain(vF - v, 2, 302).x) * .10 + vec2(grain(vF - v * 1.2, 4, 303).x, grain(vF - v * 1.2, 4, 304).x) * .040 + vec2(grain(vF - v * 1.3, 6, 308).x, grain(vF - v * 1.3, 6, 309).x) * .012;
  float s = 0.; for (int k = 0; k < 14; k++) { float a = (float(k) + .5) / 14.; s += source(vF - uVent * (a * a * uLong) + tord * (a * 1.5 + .10), .6 + a * 3.4) * (1. - a) * (.35 + a); }
  if (s * uForce < .002) discard;
  float n = grain(vF - v * 1.05, 3, 305).x * .45 + grain(vF - v * 1.2, 5, 306).x * .40 + (uPx < .0022 ? grain(vF - v * 1.3, 7, 307).x * .28 : 0.);
  float dens = s * uForce * max(.12, 1. + 1.5 * n), feu = textureLod(uChamp, (vF - uBoite.xy) / uBoite.z, 2.).r;
  vec3 c = uFumee.rgb * mix(1., uFumee.a, smoothstep(.2, 1.8, dens)) * (1. + .45 * n) + vec3(1., .40, .09) * min(feu * 1.3, .42);
  sortie = vec4(c, (1. - exp(-dens)) * .88);
}`;
// Chaque flamme naît quelque part sur le toit, monte, et renaît ailleurs.
const FLAMME_V = COMMUN + PLACER_ICI + `uniform float uT, uRatio; uniform vec2 uVent; layout(location=0) in vec4 aP; layout(location=1) in vec4 aT; out vec4 vC;
float h(float k) { return fract(sin(aT.w * 78.233 + k * 12.9898 + float(gl_VertexID) * 4.1414) * 43758.5453); }
void main() {
  float x = uT - aT.z, force = smoothstep(0., 1.4, x) * (1. - smoothstep(4.5, 9.5, x)); gl_Position = vec4(9.); gl_PointSize = 1.; vC = vec4(0.);
  if (force <= .02 || h(9.) > force + .12) return;
  bool vole = gl_VertexID >= 10; float vie = (vole ? 1.6 : .5) + .5 * h(1.), p = uT / vie + h(2.), u = fract(p), tour = mod(floor(p), 97.);
  vec2 r = vec2(h(3. + tour), h(5.3 + tour * 1.7)) * 2. - 1., m = aP.zw * r.x * aT.x + vec2(-aP.w, aP.z) * r.y * aT.y;
  m += uVent * u * (vole ? 70. : 5.) + vec2(sin(uT * 3. + h(6.) * 6.), -1.) * u * (vole ? 9. : 5.);
  float taille = vole ? .5 : mix(5.4, 1.1, u) * (.55 + .8 * h(7.)) * (.4 + .6 * force), pt = taille * .001 / uPx, sec = 1.5 * uRatio;
  gl_PointSize = max(pt, sec) * 2.; gl_Position = poser(aP.xy + m * .001);
  vC = vec4(mix(vec3(1., .80, .36), vec3(1., .26, .05), min(1., u * 1.3)), (1. - u) * (vole ? .9 : .62) * min(1., .35 + pt / sec));
}`;
const FLAMME_F = COMMUN + `in vec4 vC; out vec4 sortie; void main() { float d = length(gl_PointCoord - .5) * 2.; sortie = vec4(vC.rgb, vC.a * pow(max(0., 1. - d), 1.3)); }`;
// L'eau d'une digue (1), la vague (2), le dernier sort (3), le souffle d'un lac (4), la cendre (5).
const FLEAU_F = COMMUN + SOL + TERRAIN + `uniform int uQuoi; uniform float uT, uPortee, uVit, uFinit; uniform vec2 uSource, uVers; in vec2 vF; out vec4 sortie;
float flots(vec2 p, int g) { return grain(p, 2, g).x * .5 + grain(p, 4, g + 1).x * .32 + (uPx < .004 ? grain(p, 6, g + 2).x * .18 : 0.); }
// Un bruit large, pour un front qui avance d'un seul tenant.
float lent(vec2 p, int g) { return grain(p, 1, g).x * .55 + grain(p, 3, g + 1).x * .16 + grain(p, 5, g + 2).x * .035 + (uPx < .003 ? grain(p, 7, g + 3).x * .012 : 0.); }
// Des éclats : à quelle distance du bord du sien, et sa teinte.
float eclats(vec2 f, int o, int g, out float teinte) { ivec2 i; vec2 u; maille(f, o, i, u); float a = 9., b = 9.; teinte = 0.; for (int y = -1; y <= 1; y++) for (int x = -1; x <= 1; x++) { ivec2 q = i + ivec2(x, y); vec2 p = vec2(x, y) + vec2(alea(q, g), alea(q, g + 7)) - u; float d = dot(p, p); if (d < a) { b = a; a = d; teinte = alea(q, g + 13); } else if (d < b) b = d; } return (sqrt(b) - sqrt(a)) * exp2(float(-o)); }
float rides(vec2 p, vec2 v, int g) { return grain(p - v, 6, g).x * .5 + (uPx < .003 ? grain(p - v * 1.7, 8, g + 1).x * .32 : 0.) + (uPx < .0008 ? grain(p - v * 2.3, 10, g + 2).x * .25 : 0.); }
void main() {
  vec2 d = vF - uSource; float l = length(d), s = dot(d, uVers), n = flots(vF, 401), raide;
  if (uQuoi == 1) {
    // Elle s'étale depuis la brèche, d'un seul côté de la rivière, et s'amincit en s'éloignant.
    float e = lent(vF, 405), x = uT - l * (1. + .7 * e) / uVit, cote = smoothstep(-.02, .05, s + .05 * n), fond = clamp(1. - l * (1. - .6 * e) / uPortee, 0., 1.);
    if (x <= 0. || cote <= 0. || fond <= 0. || sol(vF, raide).x <= 0.) discard;
    float r = rides(vF, d / max(l, .01) * uT * .014, 411);
    vec3 c = mix(vec3(.47, .41, .29), vec3(.15, .20, .21), smoothstep(.0, .55, fond)) * (1. + .55 * r) + .16 * smoothstep(.30, .5, r);
    c = mix(c, vec3(.90, .88, .80), clamp(smoothstep(.9, 0., x) * smoothstep(-.5, .2, r) + .5 * smoothstep(.30, .52, r) * smoothstep(4., .5, x), 0., 1.));
    sortie = vec4(c, smoothstep(0., .25, x) * mix(.60, .95, smoothstep(0., .3, fond)) * cote * smoothstep(0., .07, fond)); return;
  }
  if (uQuoi == 2) {
    float z = sol(vF, raide).x, front = -2.4 + max(uT - 3.4, 0.) * uVit, x = front - s + .22 * lent(vF, 405), lim = 11. * smoothstep(.2, 3.6, uT), repli = smoothstep(uFinit, uFinit + 6., uT);
    if (x <= 0.) {
      // D'abord la mer s'en va, et l'on voit le fond.
      float nu = z <= 0. ? smoothstep(-lim - .5, -lim + 2., z) : 0.; if (nu <= 0.) discard;
      float r = rides(vF, vec2(0.), 421); sortie = vec4(vec3(.60, .53, .38) * (1. + .35 * r) + .10 * smoothstep(.2, .4, r), nu * .92); return;
    }
    float fond = clamp(1. - max(s, 0.) * (1. - .6 * n) / uPortee, 0., 1.), eau = z <= 0. ? 1. : smoothstep(0., .10, fond) * (1. - repli * smoothstep(0., .5, 1. - fond + repli));
    float r = rides(vF, uVers * uT * .030, 422), file = grain(vec2(dot(vF, vec2(-uVers.y, uVers.x)) * 5., s * .8 - uT * .10), 3, 425).x;
    vec3 c = mix(vec3(.13, .27, .31), vec3(.34, .36, .29), smoothstep(.0, .6, max(s, 0.) / uPortee)) * (1. + .5 * r);
    float ecume = smoothstep(.13, .02, x) * smoothstep(-.6, .0, r + .4 * smoothstep(.05, 0., x)) + .62 * smoothstep(.12, .42, file + r * .5) * smoothstep(1.3, .1, x);
    c = mix(c, vec3(.93, .95, .94), clamp(ecume, 0., 1.)); sortie = vec4(c, eau * (z <= 0. ? smoothstep(2.6, .6, x) : .95)); if (z > 0. && repli > 0.) sortie = vec4(mix(vec3(.36, .31, .23) * (1. + .4 * r), c, eau), max(eau * .95, smoothstep(0., .1, fond) * repli * .62)); return;
  }
  if (uQuoi == 3) {
    // Tout ce qu'il savait, d'un coup. Une bulle de lumière grandit, et dedans l'air est fendu comme du verre. On ajoute cette lumière à ce qui est peint.
    float R = .05 * smoothstep(0., 1., uT) + uPortee * (1. - exp(-max(uT - 1., 0.) * .15)), b = l - R * (1. + .02 * n), eteint = 1. - smoothstep(uFinit, uFinit + 7., uT), teinte, fin_, t2;
    float k = min(eclats(vF, 3, 431, teinte), eclats(vF, 5, 433, fin_) * 2.2 + .02), large = .0045 + uPx * 4.5, nerf = exp(-k * k / (large * large));
    float dans = smoothstep(.02, -.05, b), pres = exp(-max(-b, 0.) / (.10 + .35 * R)), anneau = exp(-b * b / (.00012 + .0010 * R * R)), coeur = .02 / (.02 + l * l * 14.) * exp(-uT * .25);
    vec3 c = vec3(.16, .52, .66) * dans * (.10 + .34 * teinte * (.35 + .65 * pres)) + vec3(.55, .95, 1.) * nerf * dans * (.22 + .78 * pres) + vec3(.80, 1., 1.) * (anneau + coeur * 1.6);
    sortie = vec4(c * eteint + vec3(.7, .95, 1.) * exp(-uT * 5.), 1.); return;
  }
  if (uQuoi == 4) {
    // Sans bruit, au ras du sol.
    vec2 v = uVers * uT * .012; float r = grain(vF - v, 3, 441).x * .60 + grain(vF - v * 1.6, 5, 442).x * .30 + (uPx < .003 ? grain(vF - v * 2.2, 7, 443).x * .10 : 0.) + .4 * n, x = uT - l * (1. + .8 * lent(vF, 405)) / uVit, bord = smoothstep(uPortee, uPortee * .55, l * (1. + .4 * n));
    sortie = vec4(vec3(.90, .93, .95) * (1. + .10 * r), clamp(smoothstep(0., 3., x) * bord * (.86 + .4 * r) * (1. - smoothstep(uFinit, uFinit + 6., uT)), 0., .96)); return;
  }
  // La cendre : elle couvre tout, moins loin de la montagne, et il en tombe encore.
  float g = grain(vF, 3, 451).x * .6 + (uPx < .008 ? .4 * grain(vF, 5, 453).x : 0.) + (uPx < .002 ? .4 * grain(vF, 8, 452).x : 0.), couche = smoothstep(0., 12., uT) * clamp(.60 + .35 * n + .16 * g, 0., .76) * exp(-l * l / 500.), tombe = 0.;
  for (int k = 0; k < 3; k++) { float t = 15. + 9. * float(k); vec2 q = gl_FragCoord.xy / t + vec2(uT * (.5 + .2 * float(k)), uT * (2.6 - .5 * float(k))); ivec2 i = ivec2(floor(q)); vec2 c = vec2(alea(i, 461 + k), alea(i, 471 + k)) * .6 + .2; tombe = max(tombe, smoothstep(.13, .05, length(q - vec2(i) - c)) * step(.45, alea(i, 481 + k))); }
  sortie = mix(vec4(vec3(.50, .49, .48) * (1. + .22 * g), couche), vec4(.80, .79, .77, 1.), tombe * .8 * smoothstep(0., 2., uT));
}`;

const Malheur = {
  /// Ce qui arrive : l'événement, la sorte, le lieu, et depuis combien de secondes. `vu` : ce qu'on a déjà montré jusqu'au bout.
  ici: null, vu: null, champ: new Float32Array(CHALEUR * CHALEUR * 4), froid: new Float32Array(32 * 32), reduites: [], prog: null, avant: 0,
  /// Le film dit ce qui arrive et depuis quand. Sinon, on le voit si l'on regarde la ville le mois où c'est tombé.
  suivre(vue, d) {
    const maintenant = performance.now() / 1000, dt = Math.min(maintenant - this.avant, .1); this.avant = maintenant;
    let x = Scene ? null : Seance?.effet?.() || null;
    if (!Seance && !Scene && vue.e > 150 && !(Temps.joue && Temps.vitesse > 1)) {
      const i = this.dernier(vue, d), evt = i === null ? null : M.e_id[i]; if (i === null) this.vu = null; else if (evt !== this.vu) { const m = this.ici, duree = 17; x = { evt, quoi: FLEAUX[M.genres[M.e_genre[i]]], lieu: M.e_lieu[i], duree, t: m?.evt === evt ? m.t + dt : 0 }; if (x.t > duree + 13) { this.vu = evt; x = null; } }
    }
    if (x) { const m = this.ici; if (m?.evt === x.evt && m.lieu === x.lieu) Object.assign(m, { t: x.t, dt }); else this.ici = { ...x, dt, pret: false }; } else this.ici = null;
    if (this.ici && !this.ici.pret) this.preparer(this.ici);
    if (this.ici) sale = true;
    return this.ici;
  },
  /// Le dernier malheur de la ville la plus proche du milieu de l'écran, s'il est du mois.
  dernier(vue, d) {
    let l = -1, r = 1.6 + .4 * vue.h / vue.e; for (const [k, t] of Villes.faites) if (t) { const q = Math.hypot(M.lx[k] - vue.x, M.ly[k] - vue.y); if (q < r) { r = q; l = k; } }
    if (l < 0) return null;
    for (let i = apres(M.e_date, d) - 1; i >= 0 && M.e_date[i] > d - 1; i--) if (M.e_lieu[i] === l && FLEAUX[M.genres[M.e_genre[i]]]) return i;
    return null;
  },
  /// Le genre et la date d'un événement. La page ne connaît que ceux qui comptent ; des autres, on ne sait que ce qu'on voit.
  genre(e, quoi) { let a = 0, b = M.e_id.length; while (a < b) { const m = (a + b) >> 1; if (M.e_id[m] < e) a = m + 1; else b = m; } return M.e_id[a] === e ? [M.genres[M.e_genre[a]], M.e_date[a]] : [Object.keys(FLEAUX).find(g => FLEAUX[g] === quoi), Temps.date]; },
  /// D'où cela vient, et par où cela va.
  preparer(m) {
    const t = Villes.faites.get(m.lieu); if (!t) return; m.pret = true;
    Object.assign(m, this.dOu(m.lieu, t, m.evt, m.quoi)); const d = des(m.evt * 31 + 7), l = Math.hypot(...m.source); m.vit = .2; m.portee = Math.max(1.2, t.loin * 1.5);
    if (m.quoi === "eau") { m.portee = l + t.loin * 1.1 + .3; m.vit = (l + t.loin * 1.1) / (m.duree * .62); }
    else if (m.quoi === "vague") { m.portee = l + t.loin * 1.2 + .4; m.vit = (l + t.loin + 2.6) / (m.duree * .55); }
    else if (m.quoi === "souffle") { m.portee = (l + t.loin) * 2.2; m.vit = (l + t.loin) / (m.duree * .5); }
    else if (m.quoi === "sort") m.portee = Math.max(3.4, t.loin * 4);
    // Les maisons prises, avec la seconde où elles le sont. Le tremblement touche aussi des villes dont il ne porte pas le nom.
    const [g] = this.genre(m.evt, m.quoi), p = Villes.plaie(m.lieu, Temps.date); m.part = p?.e === m.evt ? p.part : (DEGATS[g]?.[0] ?? 0) * .5; m.reste = DEGATS[g]?.[1] ?? 0;
    this.ranger(t, m.evt, m.quoi); const o = t.o, prises = []; let bout = 1e-6;
    for (let i = 0; i < o.mx.length; i++) if (t.mal[2 * i] < m.part) { bout = Math.max(bout, t.mal[2 * i + 1]); prises.push([o.mx[i] / 1e4, o.my[i] / 1e4, ((o.mu[i] << 24) >> 24) / 127, ((o.mv[i] << 24) >> 24) / 127, o.ma[i] / 5, o.mb[i] / 5, t.mal[2 * i + 1], d() * 10]); }
    // La dernière maison est prise aux trois quarts du temps qu'on a ; une vague, elle, n'attend pas.
    m.dure = m.quoi === "secousse" ? 3.2 / bout : m.duree * .72 / bout; for (const p of prises) p[6] *= m.dure; prises.sort((a, b) => a[6] - b[6]); m.prises = prises; m.boite = t.loin * 1.25 + .12;
  },
  /// Le vent, et le point d'où vient l'eau, vus de la ville.
  dOu(l, t, e, quoi) {
    const x = M.lx[l], y = M.ly[l], a = des(e * 31 + 7)() * 6.283, vent = [Math.cos(a), Math.sin(a)], loin = [vent[0] * (t.loin + .5), vent[1] * (t.loin + .5)];
    const source = quoi === "eau" ? this.riviere(x, y) || loin : quoi === "vague" ? this.rive(x, y, i => F.z[i] <= 0 && !F.lac[i]) || loin : quoi === "souffle" ? this.rive(x, y, i => F.lac[i] > 90) || loin : [0, 0], n = Math.hypot(...source) || 1;
    return { vent, source, vers: [-source[0] / n, -source[1] / n] };
  },
  /// Le point de la rivière la plus proche, vu de la ville.
  riviere(x, y) {
    let k = 0, mieux = null, d = 6; for (const n of F.f_n) { for (let i = 0; i < n; i++) { const q = Math.hypot(F.f_x[k + i] / 16 - x, F.f_y[k + i] / 16 - y); if (q < d) { d = q; mieux = [k, i, n]; } } k += n; }
    if (!mieux) return null; let v = []; for (let i = Math.max(0, mieux[1] - 5); i <= Math.min(mieux[2] - 1, mieux[1] + 5); i++) v.push([F.f_x[mieux[0] + i] / 16 - x, F.f_y[mieux[0] + i] / 16 - y]);
    for (let t = 0; t < 2; t++) { const w = [v[0]]; for (let i = 0; i + 1 < v.length; i++) { const [a, b] = [v[i], v[i + 1]]; w.push(a.map((x, k) => x * .75 + b[k] * .25), a.map((x, k) => x * .25 + b[k] * .75)); } w.push(v[v.length - 1]); v = w; }
    let r = v[0]; d = 1e9; for (let i = 0; i + 1 < v.length; i++) for (let j = 0; j <= 8; j++) { const p = [entre(v[i][0], v[i + 1][0], j / 8), entre(v[i][1], v[i + 1][1], j / 8)], q = Math.hypot(...p); if (q < d) { d = q; r = p; } }
    return d < .02 ? [.02, 0] : r;
  },
  /// La case la plus proche qui convient, vue de la ville : la mer, ou un lac.
  rive(x, y, bon) { const a = Math.floor(x), b = Math.floor(y); let d = 14, r = null; for (let j = -13; j <= 13; j++) for (let i = -13; i <= 13; i++) { const u = a + i, v = b + j; if (u < 0 || v < 0 || u >= F.l || v >= F.h) continue; const q = Math.hypot(u + .5 - x, v + .5 - y); if (q < d && bon(v * F.l + u)) { d = q; r = [(u + .5 - x) * .82, (v + .5 - y) * .82]; } } return r; },

  // ---------- Dans quel ordre ----------

  /// À chaque maison son rang parmi celles qui tombent (0 à 1, ou 2 : jamais) et le moment où cela arrive.
  ranger(t, e, quoi) {
    if (t.malE === e) return; t.malE = e;
    const o = t.o, n = o.mx.length, [g, date] = this.genre(e, quoi), sorte = quoi || FLEAUX[g], { vent, source: s } = this.dOu(t.l, t, e, sorte), f = Villes.toitsEn(t.l, date), d = des(e * 13 + 5), v = t.mal; v.fill(2);
    const vifs = []; for (let i = 0; i < n; i++) if (o.toit[i] < 4 && o.de[i] < f && (o.a[i] === NUL || o.a[i] >= f)) vifs.push(i);
    const assez = Math.min(vifs.length, Math.ceil(vifs.length * ((DEGATS[g]?.[0] ?? 0) + .02))); let ordre = [];
    if (assez && (sorte === "feu" || sorte === "cendre")) ordre = this.gagner(o, vifs, g === "Sac" ? 6 : g === "Raid" ? 3 : sorte === "cendre" ? 9 : 1, vent, d, assez);
    else if (assez && (sorte === "eau" || sorte === "vague")) ordre = vifs.map(i => [Math.hypot(o.mx[i] / 1e4 - s[0], o.my[i] / 1e4 - s[1]) * (.9 + .2 * d()), i]).sort((a, b) => a[0] - b[0]).slice(0, assez);
    else if (assez) ordre = vifs.map(i => [d() * (.5 + .5 * d()), i]).sort((a, b) => a[0] - b[0]).slice(0, assez);
    // Le temps du dernier vaut un.
    const bout = ordre.length ? Math.max(ordre[ordre.length - 1][0], 1e-6) : 1; t.malBout = bout; ordre.forEach(([q, i], k) => { v[2 * i] = k / vifs.length; v[2 * i + 1] = q / bout; });
    const h = peintre.g; h.bindBuffer(h.ARRAY_BUFFER, t.malB); h.bufferData(h.ARRAY_BUFFER, v, h.DYNAMIC_DRAW);
  },
  /// Le feu gagne : d'une maison à celles d'à côté, plus vite sous le vent. Quand il n'a plus de voisine, une flammèche saute.
  gagner(o, vifs, foyers, vent, d, assez) {
    const PAS = .024, cases = new Map(), cle = (a, b) => a * 8192 + b, ou = i => [o.mx[i] / 1e4, o.my[i] / 1e4], pris = new Uint8Array(o.mx.length), ordre = [], T = [], I = [];
    for (const i of vifs) { const k = cle(Math.floor(o.mx[i] / 1e4 / PAS), Math.floor(o.my[i] / 1e4 / PAS)); if (cases.has(k)) cases.get(k).push(i); else cases.set(k, [i]); }
    const pousser = (t, i) => { let k = T.length; T.push(t); I.push(i); while (k) { const p = (k - 1) >> 1; if (T[p] <= t) break; T[k] = T[p]; I[k] = I[p]; k = p; } T[k] = t; I[k] = i; };
    const tirer = () => { const r = [T[0], I[0]], t = T.pop(), i = I.pop(), n = T.length; if (n) { let k = 0; for (;;) { let f = 2 * k + 1; if (f >= n) break; if (f + 1 < n && T[f + 1] < T[f]) f++; if (T[f] >= t) break; T[k] = T[f]; I[k] = I[f]; k = f; } T[k] = t; I[k] = i; } return r; };
    for (let k = 0; k < foyers; k++) pousser(k * 1.5, vifs[Math.floor(d() * (foyers === 1 ? .5 : 1) * vifs.length)]);
    while (ordre.length < assez) {
      if (!T.length) {
        const [t, a] = ordre[Math.floor(ordre.length * (.6 + .4 * d()))] || [0, vifs[0]], [x, y] = ou(a), u = x + vent[0] * .05, w = y + vent[1] * .05; let mieux = -1, r = 1e9;
        for (const i of vifs) if (!pris[i]) { const q = Math.hypot(o.mx[i] / 1e4 - u, o.my[i] / 1e4 - w); if (q < r) { r = q; mieux = i; } } if (mieux < 0) break; pousser(Math.max(t, ordre[ordre.length - 1]?.[0] || 0) + 1 + r * 20, mieux);
      }
      const [t, i] = tirer(); if (pris[i]) continue; pris[i] = 1; ordre.push([t, i]); const [x, y] = ou(i), a = Math.floor(x / PAS), b = Math.floor(y / PAS);
      for (let q = -1; q <= 1; q++) for (let r = -1; r <= 1; r++) for (const j of cases.get(cle(a + q, b + r)) || []) if (!pris[j]) { const [u, w] = ou(j), l = Math.hypot(u - x, w - y); if (l < .027) pousser(t + (.25 + l * 45 * (1 - .65 * ((u - x) * vent[0] + (w - y) * vent[1]) / (l || 1))) * (.45 + 1.1 * d()), j); }
    }
    return ordre;
  },

  // ---------- Ceux qui sont dessous ----------

  /// Où quelqu'un se retrouve : on fuit le feu, et l'eau emporte. Rien : on ne le voit plus.
  pousser(q, o) {
    const m = this.ici; if (!m?.pret || Gens.l !== m.lieu) return o; const [x, y] = o;
    if (m.quoi === "eau" || m.quoi === "vague" || m.quoi === "souffle") {
      const dx = x - m.source[0], dy = y - m.source[1], l = Math.hypot(dx, dy), s = dx * m.vers[0] + dy * m.vers[1], depuis = m.quoi === "vague" ? m.t - 3.4 - (s + 2.4) / m.vit : s < 0 && m.quoi === "eau" ? -1 : m.t - l / m.vit; if (depuis <= 0 || l > m.portee) return o;
      // Le souffle d'un lac ne bouscule personne : on s'arrête, on se couche, et c'est tout.
      if (m.quoi === "souffle") return depuis > 4 ? null : q.fige || (q.fige = o); if (depuis > 1.6) return null; const k = depuis * depuis * .035; return [x + dx / l * k, y + dy / l * k];
    }
    if (m.quoi === "sort") return Math.hypot(x, y) < .05 + m.portee * (1 - Math.exp(-Math.max(m.t - 1, 0) * .15)) - .01 ? null : o;
    if (m.quoi !== "feu" || !m.chaud) return o;
    const u = (x + m.boite) / (2 * m.boite) * 32, v = (y + m.boite) / (2 * m.boite) * 32, h = (i, j) => i < 0 || j < 0 || i > 31 || j > 31 ? 0 : this.froid[j * 32 + i], i = Math.floor(u), j = Math.floor(v), gx = h(i + 1, j) - h(i - 1, j), gy = h(i, j + 1) - h(i, j - 1), g = Math.hypot(gx, gy), f = q.fuite || (q.fuite = [0, 0]);
    if (g > .002) { const k = Math.min(1, g * 30) * m.dt * .030 * (.6 + .8 * q.d1); f[0] -= gx / g * k; f[1] -= gy / g * k; } return [x + f[0], y + f[1]];
  },

  // ---------- Peindre ----------

  prets(p) {
    if (this.prog) return; const g = p.g; this.prog = { lueur: p.programme(CIEL_V, BRASIER_F), fumee: p.programme(CIEL_V, FUMEE_F), flamme: p.programme(FLAMME_V, FLAMME_F), fleau: p.programme(CIEL_V, FLEAU_F) };
    this.tex = p.texture(CHALEUR, CHALEUR, g.RGBA16F, g.RGBA, g.FLOAT, null, true); g.texParameteri(g.TEXTURE_2D, g.TEXTURE_MIN_FILTER, g.LINEAR_MIPMAP_LINEAR);
    this.vao = g.createVertexArray(); g.bindVertexArray(this.vao); this.buf = g.createBuffer(); g.bindBuffer(g.ARRAY_BUFFER, this.buf);
    for (const [i, o] of [[0, 0], [1, 16]]) { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, 4, g.FLOAT, false, 32, o); g.vertexAttribDivisor(i, 1); } g.bindVertexArray(null);
  },
  /// Où cela brûle, et d'où monte la fumée : une petite image autour de la ville, refaite à chaque instant.
  chauffer(m) {
    const c = this.champ, N = CHALEUR, k = N / (2 * m.boite), aire = (2 * m.boite * 1000 / N) ** 2; c.fill(0); this.froid.fill(0); m.chaud = false;
    const poussiere = m.quoi === "secousse", bout = poussiere ? 6 : EN_FLAMMES;
    for (const [x, y, , , a, b, t] of m.prises) {
      const q = m.t - t; if (q <= 0) break; if (q > bout + 6) continue; m.chaud = true;
      const feu = poussiere ? 0 : borner(q / 1.4, 0, 1) * (1 - borner((q - 4.5) / 5, 0, 1)), fum = poussiere ? borner(q / .25, 0, 1) * Math.exp(-q * .55) * 2.4 : borner(q / 2, 0, 1) * (1 - .82 * borner((q - 5) / 9, 0, 1)), s = 4 * a * b / aire;
      const u = (x + m.boite) * k - .5, v = (y + m.boite) * k - .5, i = Math.floor(u), j = Math.floor(v), fu = u - i, fv = v - j; if (i < 0 || j < 0 || i > N - 2 || j > N - 2) continue;
      for (const [w, o] of [[(1 - fu) * (1 - fv), j * N + i], [fu * (1 - fv), j * N + i + 1], [(1 - fu) * fv, (j + 1) * N + i], [fu * fv, (j + 1) * N + i + 1]]) { c[o * 4] += feu * s * w; c[o * 4 + 1] += fum * s * w; }
      // On fuit ce qui est grand, pas une seule maison : une image bien plus grossière.
      const p = Math.floor((y + m.boite) / (2 * m.boite) * 32) * 32 + Math.floor((x + m.boite) / (2 * m.boite) * 32); for (const z of [-33, -32, -31, -1, 0, 1, 31, 32, 33]) if (p + z >= 0 && p + z < 1024) this.froid[p + z] += feu * .02;
    }
  },
  /// L'image et ses réductions, faites ici : la carte graphique ne réduit pas ces nombres-là sans une extension.
  verser(g) {
    g.activeTexture(g.TEXTURE0); g.bindTexture(g.TEXTURE_2D, this.tex); let v = this.champ;
    for (let n = CHALEUR, k = 0; ; k++) {
      g.texImage2D(g.TEXTURE_2D, k, g.RGBA16F, n, n, 0, g.RGBA, g.FLOAT, v); if (n === 1) break;
      const h = n >> 1, w = this.reduites[k] || (this.reduites[k] = new Float32Array(h * h * 4)); for (let j = 0; j < h; j++) for (let i = 0; i < h; i++) for (let c = 0; c < 2; c++) { const a = (2 * j * n + 2 * i) * 4 + c, b = a + n * 4; w[(j * h + i) * 4 + c] = (v[a] + v[a + 4] + v[b] + v[b + 4]) / 4; }
      v = w; n = h;
    }
  },
  ciel(p, vue, px, prog, m) {
    const g = p.g, u = prog.u, kx = Math.floor(vue.x), ky = Math.floor(vue.y), x = M.lx[m.lieu] - kx, y = M.ly[m.lieu] - ky; g.useProgram(prog.p); g.uniform2i(u.uKm, kx, ky); g.uniform2f(u.uFr, vue.x - kx, vue.y - ky); g.uniform2f(u.uEcran, p.toile.width, p.toile.height); g.uniform1f(u.uPx, px); g.uniform1f(u.uT, m.t);
    if (u.uBoite) g.uniform3f(u.uBoite, x - m.boite, y - m.boite, 2 * m.boite); if (u.uChamp) { g.activeTexture(g.TEXTURE0); g.bindTexture(g.TEXTURE_2D, this.tex); g.uniform1i(u.uChamp, 0); } if (u.uVent) g.uniform2f(u.uVent, ...m.vent);
    if (u.uSource) g.uniform2f(u.uSource, x + m.source[0], y + m.source[1]); g.bindVertexArray(p.vide); return u;
  },
  fleau(p, vue, px, m, quoi) {
    const g = p.g, u = this.ciel(p, vue, px, this.prog.fleau, m); [["uZ", p.tZ], ["uLac", p.tLac]].forEach(([n, t], i) => { if (!u[n]) return; g.activeTexture(g.TEXTURE0 + i); g.bindTexture(g.TEXTURE_2D, t); g.uniform1i(u[n], i); }); g.activeTexture(g.TEXTURE0);
    if (u.uLod) g.uniform1i(u.uLod, 0); g.uniform1i(u.uQuoi, quoi); g.uniform1f(u.uPortee, m.portee); g.uniform1f(u.uVit, m.vit); g.uniform1f(u.uFinit, m.duree); g.uniform2f(u.uVers, ...m.vers); g.drawArrays(g.TRIANGLES, 0, 3);
  },
  /// L'eau, puis les toits tels qu'ils sont à cette seconde.
  dessous(p, vue, px) {
    const m = this.ici; if (!m?.pret) return; this.prets(p); const t = Villes.faites.get(m.lieu); if (!t || vue.e < E_RUE) return;
    if (m.quoi === "eau") this.fleau(p, vue, px, m, 1); else if (m.quoi === "vague") this.fleau(p, vue, px, m, 2);
    if (m.part > 0) Villes.maisons(p, vue, px, Villes.r, [t], 2, m.quoi === "eau" ? m.t * m.vit / t.malBout : m.quoi === "vague" ? ((m.t - 3.4) * m.vit - 2.4) / t.malBout : (m.t - (m.quoi === "feu" ? 2.4 : 0)) / m.dure);
  },
  dessus(p, vue, px) {
    const m = this.ici; if (!m?.pret || !this.prog) return; const g = p.g, feu = m.quoi === "feu", vient = doux(0, 2.2, m.t), part = 1 - doux(m.duree + 3, m.duree + 11, m.t);
    if (feu || m.quoi === "secousse") { this.chauffer(m); this.verser(g); }
    else if (m.verse !== m) { m.verse = m; this.champ.fill(0); this.verser(g); }
    if (feu || m.quoi === "cendre" || m.quoi === "sort") { const u = this.ciel(p, vue, px, this.prog.lueur, m); g.uniform1f(u.uNuit, (feu ? .82 : m.quoi === "sort" ? 1. : .62) * vient * part); g.blendFuncSeparate(g.DST_COLOR, g.SRC_COLOR, g.ONE, g.ONE); g.drawArrays(g.TRIANGLES, 0, 3); }
    if (feu && m.chaud) {
      const { p: q, u } = this.prog.flamme; g.useProgram(q); g.uniform2f(u.uEcran, p.toile.width, p.toile.height); g.uniform1f(u.uPx, px); g.uniform1f(u.uT, m.t); g.uniform1f(u.uRatio, vue.ratio); g.uniform2f(u.uVent, ...m.vent); g.uniform2f(u.uLieu, M.lx[m.lieu] - vue.x, M.ly[m.lieu] - vue.y);
      g.bindVertexArray(this.vao); g.bindBuffer(g.ARRAY_BUFFER, this.buf); if (m.verse !== m.prises) { m.verse = m.prises; g.bufferData(g.ARRAY_BUFFER, new Float32Array(m.prises.flat()), g.DYNAMIC_DRAW); }
      g.blendFuncSeparate(g.SRC_ALPHA, g.ONE, g.ONE, g.ONE); g.drawArraysInstanced(g.POINTS, 0, 12, m.prises.length);
    }
    g.blendFuncSeparate(g.SRC_ALPHA, g.ONE_MINUS_SRC_ALPHA, g.ONE, g.ONE);
    if ((feu || m.quoi === "secousse") && m.chaud) { const u = this.ciel(p, vue, px, this.prog.fumee, m); g.uniform4f(u.uFumee, ...(feu ? [.50, .46, .43, .46] : [.76, .69, .56, .84])); g.uniform1f(u.uLong, feu ? Math.max(.35, m.boite * 1.1) : .06); g.uniform1f(u.uForce, feu ? 5 : 3.4); g.drawArrays(g.TRIANGLES, 0, 3); }
    if (m.quoi === "sort") { g.blendFuncSeparate(g.ONE, g.ONE, g.ONE, g.ONE); this.fleau(p, vue, px, m, 3); g.blendFuncSeparate(g.SRC_ALPHA, g.ONE_MINUS_SRC_ALPHA, g.ONE, g.ONE); } else if (m.quoi === "souffle") this.fleau(p, vue, px, m, 4); else if (m.quoi === "cendre") this.fleau(p, vue, px, m, 5);
  },
  /// La terre tremble : de combien de points l'image se déplace.
  trembler() {
    const m = this.ici; if (!m?.pret || matchMedia("(prefers-reduced-motion: reduce)").matches) return [0, 0];
    const k = m.quoi === "secousse" ? 15 * Math.exp(-m.t * .55) : m.quoi === "sort" ? 9 * Math.exp(-m.t * .9) : m.quoi === "vague" ? 3 * doux(4, 8, m.t) * (1 - doux(9, 14, m.t)) : 0; if (k < .2) return [0, 0];
    const t = m.t * 47; return [k * (Math.sin(t) + .6 * Math.sin(t * 1.73 + 1)), k * (Math.sin(t * 1.31 + 2) + .5 * Math.sin(t * 2.17))];
  },
};

/// Depuis la fiche de quelqu'un qui était là (`vies.rs`) : poser la rue sur le lieu et le mois du malheur, et le laisser se déchaîner. `Malheur.suivre()` le prend dès qu'on y est, à la bonne date et assez près.
Gestes.catastrophe = async (e, j) => {
  // Retrouver l'événement dans les colonnes que la page a reçues.
  let a = 0, b = M.e_id.length; while (a < b) { const m = (a + b) >> 1; if (M.e_id[m] < e) a = m + 1; else b = m; }
  if (M.e_id[a] !== e) return;
  const l = M.e_lieu[a], d = M.e_date[a];
  if (l === NUL || l >= M.lx.length) return;
  // Oublier ce qu'on a déjà montré : celui-ci doit se déchaîner.
  Malheur.vu = null; Malheur.ici = null;
  Temps.arreter(); Temps.aller(d);
  if (!Villes.faites.get(l)) await Villes.demander(l);
  // Assez près pour que `Malheur.suivre()` s'y mette (vue.e > 150), et centré sur la ville.
  await voler(M.lx[l] + pris() / 2 / 200, M.ly[l], 200, 2200);
  retenir();
};
