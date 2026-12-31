// Marcher avec une armée : la vraie route, les vraies entrées et sorties, et chaque membre présent.
//
// Le registre ne note pas la place de chacun dans la colonne. `MarcheSuivie` la reconstitue donc pour dessiner,
// sans inventer un membre, une arme, une entrée ou une sortie : tout cela vient des appels de `annales.rs`.

class MarcheSuivie extends Tableau {
  constructor(d) {
    super(d.p, [1, 6, 30, 180], 1);
    this.d = d; this.p = d.p; this.debut = d.debut; this.bout = d.fin; this.t = d.debut - 1;
    this.suit = true; this.nom = ""; this.courant = null; this.dernier = null; this.prochain = 0;
    this.armies = new Map(); this.appels = [];
    for (let i = 0; i < d.v_evt.length; i++) {
      const a = { evt: d.v_evt[i], fief: d.v_fief[i], sorte: d.v_sorte[i], haltes: [], membres: new Map(), change: 0, version: -1 };
      this.armies.set(a.evt, a);
    }
    let entres = 0, sortis = 0;
    for (let i = 0; i < d.a_quand.length; i++) {
      const a = this.armies.get(d.a_evt[i]), nE = d.a_n_entres[i], nS = d.a_n_sortis[i];
      const q = { army: a, evt: a.evt, quand: d.a_quand[i], ou: d.a_ou[i], hommes: d.a_hommes[i],
        entres: d.a_entres.subarray(entres, entres + nE), armes: d.a_armes.subarray(entres, entres + nE),
        sortis: d.a_sortis.subarray(sortis, sortis + nS) };
      entres += nE; sortis += nS; a.haltes.push(q); this.appels.push(q);
    }
    this.aller(d.debut);
  }

  /// Repart de la première halte quand on recule : les appels sont additifs, on les rejoue dans leur ordre.
  recommencer() {
    for (const a of this.armies.values()) { a.membres.clear(); a.change++; }
    this.prochain = 0; this.courant = null; this.dernier = null; this.t = this.debut - 1;
  }
  aller(t) {
    const cible = borner(t, this.debut, this.bout);
    if (cible < this.t) this.recommencer();
    this.t = cible;
    while (this.prochain < this.appels.length && this.appels[this.prochain].quand <= this.t) {
      const q = this.appels[this.prochain++], a = q.army, m = a.membres;
      for (const p of q.sortis) { m.delete(p); if (p === this.p && this.courant === a.evt) this.courant = null; }
      for (let i = 0; i < q.entres.length; i++) {
        const p = q.entres[i]; m.set(p, q.armes[i]);
        if (p === this.p) { this.courant = a.evt; this.dernier = a.evt; }
      }
      if (q.entres.length || q.sortis.length) a.change++;
    }
    sale = true;
  }
  avancer(dt) {
    if (this.joue) {
      this.aller(this.t + dt * this.allures[this.allure]);
      if (this.t >= this.bout) { this.t = this.bout; this.arreter(); }
    }
    if (this.suit && this.choisiXY && !vol) {
      const [x, y] = this.choisiXY, q = Math.min(1, dt * 5);
      if (Math.hypot(x - V.x, y - V.y) * V.e > .3) { V.x += (x - V.x) * q; V.y += (y - V.y) * q; sale = true; }
    }
  }

  army() { return this.armies.get(this.courant ?? this.dernier) || this.armies.values().next().value; }
  /// Les identifiants triés ne changent que lorsqu'un appel change les membres, pas à chaque image.
  membres(a) {
    if (a.version !== a.change) { a.liste = Array.from(a.membres.keys()).sort((x, y) => x - y); a.version = a.change; }
    return a.liste || [];
  }

