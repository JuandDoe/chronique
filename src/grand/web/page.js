// La page : le temps qui passe, les commandes, et la boucle qui redessine quand il le faut.
//
// Repères : `Temps.date` compte les mois ; `Temps.vitesse` est en mois par seconde. `image()` tourne à chaque rafraîchissement et ne fait rien si rien n'a bougé. L'adresse retient ce qu'on regarde (`retenir()`).

const VITESSES = [1 / 720, 1 / 30, 7 / 30, 1, 3, 12, 36, 72, 144, 288, 600];
const Temps = {
  date: DEBUT, vitesse: 72, joue: false,
  aller(d) { this.date = borner(d, M.debut, M.fin - .01); sale = true; },
  jouer() { if (this.date >= M.fin - 1) this.date = M.debut; this.joue = true; $("#jouer").textContent = "Arrêter"; sale = true; },
  arreter() { this.joue = false; $("#jouer").textContent = "Lire"; sale = true; retenir(); },
  regler(k) { const i = VITESSES.indexOf(this.vitesse), d = i >= 0 ? i : VITESSES.reduce((m, b, j) => Math.abs(b - this.vitesse) < Math.abs(VITESSES[m] - this.vitesse) ? j : m, 0), j = borner(d + k, 0, VITESSES.length - 1); this.vitesse = VITESSES[j]; this.dire(); },
  dire() { const v = this.vitesse; $("#vitesse").textContent = v < .01 ? "une heure par seconde" : v < .1 ? "un jour par seconde" : v < 1 ? "une semaine par seconde" : v === 1 ? "un mois par seconde" : v < 12 ? `${v} mois par seconde` : v === 12 ? "un an par seconde" : `${v / 12} ans par seconde`; duree = Math.max(3, v * 1.1); },
};
let loinDuSol = false, hiver = .2, sieges = new Set(), avantImage = 0, memoire = 0;

/// L'adresse garde l'année, l'endroit et la page : on peut recharger, ou l'envoyer à soi-même.
function retenir() { if (DOUBLE) return; clearTimeout(memoire); memoire = setTimeout(() => { const o = [`d=${an(Temps.date)}.${Math.floor(Temps.date % 12)}`, `x=${V.x.toFixed(1)}`, `y=${V.y.toFixed(1)}`, `e=${V.e.toPrecision(4)}`]; if (Seance) o.push(Seance.adresse()); else if (Scene?.adresse) o.push(Scene.adresse()); if (Pages.ici && /^(\*?[a-z]\d+|ecart)$/.test(Pages.ici.j)) o.push("j=" + Pages.ici.j); if (Calques.poudre) o.push("poudre=1"); if (Croire.q) o.push(`c=${Croire.q.lieu}`, `r=${Croire.x.toFixed(2)}`); else if (Autre.cadre && Autre.x < .97) o.push("r=" + Autre.x.toFixed(2)); history.replaceState(null, "", "#" + o.join("&")); }, 250); }

