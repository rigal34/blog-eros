// Le contenu du blog : la fiche d'Eros et les chapitres de son histoire.
// Pour modifier un texte, change-le ici. Pour ajouter un chapitre,
// ajoute un bloc Chapitre { ... } à la fin de la liste CHAPITRES.

// La pancarte d'un carrousel : ce qu'on sait des photos. Le lieu s'affiche sur la photo,
// la date et les nouvelles d'Eros sur la pancarte, à côté.
#[derive(Clone, Copy, PartialEq)]
pub struct Pancarte {
    pub date: &'static str,
    pub lieu: &'static str,
    pub eros: &'static str,
}

#[derive(PartialEq)]
pub struct Chapitre {
    pub numero: u8,
    pub etape: &'static str,
    pub titre: &'static str,
    pub image: &'static str,
    // La taille de la photo en pixels (largeur, hauteur) : le cadre prend la même forme
    pub taille: (u32, u32),
    // true = pas encore de photo : le cadre affiche les mots « Photo à venir » sur un fond flou
    pub photo_a_venir: bool,
    // La même photo en grande taille, pour le zoom au clic (None = pas de zoom)
    pub image_grande: Option<&'static str>,
    pub legende: &'static str,
    // true = à la place de la photo, le cadre contient un lecteur vidéo et musique
    pub lecteur: bool,
    // Des photos qui défilent en carrousel dans le cadre, à la place de la photo :
    // (fichier, texte lu à sa place, heure de la photo). Vide = pas de carrousel.
    pub carrousel: &'static [(&'static str, &'static str, &'static str)],
    // La pancarte posée à côté du carrousel (date, lieu, nouvelles d'Eros). None = pas de pancarte.
    pub pancarte: Option<Pancarte>,
    // true = deux empreintes de patte autour du titre : une petite à gauche, une grande en haut à droite
    pub pattes_au_titre: bool,
    pub paragraphes: &'static [&'static str],
    pub encadre: Option<Encadre>,
}

#[derive(PartialEq)]
pub struct Encadre {
    pub etiquette: &'static str,
    pub texte: &'static str,
}

pub const FICHE: &[(&str, &str)] = &[
    ("Nom", "Eros"),
    ("Race", "American Staffordshire terrier"),
    ("Catégorie", "2, chien de garde et de défense"),
    ("Provenance", "Refuge"),
    ("Évaluation comportementale", "Niveau 1"),
    ("Statut", "Adopté par Bruno"),
];

