// La bataille qu'on revoit : la même, homme par homme, dans le vrai pré.
//
// Repères : `Gestes.bataille(e)` l'ouvre. Le serveur donne la place de chaque compagnie toutes les deux minutes et le sort de chacun (`journee.rs`) ; `Journee` en déduit où est chaque homme à la seconde près, en avant comme en arrière. Tant qu'il tient son rang, `dansLeRang()` le place ; quand il court, `chemin()` suit ses étapes. Dans le pré, `x` va le long de la ligne et `y` du premier camp vers le second, en mètres ; le temps est en minutes depuis le début.

/// Ce qui prend la main sur le temps et sur la carte : une bataille, un film. `null` : le monde.
let Scene = null;
const horloge = () => Scene || Temps;

/// Combien de minutes passent en une seconde. La première est le vrai temps.
const ALLURES = [1 / 60, 1 / 12, .25, .5, 1, 2, 4, 8];
/// Vingt de front ; un homme prend un peu plus d'un mètre, un rang un peu moins de deux.
const FRONT = 20, COUDE = 1.15, RANG = 1.7;
/// Au plus tant d'étapes sur le chemin de quelqu'un.
const ETAPES = 8;
const ARMES = ["une fourche", "une lance", "une pique", "une épée", "un arc", "une arbalète", "une lance, à cheval", "un bâton à feu"];
const VIVANT = 0, TUE = 1, BLESSE = 2, DE_DOS = 3, NOYE_ = 4, ETOUFFE = 5, PRIS = 6, BRULE = 7;
const deNom = s => s.startsWith("Le ") ? "du " + s.slice(3) : s.startsWith("Les ") ? "des " + s.slice(4) : /^[AEIOUÉÈÊÂÎÔÛŒaeiouéèêâîôûœ]/.test(s) ? "d'" + s : "de " + s;
const loinde = (a, b) => Math.hypot(a[0] - b[0], a[1] - b[1], a[2] - b[2]);
const doux = (a, b, x) => { const t = borner((x - a) / (b - a), 0, 1); return t * t * (3 - 2 * t); };

class Journee {
  constructor(d) {
    const N = this.N = d.h_id.length, C = this.C = d.c_n.length;
    Object.assign(this, { d, t: -3, debut: -3, fin: d.fin, bout: d.fin + 155, joue: false, allure: 4, choisi: -1, suit: false, souffle: 0 });
    // La nuit est tombée sur deux armées debout : personne n'a couru.
    this.nuit = !d.forts.some(f => f[2] === 10);
    this.lieu = d.ou; this.noms = d.noms.split("|");
    this.premier = new Uint32Array(C + 1); for (let c = 0; c < C; c++) this.premier[c + 1] = this.premier[c] + d.c_n[c];
    this.de = new Uint16Array(N); for (let c = 0; c < C; c++) this.de.fill(c, this.premier[c], this.premier[c + 1]);
    this.des = new Uint32Array(N); this.chute = new Float32Array(N).fill(1e9); this.par = new Map();
    for (let i = 0; i < N; i++) {
      let h = Math.imul(d.h_id[i] ^ 0x9E3779B9, 0x85EBCA6B); h ^= h >>> 15; h = Math.imul(h, 0x2C1B3C6D); h ^= h >>> 12; h = Math.imul(h, 0x297A2D39); this.des[i] = (h ^ h >>> 15) >>> 0;
      this.par.set(d.h_id[i], i); if (d.h_sort[i]) this.chute[i] = d.h_min[i] + this.hasard(i, 0);
    }
    this.p = new Float32Array(4); this.ou = new Float32Array(3);
    this.poser(); this.tomber(); this.quitter(); this.compter(); this.teindre(); this.salir();
    this.vifs = new Float32Array(N * 4); this.vus = new Int32Array(N); this.nVus = 0;
  }
  /// Des tirages qui ne dépendent que de la personne.
  hasard(i, k) { return ((k < 4 ? this.des[i] >>> k * 8 : Math.imul(this.des[i], 0x9E3779B1 + 2 * k) >>> 21) & 255) / 255; }
  sens(c) { return this.d.c_camp[c] ? -1 : 1; }

  // ---------- Les compagnies ----------

