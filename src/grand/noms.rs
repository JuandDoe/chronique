//! Les noms du grand monde. Un prénom et un nom de famille tiennent chacun dans un nombre : on les écrit en toutes lettres quand quelqu'un les lit.
//!
//! Repères : `prenom()` et `famille()` déplient un nombre ; `Style` est la façon de nommer d'un peuple ; `lieu()` forge un nom de lieu d'après ce qu'on voit là. Les noms de lieux qui rappellent quelqu'un ou quelque chose viennent de `lieux.rs`.

use super::des::Des;
use super::evts::Genre;
use crate::noms::{DEBUTS, DE_METIER, DE_TERRE, FAMILLES, FEMMES, FINS, HOMMES, LIEUX};

/// Combien de façons de nommer. Un peuple en a une, et ses enfants l'emportent avec eux.
pub const STYLES: usize = 8;

const H: [&[&str]; STYLES] = [
    HOMMES,
    &["Halvard", "Sigurd", "Thorgils", "Eirik", "Knut", "Ragnvald", "Ulf", "Hakon", "Sven", "Gunnar", "Asmund", "Bjarne", "Orm", "Leif", "Harald", "Styrbjorn", "Einar", "Torsten", "Ivar", "Kettil", "Rolf", "Skuli", "Vagn", "Arne", "Hrolf", "Steinar", "Egil", "Gorm", "Halfdan", "Snorri", "Yngvar", "Olaf", "Toke", "Bersi", "Finn", "Grim", "Kolbein", "Sigvald", "Throst", "Askel"],
    &["Théophane", "Basile", "Nicéphore", "Léontios", "Kosmas", "Démétrios", "Alexis", "Romanos", "Héraclios", "Phocas", "Stavros", "Isidore", "Zénon", "Philaret", "Kyros", "Manuel", "Eustathe", "Bardas", "Agapios", "Christophoros", "Loukas", "Michalis", "Nikétas", "Panthérios", "Serge", "Andronic", "Artavasde", "Joannice", "Kallistos", "Markos", "Méthode", "Photios", "Symeon", "Tarasios", "Théoctiste", "Vassili", "Xénophon", "Arsène", "Damianos", "Orestès"],
    &["Conan", "Gwenaël", "Alan", "Hervé", "Judicaël", "Morvan", "Riwal", "Tanguy", "Nominoë", "Erispoë", "Brieuc", "Cadoc", "Corentin", "Donan", "Ewen", "Fragan", "Goulven", "Hoël", "Iltud", "Jaouen", "Kaou", "Loïc", "Maël", "Neven", "Paskal", "Ronan", "Salaün", "Tudual", "Urien", "Winoc", "Yann", "Budic", "Gildas", "Gradlon", "Kenan", "Meriadec", "Primel", "Tugdual", "Armel", "Elouan"],
    &["Raimon", "Guiraud", "Bernat", "Arnau", "Peire", "Jaufré", "Aimeric", "Guilabert", "Sicart", "Bertran", "Azemar", "Uc", "Folquet", "Gaucelm", "Pons", "Roger", "Marcabru", "Cercamon", "Isarn", "Olivier", "Trencavel", "Amanieu", "Bozon", "Dalmas", "Esteve", "Ferran", "Gausbert", "Jordan", "Lop", "Matfre", "Nuno", "Ot", "Perdigon", "Rostanh", "Savaric", "Titbors", "Vidal", "Ximen", "Galceran", "Ermengaut"],
    &["Radomir", "Bogdan", "Miroslav", "Vsevolod", "Sviatopolk", "Dobrynia", "Iaroslav", "Vladan", "Boleslas", "Casimir", "Zbigniew", "Drago", "Stanko", "Milosh", "Igor", "Oleg", "Rostislav", "Mstislav", "Gleb", "Danilo", "Vuk", "Lazar", "Stefan", "Bronislav", "Kresimir", "Ljubomir", "Predrag", "Ratibor", "Slavko", "Tvrtko", "Velimir", "Zdenko", "Jaromir", "Pribislav", "Gostomysl", "Voïn", "Ouroch", "Tomislav", "Ladislas", "Vassilko"],
    &["Arslan", "Toghan", "Temür", "Batu", "Orda", "Berke", "Kaïdu", "Nogaï", "Bayan", "Sübötei", "Djebé", "Kutlug", "Alp", "Bügü", "Tarkan", "Kubrat", "Asparukh", "Khulan", "Möngke", "Ögödei", "Toluï", "Buqa", "Tughril", "Çaghan", "Qara", "Yesun", "Altan", "Bilge", "Istemi", "Mukan", "Tonyuquq", "Boïla", "Kürsich", "Tatar", "Eltemür", "Naïman", "Sartaq", "Uzbek", "Yazid", "Chagan"],
    &["Farhad", "Rostam", "Khosro", "Ardashir", "Bahram", "Shapur", "Siavash", "Kaveh", "Jamshid", "Omid", "Parviz", "Mehrdad", "Hormoz", "Daryush", "Artaban", "Mazdak", "Nersès", "Yazdgerd", "Zal", "Esfandiar", "Goudarz", "Kambiz", "Manoutchehr", "Peroz", "Ramin", "Sohrab", "Tahmasp", "Vahan", "Anoush", "Borzou", "Dariush", "Fereydoun", "Houshang", "Iraj", "Kayvan", "Mithridate", "Narseh", "Piran", "Sourena", "Varaz"],
];
const F: [&[&str]; STYLES] = [
    FEMMES,
    &["Sigrun", "Astrid", "Ingeborg", "Gudrun", "Ragnhild", "Thyra", "Solveig", "Hildr", "Freydis", "Asa", "Svanhild", "Torunn", "Gunnhild", "Bera", "Dagny", "Eydis", "Frida", "Groa", "Helga", "Idun", "Jorunn", "Katla", "Liv", "Magnhild", "Nanna", "Oddny", "Ragna", "Signy", "Tove", "Unn", "Vigdis", "Yrsa", "Alfhild", "Bodil", "Estrid", "Geirny", "Hallgerd", "Runa", "Sunniva", "Aud"],
    &["Zoé", "Théodora", "Irène", "Euphrosyne", "Anastasia", "Hélène", "Kassia", "Eudocie", "Pulchérie", "Sophia", "Xénia", "Ariadne", "Thékla", "Despina", "Kalliopé", "Léontia", "Makrina", "Nikè", "Olympia", "Pélagie", "Rhodopé", "Sévastiane", "Théophano", "Vassiliki", "Zénobie", "Agathè", "Anthousa", "Bérénice", "Chrysè", "Danaé", "Euphémie", "Glykeria", "Ioanna", "Kyra", "Mélanie", "Phèdre", "Styliané", "Théoktistè", "Marina", "Evdokia"],
    &["Nolwenn", "Gwenn", "Maëlle", "Rozenn", "Azenor", "Bleuenn", "Enora", "Haude", "Katell", "Mael-Anna", "Morgane", "Nevena", "Oanez", "Riwanon", "Soazig", "Tifenn", "Yuna", "Aourken", "Berc'hed", "Dahut", "Ermin", "Gaud", "Heodez", "Iseult", "Jenovefa", "Klervi", "Lena", "Maïwenn", "Noyale", "Pompaïa", "Sterenn", "Trifin", "Ursula", "Wenna", "Ahez", "Brec'hed", "Deniel", "Elen", "Koupaïa", "Levenez"],
    &["Azalaïs", "Ermengarde", "Esclarmonde", "Garsenda", "Beatritz", "Philippa", "Mafalda", "Saura", "Brunissende", "Cecilia", "Dulcia", "Estefania", "Flors", "Guilhelma", "Honors", "Jordana", "Laurada", "Marquesa", "Na Clara", "Orbria", "Peironela", "Raimonda", "Sancha", "Tibors", "Urraca", "Vierna", "Alamanda", "Biatris", "Castelloza", "Doulcia", "Elionor", "Faidida", "Gaudairenca", "Lombarda", "Maheut", "Nina", "Rixenda", "Serena", "Trencavela", "Ximena"],
    &["Milena", "Ljudmila", "Bogdana", "Iaroslava", "Dobrava", "Zvezdana", "Vesna", "Rada", "Jadwiga", "Wanda", "Olga", "Predslava", "Svetlana", "Zorana", "Desanka", "Draga", "Elica", "Gordana", "Ivanka", "Jelena", "Kazimira", "Ljuba", "Mira", "Nevena", "Rogneda", "Slavka", "Tsveta", "Vukosava", "Zlata", "Bronislava", "Danica", "Grozda", "Militsa", "Ogniena", "Rostislava", "Stana", "Teodora", "Vida", "Yadviga", "Zdenka"],
    &["Börte", "Khulan", "Alan-Qoa", "Töregene", "Sorgaq", "Oghul", "Altani", "Qutlun", "Aïbike", "Aysel", "Bibigul", "Chichek", "Dilara", "Erke", "Gülnar", "Ilbilge", "Janbike", "Karliga", "Mandukhaï", "Nomin", "Oyun", "Saran", "Setseg", "Tomris", "Tuya", "Ulzhan", "Yesüi", "Zerde", "Anar", "Bayalun", "Chabi", "Djamila", "Esen", "Gerel", "Khongor", "Naran", "Orbay", "Sartaq-Beki", "Temülün", "Umay"],
    &["Shirin", "Roxane", "Atossa", "Parvaneh", "Soraya", "Mandana", "Taraneh", "Yasmine", "Zohreh", "Anahita", "Banafsheh", "Daria", "Esther", "Farangis", "Golnaz", "Homa", "Iran-Dokht", "Jaleh", "Kiana", "Laleh", "Mahin", "Nasrin", "Orang", "Pourandokht", "Rudabeh", "Sudabeh", "Tahmineh", "Vashti", "Azarmidokht", "Bita", "Chehrzad", "Delaram", "Fereshteh", "Gordafarid", "Hengameh", "Katayoun", "Manijeh", "Nilufar", "Purandokht", "Zarina"],
];

