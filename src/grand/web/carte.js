// La carte : où l'on regarde, ce qu'on écrit dessus, et ce qui s'y passe.
//
// Repères : `V` est le regard (milieu en km, `e` points d'écran par km). `voler()` y mène en douceur. `Calques` dit ce qu'on montre. `dessiner()` pose les noms, les armées et les éclats par-dessus la terre ; `sous()` dit ce qu'il y a sous la souris.

const terre = $("#terre"), carte = $("#carte"), plume = carte.getContext("2d");
const V = { x: 0, y: 0, e: 1, l: 0, h: 0, ratio: 1 };
const Calques = { pays: true, noms: true, armees: true, poudre: false };
const RECIT = '"Iowan Old Style","Palatino Linotype",Palatino,"URW Palladio L",P052,Georgia,serif', OUTIL = 'system-ui,"Segoe UI",Roboto,"Noto Sans",sans-serif';
/// Le plus près qu'on puisse voir : six points d'écran par mètre dans la rue, quarante-cinq dans un pré où l'on se bat.
const lePlusPres = () => Scene ? 45000 : 6000;
let peintre = null, sale = true, choisi = -1, vol = null;

const versX = x => (x - V.x) * V.e + V.l / 2, versY = y => (y - V.y) * V.e + V.h / 2;
const monde = (px, py) => [(px - V.l / 2) / V.e + V.x, (py - V.h / 2) / V.e + V.y];
const eTout = () => Math.min(V.l / F.l, V.h / F.h) * 1.0;
function tailler() {
  V.ratio = Math.min(window.devicePixelRatio || 1, 2); V.l = innerWidth; V.h = innerHeight;
  for (const c of [terre, carte]) { c.width = Math.round(V.l * V.ratio); c.height = Math.round(V.h * V.ratio); }
  sale = true;
}
function tenir() { V.e = borner(V.e, eTout() * .8, lePlusPres()); V.x = borner(V.x, 0, F.l); V.y = borner(V.y, 0, F.h); sale = true; }
/// Tout le monde à l'écran, au-dessus de la frise et à gauche de la page ouverte.
function toutVoir(duree = 900) { const cote = pris(), e = Math.min((V.l - cote) / F.l, (V.h - 96) / F.h) * 1.02; return voler(F.l / 2 + cote / 2 / e, F.h / 2 + 48 / e, e, duree); }
/// La largeur que la page ouverte prend à la carte.
const pris = () => panneau.hidden || V.l <= 860 ? 0 : panneau.offsetWidth;

// ---------- Se déplacer ----------

/// Va quelque part en prenant de la hauteur en chemin, comme un oiseau (van Wijk et Nuij, 2003).
function voler(x, y, e, duree) {
  e = borner(e, eTout() * .8, lePlusPres());
  if (!duree) { vol = null; V.x = x; V.y = y; V.e = e; tenir(); return Promise.resolve(); }
  const w0 = V.l / V.e, w1 = V.l / e, d = Math.hypot(x - V.x, y - V.y), x0 = V.x, y0 = V.y, r = 1.35;
  let S, w, u;
  if (d < w0 * 1e-3) { S = Math.abs(Math.log(w1 / w0)) / r; const k = w1 < w0 ? -1 : 1; w = s => w0 * Math.exp(k * r * s); u = () => 0; }
  else {
    const b0 = (w1 * w1 - w0 * w0 + r ** 4 * d * d) / (2 * w0 * r * r * d), b1 = (w1 * w1 - w0 * w0 - r ** 4 * d * d) / (2 * w1 * r * r * d);
    const r0 = Math.log(Math.sqrt(b0 * b0 + 1) - b0), r1 = Math.log(Math.sqrt(b1 * b1 + 1) - b1);
    S = (r1 - r0) / r; w = s => w0 * Math.cosh(r0) / Math.cosh(r * s + r0); u = s => (w0 / (r * r) * (Math.cosh(r0) * Math.tanh(r * s + r0) - Math.sinh(r0))) / d;
  }
  if (matchMedia("(prefers-reduced-motion: reduce)").matches) duree = Math.min(duree, 1);
  return new Promise(fini => { vol = { debut: performance.now(), duree, pas: t => { const k = t < .5 ? 2 * t * t : 1 - (2 - 2 * t) ** 2 / 2, s = k * S; V.e = V.l / (t >= 1 ? w1 : w(s)); const q = t >= 1 ? 1 : u(s); V.x = entre(x0, x, q); V.y = entre(y0, y, q); }, fini }; sale = true; });
}
function avancerLeVol(t) { if (!vol) return; const k = Math.min((t - vol.debut) / vol.duree, 1); vol.pas(Math.max(k, 0)); sale = true; if (k >= 1) { const f = vol.fini; vol = null; f(); } }