  /// Le point à `distance` kilomètres derrière la tête, et la direction de la route.
  surLeChemin(pas, distance) {
    let j = 1, reste = distance;
    while (j < pas.length) {
      const l = lisser(pas[j], pas[j - 1]);
      if (reste <= l || j === pas.length - 1) {
        const q = borner(reste / (l || 1), 0, 1), a = pas[j - 1], b = pas[j];
        return [entre(a[0], b[0], q), entre(a[1], b[1], q), Math.atan2(b[1] - a[1], b[0] - a[0]) + Math.PI];
      }
      reste -= l; j++;
    }
    const a = pas[pas.length - 1]; return [a[0], a[1], 0];
  }
  /// La tête et le chemin déjà parcouru. Les segments précédents sont ajoutés jusqu'à ce que toute la colonne tienne.
  route(a, longueur) {
    const h = a.haltes; let k = 0;
    while (k < h.length && h[k].quand <= this.t) k++;
    if (!k) return { pas: [[M.lx[h[0].ou], M.ly[h[0].ou]]], ou: h[0].ou, vers: h[0].ou, front: 4 };
    const ici = h[k - 1], suit = h[k], pas = [];
    let tete = [M.lx[ici.ou], M.ly[ici.ou]], vers = ici.ou;
    if (suit && suit.ou !== ici.ou) {
      const v = Chemins.aller(ici.ou, suit.ou); let km = 0;
      for (let j = 1; j < v.length; j++) km += lisser(v[j], v[j - 1]);
      const part = Math.max(ici.quand, suit.quand - Math.max(km / 100, .2));
      if (this.t > part) {
        const q = borner((this.t - part) / Math.max(suit.quand - part, .01), 0, 1); let s = km * q, j = 1;
        while (j < v.length - 1 && s > lisser(v[j], v[j - 1])) { s -= lisser(v[j], v[j - 1]); j++; }
        const l = lisser(v[j], v[j - 1]), z = borner(s / (l || 1), 0, 1);
        tete = [entre(v[j - 1][0], v[j][0], z), entre(v[j - 1][1], v[j][1], z)]; vers = suit.ou;
        pas.push(tete, ...v.slice(0, j).reverse());
      }
    }
    if (!pas.length) pas.push(tete);
    // Derrière la tête, on remonte les vraies haltes jusqu'à avoir assez de route pour tous.
    let total = 0; for (let j = 1; j < pas.length; j++) total += lisser(pas[j], pas[j - 1]);
    for (let j = k - 2; j >= 0 && total < longueur; j--) {
      const v = Chemins.aller(h[j].ou, h[j + 1].ou).reverse();
      pas.push(...v); for (let i = 1; i < v.length; i++) total += lisser(v[i], v[i - 1]);
    }
    const disponible = Math.max(total, .001), n = a.membres.size;
    const front = Math.min(64, Math.max(4, Math.ceil(n * 1.75 / (disponible * 1000))));
    const necessaire = Math.ceil(n / front) * 1.75 / 1000, formation = pas.slice();
    // Seule la formation est prolongée si la route connue est trop courte. `pas`, dessiné à l'écran, reste la vraie route.
    if (necessaire > disponible) {
      const fin = formation[formation.length - 1], avant = formation[formation.length - 2] || [fin[0], fin[1] - 1];
      const angle = Math.atan2(fin[1] - avant[1], fin[0] - avant[0]), extension = necessaire - disponible + .1;
      formation.push([fin[0] + Math.cos(angle) * extension, fin[1] + Math.sin(angle) * extension]);
    }
    return { pas, formation, ou: ici.ou, vers, front, longueur: disponible };
  }

  /// Verse tous les membres, avec leur vraie arme. Les couleurs sont celles de la bannière, pas un prétendu vêtement enregistré.
  peindre(p, vue, px) {
    const a = this.army(); if (!a) return;
    const ids = this.membres(a), n = ids.length, r = this.route(a, Math.ceil(n / 4) * 1.75 / 1000);
    this.routeCourante = r; this.armyCourant = a;
    if (!a.v || a.v.length < n * 4) a.v = new Float32Array(Math.max(4, n * 4));
    if (!a.ecrans || a.ecrans.length < n * 2) a.ecrans = new Float32Array(Math.max(2, n * 2));
    if (!a.vus || a.vus.length < n) a.vus = new Uint32Array(Math.max(1, n));
    this.lieu = [Math.round(vue.x), Math.round(vue.y)]; this.choisiXY = null;
    const front = r.front;
    for (let i = 0; i < n; i++) {
      const id = ids[i], rang = Math.floor(i / front), file = i % front;
      const [x0, y0, angle] = this.surLeChemin(r.formation || r.pas, (rang + .5) * 1.75 / 1000);
      const cote = (file - (front - 1) / 2) / 1000, x = x0 - Math.sin(angle) * cote, y = y0 + Math.cos(angle) * cote;
      const arme = a.membres.get(id), etat = arme === 255 ? SANS_ARME : DEBOUT, hasard = (Math.imul(id, 0x9E3779B1) >>> 24) & 255;
      a.v[i * 4] = (x - this.lieu[0]) * 1000; a.v[i * 4 + 1] = (y - this.lieu[1]) * 1000;
      a.v[i * 4 + 2] = angle; a.v[i * 4 + 3] = code(arme === 255 ? 0 : arme, etat, 0, 0, hasard);
      a.ecrans[i * 2] = versX(x); a.ecrans[i * 2 + 1] = versY(y); a.vus[i] = id;
      if (id === this.p) this.choisiXY = [x, y];
    }
    this.n = n; this.vus = a.vus; this.ecrans = a.ecrans;
    const h = p.hommes || (p.hommes = new Hommes(p)), couleur = rvb(TEINTES[M.teinte[a.fief] % 16] || "#c6ad7c");
    this.draps = new Float32Array(96); this.draps.set(couleur.map(x => x / 255), 0);
    h.verser("marche", a.v, n); h.dessiner("marche", n, vue, px, this.lieu, this.draps, 1.15, 0);
  }