/// Ce qu'un peuple appelle un port, un mont, un gué : le début ou la fin des noms de lieux.
const LIEUX_DEBUT: [&[&str]; STYLES] = [
    DEBUTS,
    &["Skar", "Ulf", "Ravn", "Stor", "Lang", "Hvit", "Svart", "Rød", "Grim", "Thor", "Frey", "Elg", "Bjorn", "Kald", "Nord", "Sund", "Hel", "Vind", "Is", "Havn", "Stein", "Gammel", "Ny", "Dyr", "Orm", "Sol"],
    &["Argyro", "Théo", "Krysso", "Mélan", "Leuko", "Halo", "Potamo", "Lyko", "Néa", "Paléo", "Oro", "Pétro", "Ampelo", "Drako", "Hiéra", "Kalli", "Mono", "Xéro", "Anémo", "Kato", "Ano", "Éléo", "Pyrgo", "Astro"],
    &["Ker", "Tré", "Plou", "Lan", "Pen", "Loc", "Ros", "Coat", "Gui", "Lam", "Mor", "Bot", "Car", "Quim", "Saint-", "Plé", "Lok", "Men", "Roz", "Poul"],
    &["Castel", "Mont", "Vila", "Roca", "Bel", "Puèg", "Font", "Sant-", "Peyre", "Val", "Aigues-", "Bosc", "Cap", "Camp", "Clar", "Mir", "Ria", "Segur", "Torre", "Salv"],
    &["Vyso", "Bel", "Kras", "Zelen", "Novo", "Staro", "Tcher", "Volko", "Dobro", "Vel", "Zlato", "Gor", "Les", "Orl", "Med", "Sne", "Tur", "Voron", "Kamen", "Studen"],
    &["Kara", "Altyn", "Ak", "Kök", "Kızıl", "Sary", "Ulu", "Tash", "Boz", "Temir", "Bugu", "Kutlu", "Yeni", "Orda", "Toghan", "Khan", "Bara", "Chagan", "Ulaan", "Tenggri"],
    &["Farhad", "Shah", "Qasr-", "Zar", "Gol", "Mehr", "Sar", "Bagh-", "Nish", "Persé", "Ardab", "Hamad", "Kerm", "Yazd", "Isf", "Tabr", "Shir", "Rud", "Khor", "Bam"],
];
const LIEUX_FIN: [&[&str]; STYLES] = [
    FINS,
    &["vik", "heim", "fjord", "dal", "holm", "borg", "stad", "ness", "gard", "by", "lund", "berg", "strand", "sund", "mark", "havn", "foss", "tveit", "voll", "eid"],
    &["polis", "ia", "chori", "kastro", "limni", "nèse", "potamos", "vouno", "métochi", "kampos", "ssos", "nthe", "ri", "mandri", "lithos", "akri", "kôra", "pigi", "ros", "kos"],
    &["morvan", "véno", "guen", "dreff", "bihan", "goat", "maria", "zello", "gastel", "rozen", "arec", "nevez", "du", "vian", "énez", "quer", "derrien", "lann", "meur", "tregat"],
    &["maur", "bruna", "nova", "vert", "redon", "joios", "franc", "sec", "frach", "reial", "roja", "longa", "vielha", "mejan", "ferran", "negre", "blanc", "olm", "fòrt", "vidal"],
    &["grad", "ov", "itsa", "sk", "polié", "gora", "vets", "ino", "no", "brod", "slav", "dol", "stav", "mir", "ow", "itz", "retch", "kovo", "gorod", "ava"],
    &["tash", "kul", "ordu", "balik", "su", "tepe", "saray", "dagh", "kent", "burun", "köl", "yurt", "bulak", "baï", "art", "aral", "sir", "tau", "kala", "gol"],
    &["abad", "stan", "gerd", "kand", "shahr", "van", "ahan", "iz", "az", "rud", "dezh", "zar", "epolis", "gan", "an", "dar", "bar", "mand", "eh", "ourd"],
];

