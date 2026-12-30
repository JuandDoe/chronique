// Ce qui couve : une frontière où l'on s'en veut rougeoie, une frontière où l'on se bat brûle. Et chaque étincelle, une vache, un poirier, s'écrit là où quelqu'un en est mort.
//
// Repères : `Braises.relever(date)` range les paires de pays fâchés dans une petite table que `rancune()` lit dans `terre.js` : deux numéros, et mille fois ce qu'ils ont sur le cœur, deux mille s'ils se battent. `sous(x, y)` rend la frontière sous la souris, comme `partage()` la trouve ; `dessiner()` pose les étincelles ; `suivre()` relit la page quand le temps a passé.

/// Le côté de la table, et combien de places on essaie avant de renoncer : les mêmes que dans `rancune()`.
const BRAISES = 64, ESSAIS = 6;
const cleDeDeux = (a, b) => (a < b ? a * 65536 + b : b * 65536 + a);

const Braises = {
  table: new Uint16Array(BRAISES * BRAISES * 4), paires: new Map(), d: NaN, avec: false, neuve: true, feu: 0, lue: NaN, attend: 0,
  /// Les notes sont de décembre : entre deux, la rancune monte ou descend droit.
  relever(d) {
    const mois = Math.floor(d); if (mois === this.d && this.avec === Calques.poudre) return; this.d = mois; this.avec = Calques.poudre; const p = this.paires; p.clear();
    const bas = apres(M.q_date, mois - 12), ici = apres(M.q_date, mois), haut = apres(M.q_date, mois + 12), t = ((mois - DEBUT) % 12 + 1) / 12;
    if (Calques.poudre) for (let i = bas; i < haut; i++) { const k = cleDeDeux(M.q_a[i], M.q_b[i]), x = p.get(k) || { a: M.q_a[i], b: M.q_b[i], c: 0, guerre: -1 }; x.c += M.q_charge[i] * (i < ici ? 1 - t : t); p.set(k, x); }
    for (let i = 0, n = apres(M.w_debut, mois); i < n; i++) if (M.w_fin[i] > mois) { const k = cleDeDeux(M.w_a[i], M.w_b[i]), x = p.get(k) || { a: M.w_a[i], b: M.w_b[i], c: 0, guerre: -1 }; x.guerre = i; p.set(k, x); }
    this.table.fill(0); this.neuve = true;
    for (const x of p.values()) {
      const n = BRAISES * BRAISES - 1, h = (Math.imul(x.a, 40503) ^ Math.imul(x.b, 30011)) & n;
      for (let k = 0; k < ESSAIS; k++) { const i = (h + k & n) * 4; if (this.table[i + 3]) continue; this.table.set([x.a, x.b, x.guerre >= 0 ? 2000 : Math.min(x.c, 1000), 1], i); break; }
    }
  },
  /// Donne la table à la carte graphique, si elle a changé.
  poser(p) {
    const g = p.g; if (!this.t) this.t = p.texture(BRAISES, BRAISES, g.RGBA16UI, g.RGBA_INTEGER, g.UNSIGNED_SHORT, null);
    if (this.neuve) { this.neuve = false; g.bindTexture(g.TEXTURE_2D, this.t); g.texSubImage2D(g.TEXTURE_2D, 0, 0, 0, BRAISES, BRAISES, g.RGBA_INTEGER, g.UNSIGNED_SHORT, this.table); }
    return this.t;
  },
  async basculer() { Frise.fond = null; sale = true; if (Calques.poudre) await this.lire(); else if (Pages.ici?.j === "couve") fermer(); },

  /// Tout ce que le monde a sur le cœur, année après année, et sur combien de frontières.
  somme: null,
  annees() { if (this.somme) return this.somme; const v = this.somme = []; for (let i = 0; i < M.q_date.length; i++) { const d = M.q_date[i]; if (!v.length || v[v.length - 1][0] !== d) v.push([d, 0, 0]); const x = v[v.length - 1]; x[1] += M.q_charge[i]; x[2]++; } return v; },

  // ---------- La page ----------

  async lire() { const d = this.lue = Math.floor(Temps.date), f = await demander("/couve/" + d); if (f && Calques.poudre) montrerFiche(f, "couve"); },
  suivre() {
    if (Pages.ici?.j !== "couve" || Scene || Math.floor(Temps.date) === this.lue || this.attend) return;
    this.attend = setTimeout(() => { this.attend = 0; if (Pages.ici?.j === "couve" && !panneau.hidden) this.lire(); }, Temps.joue ? 900 : 260);
  },

  // ---------- La souris ----------

  /// La frontière sous la souris : les deux pays, si l'un en veut à l'autre.
  sous(px, py) {
    const [x, y] = monde(px, py), cl = F.l / F.pas, a = (o, g) => bruit(x, y, o, g), qx = x + a(-3, 21) * 3 + a(-1, 23) * .8, qy = y + a(-3, 22) * 3 + a(-1, 24) * .8;
    const cx = borner(Math.floor(qx / F.pas), 0, cl - 1), cy = borner(Math.floor(qy / F.pas), 0, F.h / F.pas - 1), v = [];
    for (let k = 0; k < 8; k++) { const l = M.cand[(cy * cl + cx) * 8 + k]; if (l === NUL) break; if (E.vit[l]) v.push([Math.hypot(M.lx[l] - qx, M.ly[l] - qy) - Math.min(Math.sqrt(E.gens[l]) * .028, 4.2), E.tete[l]]); }
    if (v.length < 2) return null; v.sort((a, b) => a[0] - b[0]); if (v[0][0] > 16) return null;
    const autre = v.find(q => q[1] !== v[0][1]); if (!autre || (autre[0] - v[0][0]) / 2 * V.e > 9) return null;
    return this.paires.get(cleDeDeux(v[0][1], autre[1])) || null;
  },
  dire(x) {
    const nom = k => court(E.nomPays(k)), d = Temps.date, de = this.affaires(x, d), morts = de.reduce((s, i) => s + (M.o_morts[i] || 1), 0);
    const quoi = x.guerre >= 0 ? `Ils se battent depuis ${an(M.w_debut[x.guerre])}` : x.c < 60 ? "On ne se salue plus" : x.c < 130 ? "On ferme les portes avant la nuit" : x.c < 320 ? "Personne ne passe la limite seul" : "Un rien suffirait";
    return [`${nom(x.a)} et ${nom(x.b)}`, quoi, de.length ? `${morts > 1 ? morts + " morts" : "Un mort"} depuis ${an(M.o_date[de[0]])}, pour ${M.affaires[M.o_quoi[de[0]]]}` : ""];
  },
  /// Les bagarres entre ces deux-là, depuis la dernière fois qu'on avait cessé d'y penser.
  affaires(x, d) { const v = []; let avant = d; for (let i = apres(M.o_date, d) - 1; i >= 0 && avant - M.o_date[i] < 72; i--) if (M.o_a[i] === x.a && M.o_b[i] === x.b || M.o_a[i] === x.b && M.o_b[i] === x.a) { v.push(i); avant = M.o_date[i]; } return v.reverse(); },
  page(x) { lire("k" + cleDeDeux(x.a, x.b)); },

  // ---------- Les étincelles ----------

  /// Quelqu'un en est mort, ici. S'il y a la place, on écrit pour quoi.
  vues: [],
  dessiner(d, prendreLaPlace) {
    this.vues = []; if (!Calques.poudre || Scene) return;
    const p = plume, vie = Temps.joue ? borner(duree * .8, 4, 60) : 18, bas = apres(M.o_date, d - vie), ecrit = V.e > 1.5 && (!Temps.joue || Temps.vitesse <= 36);
    for (let i = apres(M.o_date, d) - 1; i >= bas; i--) {
      const l = M.o_lieu[i], x = versX(M.lx[l]), y = versY(M.ly[l]); if (x < -60 || y < -30 || x > V.l + 60 || y > V.h + 30) continue;
      const age = (d - M.o_date[i]) / vie, n = M.o_morts[i], r = (n ? 6 + Math.sqrt(n) * 1.7 : 5) * (1 + .5 * Math.exp(-age * 9)), a = (1 - age) ** .7;
      this.vues.push([i, x, y]);
      // Quatre pointes, et le cœur plus clair que le bord.
      const branches = n ? 6 : 4; p.beginPath(); for (let k = 0; k <= branches * 2; k++) { const q = k * Math.PI / branches + .39 * (l % 4), s = k % 2 ? r * .3 : r; p.lineTo(x + Math.cos(q) * s, y + Math.sin(q) * s); }
      p.globalAlpha = a; p.fillStyle = n ? "#ff7a2e" : "#ffc36b"; p.fill(); p.beginPath(); p.arc(x, y, r * .3, 0, 7); p.fillStyle = "#fff3cf"; p.fill(); p.globalAlpha = 1;
      if (!ecrit) continue; const s = n ? `${n} morts, des granges` : M.affaires[M.o_quoi[i]], t = n ? 12.5 : 12, L = s.length * t * .47;
      if (prendreLaPlace([[x, y + r + 9, L, 15]])) ecrire(s, x, y + r + 9, t, { police: RECIT, style: n ? "" : "italic", coul: n ? "#ffb98a" : "#ffe2ad", voir: a });
    }
  },
  /// L'étincelle sous la souris.
  etincelle(px, py) { for (const [i, x, y] of this.vues) if (Math.hypot(x - px, y - py) < 11) return i; return -1; },
};
Gestes.couve = () => { Calques.poudre = true; direLesCalques(); return Braises.basculer(); };