  /// La route et la personne suivie, par-dessus la carte.
  ecrire() {
    const r = this.routeCourante, a = this.armyCourant; if (!r || !a) return;
    plume.beginPath(); r.pas.forEach((q, i) => i ? plume.lineTo(versX(q[0]), versY(q[1])) : plume.moveTo(versX(q[0]), versY(q[1])));
    plume.strokeStyle = "rgba(233,196,106,.55)"; plume.lineWidth = 2; plume.stroke();
    if (this.choisiXY) {
      const [x, y] = this.choisiXY, px = versX(x), py = versY(y);
      plume.beginPath(); plume.arc(px, py, 11, 0, 7); plume.strokeStyle = "#e9c46a"; plume.lineWidth = 2; plume.stroke();
      ecrire(this.nom || `#${this.p}`, px, py - 25, 16, { police: RECIT });
      ecrire(`${milliers(this.n)} membres · place reconstituée`, px, py - 10, 11.5, { coul: "#d9d3c4" });
    }
  }
  nommer_(v) { return v === 1 ? "un pas de cinq jours par seconde" : v === 6 ? "un mois par seconde" : `${v / 6} mois par seconde`; }
  titre() {
    const a = this.armyCourant || this.army(), d = Math.floor(this.t / 6), l = a ? (this.routeCourante?.ou ?? a.haltes[0].ou) : 0;
    return [`${MOIS[((d % 12) + 12) % 12]} ${an(d)}`, `${M.noms_lieux[l]} · ${milliers(this.n || 0)} membres`];
  }
  sousTitre() { return "Route, membres et armes enregistrés ; place dans la colonne reconstituée."; }
  frise(p, l, h) {
    const a = this.armyCourant || this.army(); if (!a || !a.haltes.length) return;
    const hs = a.haltes, x = q => 12 + (q - this.debut) / Math.max(this.bout - this.debut, 1) * (l - 24), sol = h - 15;
    const max = Math.max(1, ...hs.map(q => q.hommes)), y = n => sol - 5 - n / max * (sol - 20);
    p.beginPath(); hs.forEach((q, i) => i ? p.lineTo(x(q.quand), y(q.hommes)) : p.moveTo(x(q.quand), y(q.hommes)));
    p.strokeStyle = "#e9c46a"; p.lineWidth = 2; p.stroke(); this.curseur(p, x, sol); this.aiguille(p, x, sol);
  }
  adresse() { return `a=${this.t.toFixed(1)}&h=${this.p}`; }
  apres() { lire("p" + this.p); }
  toutVoir(duree) {
    const a = this.army(); if (!a) return Promise.resolve();
    const r = this.route(a, Math.ceil(a.membres.size / 4) * 1.75 / 1000), v = r.formation || r.pas;
    const xs = v.map(q => q[0]), ys = v.map(q => q[1]);
    const minX = Math.min(...xs), maxX = Math.max(...xs), minY = Math.min(...ys), maxY = Math.max(...ys);
    const largeur = Math.max(maxX - minX + r.front / 1000 + .2, .2), hauteur = Math.max(maxY - minY + .2, .2);
    const e = borner(Math.min((V.l - pris()) / largeur, (V.h - 220) / hauteur), .2, 2000);
    this.lacher(); return voler((minX + maxX) / 2 + pris() / 2 / e, (minY + maxY) / 2, e, duree);
  }
  viser(j) { if (j !== `p${this.p}`) return false; this.suit = true; this.toutVoir(900); return true; }
  qui(px, py) {
    let mieux = -1, distance = 14;
    for (let i = 0; i < (this.n || 0); i++) { const d = Math.hypot(this.ecrans[i * 2] - px, this.ecrans[i * 2 + 1] - py); if (d < distance) { distance = d; mieux = i; } }
    return mieux;
  }
  survoler(px, py) { const i = this.qui(px, py); return i < 0 ? null : [`#${this.vus[i]}`, "Membre réel de l’armée"]; }
  cliquer(px, py) { const i = this.qui(px, py); if (i >= 0) lire("p" + this.vus[i]); }
}

/// Depuis la fiche d'un membre : ouvrir toutes ses armées, puis suivre cet Aid. `vite` sert à restaurer l'adresse.
Gestes.marche = async (p, j, vite) => {
  const [d, f] = await Promise.all([prendre("/marche/" + p), demander("/fiche/p" + p)]);
  const m = new MarcheSuivie(d); m.nom = f?.titre || `#${p}`;
  m.entrer(Math.floor(d.debut / 6), null, "", "Quitter la marche");
  if (vite) return m;
  await m.toutVoir(2200); m.suit = true; if (Scene === m) m.jouer(); retenir(); return m;
};
