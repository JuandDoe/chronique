"use strict";
// Le monde : ce que le serveur donne, et l'état de chaque lieu et de chaque pays à n'importe quelle date.
//
// Repères : `M` tient les colonnes de `vue.rs`, `F` celles de `fond.rs`. `E.aller(date)` met à jour `E.tete`, `E.gens` et les noms ; la date compte les mois, comme dans le moteur.

const $ = s => document.querySelector(s);
const NUL = 65535, DEBUT = 1200;
const MOIS = ["janvier", "février", "mars", "avril", "mai", "juin", "juillet", "août", "septembre", "octobre", "novembre", "décembre"];
const LOT = { u8: Uint8Array, u16: Uint16Array, u32: Uint32Array, i16: Int16Array };
let M = null, F = null, E = null;
/// Le même code sert tous les mondes : le nôtre, et ceux où un jour n'a pas eu lieu (`etsi.js`). `ICI` est l'adresse de celui-ci : `/2` pour l'autre, `/2/2` pour l'autre de l'autre. `DOUBLE` : cette page est posée sur une autre, qui la conduit.
const ICI = location.pathname.match(/^(?:\/2)*/)[0], DOUBLE = window.parent !== window;

const an = d => Math.floor((d - DEBUT) / 12) + 1;
const milliers = n => Math.round(n).toLocaleString("fr-FR").replace(/[\s\u00a0]/g, "\u202f");
const borner = (x, a, b) => Math.min(b, Math.max(a, x));
const entre = (a, b, t) => a + (b - a) * t;

/// Des colonnes serrées : une table en JSON dit où chacune commence.
async function prendre(chemin) {
  const r = await fetch(ICI + chemin);
  if (!r.ok) throw new Error(chemin + " : " + r.status);
  const b = await new Response(r.body.pipeThrough(new DecompressionStream("deflate"))).arrayBuffer();
  const n = new DataView(b).getUint32(0, true);
  const t = JSON.parse(new TextDecoder().decode(new Uint8Array(b, 4, n)));
  const o = {};
  for (const [k, v] of Object.entries(t)) o[k] = v && v.t && v.n !== undefined ? new LOT[v.t](b, 4 + n + v.o, v.n) : v;
  return o;
}

/// Range des lignes par propriétaire : `debut[i]..debut[i+1]` dans `ordre`, sans changer l'ordre des dates.
function ranger(a_qui, n) {
  const debut = new Uint32Array(n + 1), ordre = new Uint32Array(a_qui.length);
  for (const q of a_qui) debut[q + 1]++;
  for (let i = 0; i < n; i++) debut[i + 1] += debut[i];
  const ou = debut.slice();
  for (let k = 0; k < a_qui.length; k++) ordre[ou[a_qui[k]]++] = k;
  return [debut, ordre];
}

/// L'état du monde. On n'y avance pas à pas que par confort : reculer coûte pareil.
class Epoque {
  constructor() {
    const n = this.n = M.lx.length, f = this.f = M.siege.length;
    this.d = NaN;
    this.tete = new Uint16Array(n).fill(NUL);
    this.gens = new Float32Array(n);
    this.vit = new Uint8Array(n);
    [this.tDebut, this.tOrdre] = ranger(M.t_lieu, n);
    this.tIci = new Int32Array(n); for (let l = 0; l < n; l++) this.tIci[l] = this.tDebut[l] - 1;
    [this.pDebut, this.pOrdre] = ranger(M.p_fief, f);
    this.pIci = new Int32Array(f); for (let k = 0; k < f; k++) this.pIci[k] = this.pDebut[k] - 1;
    // Ceux qui vivaient à chaque compte.
    const c = M.c_date.length;
    this.compte = new Float64Array(c);
    for (let k = 0; k < c; k++) { let s = 0; for (let l = k * n; l < (k + 1) * n; l++) s += M.c_gens[l]; this.compte[k] = s; }
    this.change = 0;
  }
  /// Entre quels deux comptes tombe cette date, et à quelle distance.
  entreComptes(d) { const c = M.c_date; let a = 0, b = c.length - 1; if (d >= c[b]) return [b, b, 0]; if (d <= c[0]) return [0, 0, 0]; while (b - a > 1) { const m = (a + b) >> 1; if (c[m] <= d) a = m; else b = m; } return [a, b, (d - c[a]) / (c[b] - c[a])]; }
  population(d) { const [a, b, t] = this.entreComptes(d); return entre(this.compte[a], this.compte[b], t); }
  aller(d) {
    const mois = Math.floor(d);
    if (mois === this.d) return false;
    this.d = mois;
    const { n, f, tete, gens, vit, tIci, tDebut, tOrdre, pIci, pDebut, pOrdre } = this;
    const [a, b, t] = this.entreComptes(mois);
    for (let l = 0; l < n; l++) {
      let i = tIci[l]; const bas = tDebut[l], haut = tDebut[l + 1];
      while (i + 1 < haut && M.t_date[tOrdre[i + 1]] <= mois) i++;
      while (i >= bas && M.t_date[tOrdre[i]] > mois) i--;
      tIci[l] = i;
      tete[l] = i < bas ? NUL : M.t_tete[tOrdre[i]];
      vit[l] = M.fonde[l] <= mois && mois < M.mort[l] ? 1 : 0;
      gens[l] = vit[l] ? Math.max(entre(M.c_gens[a * n + l], M.c_gens[b * n + l], t), 40) : 0;
    }
    for (let k = 0; k < f; k++) {
      let i = pIci[k]; const bas = pDebut[k], haut = pDebut[k + 1];
      while (i + 1 < haut && M.p_date[pOrdre[i + 1]] <= mois) i++;
      while (i >= bas && M.p_date[pOrdre[i]] > mois) i--;
      pIci[k] = i;
    }
    this.change++;
    return true;
  }
  /// L'état noté d'un pays à la date où l'on est : un rang dans les colonnes `p_`. Avant le premier, on prend le premier.
  pays(k) { const i = Math.max(this.pIci[k], this.pDebut[k]); return i < this.pDebut[k + 1] ? this.pOrdre[i] : -1; }
  nomPays(k) { const p = this.pays(k); return p < 0 ? "" : M.noms_pays[M.p_nom[p]]; }
  titre(k) { const p = this.pays(k); return p < 0 ? 0 : M.p_titre[p]; }
}

/// Le premier rang dont la date dépasse `d`, dans une colonne en ordre.
function apres(v, d) { let a = 0, b = v.length; while (a < b) { const m = (a + b) >> 1; if (v[m] <= d) a = m + 1; else b = m; } return a; }
/// Une suite de dés qui ne dépend que de son numéro.
function des(n) { let h = Math.imul(n ^ 0x9E3779B9, 0x85EBCA6B); return () => { h ^= h >>> 15; h = Math.imul(h, 0x2C1B3C6D); h ^= h >>> 12; h = Math.imul(h, 0x297A2D39); h ^= h >>> 15; return (h >>> 0) / 4294967296; }; }