  /// Où se tient chaque compagnie à chaque image, tournée vers celle qu'elle vise. Le moteur les laisse se marcher dessus ; ici, celle de derrière attend derrière.
  poser() {
    const { d, C } = this, K = d.minutes.length, n = (K + 1) * C;
    this.K = K; this.heures = Float32Array.from([...d.minutes, d.fin + 4]);
    const X = this.X = new Float32Array(n), Y = this.Y = new Float32Array(n), U = this.U = new Float32Array(n), W = this.W = new Float32Array(n), aux = this.aux = new Uint8Array(n), morts = new Uint16Array(n);
    for (let i = 0; i < this.N; i++) if (d.h_sort[i] && d.h_min[i] <= d.fin) { let k = Math.min((d.h_min[i] >> 1) + 1, K - 1); while (k < K - 1 && d.minutes[k] <= d.h_min[i]) k++; morts[k * C + this.de[i]]++; }
    for (let k = 1; k <= K; k++) for (let c = 0; c < C; c++) morts[k * C + c] += morts[(k - 1) * C + c];
    const fond = o => Math.ceil((d.c_n[o % C] - morts[o]) / FRONT) * RANG * (d.c_cheval[o % C] ? 1.8 : 1), loin = new Float32Array(C);
    for (let k = 0; k < K; k++) {
      const o = k * C, rangs = [];
      for (let c = 0; c < C; c++) {
        const a = o + c, x = d.v_x[a] / 2, y = d.v_y[a] / 2, j = d.v_cible[a]; let u = 0, w = this.sens(c), pousse = 0; loin[c] = 1e6 + Math.abs(y);
        if (j !== NUL && !(d.v_etat[a] & 1)) {
          const b = o + j, dx = d.v_x[b] / 2 - x, dy = d.v_y[b] / 2 - y, l = Math.hypot(dx, dy); loin[c] = l;
          if (l > 1) { u = dx / l; w = dy / l; }
          if (l < 21.5 && !(d.v_etat[b] & 1)) { aux[a] = 1; const jeu = l - (fond(a) + fond(b)) / 2 - 1.5; pousse = borner(d.v_cible[b] === c ? jeu / 2 : jeu, -3, 14); }
        }
        X[a] = x + u * pousse; Y[a] = y + w * pousse; U[a] = u; W[a] = w; if (!(d.v_etat[a] & 1)) rangs.push(c);
      }
      rangs.sort((a, b) => aux[o + b] - aux[o + a] || loin[a] - loin[b] || a - b);
      const cases = new Map(), cle = (x, y, q) => (Math.floor(x / 32) + 4096) * 16384 + (Math.floor(y / 32) + 4096) * 2 + q;
      for (const c of rangs) {
        const a = o + c, q = d.c_camp[c], gene = () => { for (let i = -1; i < 2; i++) for (let j = -1; j < 2; j++) for (const b of cases.get(cle(X[a] + i * 32, Y[a] + j * 32, q)) || []) { const dx = X[a] - X[b], dy = Y[a] - Y[b]; if (Math.abs(dy * U[a] - dx * W[a]) < 16 && Math.abs(dx * U[a] + dy * W[a]) < 9) return true; } return false; };
        for (let n = 0; n < 9 && gene(); n++) { X[a] -= U[a] * 9.5; Y[a] -= W[a] * 9.5; aux[a] = 0; }
        const z = cle(X[a], Y[a], q); if (cases.has(z)) cases.get(z).push(a); else cases.set(z, [a]);
      }
    }
    for (const v of [X, Y, U, W]) v.copyWithin(K * C, (K - 1) * C, K * C);
    // La place qu'elles prennent, pour savoir de quelle hauteur regarder.
    this.large = 60; this.haut = 60; for (let c = 0; c < C; c++) { this.large = Math.max(this.large, Math.abs(X[c]) + 20); this.haut = Math.max(this.haut, Math.abs(Y[c]) + 20); }
  }
  /// Dans `this.p` : où est une compagnie, et vers quoi elle regarde.
  pose(c, t) {
    const { C, K, heures: h, X, Y, U, W, p, d } = this; let k = 0, q = 0, recul = 0;
    if (t <= 0) recul = -t * 54; else if (t >= h[K]) k = K; else { k = Math.min(t >> 1, K - 1); while (h[k + 1] <= t) k++; while (h[k] > t) k--; q = (t - h[k]) / (h[k + 1] - h[k]); if (k + 1 < K && d.v_etat[(k + 1) * C + c] & 1) q = 0; }
    const a = k * C + c, b = q > 0 ? a + C : a; let u = entre(U[a], U[b], q), w = entre(W[a], W[b], q); const l = Math.hypot(u, w); if (l < .2) { u = U[b]; w = W[b]; } else { u /= l; w /= l; }
    p[0] = entre(X[a], X[b], q); p[1] = entre(Y[a], Y[b], q) - this.sens(c) * recul; p[2] = u; p[3] = w; return k;
  }
  /// La place de quelqu'un dans sa compagnie : le rang, puis la file. `n` : combien ils sont encore. Il faut avoir appelé `pose()`.
  dansLeRang(c, i, place, n, t) {
    const { p, ou } = this, file = place % FRONT, rang = (place - file) / FRONT, pas = this.d.c_cheval[c] ? RANG * 1.8 : RANG;
    let a = (n / FRONT / 2 - rang - .5) * pas + (this.hasard(i, 1) - .5) * .6, b = (file - (Math.min(n, FRONT) - 1) / 2) * COUDE + (this.hasard(i, 2) - .5) * .5, ang = Math.atan2(p[3], p[2]);
    if (c === this.carre && t > this.fin) { // Le dernier carré est rond.
      const e = doux(this.fin, this.fin + 1.5, t), g = place * 2.39996, r = .8 * Math.sqrt(place + .5); a = entre(a, Math.cos(g) * r, e); b = entre(b, Math.sin(g) * r, e); if (e > .5) ang += g;
    }
    ou[0] = p[0] + p[2] * a - p[3] * b; ou[1] = p[1] + p[3] * a + p[2] * b; ou[2] = ang;
  }

  // ---------- Tomber ----------

  /// Qui tombe, à quelle place, et qui prend la sienne : celui de derrière fait un pas en avant.
  tomber() {
    const { d, C, N, K, premier, chute } = this;
    this.rupture = new Float32Array(C).fill(1e9);
    for (let c = 0; c < C; c++) for (let k = 0; k < K; k++) if (d.v_etat[k * C + c] & 1) { this.rupture[c] = k === K - 1 ? d.fin + .3 : d.minutes[k] - .5; break; }
    const tient = d.forts.find(f => f[2] === 9); this.carre = -1;
    if (tient) for (let c = 0; c < C; c++) if (d.c_camp[c] === tient[1] && this.rupture[c] > 1e8) this.carre = c;
    this.place = new Uint32Array(N); this.rang = new Uint8Array(N); this.quand = new Float32Array(N).fill(-1e9); this.avant = new Uint8Array(N);
    this.r = []; this.compte = new Uint16Array(C); this.pris = new Uint16Array(C);
    this.finX = new Float32Array(N); this.finY = new Float32Array(N); this.finA = new Float32Array(N);
    for (let c = 0; c < C; c++) {
      const a = premier[c], b = premier[c + 1], v = [], r = []; for (let i = a; i < b; i++) { this.place[i] = i; this.rang[i] = i - a; if (chute[i] <= this.rupture[c]) v.push(i); }
      v.sort((x, y) => chute[x] - chute[y]); let n = b - a;
      for (const i of v) {
        const t = chute[i], s = this.rang[i], autre = this.place[a + n - 1]; this.pose(c, t); this.dansLeRang(c, i, s, n, t);
        this.finX[i] = this.ou[0]; this.finY[i] = this.ou[1]; this.finA[i] = this.ou[2] + Math.PI * (.6 + .8 * this.hasard(i, 3));
        n--; this.place[a + s] = autre; this.place[a + n] = i; this.rang[autre] = s; this.rang[i] = n; r.push([t, i, s, autre]);
      }
      this.r.push(r); this.compte[c] = n; this.pris[c] = r.length;
    }
  }
  /// Remet les rangs d'une compagnie comme ils étaient à l'instant `t`, en avant ou en arrière.
  serrer(c, t) {
    const r = this.r[c], a = this.premier[c]; let k = this.pris[c]; if (!(k < r.length && r[k][0] <= t) && !(k > 0 && r[k - 1][0] > t)) return;
    let n = this.compte[c]; const saut = Math.abs(t - this.avantT) > 1.5;
    while (k < r.length && r[k][0] <= t) { const [q, i, s, autre] = r[k++]; n--; this.place[a + s] = autre; this.place[a + n] = i; if (autre !== i) { this.avant[autre] = this.rang[autre]; this.quand[autre] = saut ? -1e9 : q; } this.rang[autre] = s; this.rang[i] = n; }
    while (k > 0 && r[k - 1][0] > t) { const [, i, s, autre] = r[--k]; this.place[a + n] = autre; this.place[a + s] = i; this.rang[autre] = n; this.rang[i] = s; this.quand[autre] = -1e9; n++; }
    this.pris[c] = k; this.compte[c] = n;
  }

  // ---------- Quitter le rang ----------

