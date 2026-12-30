// Les gens dans la rue : chacun a une porte, un métier, et un chemin entre les deux.
//
// Repères : `Gens.suivre()` demande qui vivait dans la ville qu'on regarde de près (`foyers.rs`) ; `Gens.ou(p, t)` dit où quelqu'un se trouve à cet instant ; `Gens.sous(x, y)` rend la personne ou la maison sous la souris. Rien de tout cela ne change l'histoire : ce sont de vraies personnes, à leur vraie adresse, mais personne n'a noté leur promenade.

const GENS_V = COMMUN + PLACER_ICI + `uniform float uRatio; layout(location=0) in vec3 aP; layout(location=1) in vec3 aT; out vec3 vT; out float vR;
void main() { vR = max(aP.z * .0005 / uPx, 1.15 * uRatio); vT = aT; gl_PointSize = vR * 2. + 3.; gl_Position = poser(aP.xy); }`;
const GENS_F = COMMUN + `in vec3 vT; in float vR; out vec4 sortie;
void main() { vec2 q = (gl_PointCoord - .5) * (vR * 2. + 3.); float d = length(q), o = length(q - vec2(.35, .35) * vR); float a = smoothstep(vR + .5, vR - .5, d); vec3 c = vT * (1.06 - .22 * dot(q, vec2(.7)) / max(vR, 1.)); if (vR > 2.4) c = mix(c, vec3(.86, .70, .56), smoothstep(vR * .52, vR * .52 - 1., length(q + vec2(.10) * vR))); float s = .34 * smoothstep(vR + 1.2, vR - .5, o); sortie = vec4(mix(vec3(.04), c, a), max(a, s)); }`;

