// Les troupes en marche : de loin une flèche et son chemin ; de près les hommes, quatre de front sur la vraie route, et leurs chariots derrière. Une horde n'est pas une armée : c'est un peuple, avec ses yourtes et ses troupeaux.
//
// Repères : `Armees.relever(d)` dit où est chacune à cette date et par où elle est venue ; `dessiner()` pose les flèches et les nombres sur le canevas, `peindre()` les colonnes et les camps avec le pinceau de `hommes.js` ; `sous(x, y)` rend celle qui est sous la souris.
// Une colonne se refait à chaque pas ; un camp ne bouge pas, on ne le verse qu'une fois. Dix mille hommes et leurs chariots tiennent neuf kilomètres de route.

/// On ne garde derrière une troupe que les derniers kilomètres : le chemin de toute une campagne couvrirait la carte.
const TRACE = 150;
/// À partir d'ici, on voit des gens et non une flèche.
const E_COLONNE = 70;
/// Comment on les compte et comment on en parle, selon ce qui les a mis en route.
const TROUPES = { Horde: ["personnes", "La horde"], Croisade: ["croisés", "La croisade"], Embauche: ["hommes", "Une compagnie qu'on paie"] };
/// La couleur de ceux qui n'ont pas celle de leur seigneur.
const TOILE = [.70, .60, .45];
const CAVALIERS = 0, A_PIED = 1, CHARIOTS = 2, BETES = 3;
/// Combien de camps restent sur la carte graphique.
const CAMPS_GARDES = 16;

const lisser = (a, b) => Math.hypot(b[0] - a[0], b[1] - a[1]);

/// Le sens de la marche à chaque coude : entre deux coudes on tourne peu à peu, et une troupe large ne se déchire pas dans les virages.
function sens(pas) {
  const v = pas.map((p, i) => { const a = pas[Math.max(i - 1, 0)], b = pas[Math.min(i + 1, pas.length - 1)], u = [a[0] - p[0], a[1] - p[1]], w = [p[0] - b[0], p[1] - b[1]], l = Math.hypot(...u) || 1, m = Math.hypot(...w) || 1; return [u[0] / l + w[0] / m, u[1] / l + w[1] / m]; });
  return (j, q) => { const x = entre(v[j - 1][0], v[j][0], q), y = entre(v[j - 1][1], v[j][1], q), l = Math.hypot(x, y) || 1; return [x / l, y / l]; };
}