  /// À partir de quand chacun va où il veut, et par où : on fuit, on poursuit, on se noie, on ramène un prisonnier, on cherche les siens.
  quitter() {
    const { d, N, C, premier, fin, chute } = this;
    this.libre = new Float32Array(N).fill(1e9); this.pn = new Uint8Array(N); this.pt = new Float32Array(N * ETAPES); this.pxx = new Float32Array(N * ETAPES); this.pyy = new Float32Array(N * ETAPES);
    const cote = d.gagnant ? 1 : -1, camp = i => [(this.hasard(i, 5) - .5) * this.large * .5, cote * (190 + 70 * this.hasard(i, 6))];
    for (let c = 0; c < C; c++) {
      if (this.rupture[c] > 1e8) continue;
      this.pose(c, this.rupture[c]); const n = this.compte[c], q = this.p.slice();
      for (let s = 0; s < n; s++) { const i = this.place[premier[c] + s]; this.p.set(q); this.dansLeRang(c, i, s, n, this.rupture[c]); this.fuir(i, c, this.ou[0], this.ou[1], d.c_camp[c] === d.gagnant); }
    }
    if (this.nuit) return;
    // Ceux qui poursuivent, chacun avec ceux qu'il a rattrapés.
    const victimes = new Map(); for (let i = 0; i < N; i++) if (chute[i] > fin && chute[i] < 1e8 && d.h_par[i]) { const k = this.par.get(d.h_par[i]); if (k === undefined) continue; if (victimes.has(k)) victimes.get(k).push(i); else victimes.set(k, [i]); }
    this.captif = new Map();
    for (let c = 0; c < C; c++) {
      if (d.c_camp[c] !== d.gagnant || this.rupture[c] < 1e8) continue;
      this.pose(c, fin); const n = this.compte[c], cheval = d.c_cheval[c], q = this.p.slice(), tombes = this.r[c].map(r => r[1]);
      for (let s = 0; s < n; s++) {
        const i = this.place[premier[c] + s]; this.p.set(q); this.dansLeRang(c, i, s, n, fin); const x0 = this.ou[0], y0 = this.ou[1], v = victimes.get(i), vite = (cheval ? 4.9 : 2.1) * 60;
        if (v || cheval || d.h_id[i] % 3 === 0) {
          let t = fin + .1 + this.hasard(i, 7) * .8, x = x0, y = y0; this.libre[i] = t; this.etape(i, t, x, y); let dernier = -1;
          if (v) { v.sort((a, b) => chute[a] - chute[b]); for (const j of v.slice(0, ETAPES - 3)) { if (!this.rattraper(j, t, x, y, vite)) continue; const l = Math.hypot(this.finX[j] - x, this.finY[j] - y) || 1; x = this.finX[j] - (this.finX[j] - x) / l * 1.1; y = this.finY[j] - (this.finY[j] - y) / l * 1.1; t = chute[j]; this.etape(i, t, x, y); dernier = j; } }
          else { const g = (this.hasard(i, 8) + this.hasard(i, 9) - 1) * .7, l = cheval ? 500 + 1900 * this.hasard(i, 10) : 90 + 520 * this.hasard(i, 10); x += Math.sin(g) * l; y -= cote * Math.cos(g) * l; const r = this.rive(x); if (this.derriere(x, y, r)) y = r + cote * 14; t += l / vite / .8; this.etape(i, t, x, y); }
          t += 1 + 9 * this.hasard(i, 11); this.etape(i, t, x, y);
          const [gx, gy] = dernier >= 0 && d.h_sort[dernier] === PRIS ? camp(i) : [x0, y0], l = Math.hypot(gx - x, gy - y); this.etape(i, t + l / 66, gx, gy);
          if (dernier >= 0 && d.h_sort[dernier] === PRIS) { this.etape(dernier, t, this.finX[dernier], this.finY[dernier]); this.etape(dernier, t + l / 66, gx + 1.3, gy + .4); }
        } else if (tombes.length && this.hasard(i, 8) < .72) {
          // On retourne les morts de son village, un par un, jusqu'à trouver le sien.
          const j = tombes[this.des[i] % tombes.length], t = fin + 5 + 34 * this.hasard(i, 9), l = Math.hypot(this.finX[j] - x0, this.finY[j] - y0), g = this.hasard(i, 10) * 6.283; this.libre[i] = t;
          this.etape(i, t, x0, y0); this.etape(i, t + l / 50 + .1, this.finX[j] + Math.cos(g) * 1.2, this.finY[j] + Math.sin(g) * 1.2);
        }
      }
    }
    for (let i = 0; i < N; i++) if (d.h_sort[i] === PRIS && this.pn[i] && this.pt[i * ETAPES + this.pn[i] - 1] <= chute[i] + .01) { const [x, y] = camp(i), l = Math.hypot(x - this.finX[i], y - this.finY[i]); this.etape(i, chute[i] + 2, this.finX[i], this.finY[i]); this.etape(i, chute[i] + 2 + l / 66, x, y); }
    this.entourer();
  }
  etape(i, t, x, y) { const n = this.pn[i]; if (n >= ETAPES) return; const k = i * ETAPES + n; this.pt[k] = t; this.pxx[k] = x; this.pyy[k] = y; this.pn[i]++; }
  /// Le bord de la rivière, du côté où l'on se bat, pour celui qui l'a dans le dos ; `null` : pas de rivière ici.
  rive(x) { const v = this.d.rive; if (!v || !v.length || !this.d.eau) return null; const k = (x + 2000) / this.d.pas_rive, a = Math.floor(k); if (a < 0 || a + 1 >= v.length || v[a] === 32767 || v[a + 1] === 32767) return null; return entre(v[a], v[a + 1], k - a) - (this.d.eau === 2 ? 1 : -1) * this.d.large; }
  derriere(x, y, r) { return r !== null && (this.d.eau === 2 ? y > r - 10 : y < r + 10); }
  fuir(i, c, x0, y0, revient) {
    const { d } = this, s = -this.sens(c), h = k => this.hasard(i, k), cheval = d.c_cheval[c], sort = d.h_sort[i], fatal = this.chute[i] < 1e8, t0 = this.rupture[c] + h(4) * .9;
    // On court tant qu'on a du souffle, puis on marche.
    const g = (h(5) + h(6) - 1) * .8, vx = Math.sin(g), vy = s * Math.cos(g), v1 = (cheval ? 3.7 + h(7) : 1.6 + .7 * h(7)) * 60, v2 = (cheval ? 1.7 : .95 + .3 * h(7)) * 60, dure = 8 + 14 * h(8), T = fatal ? Math.max(this.chute[i], t0 + .2) : revient ? t0 + dure : this.bout + 5;
    this.libre[i] = t0; this.etape(i, t0, x0, y0);
    const eau = d.eau === d.c_camp[c] + 1, marge = 3 + 26 * h(9) * h(9); let x = x0, y = y0, t = t0, rive = null;
    if (eau) for (let l = 0; l < 5000; l += 20) { const a = x0 + vx * l, b = y0 + vy * l, r = this.rive(a); if (r !== null && (s > 0 ? b > r - marge : b < r + marge)) { rive = l; break; } if (Math.abs(b) > 5000) break; }
    const long = u => v1 * Math.min(u, dure) + v2 * Math.max(u - dure, 0), quand = l => l <= v1 * dure ? l / v1 : dure + (l - v1 * dure) / v2;
    const veut = long(T - t0);
    if (rive === null || veut < rive) {
      if (T - t0 > dure) { x = x0 + vx * v1 * dure; y = y0 + vy * v1 * dure; this.etape(i, t0 + dure, x, y); }
      x = x0 + vx * veut; y = y0 + vy * veut; this.etape(i, T, x, y);
    } else {
      // La rivière. On s'arrête, et ceux de derrière n'arrêtent pas.
      let ta = t0 + quand(rive); x = x0 + vx * rive; y = y0 + vy * rive; if (sort === NOYE_ && ta > T - 2) ta = Math.max(t0 + .1, T - 2); this.etape(i, ta, x, y);
      const cote = h(10) < .5 ? -1 : 1, bord = q => { const r = this.rive(q); return r === null ? y : r - s * marge; }, dedans = this.d.large * 2 || 30;
      if (sort === NOYE_) { this.etape(i, T - 1.3, x + cote * 4, y); const r = this.rive(x) ?? y; this.etape(i, T, x + cote * 9, r + s * dedans * (.12 + .7 * h(11))); }
      else if (fatal) { const l = Math.min((T - ta) * 26, 420) * cote; this.etape(i, ta + (T - ta) * .5, x + l * .5, bord(x + l * .5)); this.etape(i, T, x + l, bord(x + l)); }
      else if (h(11) < .55) { const u = ta + 6 + 60 * h(12), r = this.rive(x) ?? y; this.etape(i, u, x + cote * 12, y); this.etape(i, u + 5, x + cote * 30, r + s * dedans * 1.2); this.etape(i, u + 90, x + cote * 60, r + s * (dedans + 90 * v2)); }
      else { for (const l of [300, 800, 1600]) this.etape(i, ta + l / (v2 * .8), x + cote * l, bord(x + cote * l)); this.etape(i, ta + 5600 / v2, x + cote * 5600, bord(x + cote * 1600)); }
    }
    if (fatal) { const k = i * ETAPES + this.pn[i] - 1; this.finX[i] = this.pxx[k]; this.finY[i] = this.pyy[k]; this.finA[i] = Math.atan2(vy, vx) + (h(13) - .5) * 1.4; }
    else if (revient) { const u = Math.max(T, this.fin + 3 + 12 * h(9)); this.etape(i, u, x, y); this.etape(i, u + Math.hypot(x - x0, y - y0) / 66, x0, y0); }
  }
  /// Celui-là s'est fait prendre : il courait moins vite qu'il ne croyait. On raccourcit son chemin jusqu'à ce que l'autre ait pu y être.
  rattraper(j, t, x, y, vite) {
    if (this.de[j] === this.carre) return Math.hypot(this.finX[j] - x, this.finY[j] - y) < vite * (this.chute[j] - t) * 1.6 + 12;
    const k = j * ETAPES, n = this.pn[j]; if (!n) return false;
    const x0 = this.pxx[k], y0 = this.pyy[k], ex = this.finX[j] - x0, ey = this.finY[j] - y0, peut = vite * (this.chute[j] - t) + 6;
    for (let f = 1; f > -.01; f -= .125) { if (Math.hypot(x0 + ex * f - x, y0 + ey * f - y) > peut) continue; if (f < 1) { for (let q = 1; q < n; q++) { this.pxx[k + q] = x0 + (this.pxx[k + q] - x0) * f; this.pyy[k + q] = y0 + (this.pyy[k + q] - y0) * f; } this.finX[j] = x0 + ex * f; this.finY[j] = y0 + ey * f; } return true; }
    return false;
  }
  /// Les plus proches font un cercle autour de ceux qui restent.
  entourer() {
    if (this.carre < 0) return; const { d, C, K, X, Y, U, W } = this, o = K * C, x = X[o + this.carre], y = Y[o + this.carre], v = [];
    for (let c = 0; c < C; c++) if (d.c_camp[c] === d.gagnant && this.rupture[c] > 1e8 && this.compte[c] > 20) v.push([Math.hypot(X[o + c] - x, Y[o + c] - y), c]);
    v.sort((a, b) => a[0] - b[0]); const pres = v.slice(0, 6).filter(q => q[0] < 420).map(q => q[1]).sort((a, b) => Math.atan2(Y[o + a] - y, X[o + a] - x) - Math.atan2(Y[o + b] - y, X[o + b] - x));
    const g0 = pres.length ? Math.atan2(Y[o + pres[0]] - y, X[o + pres[0]] - x) : 0, r = 24 + pres.length * 1.5;
    pres.forEach((c, k) => { const g = g0 + k / pres.length * 6.283; X[o + c] = x + Math.cos(g) * r; Y[o + c] = y + Math.sin(g) * r; U[o + c] = -Math.cos(g); W[o + c] = -Math.sin(g); });
  }
  /// Où est, dans `this.ou`, quelqu'un qui ne tient plus son rang. Rend vrai s'il bouge.
  chemin(i, t) {
    const { pt, pxx, pyy, ou } = this, a = i * ETAPES, n = this.pn[i]; let k = 1; while (k < n && pt[a + k] <= t) k++;
    if (k >= n) { const z = a + n - 1; ou[0] = pxx[z]; ou[1] = pyy[z]; ou[2] = n > 1 ? Math.atan2(pyy[z] - pyy[z - 1], pxx[z] - pxx[z - 1]) : 0; return false; }
    const z = a + k, q = borner((t - pt[z - 1]) / Math.max(pt[z] - pt[z - 1], 1e-4), 0, 1), dx = pxx[z] - pxx[z - 1], dy = pyy[z] - pyy[z - 1]; ou[0] = pxx[z - 1] + dx * q; ou[1] = pyy[z - 1] + dy * q; ou[2] = Math.atan2(dy, dx); return dx * dx + dy * dy > 1;
  }

