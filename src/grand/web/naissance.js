"use strict";
// La naissance d'un monde : la terre sort de l'eau, l'eau la creuse, puis la nuit tombe et chaque ville est une lumière. Rien n'est joué d'avance : la page montre ce que la machine vient de calculer.
//
// Repères : `suivre()` va chercher ce qui est prêt (`naissance.rs`) ; `avancer()` décide de ce qu'on montre, sans jamais dépasser ce qu'on sait ; `peindre()` pose le ciel, le sol, la mer, puis les lumières. Les hauteurs sont exagérées : à cette échelle, une vraie montagne ne se verrait pas.

const $ = s => document.querySelector(s), LOT = { u8: Uint8Array, u16: Uint16Array, u32: Uint32Array, i16: Int16Array };
const borner = (x, a, b) => Math.min(b, Math.max(a, x)), entre = (a, b, t) => a + (b - a) * t, doux = (a, b, x) => { const t = borner((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };
const milliers = n => Math.round(n).toLocaleString("fr-FR").replace(/[\s\u00a0]/g, "\u202f"), dormir = ms => new Promise(r => setTimeout(r, ms));
const TEINTES = ["#c4524a", "#dd8d3e", "#e2c14a", "#93b850", "#4ea56c", "#3fa9a2", "#5296cf", "#5c6bc9", "#9163c6", "#c062b3", "#d46b86", "#a4714d", "#75998f", "#c6ad7c", "#86a9dc", "#a9bd66"].map(h => [1, 3, 5].map(i => parseInt(h.slice(i, i + 2), 16)));
/// Combien d'ébauches par seconde, combien de temps pour habiller la terre, et combien d'années par seconde au moins et au plus.
const EBAUCHES = 4.6, HABILLER = 7, ANS = [5, 46];
const CALME = matchMedia("(prefers-reduced-motion: reduce)").matches;

let etat = null, terres = [], peau = null, annees = [], rompu = false;
async function prendre(chemin) {
  const r = await fetch(chemin); if (!r.ok) throw new Error(chemin + " : " + r.status);
  const b = await new Response(r.body.pipeThrough(new DecompressionStream("deflate"))).arrayBuffer(), n = new DataView(b).getUint32(0, true), t = JSON.parse(new TextDecoder().decode(new Uint8Array(b, 4, n))), o = {};
  for (const [k, v] of Object.entries(t)) o[k] = v && v.t && v.n !== undefined ? new LOT[v.t](b, 4 + n + v.o, v.n) : v; return o;
}
// Quelques demandes ensemble, mais on les montre toujours dans l'ordre.
async function completer(v, total, genre) {
  while (v.length < total) {
    const lot = Array.from({length: Math.min(6, total - v.length)}, (_, i) => prendre("/naissance/" + genre + "/" + (v.length + i)));
    v.push(...await Promise.all(lot));
  }
}
async function suivre() {
  let echecs = 0;
  for (;;) {
    try {
      etat = await (await fetch("/naissance/etat")).json();
      await completer(terres, etat.terres, "terre");
      if (etat.peau && !peau) peau = await prendre("/naissance/peau");
      await completer(annees, etat.annees, "annee");
      if (etat.pret) return;
      echecs = 0;
    } catch (e) { if (++echecs > 12) { rompu = true; return; } }
    await dormir(320);
  }
}

// ---------- La carte graphique ----------

const toile = $("#terre"), g = toile.getContext("webgl2", { antialias: true, powerPreference: "high-performance" });
const TETE = `#version 300 es
precision highp float; precision highp int; precision highp sampler2D;
uniform mat4 uVue; uniform vec3 uOeil, uSoleil; uniform vec2 uCote; uniform float uHaut, uQ, uFin, uNuit, uT, uNait, uPluie; uniform sampler2D uA, uB, uC;
// La hauteur en mètres : entre deux ébauches, puis celle de la carte finie. Les plaines sont relevées un peu plus que les montagnes, sinon on les croirait plates.
float haut(vec2 uv) { float z = 0.; if (uFin < 1.) z = mix(texture(uA, uv).r, texture(uB, uv).r, uQ); if (uFin > 0.) z = mix(z, texture(uC, uv).r, uFin); return z < 0. ? z : 900. * pow(z * uNait / 900., .78); }
vec3 lieu(vec2 uv, float z) { return vec3((uv.x - .5) * uCote.x, z * uHaut, (uv.y - .5) * uCote.y); }
float alea(vec2 p) { vec3 q = fract(vec3(p.xyx) * .1031); q += dot(q, q.yzx + 33.33); return fract((q.x + q.y) * q.z); }
// Un bruit lisse et sa pente.
vec3 bosse(vec2 p) { vec2 i = floor(p), f = fract(p), u = f * f * f * (f * (f * 6. - 15.) + 10.), v = 30. * f * f * (f * (f - 2.) + 1.); float a = alea(i), b = alea(i + vec2(1., 0.)), c = alea(i + vec2(0., 1.)), d = alea(i + 1.); return vec3(a + (b - a) * u.x + (c - a) * u.y + (a - b - c + d) * u.x * u.y, v * (vec2(b - a, c - a) + (a - b - c + d) * u.yx)); }
float bruit(vec2 p) { return bosse(p).x; }
const mat2 TOUR = mat2(.8, .6, -.6, .8);
float nuees(vec2 p) { float s = 0., a = .5; for (int i = 0; i < 5; i++) { s += a * bruit(p); p = TOUR * p * 2.03 + 7.; a *= .5; } return s; }
// Ce qu'il y a de nuage au-dessus d'un point, et l'ombre qu'il fait.
float nuage(vec2 q) { return smoothstep(.62 - .20 * uPluie, .92 - .22 * uPluie, nuees(q * 3.1 + vec2(uT * .035, -uT * .012)) + .10 * nuees(q * 11. - uT * .05)) * smoothstep(0., .35, uPluie); }
vec3 ciel(vec3 d) {
  float h = clamp(d.y, 0., 1.), s = max(dot(d, uSoleil), 0.), bas = 1. - smoothstep(.10, .55, uSoleil.y);
  vec3 jour = mix(mix(vec3(.50, .58, .64), vec3(.78, .36, .17), bas), mix(vec3(.13, .25, .42), vec3(.045, .075, .15), bas), pow(smoothstep(-.02, .5, h), .62)) + vec3(1., .50, .20) * (pow(s, 5.) * .30 * bas + pow(s, 60.) * .5 + pow(s, 900.) * 5.);
  jour = mix(jour, vec3(.21, .24, .28), .55 * uPluie);
  return mix(jour, mix(vec3(.040, .056, .092), vec3(.008, .013, .028), smoothstep(-.02, .35, h)), uNuit);
}
vec3 brume(vec3 c, vec3 p) { vec3 d = p - uOeil; float l = length(d); return mix(c, ciel(normalize(vec3(d.x, max(d.y, 0.) + .01, d.z))), 1. - exp(-pow(l * .17, 3.))); }
vec4 rendre(vec3 c, float a) { c = c * (2.51 * c + .03) / (c * (2.43 * c + .59) + .14); return vec4(pow(c, vec3(1. / 2.2)), a); }
`;
const SOL_V = TETE + `uniform ivec2 uGrille; out vec2 vU; out vec3 vP;
void main() { ivec2 q = ivec2(gl_VertexID >> 1, gl_InstanceID + (gl_VertexID & 1)); vU = vec2(q) / vec2(uGrille - 1); vP = lieu(vU, haut(vU)); gl_Position = uVue * vec4(vP, 1.); }`;
const SOL_F = TETE + `uniform sampler2D uPeau, uPA, uPB; uniform float uPQ, uPays, uPas, uHerbe; uniform vec2 uCases; in vec2 vU; in vec3 vP; out vec4 sortie;
void main() {
  vec2 e = vec2(uPas, uPas * uCote.x / uCote.y); float z = haut(vU);
  vec3 a = lieu(vU - vec2(e.x, 0.), haut(vU - vec2(e.x, 0.))), b = lieu(vU + vec2(e.x, 0.), haut(vU + vec2(e.x, 0.))), c = lieu(vU - vec2(0., e.y), haut(vU - vec2(0., e.y))), d = lieu(vU + vec2(0., e.y), haut(vU + vec2(0., e.y))), n = normalize(cross(d - c, b - a));
  // L'ombre des montagnes : on remonte vers le soleil, et l'on regarde si quelque chose dépasse.
  float ombre = 1.; for (int k = 1; k < 15; k++) { float t = float(k * k) * .0011 + float(k) * .0016; vec3 p = vP + uSoleil * t; vec2 u = p.xz / uCote + .5; float r = (haut(u) * uHaut - p.y) / t; ombre = min(ombre, 1. - smoothstep(-.03, .08, r)); }
  ombre *= 1. - .72 * nuage((vP + uSoleil * (.17 / max(uSoleil.y, .15))).xz);
  float creux = 0.; for (int k = 0; k < 6; k++) { float w = float(k) * 1.047; creux += haut(vU + vec2(cos(w), sin(w)) * e * 7.) - z; } creux = clamp(1. - creux / 6. * uHaut * 9., .40, 1.12);
  float g = bruit(vU * 900.) * .5 + bruit(vU * 330.) * .5, raide = 1. - n.y;
  vec3 nue = mix(mix(vec3(.150, .118, .075), vec3(.205, .145, .092), smoothstep(100., 900., z)), vec3(.23, .20, .185), smoothstep(900., 1950., z)); nue = mix(nue, vec3(.155, .125, .11), smoothstep(.12, .4, raide)); nue = mix(nue, vec3(.72, .76, .82), smoothstep(1900., 2420., z + g * 350.) * smoothstep(.5, .25, raide));
  // L'herbe gagne par plaques, depuis les creux.
  float pousse = smoothstep(0., .22, uHerbe * 1.5 - nuees(vU * vec2(9., 6.)) - smoothstep(200., 2400., z) * .25); vec3 peau = pow(texture(uPeau, vU).rgb, vec3(2.2)); peau = mix(vec3(dot(peau, vec3(.3, .55, .15))), peau, .86) * vec3(.74, .70, .68);
  vec3 sol = mix(nue * (.80 + .40 * g), peau, pousse); if (z < 0.) sol = vec3(.13, .125, .10);
  float bas = 1. - smoothstep(.10, .55, uSoleil.y), nl = max(dot(n, uSoleil), 0.) * ombre; vec3 jour = sol * (mix(vec3(2.75, 2.45, 2.05), vec3(3.3, 1.75, .85), bas) * nl + vec3(.30, .38, .52) * creux * (.55 + .45 * n.y));
  // La nuit, la lune éclaire d'en face, et les pays se devinent à leur bord.
  vec3 lune = sol * (vec3(.30, .40, .58) * (.80 * max(dot(n, normalize(vec3(-.55, .62, -.56))), 0.) + .18 * creux)), vu = mix(jour, lune, uNuit);
  if (uPays > 0. && z > 0.) {
    vec2 o = .55 / uCases, k = vU + (vec2(bruit(vU * uCases * .8), bruit(vU * uCases * .8 + 31.)) - .5) * 1.3 / uCases;
    #define PAYS(q) mix(texture(uPA, q), texture(uPB, q), uPQ)
    vec4 p = PAYS(k), x1 = PAYS(k + vec2(o.x, 0.)), x0 = PAYS(k - vec2(o.x, 0.)), y1 = PAYS(k + vec2(0., o.y)), y0 = PAYS(k - vec2(0., o.y)); float plat = smoothstep(.42, .12, raide), bord = smoothstep(.12, .7, length(x1 - x0) + length(y1 - y0)) * plat; vec3 t = pow(p.rgb / max(p.a, .01), vec3(2.2)); t = mix(vec3(dot(t, vec3(.3, .55, .15))), t, .72);
    vu = mix(vu, vu * .5 + t * (.018 + .85 * dot(vu, vec3(.33))), .75 * p.a * uPays * (.35 + .65 * plat)) + t * bord * p.a * uPays * .085;
  }
  sortie = rendre(brume(vu, vP), 1.);
}`;
const MER_V = TETE + `out vec3 vP; void main() { vec2 q = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2. - 1.; vP = vec3(q.x * 14., 0., q.y * 14.); gl_Position = uVue * vec4(vP, 1.); }`;
const MER_F = TETE + `in vec3 vP; out vec4 sortie;
void main() {
  vec2 u = vP.xz / uCote + .5, m = min(u, 1. - u); float dans = smoothstep(0., .07, min(m.x, m.y * uCote.y / uCote.x)), z = haut(clamp(u, 0., 1.)); if (dans > 0. && z > 0.) discard; float fond = mix(900., -z, dans * dans);
  vec3 vers = normalize(vP - uOeil); float loin = length(vP - uOeil), t = uT * .32;
  vec2 q = vP.xz * 21., o = vec2(0.); float a = 1.; mat2 R = mat2(1.); for (int i = 0; i < 5; i++) { o += a * (R * bosse(q + t * (1. + .4 * float(i)) * vec2(.8, .5)).yz) * exp(-loin * .22 * float(i)); q = TOUR * q * 1.93 + 13.; R = R * transpose(TOUR); a *= .62; }
  vec3 n = normalize(vec3(o.x * .045, 1., o.y * .045)), r = reflect(vers, n); r.y = abs(r.y);
  float fre = .025 + .975 * pow(1. - max(dot(-vers, n), 0.), 5.), peu = exp(-fond / 55.);
  vec3 eau = mix(vec3(.006, .026, .046), vec3(.022, .105, .115), peu) * mix(1., .10, uNuit) * (1. - .45 * uPluie), c = mix(eau, ciel(r), min(fre, .8));
  float large = mix(420., 60., smoothstep(1., 5., loin)), s = max(dot(r, uSoleil), 0.); c += vec3(1.3, .66, .28) * pow(s, large) * 1.5 * (1. - uNuit) * (1. - uPluie) * (1. - nuage(vP.xz) * .9);
  float bord = smoothstep(24., 0., fond + 9. * sin(uT * .9 + bruit(vP.xz * 28.) * 9.)); c += vec3(.42, .47, .47) * bord * .30 * mix(1., .10, uNuit) * dans;
  sortie = rendre(brume(c, vP), mix(.99, .72, peu));
}`;
const NUE_V = TETE + `out vec3 vP; void main() { vec2 q = vec2(gl_VertexID & 1, gl_VertexID >> 1) * 2. - 1.; vP = vec3(q.x * 5., .17, q.y * 5.); gl_Position = uVue * vec4(vP, 1.); }`;
const NUE_F = TETE + `in vec3 vP; out vec4 sortie;
void main() { float a = nuage(vP.xz), b = nuage(vP.xz + uSoleil.xz * .05), l = length(vP.xz); if (a < .01) discard; vec3 c = mix(vec3(.58, .56, .56), vec3(.17, .19, .23), clamp(a * .55 + (b - a) * .9 + .2, 0., 1.)) * mix(1., .16, uNuit); sortie = rendre(brume(c, vP), a * .74 * smoothstep(4.6, 1.6, l)); }`;
const CIEL_V = TETE + `out vec2 vQ; void main() { vQ = vec2(gl_VertexID == 1 ? 3. : -1., gl_VertexID == 2 ? 3. : -1.); gl_Position = vec4(vQ, 1., 1.); }`;
const CIEL_F = TETE + `uniform vec3 uX, uY, uZ; in vec2 vQ; out vec4 sortie;
void main() { vec3 d = normalize(uX * vQ.x + uY * vQ.y + uZ), c = ciel(d); vec2 q = vec2(atan(d.z, d.x) * 90., d.y * 110.), i = floor(q); float a = alea(i); vec2 p = fract(q) - .5 - (vec2(alea(i + 3.), alea(i + 7.)) - .5) * .7; c += vec3(.8, .9, 1.) * step(.93, a) * smoothstep(.09, .0, length(p)) * uNuit * smoothstep(.02, .25, d.y) * (.5 + .5 * sin(uT * (1. + a) + a * 99.)); sortie = rendre(c, 1.); }`;
// Une ville : une lueur au ras du sol. Un malheur : un éclat, puis un anneau qui s'ouvre.
const FEU_V = TETE + `layout(location=0) in vec4 aP; layout(location=1) in vec4 aC; uniform float uEcran; out vec4 vC; out float vA;
void main() { vec3 p = lieu(aP.xy, max(haut(aP.xy), 0.)) + vec3(0., .004, 0.); gl_Position = uVue * vec4(p, 1.); float t = aP.z * uEcran / gl_Position.w; vC = vec4(aC.rgb, aC.a * min(1., t / 2.6)); vA = aP.w; gl_PointSize = clamp(t, 2.6, 260.); gl_Position.z -= .004 * gl_Position.w; }`;
const FEU_F = TETE + `in vec4 vC; in float vA; out vec4 sortie; void main() { float d = length(gl_PointCoord - .5) * 2.; float f = vA < 0. ? pow(max(0., 1. - d), 2.6) * .8 + .8 * smoothstep(.26, .0, d) : smoothstep(.11, 0., abs(d - vA)) * (1. - vA) + pow(max(0., 1. - d), 3.) * (1. - vA) * (1. - vA) * .9; sortie = vec4(vC.rgb * f * vC.a, 0.); }`;

function programme(v, f) {
  const p = g.createProgram(); for (const [t, s] of [[g.VERTEX_SHADER, v], [g.FRAGMENT_SHADER, f]]) { const x = g.createShader(t); g.shaderSource(x, s); g.compileShader(x); if (!g.getShaderParameter(x, g.COMPILE_STATUS)) throw new Error(g.getShaderInfoLog(x)); g.attachShader(p, x); }
  g.linkProgram(p); if (!g.getProgramParameter(p, g.LINK_STATUS)) throw new Error(g.getProgramInfoLog(p));
  const u = {}; for (let i = g.getProgramParameter(p, g.ACTIVE_UNIFORMS) - 1; i >= 0; i--) { const n = g.getActiveUniform(p, i).name; u[n] = g.getUniformLocation(p, n); } return { p, u };
}
function texture(filtre = g.LINEAR) { const t = g.createTexture(); g.bindTexture(g.TEXTURE_2D, t); for (const [k, v] of [[g.TEXTURE_MIN_FILTER, filtre], [g.TEXTURE_MAG_FILTER, filtre], [g.TEXTURE_WRAP_S, g.CLAMP_TO_EDGE], [g.TEXTURE_WRAP_T, g.CLAMP_TO_EDGE]]) g.texParameteri(g.TEXTURE_2D, k, v); return t; }
function verserHaut(t, o) { const v = new Float32Array(o.z.length); for (let i = 0; i < v.length; i++) v[i] = o.z[i] / 4 - 4096; g.bindTexture(g.TEXTURE_2D, t); g.pixelStorei(g.UNPACK_ALIGNMENT, 4); g.texImage2D(g.TEXTURE_2D, 0, g.R16F, o.l, o.h, 0, g.RED, g.FLOAT, v); }
function verserPays(t, o) { const v = new Uint8Array(o.pays.length * 4); for (let i = 0; i < o.pays.length; i++) if (o.pays[i] < 255) { const c = TEINTES[o.pays[i] % 16]; v[i * 4] = c[0]; v[i * 4 + 1] = c[1]; v[i * 4 + 2] = c[2]; v[i * 4 + 3] = 255; } g.bindTexture(g.TEXTURE_2D, t); g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, o.l, o.h, 0, g.RGBA, g.UNSIGNED_BYTE, v); }

// ---------- Où l'on en est ----------

/// `k` : l'ébauche qu'on voit ; `habit` : de la terre nue à la terre verte ; `a` : l'année. `depuis` : les secondes du soir.
const S = { k: 0, habit: 0, a: 0, i: 0, depuis: 0, finie: 0, eclats: [], dit: 0, dits: [], posees: [-1, -1], pays: [-1, -1], lac: .55, pente: .27, zoom: 1.95, tourne: 0 };
/// L'ébauche où la terre est finie : on ne le sait qu'à la fin, on le suppose avant.
const bout = () => peau ? terres.length - 1 : Math.max(60, terres.length);
function avancer(dt) {
  if (!etat) return;
  const relief = terres.length, fini = !!peau;
  // Un monde repris a déjà sa terre et son passé : on entre où il en est.
  if (fini && !relief && annees.length && S.habit < 1) { S.habit = 1; S.a = annees[0].an; }
  if (S.k < relief - 1 || !fini) S.k = Math.min(S.k + dt * EBAUCHES, Math.max(relief - 1.001, 0));
  if (fini && S.k >= relief - 1.01) S.habit = Math.min(1, S.habit + dt / HABILLER);
  if (S.habit >= 1 && annees.length) {
    S.depuis += dt; const bout = annees[annees.length - 1].an, reste = bout - S.a;
    // On rattrape le monde qui se fait, sans jamais le dépasser. Quand chaque année lui coûte, on va à son pas.
    if (S.depuis > 2.6) S.a = Math.min(bout, S.a + dt * borner(reste / 3, etat.pret ? ANS[0] : .15, ANS[1]) * doux(2.6, 7, S.depuis));
    while (S.i < annees.length - 1 && annees[S.i + 1].an <= S.a) { S.i++; passer(annees[S.i], annees[S.i - 1]); }
    if (etat.pret && annees.length === etat.annees && S.a >= bout - .01) S.finie += dt;
  }
  S.tourne += CALME ? 0 : dt * .017;
}
/// Une année vient de passer : ce qui y est arrivé.
function passer(o) {
  const n = Math.min(o.ex.length, 60); for (let j = 0; j < n; j++) S.eclats.push({ x: o.ex[j] / etat.l, y: o.ey[j] / etat.h, n: o.en[j], q: o.eq[j], t: -(de(o.an * 61 + j) + .5) * .5 });
  for (let j = 0; j < Math.min(o.mx.length, 90); j++) S.eclats.push({ x: o.mx[j] / etat.l, y: o.my[j] / etat.h, n: o.mn[j], q: 5, t: -j / 90 * .6 });
  if (S.eclats.length > 900) S.eclats.splice(0, S.eclats.length - 900); for (const [a, p, s] of o.dits) S.dits.push({ a, p, s });
}

// ---------- Peindre ----------

const P = {}, B = {}; let grille = [768, 512];
function preparer() {
  P.sol = programme(SOL_V, SOL_F); P.mer = programme(MER_V, MER_F); P.ciel = programme(CIEL_V, CIEL_F); P.nue = programme(NUE_V, NUE_F); P.feu = programme(FEU_V, FEU_F);
  B.A = texture(); B.B = texture(); B.C = texture(); B.peau = texture(); B.PA = texture(); B.PB = texture(); B.vide = g.createVertexArray(); B.feux = g.createVertexArray(); g.bindVertexArray(B.feux); B.tampon = g.createBuffer(); g.bindBuffer(g.ARRAY_BUFFER, B.tampon);
  for (const i of [0, 1]) { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, 4, g.FLOAT, false, 32, i * 16); } g.bindVertexArray(null);
  for (const t of [B.A, B.B, B.C]) { g.bindTexture(g.TEXTURE_2D, t); g.texImage2D(g.TEXTURE_2D, 0, g.R16F, 1, 1, 0, g.RED, g.FLOAT, new Float32Array([-900])); } for (const t of [B.peau, B.PA, B.PB]) { g.bindTexture(g.TEXTURE_2D, t); g.texImage2D(g.TEXTURE_2D, 0, g.RGBA8, 1, 1, 0, g.RGBA, g.UNSIGNED_BYTE, new Uint8Array(4)); }
}
const croix = (a, b) => [a[1] * b[2] - a[2] * b[1], a[2] * b[0] - a[0] * b[2], a[0] * b[1] - a[1] * b[0]], unite = v => { const l = Math.hypot(...v); return v.map(x => x / l); }, points = (a, b) => a[0] * b[0] + a[1] * b[1] + a[2] * b[2];
function camera(rapport) {
  // Du ras de l'eau, quand la terre en sort, jusqu'en l'air, quand il y a un monde à regarder.
  const monte = doux(0, 1, S.habit), z = S.zoom * entre(.98, 1.17, monte), pente = borner(S.pente + monte * .56, .06, 1.45), lac = S.lac + S.tourne, vise = [0, 0, 0];
  const o = [vise[0] + Math.sin(lac) * Math.cos(pente) * z, vise[1] + Math.sin(pente) * z, vise[2] + Math.cos(lac) * Math.cos(pente) * z], f = unite(vise.map((v, i) => v - o[i])), x = unite(croix(f, [0, 1, 0])), y = croix(x, f), k = 1 / Math.tan(.36 * Math.max(1, 1.25 / rapport)), a = .02, b = 30;
  const V = [[x[0], y[0], -f[0]], [x[1], y[1], -f[1]], [x[2], y[2], -f[2]]], t = [-points(x, o), -points(y, o), points(f, o)], M = new Float32Array(16);
  for (let c = 0; c < 3; c++) { M[c * 4] = V[c][0] * k / rapport; M[c * 4 + 1] = V[c][1] * k; M[c * 4 + 2] = V[c][2] * (a + b) / (a - b); M[c * 4 + 3] = -V[c][2]; }
  M[12] = t[0] * k / rapport; M[13] = t[1] * k; M[14] = t[2] * (a + b) / (a - b) + 2 * a * b / (a - b); M[15] = -t[2];
  // Le monde se tient un peu au-dessus du milieu : le bas de l'image est pour les mots.
  const leve = entre(-.02, .17, monte); for (let c = 0; c < 4; c++) M[c * 4 + 1] += leve * M[c * 4 + 3];
  return { M, o, x: x.map(v => v * rapport / k), y: y.map(v => v / k), z: f.map((v, i) => v - y[i] * leve / k), k };
}
function peindre(temps) {
  const r = Math.min(devicePixelRatio || 1, 1.5, finesse / innerWidth), L = Math.round(innerWidth * r), H = Math.round(innerHeight * r); if (toile.width !== L || toile.height !== H) { toile.width = L; toile.height = H; }
  g.viewport(0, 0, L, H); const c = camera(L / H);
  // Le soleil se lève sur l'eau, monte, et se couche quand les bateaux arrivent. Il tourne avec nous : la terre reste éclairée de côté.
  const p = terres.length || !peau ? S.k / bout() : 1, nuit = doux(.5, 7.5, S.depuis), haut = entre(entre(.10, .66, doux(.05, 1, p)), .08, doux(0, 5.5, S.depuis)), cap = S.tourne + .55 + Math.PI + entre(entre(-.35, -1.25, doux(0, .8, p)), .9, doux(0, 5.5, S.depuis)), soleil = unite([Math.sin(cap), haut, Math.cos(cap)]), pluie = doux(.02, .30, S.habit) * (1 - doux(.62, 1, S.habit));
  const e = Math.floor(S.k), q = S.k - e; if (terres.length) { const [a, b] = [e, Math.min(e + 1, terres.length - 1)]; if (S.posees[0] !== a) { if (S.posees[1] === a) { [B.A, B.B] = [B.B, B.A]; S.posees = [a, -1]; } else { verserHaut(B.A, terres[a]); S.posees[0] = a; } } if (S.posees[1] !== b) { verserHaut(B.B, terres[b]); S.posees[1] = b; } }
  if (peau && !B.habit) { B.habit = true; verserHaut(B.C, peau); g.bindTexture(g.TEXTURE_2D, B.peau); g.pixelStorei(g.UNPACK_ALIGNMENT, 1); g.texImage2D(g.TEXTURE_2D, 0, g.RGB8, peau.l, peau.h, 0, g.RGB, g.UNSIGNED_BYTE, peau.rvb); g.pixelStorei(g.UNPACK_ALIGNMENT, 4); }
  const ici = annees[S.i], suit = annees[Math.min(S.i + 1, annees.length - 1)], part = ici && suit !== ici ? borner((S.a - ici.an) / Math.max(suit.an - ici.an, 1e-6), 0, 1) : 0;
  if (ici) { const a = S.i, b = Math.min(S.i + 1, annees.length - 1); if (S.pays[0] !== a) { if (S.pays[1] === a) { [B.PA, B.PB] = [B.PB, B.PA]; S.pays = [a, -1]; } else { verserPays(B.PA, annees[a]); S.pays[0] = a; } } if (S.pays[1] !== b) { verserPays(B.PB, annees[b]); S.pays[1] = b; } }
  const cote = [2, 2 * (etat ? etat.h / etat.l : .667)], l = etat ? etat.l : 768;
  const commun = u => {
    g.uniformMatrix4fv(u.uVue, false, c.M); if (u.uOeil) g.uniform3fv(u.uOeil, c.o); if (u.uSoleil) g.uniform3fv(u.uSoleil, soleil); if (u.uCote) g.uniform2fv(u.uCote, cote); if (u.uHaut) g.uniform1f(u.uHaut, 3.2e-5 * (768 / l) ** .45); if (u.uNait) g.uniform1f(u.uNait, terres.length ? doux(-1, 9, S.k) : 1);
    for (const [n, v] of [["uQ", q], ["uFin", terres.length ? doux(0, .30, S.habit) : 1], ["uNuit", nuit], ["uPluie", pluie], ["uHerbe", terres.length ? S.habit : 1], ["uT", temps % 3600]]) if (u[n]) g.uniform1f(u[n], v);
    [["uA", B.A], ["uB", B.B], ["uC", B.C], ["uPeau", B.peau], ["uPA", B.PA], ["uPB", B.PB]].forEach(([n, t], i) => { g.activeTexture(g.TEXTURE0 + i); g.bindTexture(g.TEXTURE_2D, t); if (u[n]) g.uniform1i(u[n], i); });
  };
  g.disable(g.BLEND); g.disable(g.DEPTH_TEST); g.depthMask(true); g.clear(g.DEPTH_BUFFER_BIT); g.bindVertexArray(B.vide);
  g.useProgram(P.ciel.p); commun(P.ciel.u); g.uniform3fv(P.ciel.u.uX, c.x); g.uniform3fv(P.ciel.u.uY, c.y); g.uniform3fv(P.ciel.u.uZ, c.z); g.drawArrays(g.TRIANGLES, 0, 3);
  g.enable(g.DEPTH_TEST); g.depthFunc(g.LEQUAL);
  const large = Math.min(768, Math.ceil(finesse / 2)); grille = [large, Math.round(large * cote[1] / 2)]; g.useProgram(P.sol.p); commun(P.sol.u); g.uniform2i(P.sol.u.uGrille, ...grille); g.uniform1f(P.sol.u.uPas, 1 / (S.habit > .15 && peau ? peau.l : terres[0]?.l || 384)); g.uniform1f(P.sol.u.uPQ, part); g.uniform1f(P.sol.u.uPays, doux(3, 8, S.depuis)); g.uniform2f(P.sol.u.uCases, ici?.l || 192, ici?.h || 128);
  g.drawArraysInstanced(g.TRIANGLE_STRIP, 0, 2 * grille[0], grille[1] - 1);
  g.enable(g.BLEND); g.blendFunc(g.SRC_ALPHA, g.ONE_MINUS_SRC_ALPHA); g.useProgram(P.mer.p); commun(P.mer.u); g.drawArrays(g.TRIANGLE_STRIP, 0, 4);
  if (pluie > .01) { g.useProgram(P.nue.p); commun(P.nue.u); g.depthMask(false); g.drawArrays(g.TRIANGLE_STRIP, 0, 4); g.depthMask(true); }
  const n = lumieres(ici, suit, part, nuit, temps); if (n) { g.useProgram(P.feu.p); commun(P.feu.u); g.uniform1f(P.feu.u.uEcran, H * c.k); g.blendFunc(g.ONE, g.ONE); g.depthMask(false); g.bindVertexArray(B.feux); g.drawArrays(g.POINTS, 0, n); g.depthMask(true); }
}
let paquet = new Float32Array(1 << 16);
/// Les villes d'une année glissent vers celles de la suivante ; les malheurs s'ouvrent et passent. Chaque village est poussé un peu de côté : posés au centre de leur case, ils feraient un damier.
function lumieres(ici, suit, part, nuit, temps) {
  let n = 0; const mettre = (x, y, t, a, c, f) => { if ((n + 1) * 8 > paquet.length) { const w = new Float32Array(paquet.length * 2); w.set(paquet); paquet = w; } paquet.set([x, y, t, a, c[0], c[1], c[2], f], n * 8); n++; };
  if (ici && nuit > .02) {
    if (!suit.par) { suit.par = new Map(); for (let i = 0; i < suit.vx.length; i++) suit.par.set(suit.vx[i] * 8192 + suit.vy[i], suit.vn[i]); } if (!ici.par) { ici.par = new Map(); for (let i = 0; i < ici.vx.length; i++) ici.par.set(ici.vx[i] * 8192 + ici.vy[i], ici.vn[i]); }
    const l = etat.l, gros = Math.sqrt(l / 768), feu = (k, a, b) => { const v = entre(a, b, part); if (v < 1) return; const x = Math.floor(k / 8192), y = k % 8192, s = Math.sqrt(v), f = Math.min(1, .16 + s / 95); mettre((x + de(k) * 3) / l, (y + de(k + .5) * 3) / etat.h, (.0052 + s * .00025) / Math.sqrt(gros), -1, [1, .66 + .18 * f, .30 + .36 * f], nuit * Math.min(1, .15 + s / 75)); };
    for (const [k, v] of ici.par) feu(k, v, suit.par.get(k) || 0); if (suit !== ici) for (const [k, v] of suit.par) if (!ici.par.has(k)) feu(k, 0, v);
  }
  // Pendant que la terre se fait, le feu sort par les volcans.
  if (peau && S.habit < .5 && terres.length) for (const [x, y] of peau.volcans) { const b = .75 + .25 * Math.sin(temps * 2.3 + x) * Math.sin(temps * 3.7 + y); mettre(x / etat.l, y / etat.h, .05 * b, -1, [1, .26, .05], doux(6, 16, S.k) * (1 - doux(.1, .5, S.habit)) * b * .9); }
  const TON = [[1, .13, .08], [.62, .95, .25], [1, .50, .10], [.25, .75, 1], [.80, .55, 1], [1, .80, .55]];
  for (const e of S.eclats) { if (e.t < 0) continue; const s = Math.log2(1 + e.n / 40), marche = e.q === 5; mettre(e.x, e.y, marche ? .009 + e.n * 1.2e-7 : .016 + .0125 * s, marche ? -1 : e.t, TON[e.q], marche ? .5 * (1 - e.t) : Math.min(.75, .22 + s * .075)); }
  if (n) { g.bindBuffer(g.ARRAY_BUFFER, B.tampon); g.bufferData(g.ARRAY_BUFFER, paquet.subarray(0, n * 8), g.STREAM_DRAW); } return n;
}

