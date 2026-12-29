//! Les noms de gens, de lieux et de maisons, et de quoi en fabriquer.

pub const HOMMES: &[&str] = &[
    "Aldric", "Aubin", "Baudouin", "Bertrand", "Corentin", "Eudes", "Enguerrand", "Foulques",
    "Gauvain", "Geoffroy", "Gontran", "Guilhem", "Hugues", "Isambard", "Josselin", "Lothaire",
    "Malo", "Milon", "Odon", "Perrin", "Raoul", "Renaud", "Robin", "Roland", "Savary",
    "Tancrède", "Thibault", "Ulric", "Valère", "Yvain", "Amaury", "Arnaud", "Bohémond", "Cédric",
    "Drogon", "Evrard", "Ferrand", "Garin", "Hardouin", "Landry", "Mathurin", "Norbert",
    "Ogier", "Philibert", "Quentin", "Rigaud", "Sigebert", "Théobald", "Urbain", "Wandrille",
];
pub const FEMMES: &[&str] = &[
    "Aliénor", "Aude", "Béatrix", "Blanche", "Clémence", "Cunégonde", "Douce", "Edwige",
    "Éléonore", "Ermeline", "Esclarmonde", "Flore", "Gersende", "Guenièvre", "Héloïse",
    "Hersende", "Ide", "Isabeau", "Jehanne", "Laudine", "Lucarde", "Mélisende", "Mathilde",
    "Mirabelle", "Nicolette", "Oriane", "Pétronille", "Perrine", "Quitterie", "Rosemonde",
    "Sibylle", "Solène", "Tiphaine", "Viviane", "Yolande", "Yseult", "Adélaïde", "Agnès",
    "Brunehilde", "Constance", "Doette", "Emma", "Frédégonde", "Garsende", "Hildegarde",
    "Iolanthe", "Ludivine", "Marguerite", "Odile", "Radegonde",
];
pub const MAISONS: &[(&str, &str)] = &[
    ("Corvane", "Nous n'oublions pas"),
    ("Aubrenoire", "Avant l'aube, le fer"),
    ("Hautelande", "La terre d'abord"),
    ("Morneval", "Le silence est une lame"),
    ("Orsenne", "Tout se paie"),
    ("Brisefer", "Rien ne plie"),
    ("Valcendre", "De nos cendres"),
    ("Sombreval", "La nuit nous connaît"),
    ("Roncier", "Qui s'y frotte"),
    ("Clairmarais", "L'eau est patiente"),
    ("Malépine", "La fleur et l'épine"),
    ("Grisaigue", "Toujours en aval"),
    ("Fauconnet", "D'en haut, tout se voit"),
    ("Tourmentin", "Fils de l'orage"),
    ("Pierrelance", "Debout"),
    ("Vaudoré", "Le soleil nous doit"),
];
pub const FAMILLES: &[&str] = &[
    "Boisvert", "Carrel", "Dutertre", "Escande", "Fournel", "Gaudry", "Houdant", "Jaquemin",
    "Lambrecq", "Maupertuis", "Naudet", "Oudinel", "Pasquier", "Quesnel", "Rouvray", "Sauvageot",
    "Taillefer", "Vasseur", "Ybert", "Audebrand", "Becquart", "Chastain", "Delorge", "Estienne",
    "Ferrandel", "Grimoult", "Hennequin", "Jourdan", "Lescot", "Marchais", "Noiret", "Olivet",
    "Poitevin", "Ricouart", "Sénéchal", "Tisserand", "Vigneron", "Baudry", "Cordier", "Mercadier",
];
pub const LIEUX: &[&str] = &[
    "Valdombre", "Hautecombe", "Pont-l'Abbesse", "Roquenoire", "Saint-Aurèle", "Les Tourbières",
    "Fort-Givre", "Clairefontaine", "Ormeval", "Port-Corbeau", "Mirecendre", "Grandlande",
    "Aiguebrune", "Montfaucon", "La Sablière", "Bois-le-Loup", "Castelgris", "Orval",
    "Les Quatre-Vents", "Rochemorte", "Vieux-Moulin", "Argentelle", "Noirmont", "Belle-Rive",
];
// Pour les grandes cartes : début + fin.
pub const DEBUTS: &[&str] = &[
    "Val", "Mont", "Roche", "Haute", "Claire", "Noire", "Belle", "Font", "Aigue", "Pont", "Fort", "Franche", "Grande", "Vieille", "Rouge",
    "Blanche", "Froide", "Longue", "Pierre", "Chante", "Mire", "Passe", "Garde", "Brume", "Châtel", "Ville", "Bourg", "Sauve", "Ronce", "Orge",
];
pub const FINS: &[&str] = &[
    "rive", "combe", "mont", "garde", "lac", "pré", "vent", "lande", "moulin", "bois", "fosse", "croix", "neige", "plaine", "marche", "tour",
    "val", "source", "roc", "bruyère", "mare", "colline", "butte", "ferme", "chêne", "borne", "fumée", "aulne", "pie", "corne",
    "gué", "lune", "chaux", "forge", "cime", "louve", "tarn", "dune", "brèche", "grève",
];
pub const DEBUTS_MAISONS: &[&str] = &["Haut", "Noir", "Rouge", "Fer", "Loup", "Grand", "Clair", "Mal", "Beau", "Sang", "Vert", "Franc", "Dur"];
pub const FINS_MAISONS: &[&str] = &["fort", "castel", "mont", "bois", "court", "pré", "lac", "fief", "roc", "heaume", "lys", "estoc"];
/// Les noms qui se donnent quand trop de gens portent le même : par métier (paysan, artisan, marchand, prêtre, chevalier), puis par terrain (plaine, vallée, côte, montagne, forêt).
pub const DE_METIER: [&[&str]; 5] = [
    &["Bouvier", "Charrue", "Faucheur", "Gerbier", "Laboureur", "Métayer", "Porcher", "Semeur"],
    &["Charron", "Fèvre", "Maréchal", "Potier", "Sabotier", "Tonnelier", "Charpentier", "Serrurier"],
    &["Besace", "Colporteur", "Mulet", "Péager", "Saunier", "Sonnemaille", "Trébuchet", "Balancier"],
    &["Chantre", "Clocher", "Lévêque", "Moine", "Prieur", "Psautier", "Sacristain", "Cierge"],
    &["Écuyer", "Gantelet", "Haubert", "Lancier", "Pavois", "Sergent", "Tranchelance", "Vaillant"],
];
pub const DE_TERRE: [&[&str]; 5] = [
    &["Deschamps", "Duchêne", "Duclos", "Dupré", "Lagrange", "Plantier", "Sillon", "Froment"],
    &["Duval", "Dupont", "Lariveraine", "Dumoulin", "Desprez", "Fontaine", "Dugué", "Prairie"],
    &["Dugrain", "Falaise", "Goémon", "Lagrève", "Marin", "Rivage", "Salin", "Legoéland"],
    &["Aigremont", "Dumont", "Durocher", "Larroque", "Pierrefeu", "Ravin", "Combes", "Neige"],
    &["Dubois", "Duhoux", "Fougère", "Laforêt", "Lecerf", "Loubier", "Rameau", "Taillis"],
];