function ecouter() {
  let prise = null, bouge = false; const doigts = new Map();
  const zoomer = (px, py, k) => { const [x, y] = monde(px, py); V.e = borner(V.e * k, eTout() * .8, lePlusPres()); V.x = x - (px - V.l / 2) / V.e; V.y = y - (py - V.h / 2) / V.e; vol = null; tenir(); };
  carte.addEventListener("pointerdown", e => { carte.setPointerCapture(e.pointerId); doigts.set(e.pointerId, [e.clientX, e.clientY]); prise = [e.clientX, e.clientY]; bouge = false; vol = null; carte.focus({ preventScroll: true }); });
  carte.addEventListener("pointermove", e => {
    if (!doigts.has(e.pointerId)) { survoler(e.clientX, e.clientY); return; }
    const avant = doigts.get(e.pointerId); doigts.set(e.pointerId, [e.clientX, e.clientY]);
    if (doigts.size === 2) { const [a, b] = [...doigts.values()], d = Math.hypot(a[0] - b[0], a[1] - b[1]); if (prise.d) zoomer((a[0] + b[0]) / 2, (a[1] + b[1]) / 2, d / prise.d); prise.d = d; bouge = true; return; }
    if (Math.hypot(e.clientX - prise[0], e.clientY - prise[1]) > 4) bouge = true;
    if (bouge) { if (Scene) Scene.lacher?.(); V.x -= (e.clientX - avant[0]) / V.e; V.y -= (e.clientY - avant[1]) / V.e; tenir(); carte.classList.add("tire"); $("#bulle").hidden = true; }
  });
  const lacher = e => { doigts.delete(e.pointerId); carte.classList.remove("tire"); if (!bouge && e.type === "pointerup") cliquer(e.clientX, e.clientY); };
  carte.addEventListener("pointerup", lacher); carte.addEventListener("pointercancel", lacher);
  carte.addEventListener("pointerleave", () => { $("#bulle").hidden = true; });
  carte.addEventListener("wheel", e => { e.preventDefault(); zoomer(e.clientX, e.clientY, Math.exp(-borner(e.deltaY, -240, 240) * (e.deltaMode ? .05 : .0016))); }, { passive: false });
  carte.addEventListener("dblclick", e => { const [x, y] = monde(e.clientX, e.clientY); voler(x, y, V.e * 3, 500); });
  addEventListener("resize", () => { tailler(); tenir(); });
}

// ---------- Ce qu'il y a sous la souris ----------

