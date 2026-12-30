// La rue : chaque maison de chaque ville, posée sur la carte quand on s'approche.
//
// Repères : `Villes.peindre()` demande le plan des lieux qu'on voit (`rue.rs`) et le dessine. Une maison porte un numéro : elle est debout s'il y a assez de foyers ce jour-là. `Villes.toits(l)` dit combien il y en a, `Villes.ruines(l)` combien il y en a eu il n'y a pas si longtemps, `Villes.plaie(l)` ce qu'un malheur en a pris (`malheur.js` dit lesquelles).

const PLACER_ICI = `uniform vec2 uLieu; vec4 poser(vec2 km) { vec2 e = (uLieu + km) / uPx; return vec4(e.x * 2. / uEcran.x, -e.y * 2. / uEcran.y, 0., 1.); }
`;
const RUE_V = COMMUN + PLACER_ICI + `layout(location=0) in vec2 aP; layout(location=1) in vec2 aN; layout(location=2) in vec2 aD; out float vA, vR;
void main() { vR = aD.y; float px = max(aD.x * .0005 / uPx, .55); vA = clamp(aD.x * .001 / uPx / 1.1, .0, 1.); vec4 e = poser(aP); gl_Position = e + vec4(aN.x * px * 2. / uEcran.x, -aN.y * px * 2. / uEcran.y, 0., 0.); }`;
// Une rue va jusqu'à sa dernière porte. Au-delà, l'herbe reprend celle qui menait à des ruines.
const RUE_F = COMMUN + `uniform vec4 uTeinte; uniform float uFoyers, uAnciens; in float vA, vR; out vec4 sortie; void main() { if (vR >= max(uFoyers, uAnciens) || uFoyers <= 0. && vR <= 0.) discard; sortie = vec4(uTeinte.rgb, uTeinte.a * vA * (vR < uFoyers ? 1. : .38)); }`;