  // ---------- Compter, teindre, salir ----------

  compter() {
    const { d, N } = this, n = this.bout - this.debut + 2, mort = s => s && s !== BLESSE && s !== PRIS;
    this.ligne = [new Int32Array(n), new Int32Array(n)]; this.morts = new Int32Array(n);
    // Ils tiennent la ligne, puis ils tombent ou ils courent.
    for (let i = 0; i < N; i++) { const c = this.de[i], sort = Math.min(this.chute[i], this.rupture[c]); this.ligne[d.c_camp[c]][0]++; if (sort < 1e8) this.ligne[d.c_camp[c]][Math.min(Math.ceil(sort - this.debut), n - 1)]--; if (mort(d.h_sort[i])) this.morts[Math.min(Math.ceil(this.chute[i] - this.debut), n - 1)]++; }
    for (const v of this.ligne) for (let k = 1; k < n; k++) v[k] += v[k - 1];
    this.cumul = this.morts.slice(); for (let k = 1; k < n; k++) this.cumul[k] += this.cumul[k - 1];
    // Ceux qui sont couchés, dans l'ordre où ils sont tombés.
    const v = []; for (let i = 0; i < N; i++) if (d.h_sort[i] && d.h_sort[i] !== PRIS) v.push(i); v.sort((a, b) => this.chute[a] - this.chute[b]);
    this.couches = Uint32Array.from(v); this.quandCouches = Float32Array.from(v, i => this.chute[i]);
    this.dits = d.forts.map(f => ({ t: f[0], camp: f[1], quoi: f[2], n: f[3], qui: f[4], s: f[5] })).sort((a, b) => a.t - b.t);
    // Où l'éclair est tombé.
    for (const f of this.dits) if (f.quoi === 8) { let x = 0, y = 0, q = 0; for (let i = 0; i < N; i++) if (d.h_sort[i] === BRULE && d.h_min[i] === f.t && d.c_camp[this.de[i]] !== f.camp) { x += this.finX[i]; y += this.finY[i]; q++; } if (q) f.ou = [x / q, y / q]; }
    if (!this.nuit) this.dits.push({ t: this.fin + 52, quoi: 20, s: "Ceux qui ont gagné cherchent les leurs parmi les morts." }, { t: this.fin + 150, quoi: 21, s: `${milliers(this.cumul[n - 1])} hommes ne rentreront pas.` });
  }
  mortsA(t) { return this.cumul[borner(Math.floor(t - this.debut), 0, this.cumul.length - 1)]; }
  enLigne(camp, t) { return this.ligne[camp][borner(Math.floor(t - this.debut), 0, this.cumul.length - 1)]; }
  /// Chaque camp a la couleur de son pays, et chaque compagnie la sienne à peu près : on s'habille dans son village.
  teindre() {
    const c = [0, 1].map(k => rvb(TEINTES[M.teinte[this.d.camps[k][1]] % 16])), autres = ["#efe2c0", "#3b4f9b", "#b2382e", "#e3b83c", "#4b8b57"].map(rvb);
    if (loinde(c[0], c[1]) < 120) c[1] = autres.reduce((a, b) => loinde(b, c[0]) > loinde(a, c[0]) ? b : a);
    this.couleurs = c; this.draps = new Float32Array(96);
    for (let k = 0; k < 2; k++) for (let i = 0; i < 14; i++) { const cl = .80 + .34 * (i * 5 % 14) / 13, r = (i * 3 % 14 / 13 - .5) * 26; this.draps.set([(c[k][0] * cl + r) / 255, c[k][1] * cl / 255, (c[k][2] * cl - r) / 255], (k * 14 + i) * 3); }
    this.draps.set([.56, .50, .41], 84); this.draps.set([.07, .06, .055], 93);
  }
  drap(i) { const c = this.de[i]; return this.d.c_camp[c] * 14 + c * 5 % 14; }
  /// L'herbe qu'ils ont piétinée : à quelle minute elle a cédé, combien, et ce qui a coulé dessus.
  salir() {
    const { d, C, K, X, Y } = this, n = 256, cote = this.cote = Math.max(this.large, this.haut) + 120, poids = new Float32Array(n * n), quand = new Float32Array(n * n).fill(250), sang = new Float32Array(n * n), pas = 2 * cote / n;
    const poser = (v, x, y, w, t) => { const i = (x + cote) / pas - .5, j = (y + cote) / pas - .5, r = Math.ceil(19 / pas); for (let b = Math.floor(j) - r; b <= j + r + 1; b++) for (let a = Math.floor(i) - r; a <= i + r + 1; a++) { if (a < 0 || b < 0 || a >= n || b >= n) continue; const q = Math.max(0, 1 - Math.hypot(a - i, b - j) * pas / 19); if (!q) continue; const z = b * n + a; v[z] += w * q; if (t !== undefined && v[z] > .5 && t < quand[z]) quand[z] = t; } };
    for (let k = 0; k < K; k++) for (let c = 0; c < C; c++) { const a = k * C + c; if (d.v_etat[a] & 1) continue; const bouge = k ? Math.hypot(X[a] - X[a - C], Y[a] - Y[a - C]) > 6 : false; poser(poids, X[a], Y[a], (this.aux[a] ? .36 : bouge ? .16 : .02) * d.c_n[c] / 100, d.minutes[k]); }
    for (let i = 0; i < this.N; i++) if (d.h_sort[i] && d.h_sort[i] !== PRIS && d.h_sort[i] !== NOYE_) { const x = Math.round((this.finX[i] + cote) / pas - .5), y = Math.round((this.finY[i] + cote) / pas - .5); if (x >= 0 && y >= 0 && x < n && y < n) sang[y * n + x]++; }
    this.boue = new Uint8Array(n * n * 4); for (let z = 0; z < n * n; z++) this.boue.set([quand[z], 255 * (1 - Math.exp(-poids[z] * .55)), 255 * (1 - Math.exp(-sang[z] / 5)), 255], z * 4);
  }

