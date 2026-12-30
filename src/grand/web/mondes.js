// Les mondes autour de celui-ci : ceux qu'on a refaits sans un jour, et les dossiers gardés à côté. On les ouvre un par un, puis on les liste ou on les classe.
//
// Repères : `Gestes.mondes` demande au serveur de commencer (`/mondes`), attend que tous soient ouverts, puis montre la page (`/empiles` ou `/concours`, dans `mondes.rs`). Le numéro du geste choisit la page : 0 la pile, 1 le concours.

Gestes.mondes = async (n) => {
  const concours = n === 1;
  let s = await demander("/mondes");
  if (!s) return null;
  const titre = concours ? "Concours des mondes" : "Les mondes empilés";
  const attente = () => montrerFiche({ titre, sous: s.mot === "pret" ? "" : `On ouvre les mondes un par un : ${s.faits} sur ${s.total}.`, lieu: null, date: null, blocs: [] }, "mondes" + n);
  attente();
  for (let k = 0; k < 200 && s.mot !== "pret"; k++) {
    await new Promise(r => setTimeout(r, 400));
    s = await demander("/mondes"); if (!s) return null;
    attente();
  }
  const f = await demander(concours ? "/concours" : "/empiles");
  if (f) montrerFiche(f, concours ? "concours" : "empiles");
  return null;
};