// ---------- Dire ----------

const de = k => { const x = Math.sin(k * 12.9898) * 43758.5453; return x - Math.floor(x) - .5; };
const poser = (s, t) => { const e = $(s); if (e.textContent !== t) e.textContent = t; };
function dire(temps) {
  const tete = $("header"), ici = annees[S.i], ans = S.depuis > 1.2; tete.classList.toggle("mots", !ans);
  if (rompu) { tete.classList.add("mots"); poser("header strong", "On a perdu le fil."); poser("header span", "Le programme s'est arrêté. Relance-le : il reprendra où il en était."); return; }
  if (!ans) { const p = terres.length ? S.k / bout() : 0; poser("header strong", !etat ? "Un monde naît." : S.habit > .25 ? "Il pleut, et l'herbe pousse." : S.habit > 0 ? "L'eau trouve son chemin." : p < .12 ? "La terre sort de l'eau." : p < .62 ? "Elle se plisse, et l'eau la creuse." : "Les montagnes s'usent."); poser("header span", etat ? `${milliers(etat.l)} kilomètres sur ${milliers(etat.h)}, graine ${etat.graine}` : ""); }
  else { poser("header strong", String(Math.max(1, Math.floor(S.a)))); const s = annees[Math.min(S.i + 1, annees.length - 1)], t = s !== ici ? borner((S.a - ici.an) / (s.an - ici.an), 0, 1) : 0, v = Math.round(entre(ici.vivants, s.vivants, t)); poser("header span", v ? `${milliers(v)} vivants${ici.trones > 1 ? `, ${milliers(ici.trones)} pays` : ""}` : "Il n'y a plus personne."); }
  $("#ou i").style.width = (ans ? Math.min(100, 100 * S.a / etat.jusque) : 0) + "%";
  // Une phrase à la fois, le temps de la lire ; de toutes celles qu'on a passées, la plus lourde.
  const d = $("#dit"); if (S.finie > 1.2) { d.classList.remove("la"); const f = $("#fin"); if (f.hidden) { const o = annees[annees.length - 1]; f.hidden = false; $("#fin p").textContent = `${o.an === 1 ? "Un an a passé" : (o.an === 1000 ? "Mille" : milliers(o.an)) + " ans ont passé"}. ${milliers(o.nes)} personnes ont vécu là. ${o.vivants ? milliers(o.vivants) + " y sont encore." : "Il n'en reste aucune."}`; if (o.an !== 1000) poser("#fin a", "Regarder le film"); $("#fin a").focus({ preventScroll: true }); document.title = "Le monde est prêt"; } return; }
  if (temps > S.dit && S.dits.length) { const x = S.dits.reduce((a, b) => b.p > a.p ? b : a); S.dits = []; d.classList.remove("la"); setTimeout(() => { d.textContent = x.s; d.classList.add("la"); }, 420); S.dit = temps + 1.6 + x.s.length * .042; } else if (temps > S.dit + 1.5) d.classList.remove("la");
}