/// Le village vivant le plus proche, et ce qu'on y voit : lui s'il est sous la souris, sinon le pays.
function sous(px, py) {
  const [x, y] = monde(px, py), pas = F.pas, cl = F.l / pas, cx = Math.floor(x / pas), cy = Math.floor(y / pas);
  if (cx < 0 || cy < 0 || cx >= cl || cy >= F.h / pas) return null;
  let mieux = -1, d = 1e9;
  for (let k = 0; k < 8; k++) { const l = M.cand[(cy * cl + cx) * 8 + k]; if (l === NUL) break; if (!E.vit[l]) continue; const q = Math.hypot(M.lx[l] - x, M.ly[l] - y); if (q < d) { d = q; mieux = l; } }
  // En mer, un port tout proche compte encore.
  if (mieux < 0) return null;
  return { lieu: mieux, pres: d * V.e < 9 || V.e > 60 && d < 1.5, pays: E.tete[mieux], loin: d };
}
let vise = null;
function survoler(px, py) {
  const b = $("#bulle"), scene = Scene?.survoler?.(px, py), g = Scene ? null : Gens.sous(px, py);
  if (scene) { const [t, ...u] = scene, a = document.createElement("strong"); a.textContent = t; b.replaceChildren(a, ...u.filter(Boolean).map(s => { const c = document.createElement("span"); c.textContent = s; return c; })); vise = null; carte.classList.add("vise"); poserLaBulle(px, py); return; }
  if (Scene?.survoler) { b.hidden = true; carte.classList.remove("vise"); return; }
  if (g) { const [t, u] = Gens.dire(g), a = document.createElement("strong"), c = document.createElement("span"); a.textContent = t; c.textContent = u; b.replaceChildren(a, c); vise = null; carte.classList.add("vise"); poserLaBulle(px, py); return; }
  const s = sous(px, py);
  carte.classList.toggle("vise", !!s);
  if (!s || s.loin > 26) { b.hidden = true; return; }
  const cle = s.lieu + (s.pres ? "l" : "f");
  if (vise !== cle || b.hidden) {
    vise = cle; b.textContent = "";
    const t = document.createElement("strong"), u = document.createElement("span");
    const pays = s.pays === NUL ? "à personne" : E.nomPays(s.pays);
    if (s.pres) { t.textContent = M.noms_lieux[s.lieu]; u.textContent = milliers(E.gens[s.lieu]) + " personnes, " + pays; }
    else { t.textContent = pays[0].toUpperCase() + pays.slice(1); u.textContent = M.noms_lieux[s.lieu]; }
    b.append(t, u);
  }
  poserLaBulle(px, py);
}
function poserLaBulle(px, py) { const b = $("#bulle"); b.hidden = false; const l = b.offsetWidth; b.style.transform = `translate(${Math.min(px + 14, V.l - l - 8)}px, ${py + 16 + b.offsetHeight > V.h ? py - b.offsetHeight - 10 : py + 16}px)`; }
function cliquer(px, py) {
  if (Scene?.cliquer) { Scene.cliquer(px, py); return; }
  const g = Gens.sous(px, py);
  if (g) { if (g.qui) { Gens.choisi = g.qui.p[0]; lire("p" + g.qui.p[0]); } else Gens.page(g.chez); return; }
  // Un éclat d'abord : c'est petit, et cela ne dure pas.
  for (const x of eclats) if (x.px && Math.hypot(x.px - px, x.py - py) < 13) { lire("e" + M.e_id[x.i]); return; }
  const s = sous(px, py);
  if (!s || s.loin > 26) { fermer(); return; }
  if (s.pres || s.pays === NUL) lire("l" + s.lieu); else lire("f" + s.pays);
}

// ---------- Ce qui se passe ----------

/// Ce que chaque genre d'événement laisse voir. Rien : on ne dessine pas.
const VUS = { Bataille: "choc", Sac: "feu", Incendie: "feu", Raid: "feu", Eruption: "volcan", Tremblement: "onde", Vague: "vague", DigueRompue: "vague", LacSouffle: "onde", DernierSort: "sort", Sortilege: "sort", Danse: "onde", Couronne: "or", Empire: "or", ChantierFini: "or", Savoir: "or", Gueux: "feu", RoiDesGueux: "feu", Croisade: "or", Schisme: "onde", Dragon: "volcan", DragonTue: "or", Verre: "sort", Oubli: "onde", Horde: "feu", Peste: "peste", Ile: "vague", FinDuMonde: "onde", Emeute: "feu", Glace: "vague", Creux: "sort", Ressortis: "sort", Hantise: "sort", Ligue: "or" };
const COULEUR = { choc: [255, 122, 82], feu: [255, 142, 60], volcan: [255, 88, 40], onde: [222, 208, 180], vague: [120, 190, 214], sort: [150, 226, 232], or: [233, 196, 106], peste: [150, 170, 90] };
/// Combien de mois un éclat reste, selon son poids et la vitesse.
let duree = 10;
let eclats = [];
function releverLesEclats(d, duree) {
  eclats = [];
  const bas = apres(M.e_date, d - duree * 2.2), haut = apres(M.e_date, d);
  for (let i = bas; i < haut; i++) {
    const quoi = VUS[M.genres[M.e_genre[i]]]; if (!quoi || M.e_lieu[i] === NUL) continue;
    const vie = duree * (.7 + M.e_poids[i] / 66), age = (d - M.e_date[i]) / vie; if (age >= 1) continue;
    eclats.push({ i, quoi, age, poids: M.e_poids[i], x: M.lx[M.e_lieu[i]], y: M.ly[M.e_lieu[i]] });
  }
}
/// Les taches que la carte graphique pose sous les villages : peste, feux, armées en marche.
function taches(d) {
  const v = [], poser = (x, y, r, forme, c, a) => v.push(x, y, r, forme, c[0] / 255, c[1] / 255, c[2] / 255, a);
  const px = 1 / V.e;
  // La peste : une ombre sur chaque lieu où elle est passée, le temps qu'on enterre.
  const bas = apres(M.x_date, d - 26), haut = apres(M.x_date, d);
  for (let i = bas; i < haut; i++) { const l = M.x_lieu[i], age = (d - M.x_date[i]) / 26; poser(M.lx[l], M.ly[l], Math.max(7 + Math.sqrt(M.x_morts[i]) * .34, 5 * px), 0, [26, 20, 34], .62 * (1 - age) * (1 - age) * Math.min(1, M.x_morts[i] / 14 + .3)); }
  for (const e of eclats) {
    const c = COULEUR[e.quoi], k = e.age, s = (1 - k) * (1 - k * .5), r = (4 + e.poids * .15) * px, grand = e.poids > 40;
    if (e.quoi === "peste") continue;
    if (e.quoi === "volcan") poser(e.x, e.y, 24 + 110 * Math.sqrt(k), 0, [40, 34, 34], .5 * (1 - k));
    poser(e.x, e.y, r * (grand ? 1.9 : 1.5), 2, c, s);
    if (e.poids >= 26) poser(e.x, e.y, r * (1.1 + (grand ? 2.4 : 1.4) * Math.sqrt(k)), 1, c, .85 * s);
    if (grand) poser(e.x, e.y, r * (.9 + 1.3 * Math.sqrt(k)), 1, c, .5 * s);
  }
  return v;
}