const SURNOMS: [&str; 32] = ["Le Roux", "Le Grand", "Le Borgne", "Le Noir", "Le Sourd", "Le Fort", "Le Maigre", "Le Vieux", "Le Tort", "Le Bègue", "Le Blond", "Le Long", "Le Doux", "Le Gaucher", "Le Muet", "Le Hardi", "Courtecuisse", "Boileau", "Malherbe", "Tournemine", "Passavant", "Mangepain", "Poildevache", "Heurtevent", "Trousselot", "Bonnefoy", "Painsec", "Coupechêne", "Brisepot", "Vaudecœur", "Tirelire", "Pendloup"];
const RACINES: [&[&str]; STYLES] = [
    &["Bois", "Champ", "Clos", "Fon", "Gar", "Haut", "Lam", "Mar", "Mont", "Pel", "Ren", "Rouss", "Val", "Vill", "Ber", "Chaill", "Del", "Far", "Gaud", "Hur", "Jouv", "Lor", "Maur", "Nor", "Per", "Prév", "Rab", "Sauv", "Taur", "Ver"],
    &["Orm"],
    &["Argyr", "Mélis", "Kantakouz", "Phok", "Doukh", "Skler", "Komn", "Laskar", "Palé", "Vran", "Bryenn", "Gavr", "Kourk", "Dalass", "Mousel", "Tornik", "Xiph", "Kéroul", "Bourtz", "Rhang"],
    &["Kerm", "Le G", "Tré", "Goas", "Kerg", "Penn", "Quér", "Rosm", "Lan", "Coat", "Le B", "Kerv", "Trég", "Mor", "Ploe", "Guiv", "Kerd", "Loz", "Mér", "Nev"],
    &["Bel", "Mont", "Fabr", "Pog", "Sab", "Cabr", "Rocaf", "Verd", "Escud", "Marc", "Palm", "Torr", "Sol", "Vil", "Garr", "Pal", "Ferr", "Bosc", "Cam", "Riv"],
    &["Voronts"],
    &["Loups", "Aigles", "Cerfs", "Chevaux", "Corbeaux", "Ours", "Faucons", "Béliers", "Saumons", "Lynx"],
    &["Ror"],
];
const QUEUES: [&[&str]; STYLES] = [
    &["ier", "in", "ard", "eau", "ot", "et", "elin", "and", "ault", "ois", "ey", "ert", "ange", "eron", "iaux", "oux", "igny", "ant", "aire", "olle", "esnay", "uisson", "embert", "ançon", "erie", "illon", "inet", "oche", "urand", "aume"],
    &[""],
    &["os", "ène", "akis", "idès", "opoulos", "as", "ès", "anos", "itzès", "iatès", "ellis", "oudis"],
    &["arec", "off", "ével", "iou", "ennec", "ouan", "adec", "eur", "ic", "aouen", "euc", "ohic", "ivel", "ouarn", "an", "oët"],
    &["mont", "ier", "fort", "anel", "ès", "adou", "ega", "ell", "olas", "ado", "and", "ayre", "illas", "ons", "eta", "ac"],
    &[""],
    &["Gris", "Blancs", "Noirs", "Rouges", "d'Argent", "du Nord", "Bleus", "de Fer", "du Soir", "d'Or", "du Fleuve", "Boiteux"],
    &[""],
];
/// Les peuples où l'on porte le nom de son père, et non celui de sa famille.
pub fn du_pere(style: u8) -> bool { matches!(style, 1 | 5 | 7) }