pub const CHAPITRES: &[Chapitre] = &[
    Chapitre {
        numero: 1,
        etape: "Présentation",
        titre: "Race de chien American Staff",
        image: "images/chapitre-1.jpg",
        taille: (1600, 1000),
        photo_a_venir: false,
        image_grande: None,
        legende: "",
        lecteur: true,
        carrousel: &[],
        pancarte: None,
        pattes_au_titre: false,
        paragraphes: &[],
        encadre: None,
    },
    Chapitre {
        numero: 2,
        etape: "Avant le refuge",
        titre: "Enfin libre",
        image: "images/chapitre-2-plage.webp",
        taille: (1600, 1000),
        photo_a_venir: false,
        image_grande: Some("images/chapitre-2-plage-grande.webp"),
        legende: "Eros à la plage.",
        lecteur: false,
        carrousel: &[],
        pancarte: None,
        pattes_au_titre: false,
        paragraphes: &[
            "Ses anciens propriétaires se servaient de lui pour des combats de chiens. Eros n'avait connu ni la douceur ni le jeu. On l'avait obligé à se battre.",
            "Quand je l'ai récupéré, il était en très mauvais état. Son corps portait les marques de ce qu'il avait subi.",
        ],
        encadre: Some(Encadre {
            etiquette: "Ce que dit la loi",
            texte: "Organiser des combats de chiens est interdit en France. Les mauvais traitements envers les animaux sont punis d'amende et de prison.",
        }),
    },
    Chapitre {
        numero: 3,
        etape: "La maladie",
        titre: "Eros et son copain Bruno",
        image: "images/chapitre-3-eros-et-bruno.webp",
        taille: (1600, 1460),
        photo_a_venir: false,
        image_grande: None,
        legende: "",
        lecteur: false,
        carrousel: &[],
        pancarte: None,
        pattes_au_titre: false,
        paragraphes: &[
            "Eros avait une infection aux poumons. Il était faible et il respirait mal. Pendant plusieurs jours, il a été entre la vie et la mort.",
            "Je ne savais pas s'il allait s'en sortir. Je suis resté près de lui. Je voulais qu'il sache qu'il n'était plus seul.",
        ],
        encadre: None,
    },
    Chapitre {
        numero: 4,
        etape: "La guérison",
        titre: "Eros en balade à Mauguio",
        image: "images/balade-mauguio-1.webp",
        taille: (1600, 1460),
        photo_a_venir: false,
        image_grande: None,
        legende: "Eros reprend des forces.",
        lecteur: false,
        carrousel: &[
            ("images/balade-mauguio-1.webp", "Eros debout sur un bloc de béton, pendant la balade à Mauguio.", "15 h 56"),
            ("images/balade-mauguio-2.webp", "Eros couché sur le bloc de béton, la langue pendante.", "15 h 59"),
            ("images/balade-mauguio-3.webp", "Eros couché sur le bloc de béton, au soleil.", "15 h 59"),
            ("images/balade-mauguio-4.webp", "Eros couché au bord du bloc, les pattes de devant dans le vide.", "15 h 59"),
        ],
        pancarte: Some(Pancarte {
            date: "25 décembre 2026",
            lieu: "Mauguio (34)",
            eros: "convalescence et forme retrouvée",
        }),
        pattes_au_titre: true,
        paragraphes: &[
            "Eros s'est battu, cette fois pour vivre. Petit à petit, il a repris des forces.",
            "La confiance est venue ensuite, lentement. Un regard, puis un pas vers moi. Ce chien qu'on avait forcé à se battre découvrait qu'une main pouvait aussi le caresser.",
        ],
        encadre: None,
    },
    Chapitre {
        numero: 5,
        etape: "Aujourd'hui",
        titre: "Eros aujourd'hui",
        image: "images/chapitre-5.jpg",
        taille: (1600, 1000),
        photo_a_venir: false,
        image_grande: None,
        legende: "Eros aujourd'hui.",
        lecteur: false,
        carrousel: &[],
        pancarte: None,
        pattes_au_titre: false,
        paragraphes: &[
            "Aujourd'hui, Eros vit avec moi. Il est assuré, j'ai obtenu son permis de détention, et il a passé son évaluation comportementale : niveau 1, le niveau le plus bas.",
            "Dehors, il porte toujours sa laisse et sa muselière, comme la loi le demande pour les chiens de catégorie 2. Les personnes qui le connaissent le disent : Eros est un chien très gentil, qui joue volontiers avec les autres chiens.",
        ],
        encadre: None,
    },
];

pub const CHIENS_CATEGORIE_2: &str = "L'American Staffordshire terrier avec pedigree, le Rottweiler et les chiens qui lui ressemblent, et le Tosa.";

pub const OBLIGATIONS: &[(&str, &str)] = &[
    ("Identification", "Une puce électronique enregistrée au fichier national (I-CAD)."),
    ("Vaccin contre la rage", "À jour, inscrit dans le passeport européen du chien."),
    ("Attestation d'aptitude", "Une journée de formation suivie par le maître."),
    ("Évaluation comportementale", "Réalisée par un vétérinaire agréé."),
    ("Assurance", "Une responsabilité civile qui couvre les dommages causés par le chien."),
    ("Permis de détention", "Délivré gratuitement par la mairie, un permis par chien."),
    ("Laisse et muselière", "Sur la voie publique, dans les parties communes des immeubles, les lieux publics et les transports."),
];

pub const NIVEAUX: &[(u8, &str)] = &[
    (1, "Pas de risque particulier, en dehors de ceux de tout chien."),
    (2, "Risque faible, pour certaines personnes ou certaines situations."),
    (3, "Risque critique, pour certaines personnes ou certaines situations."),
    (4, "Risque élevé, pour certaines personnes."),
];

pub const NIVEAU_EROS: u8 = 1;

// Les photos récentes, montrées dans « Les nouvelles d'Eros » : (fichier, légende).
pub const GALERIE: &[(&str, &str)] = &[
    ("images/eros-assis.webp", "Eros assis."),
    ("images/barbecue.webp", "Eros surveille le barbecue."),
    ("images/corbeille.webp", "Eros dans la corbeille de sa copine Capucine."),
];