// ---------- Les armées ----------

let marches = null;
/// Une armée est une suite de haltes : le pas, le lieu, les hommes.
function rangerLesMarches() {
  const par = new Map();
  for (let i = 0; i < M.m_evt.length; i++) { let a = par.get(M.m_evt[i]); if (!a) par.set(M.m_evt[i], a = []); a.push([M.m_quand[i] / 6, M.m_ou[i], M.m_hommes[i]]); }
  marches = [...par].map(([evt, v]) => ({ evt, v, debut: v[0][0], fin: v[v.length - 1][0] + 1.5 })).sort((a, b) => a.debut - b.debut);
  marches.debuts = Float64Array.from(marches, a => a.debut);
}
/// On ne garde derrière elle que les derniers kilomètres : le chemin de toute une campagne couvrirait la carte.
const TRACE = 150;
function dessinerLesArmees(d) {
  const long = duree > 40 ? 8 : 3;
  for (let i = apres(marches.debuts, d) - 1; i >= 0; i--) {
    const a = marches[i]; if (d - a.debut > 30) break; if (d > a.fin + long) continue;
    let k = 0; while (k < a.v.length && a.v[k][0] <= d) k++; if (!k) continue;
    const [quand, ici, hommes] = a.v[k - 1], [x0, y0] = [versX(M.lx[ici]), versY(M.ly[ici])]; if (x0 < -400 || y0 < -400 || x0 > V.l + 400 || y0 > V.h + 400) continue;
    // Le chemin déjà fait, en remontant depuis l'endroit où elle est.
    const pas = []; let reste = TRACE;
    if (k < a.v.length) { const v = Chemins.aller(ici, a.v[k][1]), t = borner((d - quand) / Math.max(a.v[k][0] - quand, .1), 0, 1) * (v.length - 1), n = Math.floor(t); pas.push(...v.slice(0, n + 1).reverse()); if (t > n) pas.unshift([entre(v[n][0], v[n + 1][0], t - n), entre(v[n][1], v[n + 1][1], t - n)]); }
    for (let j = k - 1; j > 0 && pas.length < 240; j--) pas.push(...[...Chemins.aller(a.v[j - 1][1], a.v[j][1])].reverse());
    if (!pas.length) pas.push([M.lx[ici], M.ly[ici]]);
    const pts = [[versX(pas[0][0]), versY(pas[0][1])]];
    for (let j = 1; j < pas.length && reste > 0; j++) { reste -= Math.hypot(pas[j][0] - pas[j - 1][0], pas[j][1] - pas[j - 1][1]); pts.push([versX(pas[j][0]), versY(pas[j][1])]); }
    const fond = d > a.fin ? 1 - (d - a.fin) / long : 1, w = 1 + Math.sqrt(hommes) / 60, t = 3 + Math.sqrt(hommes) / 22, [x, y] = pts[0];
    // Plus c'est vieux, plus c'est pâle : quatre bouts, du plus ancien au plus neuf.
    plume.lineCap = "butt"; plume.lineJoin = "round";
    for (const [c, l, f] of [["20,14,12", w + 1.8, .5], ["250,226,190", w, .92]]) for (let q = 3; q >= 0; q--) { const u = Math.floor(pts.length * q / 4), v = Math.min(pts.length, Math.floor(pts.length * (q + 1) / 4) + 1); if (v - u < 2) continue; plume.beginPath(); for (let j = u; j < v; j++) plume.lineTo(...pts[j]); plume.strokeStyle = `rgba(${c},${f * fond * (1 - q * .24)})`; plume.lineWidth = l; plume.stroke(); }
    // Le gros de la troupe : un bloc, tourné vers là où il va.
    const p = pts[Math.min(2, pts.length - 1)], ang = pts.length > 1 ? Math.atan2(y - p[1], x - p[0]) : 0;
    plume.save(); plume.translate(x, y); plume.rotate(ang); plume.globalAlpha = fond; plume.beginPath();
    [[1.25, 0], [.35, .72], [-.8, .72], [-.8, -.72], [.35, -.72]].forEach(([u, v], i) => i ? plume.lineTo(u * t, v * t) : plume.moveTo(u * t, v * t)); plume.closePath();
    plume.fillStyle = "#f7e3c0"; plume.strokeStyle = "#241a16"; plume.lineWidth = 1.2; plume.fill(); plume.stroke(); plume.restore();
    if (hommes > 6000 && fond > .5) ecrire(milliers(hommes) + " hommes", x, y - t - 6, 12, { gras: 600, coul: "#fbeccb" });
  }
}