// Trois passes : la terre battue autour de la maison, son ombre, et le toit.
const MAISON_V = COMMUN + PLACER_ICI + SOL + TERRAIN + `
uniform float uFoyers, uAnciens, uDate, uSiege, uVille; uniform int uPasse; uniform vec2 uOu;
layout(location=0) in vec2 aC; layout(location=1) in vec4 aP; layout(location=2) in vec4 aT; layout(location=3) in vec3 aR; layout(location=4) in vec2 aMal;
out vec2 vC, vM, vF; flat out vec2 vH, vU, vMal; flat out float vToit, vGraine, vVoir, vRuine;
const float HAUT[19] = float[19](4.5, 6.5, 8., 4.5, 7., 15., 34., 15., 8., 6., 9., 1.5, 13., 10., 34., 11., 11., 0., 5.);
void main() {
  gl_Position = vec4(9.); vC = aC; vMal = aMal; vToit = aT.z; vGraine = aT.w; vRuine = 0.; if (aT.z == 17. && uPasse > 0 || (aT.z == 18. || aT.z == 16.) && uPasse == 0) return;
  if (aR.z > uDate || aR.y < uFoyers || (aT.z == 7. && uSiege < .5)) return;
  if (aR.x >= uFoyers) { if (aR.x >= uAnciens || uPasse == 1) return; vRuine = 1.; }
  vH = aT.xy * .2; vU = aP.zw;
  // Une maison plus petite qu'un point d'écran s'étale, et pâlit d'autant.
  float m = uPx * 1000., gros = max(1., 1.25 * m / (vH.x + vH.y)); vVoir = 1. / gros;
  vec2 d = aC * (uPasse == 0 ? vec2(aT.z == 17. ? vH.x * 1.15 : length(vH) + mix(11., 24., uVille)) : vH * gros + m), c = aP.xy * .1, n = vec2(-aP.w, aP.z);
  vM = d; if (uPasse == 0) vVoir = smoothstep(9., 2.5, m) * (.6 + .4 * vVoir);
  if (uPasse == 1) { if (m > 1.6) return; c += HAUT[int(aT.z)] * .42; }
  vec2 km = (c + aP.zw * d.x + n * d.y) * .001, f = uOu - vec2(uKm) + aP.xy * .0001; float raide;
  if (sol(f, raide).x <= 0. || rive(vec2(uKm) + f) > .5) return;
  gl_Position = poser(km); vF = uOu - vec2(uKm) + km;
}`;
const MAISON_F = COMMUN + SOL + `
uniform int uPasse, uReste; uniform float uNeige, uPart, uQuand, uVille;
in vec2 vC, vM, vF; flat in vec2 vH, vU, vMal; flat in float vToit, vGraine, vVoir, vRuine; out vec4 sortie;
float de(float k) { return fract(sin(vGraine * 91.7 + k * 37.3) * 4375.5); }
void main() {
  float m = uPx * 1000.; vec2 q = vM / vH; int t = int(vToit);
  if (uPasse == 0 && t == 17) { vec2 g = vM / 1.7 + .4 * vec2(sin(vM.y * 1.3), sin(vM.x * 1.1)); vec2 j = abs(fract(g) - .5); float pave = smoothstep(.5, .5 - .10 - m * .4, max(j.x, j.y)); sortie = vec4(vec3(.60, .56, .48) * (m < .35 ? mix(.86, 1., pave) : .97) * mix(vec3(1.), vec3(1.24, 1.32, 1.52), uNeige * .5), smoothstep(1., .90, length(vC)) * vVoir); return; }
  if (uPasse == 0) {
    // De la terre battue près des murs, de l'herbe et des carrés de légumes plus loin.
    float d = length(vC), g = grain(vF, 6, 91).x + (m < .9 ? grain(vF, 9, 92).x * .55 : 0.), j = step(.62, de(4.)) * smoothstep(.35, .6, d); vec3 terre = mix(mix(vec3(.44, .46, .27), vec3(.54, .49, .36), uVille * .8 + .25 * g), vec3(.36, .44, .22), j * (.55 + .3 * g)); if (j > .5 && m < .45) terre *= 1. - .12 * step(.5, fract(dot(vM, vU) * .8));
    // La neige tient dans les cours, moins là où l'on passe.
    terre = mix(terre, vec3(.80, .82, .85), uNeige * mix(.88, .55, uVille) * (1. - .35 * smoothstep(.55, .2, d)));
    sortie = vec4(terre * (1. + .10 * g), smoothstep(1., .45, d) * mix(.42, .72, uVille) * vVoir * (1. - .5 * vRuine)); return; }
  // Le bord, adouci sur un point d'écran.
  vec2 b = (vH - abs(vM)) / m + .5; float plein = clamp(min(b.x, b.y), 0., 1.);
  vec3 c; float jour = 1.;
  vec2 v = vec2(-vU.y, vU.x); vec2 s = vec2(-.707);
  if (t <= 3 || t == 8 || t == 9 || t == 13) {
    // Deux pans, et le faîte dans le sens le plus long.
    bool tard = vH.x >= vH.y; float k = tard ? q.y : q.x; vec2 n = (tard ? v : vU) * sign(k);
    jour = .86 + .30 * dot(n, s);
    float a = de(1.);
    c = t == 0 || t == 3 ? mix(vec3(.62, .52, .33), vec3(.50, .43, .30), a) : t == 1 || t == 9 ? mix(vec3(.68, .37, .25), vec3(.53, .31, .25), a) : t == 2 ? mix(vec3(.40, .43, .48), vec3(.50, .50, .50), a) : t == 8 ? vec3(.55, .40, .26) : vec3(.47, .42, .48);
    c *= .92 + .16 * de(2.);
    if (m < .30) { float w = (tard ? vH.y : vH.x), r = abs(k) * w; c *= 1. - .13 * smoothstep(.30, .10, m) * smoothstep(.35, .65, fract(r / (t == 0 || t == 3 ? .55 : .32))); c = mix(c, c * 1.22, smoothstep(.22 + m, .0, r)); }
    if (t == 13) { float h = max(abs(q.x), abs(q.y)); if (h < .45) { c = vec3(.55, .56, .38); jour = 1.; } }
  } else if (t <= 6) {
    // Une nef, un transept, un clocher à l'ouest, et une abside ronde.
    float nef = step(abs(q.y), .44) * step(q.x, .80), croix = step(abs(q.x - .22), .15), tour = step(q.x, -.66) * step(abs(q.y), t == 4 ? .5 : .62), abside = step(length((vM - vec2(.80 * vH.x, 0.)) / (.44 * vH.y)), 1.);
    if (t == 4) croix = 0.;
    if (nef + croix + tour + abside < .5) plein = 0.;
    float k = croix > .5 && abs(q.y) > .44 ? q.x - .22 : q.y; vec2 n = croix > .5 && abs(q.y) > .44 ? vU * sign(k) : v * sign(k);
    jour = .86 + .30 * dot(n, s); c = t == 4 ? vec3(.55, .42, .34) : vec3(.44, .49, .54);
    if (tour > .5) { c = vec3(.72, .67, .58); jour = 1.02 - .25 * max(abs(q.y) - .3, 0.); if (length(vec2((q.x + .83) * vH.x, vM.y)) < .34 * vH.y) c = vec3(.36, .40, .46); }
    if (t == 6 && m < .8) { float arc = fract((q.x + 1.) * 7.); if (abs(q.y) > .44 && abs(q.y) < .56 && croix < .5 && q.x < .8 && arc < .25) { plein = 1.; c = vec3(.66, .62, .55); jour = 1.; } }
  } else if (t == 7) {
    float bord = max(abs(q.x), abs(q.y)), coin = length(abs(q) - .86) * min(vH.x, vH.y);
    c = vec3(.60, .54, .42); jour = 1.;
    if (bord > .80 && bord < .93) { c = vec3(.68, .65, .58); jour = .9 + .2 * step(.865, bord); } else if (bord >= .93) plein = 0.;
    if (coin < .15 * vH.x) { plein = 1.; c = vec3(.42, .45, .50); jour = .82 + .4 * dot(normalize(abs(q) - .86) * sign(q), s); }
    vec2 k = abs(q - vec2(.18, -.16)); if (max(k.x, k.y) < .30) { c = vec3(.40, .43, .49); jour = .86 + .30 * dot(vU * sign(q.x - .18) * step(k.y, k.x) + v * sign(q.y + .16) * step(k.x, k.y), s); if (max(k.x, k.y) > .26) c = vec3(.66, .63, .57); }
    vec2 g = abs(q - vec2(-.45, .42)); if (g.x < .14 && g.y < .30) { c = vec3(.55, .36, .27); jour = .86 + .3 * sign(q.x + .45) * dot(vU, s); }
  } else if (t == 12) { if (abs(q.x) < .34) { c = vec3(.52, .48, .42); } else { float r = length((abs(q) - vec2(.66, 0.)) * vH) / (.34 * vH.x); if (r > 1.) plein = 0.; c = vec3(.66, .62, .55); jour = 1.08 - .22 * r; } }
  else if (t == 18) { float r = length(q) * (1. + .16 * sin(atan(q.y, q.x) * 5. + vGraine * 40.)); plein = clamp((1. - r) * vH.x / m + .5, 0., 1.); c = mix(vec3(.25, .37, .18), vec3(.36, .44, .20), de(3.)); jour = 1. - .34 * dot(q, vec2(.7)) - .16 * r; }
  else { float r = length(q); plein = clamp((1. - r) * min(vH.x, vH.y) / m + .5, 0., 1.); c = t == 10 ? vec3(.70, .66, .58) : t == 11 ? vec3(.50, .50, .50) : t == 14 ? vec3(.80, .74, .62) : t == 15 ? vec3(.74, .72, .68) : vec3(.62, .59, .53); jour = .92 + .34 * dot(vM / max(length(vM), .01), s) * r; if (t == 11 && r < .55) c = vec3(.10, .14, .18); if (t == 10) { vec2 w = abs(vec2(vM.x + vM.y, vM.x - vM.y) * .707); if (min(w.x, w.y) < .35) { c = vec3(.92, .89, .82); } } }
  if (uPasse == 1) { sortie = vec4(.05, .05, .08, plein * .36 * smoothstep(1.6, .7, m)); return; }
  c *= jour;
  c = mix(c, vec3(.90, .92, .95) * (.62 + .42 * jour), uNeige * (t == 18 ? .6 : .92));
  // Ce qu'un malheur a pris : des poutres noires, un tas de pierres, ou un rectangle de boue.
  if (t < 4 && vMal.x < uPart && vMal.y <= uQuand) {
    float k = de(floor(vM.x * 1.3) + floor(vM.y * 1.3) * 7.), r = min(vH.x - abs(vM.x), vH.y - abs(vM.y));
    c = uReste == 0 ? mix(vec3(.09, .08, .08), vec3(.20, .16, .13), k) : uReste == 1 ? mix(vec3(.44, .41, .36), vec3(.66, .62, .54), k) * (r < .8 + k ? 1.1 : .82) : r < .6 ? vec3(.40, .36, .29) : mix(vec3(.35, .30, .22), vec3(.42, .37, .27), k);
    if (uReste == 1 && m < 1.) plein *= smoothstep(-.4, .5, r - 1.3 * de(floor(vM.x * .8) * 3. + floor(vM.y * .8) * 11.) + .3); c = mix(c, vec3(.80, .82, .85), uNeige * .35);
  }
  float voir = 1.;
  if (vRuine > .5 && t != 18) { float r = min(vH.x - abs(vM.x), vH.y - abs(vM.y)); c = r < .9 ? vec3(.50, .48, .42) * (.85 + .3 * de(floor(vM.x) + floor(vM.y) * 9.)) : vec3(.40, .44, .26); c = mix(c, vec3(.82, .84, .87), uNeige * .75); voir = .72; }
  // Un trait sombre au bord du toit : sans lui, une rue serrée ne serait qu'une tache.
  if (m < .9 && t != 7 && t != 18 && vRuine < .5) c *= 1. - .34 * smoothstep(.34 + m, .0, min(vH.x - abs(vM.x), vH.y - abs(vM.y))) * smoothstep(.9, .4, m);
  sortie = vec4(c, plein * vVoir * voir);
}`;