  // ---------- Montrer ----------

  /// Du pré à l'écran, et retour.
  ecran(x, y) { const [a, b] = this.d.vers, [i, j] = this.lieu; return [versX(i + (-b * x + a * y) * .001), versY(j + (a * x + b * y) * .001)]; }
  pre(px, py) { const [a, b] = this.d.vers, [i, j] = monde(px, py), dx = (i - this.lieu[0]) * 1000, dy = (j - this.lieu[1]) * 1000; return [-b * dx + a * dy, a * dx + b * dy]; }
  avancer(dt) {
    if (this.joue) { this.t += dt * ALLURES[this.allure]; this.souffle += dt * Math.min(1, ALLURES[this.allure] * 6); if (this.t >= this.bout) { this.t = this.bout; this.arreter(); } sale = true; }
    if (this.suit && this.choisi >= 0 && !vol) { const o = this.place_(this.choisi, this.t); if (o) { const [a, b] = this.d.vers, x = this.lieu[0] + (-b * o[0] + a * o[1]) * .001 + pris() / 2 / V.e, y = this.lieu[1] + (a * o[0] + b * o[1]) * .001, q = Math.min(1, dt * 5); if (Math.hypot(x - V.x, y - V.y) * V.e > .3) { V.x += (x - V.x) * q; V.y += (y - V.y) * q; sale = true; } } }
  }
  /// Où est quelqu'un à cet instant, debout ou couché.
  place_(i, t) {
    if (this.chute[i] <= t && this.d.h_sort[i] !== PRIS) return [this.finX[i], this.finY[i], this.finA[i]];
    if (this.libre[i] <= t) { this.chemin(i, t); return [...this.ou]; }
    const c = this.de[i]; this.serrer(c, t); this.pose(c, t); this.dansLeRang(c, i, this.rang[i], this.compte[c], t); return [...this.ou];
  }
  peindre(p, vue, px) {
    if (!this.h || this.h.g !== p.g) { this.h = p.hommes || (p.hommes = new Hommes(p)); this.h.salir(this.boue, 256); const v = new Float32Array(this.couches.length * 4), [a, b] = this.d.vers, tour = Math.atan2(a, -b); this.couches.forEach((i, k) => { const s = this.d.h_sort[i]; v[k * 4] = -b * this.finX[i] + a * this.finY[i]; v[k * 4 + 1] = a * this.finX[i] + b * this.finY[i]; v[k * 4 + 2] = tour - this.finA[i]; v[k * 4 + 3] = code(this.d.h_arme[i] & 7, s === NOYE_ ? NOYE : COUCHE, s === BRULE ? 31 : this.drap(i), this.d.h_arme[i] >> 4 & 1, this.des[i] & 255); }); this.h.verser("morts", v, this.couches.length); }
    const { t, d, C } = this, m = 1000 / vue.e, [mx, my] = this.pre(vue.l / 2, vue.h / 2), loin = Math.hypot(vue.l, vue.h) / 2 * m + 12, gros = Math.max(.72 * vue.ratio, .8);
    this.h.peindreLeSol(vue, px, this.lieu, d.vers, this.cote, t);
    this.h.dessiner("morts", apres(this.quandCouches, t), vue, px, this.lieu, this.draps, gros * .9);
    const v = this.vifs, [a, b] = d.vers, tour = Math.atan2(a, -b), pres = m < .32, s = this.souffle; let n = 0;
    const poser = (i, etat) => { const o = this.ou; v[n * 4] = -b * o[0] + a * o[1]; v[n * 4 + 1] = a * o[0] + b * o[1]; v[n * 4 + 2] = tour - o[2]; v[n * 4 + 3] = code(d.h_arme[i] & 7, etat, etat === SANS_ARME ? 28 : this.drap(i), d.h_arme[i] >> 4 & 1, this.des[i] & 255); this.vus[n++] = i; };
    for (let c = 0; c < C; c++) {
      this.serrer(c, t); const k = this.pose(c, t), debut = this.premier[c], q = [...this.p], N = this.compte[c], parti = this.rupture[c] <= t, ici = Math.hypot(q[0] - mx, q[1] - my) < loin + 45, colle = k < this.K && this.aux[k * C + c] === 1, melee = colle || c === this.carre && t > this.fin;
      if (!ici && !parti && t < this.fin) continue;
      for (let r = 0; r < N; r++) {
        const i = this.place[debut + r];
        if (this.libre[i] <= t) { const bouge = this.chemin(i, t); if (Math.hypot(this.ou[0] - mx, this.ou[1] - my) > loin) continue; const captif = d.h_sort[i] === PRIS && this.chute[i] <= t; poser(i, captif ? SANS_ARME : bouge ? COURT : DEBOUT); continue; }
        if (!ici || this.chute[i] <= t) continue;
        const u = t - this.quand[i]; this.dansLeRang(c, i, r, N, t);
        // Celui qui prend la place d'un mort y marche ; il n'y apparaît pas.
        if (u >= 0 && u < .35) { const x = this.ou[0], y = this.ou[1], e = u / .35; this.dansLeRang(c, i, this.avant[i], N + 1, t); this.ou[0] = entre(this.ou[0], x, e); this.ou[1] = entre(this.ou[1], y, e); }
        if (melee && pres && r < FRONT) { const w = Math.sin(s * (3.1 + this.hasard(i, 1)) + this.hasard(i, 2) * 6.28), z = Math.max(0, w) * .55; this.ou[0] += q[2] * z; this.ou[1] += q[3] * z; this.ou[2] += Math.sin(s * 2.3 + this.hasard(i, 3) * 6.28) * .22; }
        poser(i, melee && r < 2 * FRONT ? FRAPPE : DEBOUT);
      }
    }
    // Les prisonniers ne sont plus dans aucun rang.
    for (const i of this.captifs || (this.captifs = Array.from({ length: this.N }, (_, i) => i).filter(i => d.h_sort[i] === PRIS && this.chute[i] <= this.rupture[this.de[i]]))) if (this.chute[i] <= t) { this.ou.set([this.finX[i], this.finY[i], this.finA[i]]); poser(i, SANS_ARME); }
    this.nVus = n; this.avantT = t; this.h.verser("vifs", v, n); this.h.dessiner("vifs", n, vue, px, this.lieu, this.draps, gros);
  }