// ---------- Écrire ----------

function ecrire(s, x, y, t, o = {}) {
  plume.font = `${o.style || ""} ${o.gras || 400} ${t}px ${o.police || OUTIL}`; plume.textAlign = o.aligne || "center"; plume.textBaseline = "middle";
  plume.lineJoin = "round"; plume.globalAlpha = o.voir ?? 1; plume.strokeStyle = o.bord || "rgba(16,14,14,.72)"; plume.lineWidth = Math.max(2.4, t * .17); plume.strokeText(s, x, y); plume.fillStyle = o.coul || "#f1ebde"; plume.fillText(s, x, y); plume.globalAlpha = 1;
}
/// Des lettres écartées le long d'un axe, un peu cintrées.
function etirer(s, x, y, long, t, ang, voir) {
  plume.font = `400 ${t}px ${RECIT}`; plume.textAlign = "center"; plume.textBaseline = "middle"; plume.lineJoin = "round";
  const l = [...s].map(c => plume.measureText(c).width), somme = l.reduce((a, b) => a + b, 0), jeu = l.length > 1 ? borner((long - somme) / (l.length - 1), t * .02, t * 1.5) : 0;
  const total = somme + jeu * (l.length - 1), R = total * 2.6;
  plume.save(); plume.translate(x, y); plume.rotate(ang); plume.globalAlpha = voir;
  let p = -total / 2;
  for (const passe of [0, 1]) { p = -total / 2; [...s].forEach((c, i) => { const m = p + l[i] / 2, a = m / R; plume.save(); plume.translate(Math.sin(a) * R, R - Math.cos(a) * R - total * total / R / 24); plume.rotate(a); if (passe) { plume.fillStyle = "#fbf4e4"; plume.fillText(c, 0, 0); } else { plume.strokeStyle = "rgba(18,15,14,.55)"; plume.lineWidth = Math.max(2, t * .13); plume.strokeText(c, 0, 0); } plume.restore(); p += l[i] + jeu; }); }
  plume.restore();
}