/// À partir de là, on voit les maisons.
const E_RUE = 34;
const Villes = {
  faites: new Map(), encours: 0, arrivees: 0,
  /// Combien de foyers il y a là aujourd'hui : `PAR_MAISON` dans `rue.rs`.
  toits(l) { return E.vit[l] ? Math.ceil(E.gens[l] / 4.6) : 0; },
  /// Le plus qu'il y en ait eu depuis soixante-dix ans : il en reste des murs.
  ruines(l) { const n = E.n, d = E.d; let m = 0; for (let k = 0; k < M.c_date.length; k++) if (M.c_date[k] <= d && M.c_date[k] > d - 840) m = Math.max(m, M.c_gens[k * n + l]); return Math.ceil(m / 4.6); },
  /// Combien il y en avait à cette date.
  toitsEn(l, d) { const [a, b, t] = E.entreComptes(d); return Math.ceil(entre(M.c_gens[a * E.n + l], M.c_gens[b * E.n + l], t) / 4.6); },
  /// Jusqu'où elle va ce jour-là dans chaque direction, en kilomètres : une fonction de l'angle. Sa dernière porte, ou son rempart ; les moulins (10) sont au vent, bien plus loin.
  tour(l, d) {
    const f = this.toitsEn(l, d), t = this.faites.get(l); if (!t) return () => .1 + Math.sqrt(f) * .0092; const N = 72, p = new Float32Array(N).fill(.05), { mx, my, de, a, quand, toit, w_n, w_x, w_y, w_date } = t.o;
    const voir = (x, y) => { const k = Math.floor((Math.atan2(y, x) / 6.28319 + 1) * N) % N; p[k] = Math.max(p[k], Math.hypot(x, y) / 1e4); };
    for (let i = 0; i < mx.length; i++) if (toit[i] !== 10 && de[i] < f && a[i] >= f && quand[i] <= d) voir(mx[i], my[i]); for (let i = 0, k = 0; i < w_n.length; i++) for (let j = 0; j < w_n[i]; j++, k++) if (w_date[i] <= d) voir(w_x[k], w_y[k]);
    // On contourne un faubourg, on n'épouse pas chaque ruelle : le plus loin des voisins, puis leur moyenne.
    const large = p.map((_, i) => { let m = 0; for (let k = -2; k <= 2; k++) m = Math.max(m, p[(i + k + N) % N]); return m; }), doux = large.map((_, i) => { let s = 0; for (let k = -3; k <= 3; k++) s += large[(i + k + N) % N]; return s / 7; });
    return w => { const u = ((w / 6.28319 % 1) + 1) % 1 * N - .5, i = Math.floor(u), q = u - i; return entre(doux[(i + N) % N], doux[(i + 1) % N], q); };
  },
  /// Ce qui a brûlé ou s'est écroulé ces dernières années, et qu'on n'a pas encore rebâti : l'événement, la part, et ce qu'il en reste.
  plaie(l, d) {
    let b = null;
    for (let i = apres(M.e_date, d) - 1; i >= 0 && M.e_date[i] > d - 72; i--) {
      if (M.e_lieu[i] !== l) continue; const q = DEGATS[M.genres[M.e_genre[i]]]; if (!q) continue;
      const part = Math.min(q[0], .12 + 3 * M.e_morts[i] / Math.max(E.gens[l], 60)) * (1 - (d - M.e_date[i]) / 72); if (!b || part > b.part) b = { e: M.e_id[i], part, reste: q[1] };
    }
    return b;
  },
  async demander(l) {
    this.faites.set(l, null); this.encours++;
    try { this.faites.set(l, this.batir(await prendre("/plan/" + l))); } catch (e) { console.error(e); }
    this.encours--; this.arrivees++; sale = true;
  },
  /// Du plan aux tampons de la carte graphique.
  batir(o) {
    const g = peintre.g, n = o.mx.length, w = o.w_x.length, v = new Float32Array((n + w) * 11), d = des(o.lieu * 7919 + 3), signe = x => (x > 127 ? x - 256 : x) / 127;
    for (let i = 0; i < n; i++) v.set([o.mx[i], o.my[i], signe(o.mu[i]), signe(o.mv[i]), o.ma[i], o.mb[i], o.toit[i], d(), o.de[i], o.a[i] === NUL ? 1e9 : o.a[i], o.quand[i]], i * 11);
    // Les tours des remparts.
    let k = 0; const murs = [];
    for (let r = 0; r < o.w_n.length; r++) { const p = []; for (let i = 0; i < o.w_n[r]; i++, k++) { v.set([o.w_x[k], o.w_y[k], 1, 0, 17, 17, 16, d(), 0, 1e9, o.w_date[r]], (n + k) * 11); p.push([o.w_x[k] / 1e4, o.w_y[k] / 1e4, 2.6, 0]); } p.push(p[0]); murs.push({ date: o.w_date[r], ruban: peintre.rubans([p], 0) }); }
    const vao = g.createVertexArray(); g.bindVertexArray(vao);
    peintre.tampon([-1, -1, 1, -1, -1, 1, 1, 1], 0, 2);
    const b = g.createBuffer(); g.bindBuffer(g.ARRAY_BUFFER, b); g.bufferData(g.ARRAY_BUFFER, v, g.STATIC_DRAW);
    for (const [i, t, q] of [[1, 4, 0], [2, 4, 16], [3, 3, 32]]) { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, t, g.FLOAT, false, 44, q); g.vertexAttribDivisor(i, 1); }
    const mal = new Float32Array((n + w) * 2).fill(2), malB = peintre.tampon(mal, 4, 2, g.DYNAMIC_DRAW); g.vertexAttribDivisor(4, 1);
    g.bindVertexArray(null);
    const rues = this.rues(o);
    return { l: o.lieu, o, vao, mal, malB, n: n + w, rues: peintre.rubans(rues, 0), murs, loin: Math.max(.1, ...o.mx.map((x, i) => Math.hypot(x, o.my[i]) / 1e4)) };
  },
  /// Les rues, et à chaque pas combien de foyers il faut pour qu'on ait besoin d'aller jusque-là : la première porte, ou la première ruelle, qui soit plus loin.
  rues(o) {
    const R = o.s_n.length, portes = Array.from({ length: R }, () => []), rues = []; let k = 0;
    for (let i = 0; i < o.mx.length; i++) if (o.m_rue[i] < R) portes[o.m_rue[i]].push([o.m_ou[i] * 1e-4 + .008, o.de[i]]);
    for (let r = 0; r < R; r++) if (o.s_pere[r] < R) portes[o.s_pere[r]].push([o.s_ou[r] * 1e-4 + .004, o.s_rang[r]]);
    for (let r = 0; r < R; r++) {
      const p = []; let s = 0, avant = null;
      for (let i = 0; i < o.s_n[r]; i++, k++) {
        const x = o.s_x[k] / 1e4, y = o.s_y[k] / 1e4, l = avant ? Math.hypot(x - avant[0], y - avant[1]) : 0, n = Math.max(1, Math.ceil(l / .012));
        for (let j = avant ? 1 : n; j <= n; j++) p.push([avant ? entre(avant[0], x, j / n) : x, avant ? entre(avant[1], y, j / n) : y, o.s_large[r] / 10, s + l * j / n]);
        s += l; avant = [x, y];
      }
      const v = portes[r].sort((a, b) => a[0] - b[0]); let rang = NUL;
      for (let i = p.length - 1; i >= 0; i--) { while (v.length && v[v.length - 1][0] >= p[i][3]) rang = Math.min(rang, v.pop()[1]); p[i][3] = Math.max(rang, o.s_rang[r]); }
      rues.push(p);
    }
    return rues;
  },
  /// Les lieux dont on voit au moins un toit.
  visibles(vue) {
    const L = vue.l / vue.e / 2 + 1.6, H = vue.h / vue.e / 2 + 1.6, v = [];
    for (let l = 0; l < E.n; l++) if (Math.abs(M.lx[l] - vue.x) < L && Math.abs(M.ly[l] - vue.y) < H && M.fonde[l] <= E.d) v.push(l);
    return v.sort((a, b) => Math.hypot(M.lx[a] - vue.x, M.ly[a] - vue.y) - Math.hypot(M.lx[b] - vue.x, M.ly[b] - vue.y));
  },
  /// Ce que chaque passe doit savoir : où l'on regarde, et quelle ville.
  commun(p, vue, px, u, t) { const g = p.g, kx = Math.floor(vue.x), ky = Math.floor(vue.y); g.uniform2i(u.uKm, kx, ky); g.uniform2f(u.uFr, vue.x - kx, vue.y - ky); g.uniform2f(u.uEcran, p.toile.width, p.toile.height); g.uniform1f(u.uPx, px); g.uniform2f(u.uLieu, M.lx[t.l] - vue.x, M.ly[t.l] - vue.y); g.uniform1f(u.uFoyers, t.foyers); g.uniform1f(u.uAnciens, t.anciens); },
  /// Le sol (0), les ombres (1) ou les toits (2) de quelques villes. `quand` : où en est le malheur, de 0 à 1 ; après, tout ce qui devait tomber est tombé.
  maisons(p, vue, px, r, v, passe, quand = 9) {
    const g = p.g, u = p.p.maison.u; g.useProgram(p.p.maison.p);
    [["uZ", p.tZ], ["uLac", p.tLac]].forEach(([n, t], i) => { g.activeTexture(g.TEXTURE0 + i); g.bindTexture(g.TEXTURE_2D, t); g.uniform1i(u[n], i); }); g.uniform1i(u.uLod, 0); g.uniform1i(u.uPasse, passe); g.uniform1f(u.uDate, r.date); g.uniform1f(u.uQuand, quand);
    for (const t of v) { this.commun(p, vue, px, u, t); g.uniform2f(u.uOu, M.lx[t.l], M.ly[t.l]); g.uniform1f(u.uSiege, this.seigneurs.has(t.l) ? 1 : 0); g.uniform1f(u.uNeige, t.neige); g.uniform1f(u.uPart, t.plaie ? t.plaie.part : 0); g.uniform1i(u.uReste, t.plaie ? t.plaie.reste : 0); g.uniform1f(u.uVille, borner((t.foyers - 60) / 400, 0, 1)); g.bindVertexArray(t.vao); g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 4, t.n); }
  },
  peindre(p, vue, r, px) {
    if (vue.e < E_RUE || r.vieux > .5) return;
    const g = p.g, ici = this.visibles(vue), v = [];
    for (const l of ici) { const t = this.faites.get(l); if (t) v.push(t); else if (t === undefined && this.encours < 6) this.demander(l); }
    if (this.faites.size > 400) for (const [l, t] of this.faites) if (t && !ici.includes(l)) { g.deleteVertexArray(t.vao); this.faites.delete(l); if (this.faites.size < 300) break; }
    if (!v.length) return;
    const voir = borner((vue.e - E_RUE) / 20, 0, 1), m = Malheur.ici; this.r = r;
    this.seigneurs = new Set(); for (let k = 0; k < M.siege.length; k++) if (E.pIci[k] >= E.pDebut[k]) this.seigneurs.add(M.siege[k]);
    for (const t of v) {
      Object.assign(t, { foyers: this.toits(t.l), anciens: this.ruines(t.l), neige: this.neige(t.l, r.hiver), plaie: m?.pret && m.lieu === t.l ? { e: m.evt, part: m.part, reste: m.reste } : this.plaie(t.l, r.date) });
      if (t.plaie) Malheur.ranger(t, t.plaie.e, m?.lieu === t.l ? m.quoi : null);
    }
    const maisons = passe => this.maisons(p, vue, px, r, v, passe);
    maisons(0);
    const rubans = (quoi, teinte) => { g.useProgram(p.p.rue.p); const u = p.p.rue.u; g.uniform4f(u.uTeinte, ...teinte); for (const t of v) { this.commun(p, vue, px, u, t); for (const [vao, n] of quoi(t)) { g.bindVertexArray(vao); g.drawArrays(g.TRIANGLE_STRIP, 0, n); } } };
    rubans(t => [t.rues], [.64, .58, .47, .95 * voir]);
    maisons(1);
    rubans(t => t.murs.filter(m => m.date <= r.date).map(m => m.ruban), [.63, .60, .53, voir]);
    maisons(2);
    g.activeTexture(g.TEXTURE0);
  },
  neige(l, hiver) { const c = Math.floor(M.ly[l] / F.pas) * (F.l / F.pas) + Math.floor(M.lx[l] / F.pas), t = F.chaud[c] / 3 - 40 - Math.max(F.z[M.ly[l] * F.l + M.lx[l]] / 4, 0) * .006, x = borner((t + 1 - hiver * 9 - 1.5) / -4, 0, 1); return x * x * (3 - 2 * x); },
};