function mettreAJour(net) {
  const d = Temps.date;
  if (E.aller(d) || net) {
    sieges = new Set(); for (let i = apres(M.g_de, d) - 1; i >= 0 && d - M.g_de[i] < 48; i--) if (d < M.g_a[i] + 1) sieges.add(M.g_lieu[i]);
    peintre.mettre(E, sieges);
    if (!Scene) direOu(d);
    $("#frise").setAttribute("aria-valuenow", an(d));
  }
  if (Scene) { eclats = []; return; }
  Braises.relever(d); Braises.suivre();
  Croire.suivre(d); if (Croire.x > .001) noms.placer(net); releverLesEclats(d, Temps.joue || Seance ? duree : 12);
}
/// Sous l'année : combien vivent dans le monde, ou dans la ville au-dessus de laquelle on est.
function direOu(d) {
  const dit = (Seance || Scene)?.titre?.(); if (dit) { poser_("#date strong", dit[0]); poser_("#date span", dit[1]); if (Seance) return; const m = Scene.sousTitre?.(), c = $("#dit"); c.hidden = !m; if (m) { const p = $("#dit p"); if (p.dataset.s !== m) { p.dataset.s = m; p.textContent = m.replace(/⟦[^|]*\|([^⟧]*)⟧/g, "$1"); } } return; }
  poser_("#date strong", String(an(d)));
  const mois = Temps.vitesse <= 12 || !Temps.joue ? MOIS[Math.floor(d % 12)] + ", " : ""; let s = milliers(E.population(d)) + " vivants";
  if (V.e > 420) { const v = sous(V.l / 2, V.h / 2); if (v && v.loin < 2.2) s = `${M.noms_lieux[v.lieu]}, ${milliers(E.gens[v.lieu])} personnes`; }
  const la = V.e > 420 || Autre.cache ? null : Autre.population(d); if (la !== null) s += `, ${milliers(la)} là-bas`;
  if (Croire.dessous) { const q = Croire.q; s = `${milliers(q.connus)} village${q.connus > 1 ? "s" : ""} connu${q.connus > 1 ? "s" : ""} ${q.a}, sur ${milliers(q.vrais)}`; }
  poser_("#date span", mois + s);
}
const poser_ = (ou, s) => { const o = $(ou); if (o.textContent !== s) o.textContent = s; };
function image(t) {
  requestAnimationFrame(image);
  const dt = Math.min((t - avantImage) / 1000, .1); avantImage = t;
  avancerLeVol(t);
  if (Seance) Seance.avancer(dt); else if (Scene) Scene.avancer(dt); else if (Temps.joue) { Temps.date += dt * Temps.vitesse; if (Temps.date >= M.fin - .01) { Temps.date = M.fin - .01; Temps.arreter(); } Braises.feu += dt * 2.2; sale = true; }
  // Quand les années filent, la neige ne clignote pas.
  const lent = Temps.joue ? borner(1.4 - Temps.vitesse / 14, 0, 1) : 1, but = entre(.22, .5 + .5 * Math.cos(2 * Math.PI * (Temps.date % 12 - .5) / 12), lent);
  if (Math.abs(but - hiver) > .004) { hiver += (but - hiver) * Math.min(1, dt * 5); sale = true; }
  if (!sale) return;
  sale = false;
  dessinerTout();
  if (noms.bougent || Croire.vue && Croire.q.noms.bougent) sale = true;
}
function dessinerTout(net) {
  Malheur.suivre(V, Temps.date); const [dx, dy] = Malheur.trembler(); V.x += dx / V.e; V.y += dy / V.e;
  mettreAJour(net); Armees.relever(Temps.date); if (Seance || Scene || V.e > 380) direOu(Temps.date); else if (loinDuSol !== true) direOu(Temps.date); loinDuSol = V.e <= 380;
  peintre.peindre(V, { date: Temps.date, hiver, couve: Scene ? 0 : Calques.poudre ? 1 : .5, pays: Calques.pays ? borner(1.15 - (V.e - 16) / 60, .0, 1) : 0, choisi, taches: taches(Temps.date), points: Scene ? 0 : borner(1 - (V.e - 34) / 30, 0, 1) });
  dessiner(Temps.date, net); V.x -= dx / V.e; V.y -= dy / V.e;
  if (DOUBLE) return;
  Frise.dessiner(Temps.date); Autre.mener();
}

/// Un calque peut aussi venir de l'adresse ou d'une page : les boutons disent ce qui est.
function direLesCalques() { for (const b of document.querySelectorAll("#calques button")) b.setAttribute("aria-pressed", !!Calques[b.dataset.k]); sale = true; }
function preparerLesCommandes() {
  const basculer = () => { const h = horloge(); h.joue ? h.arreter() : h.jouer(); }, tout = () => Scene?.toutVoir ? Scene.toutVoir(900) : toutVoir();
  $("#jouer").addEventListener("click", basculer); $("#sortir").addEventListener("click", () => (Seance || Scene)?.sortir()); $("#ranger").addEventListener("click", () => Croire.fermer());
  $("#lent").addEventListener("click", () => horloge().regler(-1)); $("#vite").addEventListener("click", () => horloge().regler(1)); $("#tout").addEventListener("click", tout);
  for (const [k, nom] of [["pays", "Pays"], ["noms", "Noms"], ["armees", "Armées"], ["poudre", "Poudrières"]]) { const b = fabriquer("button", "", nom); b.dataset.k = k; b.addEventListener("click", () => { Calques[k] = !Calques[k]; direLesCalques(); if (k === "poudre") Braises.basculer(); }); $("#calques").append(b); }
  direLesCalques();
  if (ICI) { const b = fabriquer("button", "", "Revenir au monde d'avant"); b.id = "remonter"; b.addEventListener("click", () => { Autre.haut = true; passer(); }); $("#calques").before(b); document.body.classList.add("refaite"); }
  addEventListener("keydown", e => {
    if (e.target.matches("input") || e.ctrlKey || e.metaKey || e.altKey) return;
    const k = e.key, h = horloge(), saut = Seance ? (e.shiftKey ? 30 : 5) : (e.shiftKey ? 10 : 1) * (Scene ? 1 : 12), aller = k => { if (!Seance) h.arreter(); h.aller((h === Temps ? h.date : h.t) + k); };
    if (k === " ") { if (e.target.matches("button, a")) return; basculer(); }
    else if (k === "ArrowRight") aller(saut); else if (k === "ArrowLeft") aller(-saut);
    else if (k === "+" || k === "=") h.regler(1); else if (k === "-") h.regler(-1); else if (k === "0") tout(); else if (k === "/") $("#cherche input").focus(); else if (k === "Escape") { if ((Seance || Scene) && panneau.hidden) (Seance || Scene).sortir(); else if (Croire.q && panneau.hidden) Croire.fermer(); else fermer(); } else return;
    e.preventDefault();
  });
}