const METIERS = ["paysan", "berger", "pêcheur", "artisan", "forgeron", "maçon", "mineur", "marchand", "marin", "prêtre", "scribe", "soldat", "noble", "mage", "mendiant", "captif"], METIERES = ["paysanne", "bergère", "pêcheuse", "artisane", "forgeronne", "maçonne", "mineuse", "marchande", "marin", "prêtresse", "scribe", "soldate", "noble", "mage", "mendiante", "captive"];
const DRAPS = [[.44, .36, .27], [.36, .38, .32], [.50, .44, .34], [.35, .38, .44], [.52, .36, .28], [.58, .53, .44], [.31, .34, .30], [.47, .40, .42]];
/// À partir de là, on voit quelqu'un.
const E_GENS = 650;
const Gens = {
  l: -1, d: 0, encours: false, tous: [], portes: new Map(), foyers: [], choisi: 0, places: null, prog: null,
  actif(vue) { return vue.e > E_GENS && this.l >= 0 && !Temps.joue; },
  /// La ville la plus proche du milieu de l'écran : on y cherche qui vivait là.
  suivre(vue) {
    if (vue.e <= E_GENS || Temps.joue || this.encours) return;
    let mieux = -1, d = 1e9; for (const [l, t] of Villes.faites) if (t && t.foyers > 0) { const q = Math.hypot(M.lx[l] - vue.x, M.ly[l] - vue.y) - t.loin; if (q < d) { d = q; mieux = l; } }
    if (mieux < 0 || d > .5 || mieux === this.l && Math.abs(this.d - E.d) < 6) { if (mieux >= 0 && this.clos !== sieges.has(this.l) && this.foyers.length && Villes.faites.get(this.l)) this.ranger(Villes.faites.get(this.l)); return; }
    this.chercher(mieux, E.d);
  },
  async chercher(l, d) {
    this.encours = true;
    const r = await demander(`/foyers/${l}/${d}`), t = Villes.faites.get(l);
    this.encours = false; sale = true;
    if (!r || !t) return;
    this.l = l; this.d = d; this.foyers = r.foyers; this.ranger(t);
  },
  ranger(t) {
    const o = t.o, porte = new Map(); for (let i = 0; i < o.mx.length; i++) if (o.m_rue[i] !== NUL && o.toit[i] < 3) porte.set(o.de[i], i);
    if (!t.fils) { let k = 0; t.fils = Array.from(o.s_n, n => { const v = [], c = [0]; for (let i = 0; i < n; i++, k++) { v.push([o.s_x[k] / 1e4, o.s_y[k] / 1e4]); if (i) c.push(c[i - 1] + Math.hypot(v[i][0] - v[i - 1][0], v[i][1] - v[i - 1][1])); } return { v, c }; }); }
    // Une ville assiégée a fermé ses portes : personne ne va plus aux champs.
    this.portes = new Map(); this.tous = []; const clos = this.clos = sieges.has(this.l);
    const special = q => { for (let i = 0; i < o.toit.length; i++) if (q.includes(o.toit[i]) && o.de[i] < t.foyers && (o.a[i] === NUL || o.a[i] >= t.foyers)) return [o.mx[i] / 1e4, o.my[i] / 1e4]; return null; };
    const eglise = special([6, 5, 4]), chateau = special([7]), place = .001 * (o.toit.includes(17) ? .85 * o.ma[o.toit.indexOf(17)] / 5 : 6);
    // Jusqu'où va chaque rue ce jour-là : sa dernière porte, ou sa dernière ruelle.
    const fin = new Float32Array(o.s_n.length), aller = (r, s) => { if (r < fin.length) fin[r] = Math.max(fin[r], s / 1e4 + .01); };
    for (let i = 0; i < o.mx.length; i++) if (o.de[i] < t.foyers) aller(o.m_rue[i], o.m_ou[i]); for (let r = 0; r < fin.length; r++) if (o.s_rang[r] < t.foyers) aller(o.s_pere[r], o.s_ou[r]);
    for (const f of this.foyers) {
      const i = porte.get(f[0]); if (i === undefined) continue;
      if (this.portes.has(i)) this.portes.get(i).push(f); else this.portes.set(i, [f]);
      const c = [o.mx[i] / 1e4, o.my[i] / 1e4], rue = o.m_rue[i], s = o.m_ou[i] / 1e4, seuil = this.surRue(t, rue, s), k = Math.hypot(seuil[0] - c[0], seuil[1] - c[1]) || 1, b = o.mb[i] / 5e3, la = [c[0] + (seuil[0] - c[0]) * b / k, c[1] + (seuil[1] - c[1]) * b / k];
      f.maison = i;
      for (const p of f[1]) {
        const d = des(p[0]), q = { p, la, seuil, d1: d(), d2: d(), d3: d(), d4: d(), drap: p[4] === 12 ? [.62, .18, .17] : p[4] === 9 ? [.86, .84, .78] : p[4] === 13 ? [.40, .62, .70] : DRAPS[Math.floor(d() * DRAPS.length)] };
        const age = p[2], m = p[4];
        // Où l'on va le jour : aux champs, au marché, à l'église, au château, ou nulle part.
        const but = age < 5 ? "porte" : age < 13 ? "rue" : m === 12 || m === 11 ? "chateau" : m === 9 ? "eglise" : m === 14 ? "eglise" : m === 7 || m === 10 ? "marche" : m < 3 || m === 6 || m === 15 ? (p[3] && q.d1 < .45 ? "marche" : !clos ? "champs" : q.d1 < .7 ? "rue" : "porte") : q.d1 < .4 ? "marche" : "porte";
        q.but = but; Object.assign(q, this.chemin(t, q, rue, s, but, { eglise, chateau, place, fin })); this.tous.push(q);
      }
    }
    this.places = new Float32Array(this.tous.length * 6);
  },
  /// Le point d'une rue, à tant de son début.
  surRue(t, r, s) { const { v, c } = t.fils[r]; let k = apres(c, s); k = borner(k, 1, v.length - 1); const q = borner((s - c[k - 1]) / Math.max(c[k] - c[k - 1], 1e-9), 0, 1); return [entre(v[k - 1][0], v[k][0], q), entre(v[k - 1][1], v[k][1], q)]; },
  /// De la porte au bout de la journée, par les rues : on remonte de ruelle en rue jusqu'à la grande.
  chemin(t, q, rue, s, but, vers) {
    const o = t.o, pas = [q.la, q.seuil], tronc = (r, a, b) => { const { v, c } = t.fils[r]; pas.push(this.surRue(t, r, a)); if (a > b) { for (let i = c.length - 1; i >= 0; i--) if (c[i] < a && c[i] > b) pas.push(v[i]); } else for (let i = 0; i < c.length; i++) if (c[i] > a && c[i] < b) pas.push(v[i]); pas.push(this.surRue(t, r, b)); };
    if (but === "porte") { /* on reste devant chez soi */ }
    else if (but === "rue") { const b = borner(s + (q.d2 - .5) * .12, 0, t.fils[rue].c[t.fils[rue].c.length - 1]); tronc(rue, s, b); }
    else {
      let r = rue, a = s, n = 0;
      while (o.s_pere[r] !== NUL && n++ < 60) { tronc(r, a, 0); a = o.s_ou[r] / 1e4; r = o.s_pere[r]; }
      // Au bout de la rue, chacun coupe à travers champs jusqu'au sien.
      if (but === "champs") { tronc(r, a, borner(vers.fin[r], a, Math.max(a, t.fils[r].c[t.fils[r].c.length - 1]))); const e = pas[pas.length - 1], u = Math.hypot(e[0], e[1]) || 1, v = .04 + q.d2 * .5, w = (q.d3 - .5) * 1.7 * v; pas.push([e[0] + e[0] / u * v - e[1] / u * w, e[1] + e[1] / u * v + e[0] / u * w]); }
      else { tronc(r, a, 0); const c = (but === "chateau" && vers.chateau) || (but === "eglise" && vers.eglise); if (c) pas.push(c); else { const u = q.d2 * 6.283, w = Math.sqrt(q.d3) * vers.place; pas.push([Math.cos(u) * w, Math.sin(u) * w]); } }
    }
    const c = [0]; for (let i = 1; i < pas.length; i++) c.push(c[i - 1] + Math.hypot(pas[i][0] - pas[i - 1][0], pas[i][1] - pas[i - 1][1]));
    // Neuf mètres par seconde d'écran : bien plus vite qu'un homme, assez lentement pour qu'on le suive.
    const long = c[c.length - 1], marche = long / .009; return { pas, c, long, marche, tour: 2 * marche + 30 + 70 * q.d1, phase: q.d4 };
  },
  /// Où est quelqu'un, en ce moment. `null` : à l'intérieur.
  ou(q, t) {
    const u = ((t / q.tour + q.phase) % 1) * q.tour, dehors = q.tour - 2 * q.marche, chez = dehors * .4; let s;
    if (u < chez) { if (q.but !== "porte" || (q.d2 > .5 && u < chez * .5)) return q.p[0] === this.choisi ? q.la : null; s = 0; }
    else if (u < chez + q.marche) s = (u - chez) * .009; else if (u < chez + q.marche + dehors * .6) { if (q.but === "eglise" || q.but === "chateau") return null; s = q.long; } else s = q.long - (u - chez - q.marche - dehors * .6) * .009;
    const { pas, c } = q; let k = 1; while (k < c.length - 1 && c[k] < s) k++;
    const w = borner((s - c[k - 1]) / Math.max(c[k] - c[k - 1], 1e-9), 0, 1), x = entre(pas[k - 1][0], pas[k][0], w), y = entre(pas[k - 1][1], pas[k][1], w), dx = pas[k][0] - pas[k - 1][0], dy = pas[k][1] - pas[k - 1][1], l = Math.hypot(dx, dy) || 1, r = (q.d2 - .5) * .0032;
    // On ne marche pas en file : chacun tient son côté de la rue. Arrivé, on tourne un peu en rond.
    const flane = s >= q.long || s <= 0 ? .0018 : .0002;
    return [x - dy / l * r + Math.sin(t * (.4 + q.d1) + q.d2 * 9) * flane, y + dx / l * r + Math.cos(t * (.3 + q.d3) + q.d1 * 9) * flane];
  },
  peindre(p, vue, px) {
    this.suivre(vue);
    if (!this.actif(vue)) return;
    const g = p.g, t = performance.now() / 1000, a = this.places; let n = 0;
    const L = vue.l / vue.e / 2 + .05, H = vue.h / vue.e / 2 + .05, x0 = vue.x - M.lx[this.l], y0 = vue.y - M.ly[this.l];
    for (const q of this.tous) { let o = this.ou(q, t); if (o) o = Malheur.pousser(q, o); q.vu = o; if (!o || Math.abs(o[0] - x0) > L || Math.abs(o[1] - y0) > H) { q.vu = null; continue; } a[n * 6] = o[0]; a[n * 6 + 1] = o[1]; a[n * 6 + 2] = q.p[2] < 13 ? .75 + q.p[2] * .03 : 1.15; a.set(q.drap, n * 6 + 3); n++; }
    if (!this.prog) { this.prog = p.programme(GENS_V, GENS_F); this.vao = g.createVertexArray(); g.bindVertexArray(this.vao); this.buf = g.createBuffer(); g.bindBuffer(g.ARRAY_BUFFER, this.buf); for (const [i, q] of [[0, 0], [1, 12]]) { g.enableVertexAttribArray(i); g.vertexAttribPointer(i, 3, g.FLOAT, false, 24, q); } }
    const u = this.prog.u; g.useProgram(this.prog.p); g.uniform2f(u.uEcran, p.toile.width, p.toile.height); g.uniform1f(u.uPx, px); g.uniform1f(u.uRatio, vue.ratio); g.uniform2f(u.uLieu, M.lx[this.l] - vue.x, M.ly[this.l] - vue.y);
    g.bindVertexArray(this.vao); g.bindBuffer(g.ARRAY_BUFFER, this.buf); g.bufferData(g.ARRAY_BUFFER, a.subarray(0, n * 6), g.STREAM_DRAW); g.drawArrays(g.POINTS, 0, n);
    if (!matchMedia("(prefers-reduced-motion: reduce)").matches) sale = true;
  },
  /// Les croix sur les portes, et celui qu'on suit des yeux.
  ecrire() {
    if (!this.actif(V)) return;
    const x = u => versX(M.lx[this.l] + u), y = u => versY(M.ly[this.l] + u), o = Villes.faites.get(this.l)?.o; if (!o) return;
    for (const f of this.foyers) { if (f.maison === undefined || !f[2].some(m => m[4])) continue; const px = x(o.mx[f.maison] / 1e4), py = y(o.my[f.maison] / 1e4); if (px < 0 || py < 0 || px > V.l || py > V.h) continue; const peste = f[2].some(m => m[2] === 12), t = borner(V.e * .0016, 2.4, 9); plume.beginPath(); plume.moveTo(px - t, py - t); plume.lineTo(px + t, py + t); plume.moveTo(px + t, py - t); plume.lineTo(px - t, py + t); plume.strokeStyle = peste ? "#ff5a3c" : "rgba(244,238,224,.92)"; plume.lineWidth = peste ? t * .42 : t * .28; plume.stroke(); }
    if (this.choisi) for (const q of this.tous) if (q.p[0] === this.choisi && q.vu) { const px = x(q.vu[0]), py = y(q.vu[1]); plume.beginPath(); plume.arc(px, py, 11, 0, 7); plume.strokeStyle = "#e9c46a"; plume.lineWidth = 2; plume.stroke(); ecrire(q.p[1], px, py - (Seance ? 25 : 21), Seance ? 20 : 14, { police: RECIT }); }
  },
  sous(px, py) {
    if (!this.actif(V)) return null;
    const [mx, my] = monde(px, py), x = mx - M.lx[this.l], y = my - M.ly[this.l]; let mieux = null, d = 9 / V.e;
    for (const q of this.tous) if (q.vu) { const r = Math.hypot(q.vu[0] - x, q.vu[1] - y); if (r < d) { d = r; mieux = q; } }
    if (mieux) return { qui: mieux };
    const t = Villes.faites.get(this.l), o = t?.o; if (!o) return null;
    const s = q => (q > 127 ? q - 256 : q) / 127;
    for (const [i, f] of this.portes) { const dx = x - o.mx[i] / 1e4, dy = y - o.my[i] / 1e4, u = s(o.mu[i]), v = s(o.mv[i]); if (Math.abs(dx * u + dy * v) < o.ma[i] / 5e3 && Math.abs(dy * u - dx * v) < o.mb[i] / 5e3) return { chez: f }; }
    return null;
  },
  metier(p) { return p[2] < 13 ? "enfant" : (p[3] ? METIERES : METIERS)[p[4]]; },
  dire(s) {
    if (s.qui) { const p = s.qui.p; return [p[1], `${p[2]} ans, ${this.metier(p)}`]; }
    const g = s.chez.flatMap(f => f[1]), n = g.length, morts = s.chez.flatMap(f => f[2]); const chef = g.reduce((a, b) => b[2] > a[2] ? b : a);
    return ["Chez " + chef[1], n === 1 ? "vit seul" + (chef[3] ? "e" : "") : `${n} personnes` + (morts.length ? `, ${morts.length} mort${morts.length > 1 ? "s" : ""} cette année` : "")];
  },
  /// La page d'une maison : ceux qui y vivent, et ceux qui viennent de mourir.
  page(chez) {
    const g = chez.flatMap(f => f[1]).sort((a, b) => b[2] - a[2]), morts = chez.flatMap(f => f[2]), blocs = [["L", g.map(p => `⟦p${p[0]}|${p[1]}⟧, ${p[2] < 1 ? "né cette année" : p[2] === 1 ? "un an" : p[2] + " ans"}${p[2] < 13 ? "" : ", " + this.metier(p)}`)]];
    if (morts.length) blocs.push(["P", "Cette année"], ["L", morts.map(m => `⟦p${m[0]}|${m[1]}⟧, ${m[3]}`)]);
    montrerFiche({ titre: "Chez " + g[0][1], sous: `${M.noms_lieux[this.l]}, ${an(this.d)}`, lieu: null, date: null, blocs }, "maison-" + this.l + "-" + chez[0][0]);
  },
};
/// Va chez quelqu'un, de son vivant.
Gestes.maison = async (p, j) => {
  const f = await demander("/fiche/p" + p); if (!f || f.lieu === null) return;
  const l = f.lieu, d = Math.min(Math.max(f.date - 2, M.debut), M.fin - 1); Temps.arreter(); Temps.aller(d); Gens.choisi = p;
  await voler(M.lx[l] + pris() / 2 / 1500, M.ly[l], 1500, 2200); if (!Villes.faites.get(l)) await Villes.demander(l); await Gens.chercher(l, Math.floor(d));
  const q = Gens.tous.find(q => q.p[0] === p); if (q) await voler(M.lx[l] + q.la[0] + pris() / 2 / 3200, M.ly[l] + q.la[1], 3200, 1400);
};