/// Le nombre qui désigne le prénom `k` d'un style : la façon de nommer, homme ou femme, et le rang.
pub fn code(style: u8, femme: bool, k: u32) -> u16 { let v = if femme { F } else { H }[style as usize % STYLES]; (style as u16 % STYLES as u16) << 8 | (femme as u16) << 7 | (k as usize % v.len()) as u16 }
pub fn prenom(n: u16) -> &'static str { let v = if n >> 7 & 1 == 1 { F } else { H }[(n >> 8) as usize % STYLES]; v[(n & 127) as usize % v.len()] }
/// Un prénom au hasard. Les premiers de la liste sont les plus donnés.
pub fn donner(style: u8, femme: bool, d: &mut Des) -> u16 { let n = if femme { F } else { H }[style as usize % STYLES].len() as u32; let k = d.n(n).min(d.n(n)); code(style, femme, k) }

/// Un nom de famille neuf, pour quelqu'un qui en méritait un.
pub fn surnommer(style: u8, d: &mut Des) -> u16 { (style as u16 % STYLES as u16) << 13 | d.n(4096) as u16 }
/// Porter le nom de son père : le prénom de l'un devient le nom de l'autre.
pub fn fils_de(prenom_du_pere: u16) -> u16 { (prenom_du_pere >> 8) << 13 | 0x1000 | (prenom_du_pere & 255) }
/// Le nom de famille, en toutes lettres. `femme` : dans certains pays, une fille ne porte pas le même nom que son frère.
pub fn famille(n: u16, femme: bool) -> String {
    let (style, k) = ((n >> 13) as usize, (n & 0x0FFF) as usize);
    if n & 0x1000 != 0 {
        let pere = prenom((style as u16) << 8 | (n & 255));
        return match style {
            1 => format!("{pere}{}", if femme { "sdottir" } else { "sson" }),
            5 => { let r = pere.trim_end_matches(['a', 'o', 'e']); if femme { format!("{r}ovna") } else { format!("{r}ovitch") } }
            _ => format!("{} {pere}", if femme { "bint" } else { "ibn" }),
        };
    }
    match style {
        0 => {
            // Les noms qu'on a toujours portés, ceux d'un métier, ceux d'une terre, un surnom, et tous ceux qu'on a usés jusqu'à ne plus les comprendre.
            let k = if k < 40 { return FAMILLES[k].into() } else { k - 40 };
            let k = if k < 40 { return DE_METIER[k / 8][k % 8].into() } else { k - 40 };
            let k = if k < 40 { return DE_TERRE[k / 8][k % 8].into() } else { k - 40 };
            let k = if k < 32 { return SURNOMS[k].into() } else { k - 32 };
            format!("{}{}", RACINES[0][k % 30], QUEUES[0][k / 30 % 30])
        }
        6 => format!("des {} {}", RACINES[6][k % 10], QUEUES[6][k / 10 % 12]),
        s => { let (r, q) = (RACINES[s], QUEUES[s]); format!("{}{}", r[k % r.len()], q[k / r.len() % q.len()]) }
    }
}