async function commencer() {
  try {
    [M, F] = await Promise.all([prendre("/monde"), prendre("/fond")]);
    E = new Epoque(); noms = new Noms(E, M.lx, M.ly); Armees.ranger(); rangerLesVoisins(); tailler(); peintre = new Peintre(terre);
    Frise.preparer(); preparerLesFiches(); preparerLesCommandes(); ecouter(); if (+M.rythme > 0) Temps.vitesse = +M.rythme; Temps.dire();
    toutVoir(0); Temps.date = Math.max(M.debut, M.fin - 6);
    if (DOUBLE) { document.body.classList.add("suit"); for (let k = 0; k < 2; k++) dessinerTout(true); $("#attente").remove(); document.body.dataset.pret = "1"; addEventListener("resize", () => dessinerTout()); parent.Monde.reveiller(); return; }
    // Un autre monde attend peut-être déjà, ou se refait encore.
    const s = await demander("/etsi"); if (s) { Autre.recevoir(s); if (s.mot === "pret") Autre.ouvrir(); else Autre.demander(s.evt); }
    const o = Object.fromEntries(location.hash.slice(1).split("&").map(x => x.split("=")));
    if (o.d) { const [a, m] = o.d.split("."); Temps.aller(DEBUT + (+a - 1) * 12 + (+m || 0)); }
    if (o.x) voler(+o.x, +o.y, +o.e);
    if (o.v) { Temps.vitesse = VITESSES.reduce((a, b) => Math.abs(b - o.v) < Math.abs(a - o.v) ? b : a); Temps.dire(); }
    if (o.poudre) { Calques.poudre = true; direLesCalques(); }
    hiver = .5 + .5 * Math.cos(2 * Math.PI * (Temps.date % 12 - .5) / 12);
    if (o.f) await Gestes.film(+o.f, "", true);
    else if (o.b) {
      const j = await Gestes.bataille(+o.b, "", true);
      if (o.x) voler(+o.x, +o.y, +o.e); else j.toutVoir(0);
      j.aller(+(o.t || 0));
      if (o.j) await lire(o.j);
      if (o.q) j.choisir(+o.q);
      if (o.h) j.viser("p" + o.h);
    }
    else if (o.a && o.h) {
      const m = await Gestes.marche(+o.h, "", true);
      m.aller(+(o.a || m.debut));
      if (o.x) voler(+o.x, +o.y, +o.e); else await m.toutVoir(0);
      if (o.j) await lire(o.j);
    }
    else if (o.n) { const n = await Gestes.nouvelle(+o.n, "", true); if (o.x) { n.lacher(); voler(+o.x, +o.y, +o.e); } n.aller(+(o.t || 0)); }
    else if (o.o) { const n = await Gestes.onde(0, "", true); if (n) { if (o.x) { n.lacher(); voler(+o.x, +o.y, +o.e); } n.aller(+o.o); } }
    else if (o.j === "ecart") { const f = await demander("/ecart"); if (f) montrerFiche(f, "ecart"); } else if (o.j) await lire(o.j, !o.d && o.j[0] === "h"); else if (!location.hash.slice(1)) { await lire("x0"); toutVoir(0); }
    if (o.c) { await Gestes.croire(+o.c, "", true); Croire.rideau?.poser(+(o.r || 0)); if (!o.x) await Croire.regarder(0); }
    else if (o.r && Autre.cadre) { Autre.rideau.poser(+o.r); for (let k = 0; k < 200 && !Autre.monde; k++) await new Promise(r => setTimeout(r, 50)); }
    for (let k = 0; k < 2; k++) dessinerTout(true);
    $("#attente").remove(); document.body.dataset.pret = "1";
    requestAnimationFrame(t => { avantImage = t; image(t); });
    addEventListener("resize", () => { Frise.tailler(); sale = true; });
  } catch (e) { $("#attente p").textContent = "La carte ne s'ouvre pas : " + e.message; console.error(e); }
}
commencer();