  // ---------- Écrire par-dessus ----------

  ecrire() {
    const { d, t } = this, e = V.e, [a, b] = d.vers; let incline = Math.atan2(a, -b); if (Math.cos(incline) < 0) incline += Math.PI; if (incline > Math.PI) incline -= 2 * Math.PI;
    this.tracerLesFleches(t);
    // Une bannière par compagnie, à la couleur de son pays ; de loin, une sur quatre.
    const tous = e > 1500 ? 1 : e > 800 ? 3 : 9, w = borner(e / 300, 6, 18);
    if (e > 260) for (let c = 0; c < this.C; c++) {
      if (c % tous && !this.chefs().includes(c) || this.rupture[c] <= t || this.compte[c] < 4) continue; this.pose(c, t); const [x, y] = this.ecran(this.p[0] - this.p[2] * 1.5, this.p[1] - this.p[3] * 1.5); if (x < -30 || y < -40 || x > V.l + 30 || y > V.h + 40) continue;
      const chef = this.chefs().includes(c), q = chef ? w * 1.6 : w, h = q * 1.9, o = Math.sin(performance.now() / 380 + c) * q * .10;
      plume.strokeStyle = "rgba(20,14,12,.9)"; plume.lineWidth = Math.max(1, q * .11); plume.beginPath(); plume.moveTo(x, y); plume.lineTo(x, y - h); plume.stroke();
      plume.beginPath(); plume.moveTo(x, y - h); plume.quadraticCurveTo(x + q * .5, y - h - o * 2, x + q, y - h + o); plume.lineTo(x + q * .76, y - h + q * .34); plume.lineTo(x + q, y - h + q * .68 + o); plume.quadraticCurveTo(x + q * .5, y - h + q * .68 - o * 2, x, y - h + q * .68); plume.closePath(); plume.fillStyle = this.banniere(c); plume.fill(); plume.lineWidth = Math.max(.6, q * .06); plume.strokeStyle = chef ? "#f6e6b8" : "rgba(20,14,12,.6)"; plume.stroke();
    }
    // Le nom de chaque pays, derrière sa ligne.
    const voir = borner((3200 - e) / 1200, 0, 1); if (voir > 0) for (let k = 0; k < 2; k++) {
      const n = this.enLigne(k, t); if (n < 20) continue; let y = 0, q = 0; for (let c = 0; c < this.C; c += 3) if (d.c_camp[c] === k && this.rupture[c] > t) { this.pose(c, t); y += this.p[1]; q++; }
      const s = k ? 1 : -1, nom = court(d.camps[k][0]).toUpperCase(), taille = borner(this.large * e / 1000 * .07, 11, 25), droit = Math.abs(incline) < 1.1, long = droit ? Math.min(this.large * e / 1000 * 1.1, nom.length * taille * 1.25) : nom.length * taille * .95;
      // Une ligne debout sur l'écran porte son nom à côté d'elle, pas en travers.
      const [x, z] = this.ecran(0, (q ? y / q : s * 300) + s * (this.haut * .34 + 80 + (droit ? 0 : Math.abs(a) * long / 2 / e * 1000))); etirer(nom, x, z, long, taille, droit ? incline : 0, .92 * voir);
    }
    for (const f of this.dits) if (f.ou && t >= f.t && t < f.t + 4) { const u = (t - f.t) / 4, [x, y] = this.ecran(...f.ou), r = (20 + 50 * Math.sqrt(u)) * e / 1000, g = plume.createRadialGradient(x, y, 0, x, y, r); g.addColorStop(0, `rgba(200,250,255,${.85 * (1 - u) ** 2})`); g.addColorStop(.5, `rgba(110,220,236,${.45 * (1 - u)})`); g.addColorStop(1, "rgba(110,220,236,0)"); plume.fillStyle = g; plume.beginPath(); plume.arc(x, y, r, 0, 7); plume.fill(); }
    if (this.carre >= 0 && t > this.fin && this.compte[this.carre] > 0 && t < this.fin + 41) { this.pose(this.carre, t); const [x, y] = this.ecran(this.p[0], this.p[1]), r = Math.max((4 + .8 * Math.sqrt(this.compte[this.carre])) * e / 1000, 9); plume.beginPath(); plume.arc(x, y, r, 0, 7); plume.strokeStyle = "#e9c46a"; plume.lineWidth = 2; plume.stroke(); ecrire(`${this.compte[this.carre]} debout`, x, y - r - 12, 14, { gras: 600, coul: "#f6dfa4" }); }
    this.nommer(t);
  }
  /// La couleur d'une bannière : celle de son pays, sauf si l'on s'y tromperait de camp.
  banniere(c) { const k = this.d.c_camp[c], f = this.d.c_fief[c], t = rvb(TEINTES[M.teinte[f] % 16]); return `rgb(${f === this.d.camps[k][1] ? this.couleurs[k] : loinde(t, this.couleurs[1 - k]) < 100 ? t.map((x, i) => (x + 2 * this.couleurs[k][i]) / 3) : t})`; }
  /// Les compagnies où marchent les deux chefs.
  chefs() { return this.chefs_ || (this.chefs_ = this.d.camps.map(c => { const i = this.par.get(c[2]); return i === undefined ? -1 : this.de[i]; })); }
  /// Les deux chefs, et celui qu'on suit.
  nommer(t) {
    for (let k = 0; k < 2; k++) { const i = this.par.get(this.d.camps[k][2]); if (i === undefined || i === this.choisi || V.e < 260) continue; const o = this.place_(i, t), [x, y] = this.ecran(o[0], o[1]), mort = this.chute[i] <= t; if (mort && t > this.chute[i] + 8) continue; ecrire(this.noms[i], x, y + 14, borner(V.e / 90, 12, 16), { police: RECIT, coul: mort ? "#ff9a78" : "#f6e6b8" }); }
    if (this.choisi < 0) return; const i = this.choisi, o = this.place_(i, t), [x, y] = this.ecran(o[0], o[1]), r = Math.max(V.e / 1000 * .9, 9);
    plume.beginPath(); plume.arc(x, y, r, 0, 7); plume.strokeStyle = "#e9c46a"; plume.lineWidth = 2; plume.stroke(); ecrire(this.noms[i], x, y - r - 28, 17, { police: RECIT }); ecrire(this.destin(i, t), x, y - r - 11, 12.5, { coul: this.chute[i] < 1e8 ? "#ffb08c" : "#d9d3c4" });
  }
  tracerLesFleches(t) {
    if (V.e < 900) return; const { d, C } = this, k = Math.min(Math.max(t, 0) >> 1, this.K - 2), o = k * C; if (t > this.fin || t < 0) return; plume.beginPath();
    for (let c = 0; c < C; c++) { if (!(d.v_etat[o + c] & 4) || this.rupture[c] <= t) continue; const j = d.v_cible[o + c]; if (j === NUL) continue; this.pose(c, t); const x = this.p[0], y = this.p[1]; this.pose(j, t); const u = this.p[0] - x, w = this.p[1] - y, l = Math.hypot(u, w); if (l < 18) continue;
      for (let q = 0; q < 9; q++) { const f = (this.souffle * 1.1 + q * .618 + c * .37) % 1, g = ((q * 7 + c * 3) % 11 / 11 - .5) * 20, h = Math.sin(f * Math.PI) * 7, X = x + u * f - w / l * g, Y = y + w * f + u / l * g, [a, b] = this.ecran(X, Y), [a2, b2] = this.ecran(X + u / l * 1.7, Y + w / l * 1.7); if (a < 0 || b < 0 || a > V.l || b > V.h) continue; plume.moveTo(a, b - h * V.e / 1000); plume.lineTo(a2, b2 - h * V.e / 1000 - Math.cos(f * Math.PI) * 1.4 * V.e / 1000); } }
    plume.strokeStyle = "rgba(24,16,12,.6)"; plume.lineWidth = borner(V.e / 9000, .7, 2.6); plume.stroke();
  }
  /// Ce qui attend quelqu'un, ou ce qui lui est arrivé.
  destin(i, t) {
    const s = this.d.h_sort[i], c = this.chute[i], n = Math.ceil(c - t), min = n => n <= 1 ? "une minute" : `${n} minutes`;
    if (!s) return t > this.rupture[this.de[i]] ? "court, et rentrera" : "encore debout ce soir";
    if (c > t) return s === BLESSE ? `tombe dans ${min(n)}` : s === PRIS ? `sera pris dans ${min(n)}` : `encore ${min(n)} à vivre`;
    const v = Math.floor(t - c), p = this.par.get(this.d.h_par[i]), par = p === undefined ? "" : `, de la main ${deNom(this.noms[p])}`;
    return { [TUE]: "tombé", [BLESSE]: "à terre, et respire", [DE_DOS]: "frappé dans le dos", [NOYE_]: "noyé", [ETOUFFE]: "étouffé sous les autres", [PRIS]: "prisonnier", [BRULE]: "brûlé" }[s] + (v < 1 ? " à l'instant" : ` il y a ${min(v)}`).replace(s === BLESSE || s === PRIS ? / (il y a .*|à l'instant)/ : /$^/, "") + par;
  }
  qui(px, py) {
    const [x, y] = this.pre(px, py), [a, b] = this.d.vers, X = -b * x + a * y, Y = a * x + b * y, v = this.vifs; let d = Math.max(10 * 1000 / V.e, .5), m = -1;
    for (let k = 0; k < this.nVus; k++) { const r = Math.hypot(v[k * 4] - X, v[k * 4 + 1] - Y); if (r < d) { d = r; m = this.vus[k]; } }
    for (let k = apres(this.quandCouches, this.t) - 1; k >= 0; k--) { const i = this.couches[k], r = Math.hypot(this.finX[i] - x, this.finY[i] - y) + .2; if (r < d) { d = r; m = i; } }
    return m;
  }
  survoler(px, py) {
    const i = this.qui(px, py); if (i < 0) return null; const { d } = this, k = d.h_tues[i];
    return [this.noms[i], `${d.h_age[i]} ans, ${d.h_arme[i] >> 5 & 1 ? "les mains vides" : ARMES[d.h_arme[i] & 7]}, ${deNom(M.noms_lieux[d.h_lieu[i]])}`, this.destin(i, this.t), k > 1 && this.t > this.fin ? `en a tué ${k}` : ""];
  }
  cliquer(px, py) { const i = this.qui(px, py); if (i < 0) { this.lacher(); this.choisi = -1; sale = true; return; } this.choisir(i); lire("p" + this.d.h_id[i]); }
  choisir(i) { this.choisi = i; this.suit = true; sale = true; }
  lacher() { this.suit = false; }
  /// Une page parle de quelqu'un qui est là : on va le voir. Faux s'il n'y est pas.
  viser(j) {
    const i = j[0] === "p" ? this.par.get(+j.slice(1)) : undefined; if (i === undefined) return false;
    // Trop tard pour le voir debout : on revient quelques minutes avant.
    if (this.chute[i] < this.t - 1) this.aller(Math.max(this.chute[i] - 6, 0)); this.choisir(i);
    const o = this.place_(i, this.t), [a, b] = this.d.vers, e = Math.max(V.e, 9000); voler(this.lieu[0] + (-b * o[0] + a * o[1]) * .001 + pris() / 2 / e, this.lieu[1] + (a * o[0] + b * o[1]) * .001, e, 1300); return true;
  }

  // ---------- Le temps ----------

  aller(t) { this.t = borner(t, this.debut, this.bout); sale = true; }
  jouer() { if (this.t >= this.bout - .1) this.t = this.debut; this.joue = true; $("#jouer").textContent = "Arrêter"; sale = true; }
  arreter() { this.joue = false; $("#jouer").textContent = "Lire"; sale = true; retenir(); }
  regler(k) { this.allure = borner(this.allure + k, 0, ALLURES.length - 1); this.dire(); }
  dire() { const v = ALLURES[this.allure]; $("#vitesse").textContent = this.allure === 0 ? "le vrai temps" : v < 1 ? `${Math.round(v * 60)} secondes par seconde` : v === 1 ? "une minute par seconde" : `${v} minutes par seconde`; }
  heure() { const m = 9 * 60 + (this.d.evt * 37) % 150 + Math.floor(this.t); return `${Math.floor(m / 60)} h ${String(m % 60).padStart(2, "0")}`; }
  titre() {
    const t = this.t, n = this.mortsA(t), v = [0, 1].map(k => milliers(this.enLigne(k, t))); let s = `${M.noms_lieux[this.d.lieu]}, ${MOIS[this.d.date % 12]} ${an(this.d.date)}`;
    s += t > this.fin ? ` · ${milliers(n)} morts` : ` · ${v[0]} contre ${v[1]} dans la ligne` + (n ? `, ${milliers(n)} mort${n > 1 ? "s" : ""}` : ""); return [this.heure(), s];
  }
  /// Ce qu'on vient de voir, en une phrase.
  sousTitre() { let m = null; const dure = Math.max(3, ALLURES[this.allure] * 6); for (const f of this.dits) if (f.t <= this.t && this.t < f.t + (f.quoi >= 20 ? 40 : dure)) m = f; return m && m.s; }
  /// La frise d'une journée : ceux qui tiennent encore la ligne, dans chaque camp, et les morts de chaque minute.
  frise(p, l, h) {
    const n = this.ligne[0].length - 2, x = t => 12 + (t - this.debut) / (this.bout - this.debut) * (l - 24), sol = h - 15, haut = sol - 5, max = Math.max(this.ligne[0][0], this.ligne[1][0]), pire = Math.max(...this.morts), y = v => sol - v / max * haut;
    for (let k = 0; k < 2; k++) { const c = this.couleurs[k]; p.beginPath(); p.moveTo(x(this.debut), sol); for (let m = 0; m <= n; m++) p.lineTo(x(this.debut + m), y(this.ligne[k][m])); p.lineTo(x(this.bout), sol); p.closePath(); p.fillStyle = `rgba(${c},.20)`; p.fill(); p.beginPath(); for (let m = 0; m <= n; m++) p.lineTo(x(this.debut + m), y(this.ligne[k][m])); p.strokeStyle = `rgb(${c})`; p.lineWidth = 2; p.stroke(); }
    p.fillStyle = "#ff8a5c"; const w = Math.max((l - 24) / n - .6, 1); for (let m = 1; m <= n; m++) if (this.morts[m]) { const q = Math.sqrt(this.morts[m] / pire) * haut * .5; p.globalAlpha = .8; p.fillRect(x(this.debut + m - 1), sol - q, w, q); } p.globalAlpha = 1;
    p.font = `11px ${OUTIL}`; p.textAlign = "center"; p.textBaseline = "alphabetic"; p.fillStyle = "#9aa7b4"; const pas = l < 620 ? 60 : 30; for (let m = 0; m <= this.bout; m += pas) { p.fillText(m === 0 ? "début" : `${m} min`, x(m), h - 3); p.fillRect(x(m), sol, 1, 3); }
    p.fillStyle = "rgba(15,23,32,.55)"; p.fillRect(x(this.t), 0, x(this.bout) - x(this.t), sol);
    for (const f of this.dits) if (f.quoi < 20) { p.beginPath(); p.arc(x(f.t), 5, 3, 0, 7); p.fillStyle = f.quoi === 1 || f.quoi === 9 || f.quoi === 10 ? "#e9c46a" : "#c9d2da"; p.globalAlpha = f.t <= this.t ? 1 : .5; p.fill(); } p.globalAlpha = 1;
    p.fillStyle = "#e9c46a"; p.fillRect(x(this.t) - .75, 0, 1.5, sol); p.beginPath(); p.arc(x(this.t), sol, 4.5, 0, 7); p.fill();
    if (Frise.survol !== null) { const t = Frise.survol, f = this.dits.find(f => f.quoi < 20 && Math.abs(x(f.t) - x(t)) < 7), s = f ? f.s : `${Math.max(0, Math.floor(t))}e minute`; p.font = `600 12px ${OUTIL}`; const w = p.measureText(s).width + 14, q = borner(x(t), w / 2 + 4, l - w / 2 - 4); p.fillStyle = "#e8e4da"; p.fillRect(x(t) - .5, 0, 1, sol); p.fillStyle = "#1e2a38"; p.fillRect(q - w / 2, 8, w, 19); p.fillStyle = "#e8e4da"; p.textBaseline = "middle"; p.fillText(s, q, 18); }
  }
  adresse() { return `b=${this.d.evt}&t=${this.t.toFixed(1)}`; }
  /// Tout le pré à l'écran.
  toutVoir(duree) { const [a, b] = this.d.vers, L = this.large + 60, H = this.haut + 110, l = 2 * (Math.abs(b) * L + Math.abs(a) * H) / 1000, h = 2 * (Math.abs(a) * L + Math.abs(b) * H) / 1000, e = Math.min((V.l - pris()) / l, (V.h - 200) / h); this.lacher(); return voler(this.lieu[0] + pris() / 2 / e, this.lieu[1] + 10 / e, e, duree); }
  entrer(page) { Temps.arreter(); Temps.aller(this.d.date); Gens.choisi = 0; Scene = this; document.body.classList.add("scene"); if (page) montrerFiche(page, "rangs-" + this.d.evt); Frise.survol = null; this.dire(); $("#jouer").textContent = "Lire"; sale = true; }
  sortir() { Scene = null; document.body.classList.remove("scene"); $("#dit").hidden = true; Temps.dire(); direOu(Temps.date); $("#jouer").textContent = "Lire"; voler(V.x, V.y, Math.min(V.e, 40), 1200); lire("e" + this.d.evt); sale = true; }
}

Gestes.bataille = async (e, _, vite) => {
  const p = $("#dit p"); p.textContent = "Chacun reprend sa place."; $("#dit").hidden = false;
  const [d, f] = await Promise.all([prendre("/journee/" + e), demander("/rangs/" + e)]); $("#dit").hidden = true;
  const j = new Journee(d); j.entrer(f); if (vite) return j; await j.toutVoir(2600); if (Scene === j) j.jouer(); return j;
};
