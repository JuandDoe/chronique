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
pub const MAISONS: &[(&str, &str, &str)] = &[
    ("Corvane", "Nous n'oublions pas", "#4a4e69"),
    ("Aubrenoire", "Avant l'aube, le fer", "#8d2b3a"),
    ("Hautelande", "La terre d'abord", "#4f772d"),
    ("Morneval", "Le silence est une lame", "#6d597a"),
    ("Orsenne", "Tout se paie", "#b8860b"),
    ("Brisefer", "Rien ne plie", "#7f5539"),
    ("Valcendre", "De nos cendres", "#9c6644"),
    ("Sombreval", "La nuit nous connaît", "#335c67"),
    ("Roncier", "Qui s'y frotte", "#386641"),
    ("Clairmarais", "L'eau est patiente", "#457b9d"),
    ("Malépine", "La fleur et l'épine", "#b56576"),
    ("Grisaigue", "Toujours en aval", "#6c757d"),
    ("Fauconnet", "D'en haut, tout se voit", "#ca6702"),
    ("Tourmentin", "Fils de l'orage", "#5e548e"),
    ("Pierrelance", "Debout", "#606c38"),
    ("Vaudoré", "Le soleil nous doit", "#bc6c25"),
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