/// Un nom de lieu tel qu'on le donne quand il n'y a encore rien à raconter.
pub fn lieu(style: u8, d: &mut Des) -> String {
    let s = style as usize % STYLES;
    if s == 0 && d.sur(1, 6) { return d.choix(LIEUX).to_string(); }
    let (a, b) = (*d.choix(LIEUX_DEBUT[s]), *d.choix(LIEUX_FIN[s]));
    colle(a, b)
}

/// Le nom qu'on donne à un endroit quand il s'y est passé quelque chose. Dans deux cents ans, on demandera pourquoi.
pub fn souvenir(g: Genre, d: &mut Des) -> &'static str {
    let v: &[&str] = match g {
        Genre::Filon => &["Montdor", "L'Orière", "Val-d'Or", "Roche-d'Or", "Les Ors", "Puy-d'Or", "Fond-d'Or", "Combe-d'Or", "L'Orpailleuse", "Maudor", "Orcival", "Neuf-Écus"],
        Genre::Eruption => &["Montbrûlé", "Les Cendres", "Pierre-Noire", "Cendreval", "Feu-Dormant", "La Fournaise", "Terre-Noire", "Grise-Mine", "Champ-de-Cendre", "Le Four", "Soufrière", "Rouge-Ciel"],
        Genre::Vague | Genre::Crue | Genre::DigueRompue => &["L'Engloutie", "Haute-Marque", "Eau-Rendue", "Sable-Neuf", "Les Noyés", "Marque-d'Eau", "Sauve-Colline", "L'Eau-Passée", "Mont-Refuge", "Bois-Flotté", "Port-Perdu", "La Laisse"],
        Genre::Tremblement => &["Terre-Fendue", "La Faille", "Mur-Penché", "Les Décombres", "Pierre-Tombée", "Châteaubas", "Tremble-Mont", "Sept-Pierres", "La Fendue", "Vieux-Murs", "Clocher-Penché", "Neuf-Toits"],
        Genre::LacSouffle => &["Malenuit", "Le Dormant", "Lac-Muet", "Les Endormis", "Sans-Réveil", "Le Souffle", "Doucenuit", "Bonnenuit"],
        Genre::Incendie => &["Bois-Brûlé", "Les Braises", "Rebâtie", "Cent-Maisons", "La Brûlée", "Pierre-Neuve", "Toits-Neufs", "Les Tisons"],
        Genre::Peste => &["Croix-des-Fièvres", "Porte-Close", "La Quarantaine", "Les Survivants", "Champ-Clos", "Chaux-Vive", "Croix-Blanche", "La Fosse"],
        Genre::Sac | Genre::Bouches | Genre::Siege => &["Les Pleureuses", "Croix-aux-Morts", "Trois-Jours", "Les Ossements", "La Désolée", "Sans-Pitié", "Porte-Ouverte", "Les Muettes"],
        _ => &["Champ-Rouge", "La Mêlée", "Croix-Bataille", "Pré-des-Morts", "Les Épées", "Champ-Dolent", "Mille-Croix", "Malechamp", "Les Corbeaux", "Bataille-le-Vieux", "Terre-Rouge", "Le Repos", "Champ-des-Os", "La Déroute", "Butte-aux-Morts", "Pleurepierre"],
    };
    d.choix(v)
}