/// Où écrire le nom de chaque pays : sur son plus grand morceau d'un seul tenant, dans le sens où il s'allonge. Les noms glissent, ils ne sautent pas.
const etiquettes = new Map();
let buts = new Map(), voisins = null, placees = -1;
/// Les paires de villages assez proches pour se toucher, une fois pour toutes.
function rangerLesVoisins() {
  const ici = new Map(), cle = (x, y) => x * 4096 + y, v = [];
  for (let l = 0; l < E.n; l++) { const k = cle(M.lx[l] >> 4, M.ly[l] >> 4); if (!ici.has(k)) ici.set(k, []); ici.get(k).push(l); }
  for (let l = 0; l < E.n; l++) for (let a = -1; a < 2; a++) for (let b = -1; b < 2; b++) for (const m of ici.get(cle((M.lx[l] >> 4) + a, (M.ly[l] >> 4) + b)) || []) if (m < l && Math.hypot(M.lx[l] - M.lx[m], M.ly[l] - M.ly[m]) < 15) v.push(l, m);
  voisins = Uint16Array.from(v);
}
function chercherLesMorceaux() {
  const n = E.n, { tete, vit } = E, pere = new Uint16Array(n); for (let l = 0; l < n; l++) pere[l] = l;
  const racine = l => { while (pere[l] !== l) { pere[l] = pere[pere[l]]; l = pere[l]; } return l; };
  for (let k = 0; k < voisins.length; k += 2) { const a = voisins[k], b = voisins[k + 1]; if (tete[a] === tete[b] && tete[a] !== NUL && vit[a] && vit[b]) pere[racine(a)] = racine(b); }
  const som = new Map();
  for (let l = 0; l < n; l++) {
    if (tete[l] === NUL || !vit[l]) continue;
    const r = racine(l), x = M.lx[l], y = M.ly[l]; let s = som.get(r); if (!s) som.set(r, s = { t: tete[l], n: 0, x: 0, y: 0, xx: 0, yy: 0, xy: 0 });
    s.n++; s.x += x; s.y += y; s.xx += x * x; s.yy += y * y; s.xy += x * y;
  }
  const grands = new Map(); for (const s of som.values()) { const g = grands.get(s.t); if (!g || g.n < s.n) grands.set(s.t, s); }
  buts = new Map();
  for (const [t, s] of grands) {
    const x = s.x / s.n, y = s.y / s.n, a = s.xx / s.n - x * x, b = s.yy / s.n - y * y, c = s.xy / s.n - x * y;
    let ang = .5 * Math.atan2(2 * c, a - b); const m = (a + b) / 2, r = Math.sqrt(((a - b) / 2) ** 2 + c * c), long = Math.sqrt(m + r) * 3.1 + 8, large = Math.sqrt(Math.max(m - r, 0)) * 3.1 + 8;
    if (Math.abs(ang) > 1) ang = 0; ang = borner(ang, -.5, .5); if (long < large * 1.3) ang *= .3;
    buts.set(t, { x, y, long, large, ang, n: s.n });
  }
}
function placerLesPays(net) {
  if (placees !== E.d) { placees = E.d; chercherLesMorceaux(); }
  for (const [t, but] of buts) { const e = etiquettes.get(t); if (!e) etiquettes.set(t, { ...but, voir: net ? 1 : 0 }); else { for (const q in but) e[q] = entre(e[q], but[q], net ? 1 : .12); e.voir = net ? 1 : Math.min(1, e.voir + .06); } }
  for (const [t, e] of etiquettes) if (!buts.has(t)) { e.voir -= net ? 1 : .08; if (e.voir <= 0) etiquettes.delete(t); }
}
const court = s => s.replace(/^(le |la |l')/, "").replace(/^(royaume|empire|duché|comté|pays|ville libre|république) (de la |de l'|des |de |du |d')/, "");

function dessiner(d) {
  plume.setTransform(V.ratio, 0, 0, V.ratio, 0, 0); plume.clearRect(0, 0, V.l, V.h);
  if (Calques.poudre && !Scene) dessinerLaPoudre(d);
  if (Calques.armees && !Scene) dessinerLesArmees(d);
  // Rien ne s'écrit sur autre chose : on essaie des boîtes (milieu, largeur, hauteur), et on les prend toutes ou aucune.
  const boites = [], prendreLaPlace = v => { for (const [x, y, l, h] of v) for (const p of boites) if (Math.abs(x - p[0]) < (l + p[2]) / 2 && Math.abs(y - p[1]) < (h + p[3]) / 2) return false; boites.push(...v); return true; }, libre = (...b) => prendreLaPlace([b]);
  if (Calques.noms) {
    // Les pays d'abord, du plus grand au plus petit ; de près, ils s'effacent devant les villages.
    const pres = borner(1 - (V.e - 9) / 14, 0, 1);
    if (pres > 0 && Calques.pays && !Scene) for (const [t, e] of [...etiquettes].sort((a, b) => b[1].n - a[1].n)) {
      const x = versX(e.x), y = versY(e.y), nom = court(E.nomPays(t)); if (!nom || x < -300 || y < -200 || x > V.l + 300 || y > V.h + 200) continue;
      const long = Math.min(e.long * V.e, 760), sur = nom.length * .66;
      for (const k of [1, .72]) {
        const taille = Math.min(long * .92 / sur, e.large * V.e * .36, 46) * k; if (taille < 10) break;
        const w = Math.min(long * .9, sur * taille * 2.1), c = Math.cos(e.ang), s = Math.sin(e.ang), m = Math.max(2, Math.ceil(w / taille / 1.6));
        if (!prendreLaPlace(Array.from({ length: m }, (_, i) => { const q = ((i + .5) / m - .5) * w; return [x + c * q, y + s * q, w / m + 6, taille * 1.15]; }))) continue;
        etirer(taille > 15 ? nom.toUpperCase() : nom, x, y, w, taille > 15 ? taille * .84 : taille, e.ang, .9 * e.voir * pres); break;
      }
    }
    // Puis les villes, tant qu'il y a de la place.
    const seuil = V.e < .9 ? 9000 : V.e < 1.6 ? 4500 : V.e < 3 ? 1600 : V.e < 5 ? 700 : V.e < 9 ? 260 : 0, v = [];
    for (let l = 0; l < E.n; l++) { if (!E.vit[l] || E.gens[l] < seuil) continue; const x = versX(M.lx[l]), y = versY(M.ly[l]); if (x < -40 || y < -20 || x > V.l + 40 || y > V.h + 20) continue; v.push([E.gens[l], l, x, y]); }
    v.sort((a, b) => b[0] - a[0]);
    for (const [g, l, x, y] of v.slice(0, 220)) { const t = borner(10.5 + Math.log2(Math.max(g, 100) / 400) * .95, 10.5, 19), nom = M.noms_lieux[l]; plume.font = `400 ${t}px ${RECIT}`; const w = plume.measureText(nom).width, r = 5 + t * .55; if (V.e > 420 && Math.hypot(x - V.l / 2, y - V.h / 2) < V.e * 1.5) continue; if (libre(x, y - r, w + 6, t * 1.12)) ecrire(nom, x, y - r, t, { police: RECIT, gras: g > 12000 ? 600 : 400 }); }
  }
  if (Scene) { Scene.ecrire?.(); return; }
  Gens.ecrire();
  // Ce qui vient d'arriver, dit en deux mots.
  for (const e of eclats) { e.px = versX(e.x); e.py = versY(e.y); if (e.poids >= 34 && e.age < .8 && M.e_morts[e.i] > 60) { const s = milliers(M.e_morts[e.i]) + " morts", y = e.py + 16 + e.poids * .1; if (libre(e.px, y, s.length * 7.5, 15)) ecrire(s, e.px, y, 12.5, { gras: 600, coul: "#ffb08c", voir: borner((1 - e.age) * 2.2, 0, 1) }); } }
}
/// Les poudrières : ce qui couve entre deux capitales.
function dessinerLaPoudre(d) {
  const bas = apres(M.q_date, d - 60), haut = apres(M.q_date, d);
  for (let i = bas; i < haut; i++) {
    const a = M.siege[M.q_a[i]], b = M.siege[M.q_b[i]], c = M.q_charge[i], age = (d - M.q_date[i]) / 60;
    const x = versX(M.lx[a]), y = versY(M.ly[a]), u = versX(M.lx[b]), v = versY(M.ly[b]), k = borner((c - 80) / 140, .1, 1), mx = (x + u) / 2 - (v - y) * .14, my = (y + v) / 2 + (u - x) * .14;
    plume.beginPath(); plume.moveTo(x, y); plume.quadraticCurveTo(mx, my, u, v); plume.setLineDash([7, 5]); plume.strokeStyle = `rgba(255,${Math.round(150 - 90 * k)},70,${(1 - age) * (.4 + .6 * k)})`; plume.lineWidth = 1.5 + 4 * k; plume.stroke(); plume.setLineDash([]);
  }
}
