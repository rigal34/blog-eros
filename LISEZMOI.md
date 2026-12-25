# Le blog d'Eros

Site écrit en Rust avec Yew, compilé en WebAssembly.

## Les fichiers du projet

| Fichier | Rôle |
|---|---|
| `Cargo.toml` | La fiche du projet Rust et ses dépendances (Yew). |
| `index.html` | La page de départ que Trunk complète avec le programme Rust. |
| `style.css` | Les couleurs, les polices et la mise en page. |
| `src/main.rs` | Le point d'entrée : il lance l'application dans la page. |
| `src/lib.rs` | Il range le code en deux modules et rend `App` disponible. |
| `src/composants.rs` | Les morceaux de la page : en-tête, couverture, étapes, chapitres, catégorie 2, pied de page. |
| `src/histoire.rs` | Tout le texte du blog : la fiche d'accueil et les chapitres. |
| `src/lecteur.rs` | Le lecteur vidéo et musique du chapitre 1, dans le cadre chromé. |
| `src/carrousel.rs` | Le carrousel du chapitre 4 : les photos défilent dans le cadre chromé, dans sa scène au coucher du soleil. |
| `images/eros-ombre-chinoise.svg` | Eros en ombre chinoise dans l'herbe (silhouette tirée d'une photo de la balade). |
| `images/` | Les photos. |

## Remplacer une photo provisoire

Chaque photo provisoire affiche son nom de fichier. Remplace le fichier dans `images/` par ta vraie photo, en gardant exactement le même nom (par exemple `chapitre-1.jpg`). Il n'y a rien à changer dans le code.

## Modifier le texte ou ajouter un chapitre

Tout le texte est dans `src/histoire.rs`. Pour ajouter un chapitre, copie un bloc `Chapitre { ... }` à la fin de la liste `CHAPITRES` et change son numéro, son texte et le nom de sa photo.

## Le lecteur du chapitre 1

Le chapitre 1 (« Présentation ») n'a pas de photo : son cadre chromé contient un lecteur vidéo et musique (`lecteur: true` dans `src/histoire.rs`, composant `LecteurMedia` de `src/lecteur.rs`). Le visiteur peut seulement lire, mettre en pause et arrêter (les boutons « Lire », « Pause », « Arrêter », sous l'écran). La vidéo remplit tout le cadre, avant et pendant la lecture (agrandie : ce qui dépasse du cadre ne se voit pas) ; en plein écran, elle se voit en entière.

Ce que montre le lecteur se choisit dans Ma Valise, page « Blog d'Eros » : une vidéo ou une musique rangée dans la valise, ou un lien (YouTube, Vimeo, Dailymotion, ou un lien vers un fichier). À l'ouverture, le blog demande `lecteur/choix` à son serveur (`{"sorte": "rien" | "fichier" | "lien", ...}`) ; un fichier se lit à `lecteur/fichier`, par morceaux. Sur le serveur, nginx passe ces deux adresses seulement à la valise, en lecture. Quand rien n'est choisi, ou ailleurs que sur le serveur (GitHub Pages), le cadre affiche « Vidéo à venir ». Un clic sur l'écran d'une vidéo la met en plein écran, avec les commandes du navigateur (sans « Télécharger ») ; en sortant du plein écran, elles disparaissent. Une vidéo d'un site s'ouvre dans le lecteur de ce site au premier appui sur « Lire » ; « Pause » lui est transmis par message, « Arrêter » la referme.

## Le carrousel du chapitre 4

Le chapitre 4 (« Eros en balade à Mauguio ») n'a pas une seule photo : ses photos défilent en carrousel dans le cadre chromé (liste `carrousel` du chapitre dans `src/histoire.rs`, composant `Carrousel` de `src/carrousel.rs`). Elles passent seules toutes les 5 secondes ; « Précédente » et « Suivante » les font passer à la main. Sous le cadre, les vignettes (les photos en tout petit) montrent toutes les photos : celle qu'on regarde s'illumine, et un clic sur une vignette y va. Sur un téléphone, on peut aussi les faire glisser du doigt. Les photos ont toutes la même taille (1600 × 1460, comme le cadre). Pour en ajouter une, mets-la dans `images/` à cette taille et ajoute une ligne à la liste `carrousel`.

La scène autour du carrousel : le carrousel est posé sur un fond sombre au coucher du soleil. Sur la photo, une étiquette dit le lieu (en haut à gauche) et un compteur dit quelle photo est montrée, par exemple « 2 / 4 » (en haut à droite). En bas à gauche, Eros en ombre chinoise dans l'herbe, devant la lueur orange ; à droite du carrousel, la pancarte : date, heure de la photo montrée (elle suit le défilement) et nouvelles d'Eros (le lieu n'y est pas répété, il est déjà sur la photo). Sur un écran trop étroit, la pancarte se met dans la scène, en bas à droite ; sur un téléphone, sous l'ombre chinoise. La date, le lieu et la ligne « Eros » se changent dans `pancarte` (chapitre 4 de `src/histoire.rs`) ; l'heure de chaque photo est le troisième élément de sa ligne dans `carrousel`.

Autour du titre du chapitre 4, deux empreintes de patte dessinées à la main (`pattes_au_titre` dans `src/histoire.rs`) : une petite juste devant le « E » d'Eros, et une grande, pâle, en haut à droite au-dessus de la pancarte. La grande n'apparaît que sur un écran assez large pour que la pancarte soit à droite du carrousel.

## L'interrupteur

Le site s'ouvre éteint : fond noir, texte blanc (`data-theme="dark"` posé sur la page dans `index.html`, pour qu'elle soit noire dès la première seconde). Un clic sur l'interrupteur chromé, en haut à droite, rallume le site en clair ; un autre clic l'éteint de nouveau (`src/interrupteur.rs`).