/// Deux bouts de nom, sans lettre qui bute.
fn colle(a: &str, b: &str) -> String {
    let (x, y) = (a.chars().last().unwrap_or(' '), b.chars().next().unwrap_or(' '));
    if a.ends_with('-') { let mut c = b.chars(); return match c.next() { Some(p) => format!("{a}{}{}", p.to_uppercase(), c.as_str()), None => a.into() }; }
    let voyelle = |c: char| "aeiouyéèêëïîôöûüâà".contains(c.to_ascii_lowercase()) || "éèêëïîôöûüâà".contains(c);
    if x == y || voyelle(x) && voyelle(y) { return format!("{}{b}", &a[..a.len() - x.len_utf8()]); }
    format!("{a}{b}")
}

/// Le même lieu, mille ans plus tard : les bouches l'ont usé.
pub fn user(nom: &str, d: &mut Des) -> String {
    let mut s = nom.to_string();
    for (a, b) in [("polis", "ple"), ("grad", "grat"), ("Saint-", "Sen"), ("ville", "vie"), ("mont", "mon"), ("combe", "come"), ("fontaine", "fon"), ("rive", "rie"), ("lande", "lan"), ("heim", "em"), ("borg", "bour"), ("castel", "câtel"), ("Haute", "Aute"), ("Grande", "Gran"), ("Blanche", "Blan"), ("Froide", "Fré"), ("vieille", "viel")] {
        if s.contains(a) && d.sur(2, 3) { s = s.replace(a, b); }
    }
    if s == nom { let n = s.chars().count(); if n > 6 { s = s.chars().take(n - 2).collect::<String>() + d.choix(&["e", "on", "ay", "ou", "es"]); } }
    s
}