const Armees = {
  toutes: [], vues: [], lieu: [0, 0], cle: "", n: 0, camps: new Map(),
  /// Une troupe est une suite de haltes : le pas, le lieu, les hommes. Zéro homme : elle n'est plus.
  ranger() {
    const par = new Map();
    for (let i = 0; i < M.m_evt.length; i++) {
      let a = par.get(M.m_evt[i]);
      if (!a) par.set(M.m_evt[i], a = { evt: M.m_evt[i], fief: M.m_fief[i], sorte: M.genres[M.m_sorte[i]], v: [], fin: 0 });
      const t = M.m_quand[i] / 6; if (M.m_hommes[i]) { a.v.push([t, M.m_ou[i], M.m_hommes[i]]); a.fin = t + 1.5; } else a.fin = t;
    }
    this.toutes = [...par.values()].filter(a => a.v.length).map(a => ({ ...a, debut: a.v[0][0], horde: a.sorte === "Horde" })).sort((a, b) => a.debut - b.debut);
    this.debuts = Float64Array.from(this.toutes, a => a.debut);
  },
  /// Toutes celles qu'on pourrait voir : `pas` est leur chemin, en remontant depuis l'endroit où elles sont.
  relever(d) {
    this.vues = []; if (!Calques.armees || Scene) return;
    const long = duree > 40 ? 8 : 1.2, L = V.l / V.e / 2 + 130, H = V.h / V.e / 2 + 130;
    for (let i = apres(this.debuts, d) - 1; i >= 0; i--) {
      const a = this.toutes[i]; if (d - a.debut > 60) break; if (d > a.fin + long) continue;
      let k = 0; while (k < a.v.length && a.v[k][0] <= d) k++;
      if (!k) continue;
      const [quand, ici, hommes] = a.v[k - 1], suit = a.v[k]; if (Math.abs(M.lx[ici] - V.x) > L || Math.abs(M.ly[ici] - V.y) > H) continue;
      const pas = suit ? this.enChemin(d, quand, ici, suit) : [], campe = !pas.length;
      for (let j = k - 1; j > 0 && pas.length < 240; j--) pas.push(...[...Chemins.aller(a.v[j - 1][1], a.v[j][1])].reverse());
      if (!pas.length) pas.push([M.lx[ici], M.ly[ici]]);
      let reste = TRACE; for (let j = 1; j < pas.length; j++) { reste -= lisser(pas[j], pas[j - 1]); if (reste < 0) { pas.length = j + 1; break; } }
      this.vues.push({ a, evt: a.evt, fief: a.fief, horde: a.horde, hommes, ici, vers: suit ? suit[1] : ici, campe, pas, fond: d > a.fin ? 1 - (d - a.fin) / long : 1, siege: campe && !a.horde && sieges.has(ici) });
    }
  },
  /// Entre deux haltes : ce qui est déjà fait du chemin, en remontant. On ne part pas trois mois avant d'arriver : vingt kilomètres par jour, et le reste du temps on campe.
  enChemin(d, quand, ici, suit) {
    const v = Chemins.aller(ici, suit[1]); let km = 0; for (let j = 1; j < v.length; j++) km += lisser(v[j], v[j - 1]);
    const part = Math.max(quand, suit[0] - Math.max(km / 20, 1) / 30), t = (d - part) / Math.max(suit[0] - part, .01); if (t <= 0) return [];
    let s = km * Math.min(t, 1), j = 1; while (j < v.length - 1) { const l = lisser(v[j], v[j - 1]); if (s <= l) break; s -= l; j++; }
    const q = Math.min(s / (lisser(v[j], v[j - 1]) || 1), 1);
    return [[entre(v[j - 1][0], v[j][0], q), entre(v[j - 1][1], v[j][1], q)], ...v.slice(0, j).reverse()];
  },

  // ---------- De loin ----------

  /// Les flèches, les chemins et les nombres. `libre` dit si la place est prise.
  dessiner(libre) {
    const fleche = borner((E_COLONNE + 40 - V.e) / 40, 0, 1), noms = [];
    for (const u of this.vues) {
      const pts = u.pas.map(p => [versX(p[0]), versY(p[1])]), { hommes, fond } = u, t = 3 + Math.sqrt(hommes) / (u.horde ? 34 : 22), [x, y] = pts[0]; u.x = x; u.y = y; u.t = Math.max(t, 8);
      if (x < -400 || y < -400 || x > V.l + 400 || y > V.h + 400) continue;
      if (fleche > 0) this.trainee(pts, 1 + Math.sqrt(hommes) / 60, fond * fleche);
      if (fleche > 0) { // Le gros de la troupe : un bloc, tourné vers là où il va.
        const p = pts[Math.min(2, pts.length - 1)], ang = pts.length > 1 ? Math.atan2(y - p[1], x - p[0]) : 0;
        plume.save(); plume.translate(x, y); plume.rotate(ang); plume.globalAlpha = fond * fleche; plume.beginPath();
        [[1.25, 0], [.35, .72], [-.8, .72], [-.8, -.72], [.35, -.72]].forEach(([a, b], i) => i ? plume.lineTo(a * t, b * t) : plume.moveTo(a * t, b * t)); plume.closePath();
        plume.fillStyle = u.horde ? "#d9a35c" : "#f7e3c0"; plume.strokeStyle = "#241a16"; plume.lineWidth = 1.2; plume.fill(); plume.stroke(); plume.restore();
      }
      if ((hommes > 6000 || V.e > 12) && fond > .5 && V.e < 900) noms.push([hommes, x, y - (fleche > 0 ? t : 0) - 9, u]);
    }
    noms.sort((a, b) => b[0] - a[0]);
    for (const [, x, y, u] of noms) { const s = this.compter(u); if (libre(x, y, s.length * 7, 15)) ecrire(s, x, y, 12, { gras: 600, coul: "#fbeccb" }); }
  },
  /// Plus c'est vieux, plus c'est pâle : quatre bouts, du plus ancien au plus neuf.
  trainee(pts, w, voir) {
    plume.lineCap = "butt"; plume.lineJoin = "round";
    for (const [c, l, f] of [["20,14,12", w + 1.8, .5], ["250,226,190", w, .92]]) for (let q = 3; q >= 0; q--) {
      const a = Math.floor(pts.length * q / 4), b = Math.min(pts.length, Math.floor(pts.length * (q + 1) / 4) + 1); if (b - a < 2) continue;
      plume.beginPath(); for (let j = a; j < b; j++) plume.lineTo(...pts[j]);
      plume.strokeStyle = `rgba(${c},${f * voir * (1 - q * .24)})`; plume.lineWidth = l; plume.stroke();
    }
  },
  compter(u) { return `${milliers(u.hommes)} ${(TROUPES[u.a.sorte] || ["hommes"])[0]}`; },
  dire(u) {
    const nom = E.nomPays(u.fief), qui = TROUPES[u.a.sorte]?.[1] || (nom ? nom[0].toUpperCase() + nom.slice(1) : "Personne ne les mène");
    return [this.compter(u), `${qui}, ${u.siege ? "devant " + M.noms_lieux[u.ici] : u.campe ? "campe à " + M.noms_lieux[u.ici] : "marche sur " + M.noms_lieux[u.vers]}`];
  },

  // ---------- De près ----------

  /// L'ordre de marche, de la tête à la queue : ce que c'est, combien, combien de front, et ce qu'un rang tient de route et de large, en mètres.
  ordre(u) {
    const n = u.hommes;
    if (!u.horde) { const c = Math.floor(n * .06); return [[CAVALIERS, c, 2, 3.4, 1.5], [A_PIED, n - c, 4, 1.75, 1], [CHARIOTS, Math.floor(n / 40), 1, 9.5, 1]]; }
    // Un peuple marche par clans : les cavaliers, les chariots où dorment les vieux, ceux qui vont à pied, puis les bêtes, et des cavaliers derrière elles.
    const v = [[CAVALIERS, n * .05, 12, 3.6, 2.4]], clans = Math.ceil(n / 260);
    for (let k = 0; k < clans; k++) v.push([CAVALIERS, 22, 11, 3.6, 3], [CHARIOTS, 24, 4, 10, 6], [A_PIED, 130, 13, 1.9, 1.7], [BETES, 210, 21, 2.2, 1.6], [CAVALIERS, 9, 9, 8, 4]);
    return v;
  },
  /// Pose les gens le long du chemin fait. Ce qui n'y tient pas n'est pas encore parti.
  colonne(u, poser) {
    const { pas } = u, L = V.l / V.e / 2 + .05, H = V.h / V.e / 2 + .05; if (pas.length < 2) return;
    const vers = sens(pas); this.piste(u, L, H, vers, poser);
    let j = 1, s = 0, fait = 0, h = u.evt * 31, l = lisser(pas[1], pas[0]);
    for (const [quoi, combien, front, tient, large] of this.ordre(u)) for (let r = 0, n = Math.ceil(combien / front); r < n; r++) {
      while (s - fait > l) { fait += l; if (++j >= pas.length) return; l = lisser(pas[j], pas[j - 1]); }
      const [a, b] = [pas[j - 1], pas[j]], q = l ? (s - fait) / l : 0, x = entre(a[0], b[0], q), y = entre(a[1], b[1], q); s += tient * .001;
      if (Math.abs(x - V.x) > L || Math.abs(y - V.y) > H) { h += front; continue; }
      const [ax, ay] = vers(j, q), ang = Math.atan2(ay, ax);
      for (let f = 0; f < front; f++, h++) {
        let z = Math.imul(h, 0x9E3779B1); z ^= z >>> 15; const g = (z & 255) / 255 - .5, k = (z >>> 8 & 255) / 255 - .5, sort = z >>> 16 & 7, mou = u.horde ? 1.1 : .5;
        const e = ((f - (front - 1) / 2) * large + k * large * mou) * .001, w = g * tient * mou * .0008, X = x + ax * w - ay * e, Y = y + ay * w + ax * e, hasard = z >>> 20 & 255;
        if (quoi === CAVALIERS) poser(X, Y, ang + g * .2, 6, DEBOUT, hasard, 1);
        else if (quoi === CHARIOTS) poser(X, Y, ang + g * .15, 0, CHARIOT, hasard, 0);
        else if (quoi === BETES) poser(X, Y, ang + g * .9, sort < 5 ? 0 : sort < 7 ? 1 : 2, BETE, hasard, 0);
        else poser(X, Y, ang + g * .3, u.horde ? 1 : [0, 1, 1, 2, 4, 1, 0, 3][sort], u.horde && sort > 1 ? SANS_ARME : DEBOUT, hasard, !u.horde && hasard < 96 ? 1 : 0);
      }
    }
  },
  /// L'herbe que tant de pieds ont foulée, un peu plus loin que le dernier chariot.
  piste(u, L, H, vers, poser) {
    const { pas } = u, bout = this.long(u) * 1.15 + .4, tient = borner(Math.ceil(2500 / V.e), 8, 250); let j = 1, fait = 0, l = lisser(pas[1], pas[0]);
    for (let s = tient * .0005; s < bout; s += tient * .001) {
      while (s - fait > l) { fait += l; if (++j >= pas.length) return; l = lisser(pas[j], pas[j - 1]); }
      const [a, b] = [pas[j - 1], pas[j]], q = l ? (s - fait) / l : 0, x = entre(a[0], b[0], q), y = entre(a[1], b[1], q);
      if (Math.abs(x - V.x) < L + .2 && Math.abs(y - V.y) < H + .2) { const [ax, ay] = vers(j, q); poser(x, y, Math.atan2(ay, ax), 0, PISTE, tient, 0, u.horde ? 22 : 2); }
    }
  },
  /// Ce qu'une colonne tient de route, en kilomètres.
  long(u) { return this.ordre(u).reduce((s, [, n, front, tient]) => s + Math.ceil(n / front) * tient * .001, 0); },
  /// Un camp d'armée : une tente pour six, en rangs, sur un côté de la ville ; tout autour quand on l'assiège.
  camp(u, ville, poser) {
    const d = des(u.evt), n = Math.min(Math.ceil(u.hommes / 6), 12000), g0 = d() * 6.283, tour = u.siege ? 6.283 : 1.5, rangs = Math.max(3, Math.ceil(Math.sqrt(n * (u.siege ? .012 / ville : .05)) * (u.siege ? 3 : 2)));
    for (let k = 0; k < n; k++) {
      const r = k % rangs, a = g0 + tour * (Math.floor(k / rangs) + .5) / Math.ceil(n / rangs), q = ville + .16 + r * .0075 + (d() - .5) * .003 + .02 * Math.sin(a * 5 + u.evt), x = Math.cos(a) * q, y = Math.sin(a) * q;
      poser(x, y, a + (d() - .5) * .5, 0, TENTE, d() * 256, 0);
      if (d() < .7) { const w = d() * 6.283, z = .0032 + d() * .002; poser(x + Math.cos(w) * z, y + Math.sin(w) * z, d() * 6.283, d() < .5 ? 1 : 3, SANS_ARME, d() * 256, d() < .2 ? 1 : 0); }
    }
  },
  /// Un camp de horde : un cercle de chariots par clan, les yourtes dedans, les bêtes dehors, et la ville au milieu.
  cercles(u, ville, poser) {
    const d = des(u.evt), clans = Math.ceil(u.hommes / 150), tour = (r, g, h) => { const a = d() * 6.283, q = r + (g - r) * Math.sqrt(d()); return [Math.cos(a) * q + h[0], Math.sin(a) * q + h[1]]; };
    for (let k = 0, i = 0; k < clans && i < clans * 4; i++) {
      const q = .085 * Math.sqrt(i + .5), a = i * 2.39996, h = [Math.cos(a) * q + (d() - .5) * .03, Math.sin(a) * q + (d() - .5) * .03]; if (Math.hypot(...h) < ville + .06) continue;
      k++; const g0 = d() * 6.283; poser(h[0], h[1], g0, 0, PISTE, 88, 1, 31);
      for (let c = 0; c < 20; c++) { const b = g0 + c / 21.5 * 6.283; poser(h[0] + Math.cos(b) * .032, h[1] + Math.sin(b) * .032, b + 1.57, 0, CHARIOT, d() * 256, 0); }
      for (let c = 0; c < 24; c++) { const r = c < 1 ? 0 : c < 8 ? .0105 : .0225, b = c < 8 ? c * .898 : c * .3927; poser(h[0] + Math.cos(b) * r + (d() - .5) * .002, h[1] + Math.sin(b) * r + (d() - .5) * .002, b, 1, TENTE, d() * 256, 0); }
      for (let c = 0; c < 26; c++) poser(...tour(.003, .029, h), d() * 6.283, 1, SANS_ARME, d() * 256, 0);
      const pre = d() * 6.283, p = [h[0] + Math.cos(pre) * .058, h[1] + Math.sin(pre) * .058]; for (let c = 0; c < 70; c++) poser(...tour(0, .017, p), d() * 6.283, c < 46 ? 0 : c < 58 ? 1 : 2, BETE, d() * 256, 0);
    }
  },
  /// Le camp, déjà sur la carte graphique : un lot à lui, autour de la ville.
  monter(h, u) {
    const cle = `camp ${u.evt} ${u.ici} ${u.siege}`; let c = this.camps.get(cle);
    if (!c) {
      const v = [], ville = Villes.faites.get(u.ici)?.loin ?? .1 + Math.sqrt(E.gens[u.ici]) * .0045; let n = 0;
      (u.horde ? this.cercles : this.camp).call(this, u, ville, (x, y, ang, arme, etat, hasard, sait, drap) => { v.push(x * 1000, y * 1000, ang, code(arme, etat, drap ?? (hasard & 1), sait, hasard | 0)); n++; });
      h.lots[cle] = h.lot(); h.verser(cle, Float32Array.from(v), n); this.camps.set(cle, c = { n, cle });
      if (this.camps.size > CAMPS_GARDES) { const [vieux] = this.camps.keys(); this.camps.delete(vieux); h.oublier(vieux); }
    }
    return c;
  },
  couleur(u) { return u.horde ? [.62, .42, .24] : rvb(TEINTES[M.teinte[u.fief] % 16] || "#c6ad7c").map(x => x / 255); },
  peindre(p, vue, px) {
    if (vue.e < E_COLONNE || !this.vues.length) return;
    const h = p.hommes || (p.hommes = new Hommes(p)), gros = 1.15 * vue.ratio, cle = [Temps.date, vue.x, vue.y, vue.e, vue.l, vue.h].join();
    for (const u of this.vues) if (u.campe && u.fond > .3) { const c = this.monter(h, u), draps = new Float32Array(96); draps.set(this.couleur(u)); draps.set(TOILE, 3); h.dessiner(c.cle, c.n, vue, px, [M.lx[u.ici], M.ly[u.ici]], draps, gros, 1); }
    if (cle !== this.cle) {
      this.cle = cle; this.lieu = [Math.round(vue.x), Math.round(vue.y)]; this.draps = new Float32Array(96); let n = 0; if (!this.v) this.v = new Float32Array(1 << 18);
      this.vues.filter(u => !u.campe).slice(0, 16).forEach((u, k) => {
        this.draps.set(this.couleur(u), k * 6); this.draps.set(TOILE, k * 6 + 3);
        this.colonne(u, (x, y, ang, arme, etat, hasard, sait, drap) => {
          if ((n + 1) * 4 > this.v.length) { const w = new Float32Array(this.v.length * 2); w.set(this.v); this.v = w; }
          this.v[n * 4] = (x - this.lieu[0]) * 1000; this.v[n * 4 + 1] = (y - this.lieu[1]) * 1000; this.v[n * 4 + 2] = ang; this.v[n * 4 + 3] = code(arme, etat, drap ?? k * 2 + (hasard % 5 < 2 ? 1 : 0), sait, hasard); n++;
        });
      });
      this.n = n; h.verser("marche", this.v, n);
    }
    h.dessiner("marche", this.n, vue, px, this.lieu, this.draps, gros, 1);
  },
  /// La troupe sous la souris : sa tête, ou n'importe où le long de la colonne.
  sous(px, py) {
    let mieux = null, d = 15;
    for (const u of this.vues) {
      if (u.x === undefined || u.fond < .5) continue;
      let r = Math.hypot(u.x - px, u.y - py) - u.t * .5;
      if (V.e > E_COLONNE && !u.campe) {
        const long = this.long(u);
        for (let j = 1, s = 0; j < u.pas.length && s < long; j++) {
          const [a, b] = [u.pas[j - 1], u.pas[j]], x = versX(a[0]), y = versY(a[1]), X = versX(b[0]) - x, Y = versY(b[1]) - y, k = borner(((px - x) * X + (py - y) * Y) / (X * X + Y * Y || 1), 0, 1);
          r = Math.min(r, Math.hypot(x + X * k - px, y + Y * k - py) - .004 * V.e); s += lisser(a, b);
        }
      }
      if (r < d) { d = r; mieux = u; }
    }
    return mieux;
  },
};