// ---------- Tourner autour ----------

let tient = null; const doigts = new Map();
toile.addEventListener("pointerdown", e => { toile.setPointerCapture(e.pointerId); doigts.set(e.pointerId, [e.clientX, e.clientY]); tient = [e.clientX, e.clientY]; });
toile.addEventListener("pointermove", e => {
  if (!doigts.has(e.pointerId)) return; const avant = doigts.get(e.pointerId);
  if (doigts.size === 2) { const autre = [...doigts].find(([k]) => k !== e.pointerId)[1], a = Math.hypot(avant[0] - autre[0], avant[1] - autre[1]), b = Math.hypot(e.clientX - autre[0], e.clientY - autre[1]); S.zoom = borner(S.zoom * a / Math.max(b, 1), .5, 4); }
  else { S.lac -= (e.clientX - avant[0]) * .005; S.pente = borner(S.pente + (e.clientY - avant[1]) * .004, -.2, 1.1); } doigts.set(e.pointerId, [e.clientX, e.clientY]);
});
for (const k of ["pointerup", "pointercancel"]) toile.addEventListener(k, e => doigts.delete(e.pointerId));
toile.addEventListener("wheel", e => { e.preventDefault(); S.zoom = borner(S.zoom * Math.exp(e.deltaY * .001), .5, 4); }, { passive: false });

// Sur une machine sans accélération graphique, une image lente ne doit pas retarder toutes les suivantes.
let avant = 0, finesse = 2560, lentes = 0;
function image(ms) {
  const t = ms / 1000, dt = Math.min(t - avant, .5);
  if (!document.hidden && avant && dt > .085) {
    if (++lentes >= 3) { finesse = Math.max(480, Math.min(toile.width, finesse) * .75); lentes = 0; }
  } else lentes = 0;
  avant = t; avancer(dt); for (const e of S.eclats) e.t += dt / (e.q === 5 ? .8 : 1.9); S.eclats = S.eclats.filter(e => e.t < 1);
  peindre(t); dire(t); document.body.dataset.pret = etat ? "1" : ""; requestAnimationFrame(image);
}
if (!g) { $("header strong").textContent = "Cette page a besoin de WebGL 2."; $("header span").textContent = "Le monde se fait quand même : le terminal dit où il en est."; } else { preparer(); suivre(); requestAnimationFrame(image); }