/// « de » devant un nom : d'Orval, du Clos, des Loups.
pub fn de(nom: &str) -> String {
    if let Some(r) = nom.strip_prefix("Le ") { return format!("du {r}"); }
    if let Some(r) = nom.strip_prefix("Les ") { return format!("des {r}"); }
    let c = nom.chars().next().unwrap_or(' ');
    if "AEIOUÉÈÊÂÎÔÛŒaeiouéèêâîôûœ".contains(c) || (c == 'H' && nom.starts_with("Héloïse")) { format!("d'{nom}") } else { format!("de {nom}") }
}
/// « à » devant un nom de lieu.
pub fn a(nom: &str) -> String {
    if let Some(r) = nom.strip_prefix("Le ") { return format!("au {r}"); }
    if let Some(r) = nom.strip_prefix("Les ") { return format!("aux {r}"); }
    format!("à {nom}")
}

#[cfg(test)]
mod essais {
    use super::*;
    use crate::grand::des::Cle;

    #[test]
    fn un_nombre_redonne_toujours_le_meme_nom() {
        assert_eq!(prenom(code(0, false, 8)), "Gauvain");
        assert_eq!(famille(fils_de(code(1, false, 1)), false), "Sigurdsson");
        assert_eq!(famille(fils_de(code(1, false, 1)), true), "Sigurdsdottir");
        assert_eq!(famille(fils_de(code(5, false, 1)), true), "Bogdanovna");
        assert_eq!((de("Orval"), de("Les Fosses"), a("Le Clos")), ("d'Orval".into(), "des Fosses".into(), "au Clos".into()));
        for s in 0..STYLES as u8 {
            assert!(H[s as usize].len() <= 128 && F[s as usize].len() <= 128);
            for k in 0..3000 { let mut d = Cle::new(k, "noms", 0).pour(s as u64); assert!(!famille(surnommer(s, &mut d), k % 2 == 0).is_empty() && !lieu(s, &mut d).is_empty()); }
        }
    }
}
