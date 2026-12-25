use gloo_timers::callback::Timeout;
use wasm_bindgen::prelude::*;
use yew::prelude::*;

use crate::histoire::{
    Chapitre, CHAPITRES, CHIENS_CATEGORIE_2, FICHE, GALERIE, NIVEAUX, NIVEAU_EROS, OBLIGATIONS,
};

// Où scintillent les étoiles sur le chrome de la plaque : (gauche en %, haut en %, délai en secondes)
const ETINCELLES: &[(f32, f32, f32)] = &[
    (19.8, 22.3, 0.3),
    (11.6, 32.8, 0.9),
    (47.6, 23.3, 1.5),
    (34.0, 64.8, 2.1),
    (13.2, 3.0, 2.7),
    (89.3, 33.0, 3.3),
    (57.4, 23.8, 3.9),
    (92.6, 84.9, 4.5),
];

#[component]
pub fn App() -> Html {
    html! {
        <>
            <Entete />
            <Couverture />
            <div class="parcours">
                <Sommaire />
                <main class="recit">
                    { for CHAPITRES.iter().map(|chapitre| html! { <ChapitreVue chapitre={chapitre} /> }) }
                </main>
            </div>
            <Comprendre />
            <Nouvelles />
            <PiedDePage />
            <crate::empreintes::Empreintes />
        </>
    }
}

const MOIS: [&str; 12] = [
    "janvier", "février", "mars", "avril", "mai", "juin",
    "juillet", "août", "septembre", "octobre", "novembre", "décembre",
];

// La date du jour, lue sur l'horloge de l'appareil du visiteur, écrite comme
// « en ce 21 novembre de l'an de grâce 2026 ».
// Elle est relue à chaque ouverture du blog : elle suit donc les jours, les mois et les années.
fn date_du_jour() -> String {
    let maintenant = js_sys::Date::new_0();
    let jour = maintenant.get_date();
    // Le premier jour du mois s'écrit « 1er »
    let jour = if jour == 1 { "1er".to_string() } else { jour.to_string() };
    let mois = MOIS[maintenant.get_month() as usize % 12];
    format!("en ce {jour} {mois} de l'an de grâce {}", maintenant.get_full_year())
}

#[component]
fn Entete() -> Html {
    html! {
        <header class="entete">
            <div class="entete-int">
                <a class="marque" href="#haut">
                    <span class="marque-accueil">{ "Bienvenue sur" }</span>
                    // Le nom du blog, en lettres chromées, avec le même reflet que les cadres
                    <span class="marque-chrome">{ "le blog d'Eros" }</span>
                    <span class="marque-date">{ date_du_jour() }</span>
                </a>
                <nav class="entete-nav" aria-label="Navigation principale">
                    <a href="#chapitre-1">{ "L'histoire" }</a>
                    <a href="#comprendre">{ "La catégorie 2" }</a>
                </nav>
                <crate::interrupteur::Interrupteur />
            </div>
        </header>
    }
}

#[component]
fn Couverture() -> Html {
    html! {
        <section class="couverture" id="haut">
            <div class="couverture-int">
                <div class="couverture-texte">
                    <h1 class="titre-eros">
                        // La plaque chromée en forme d'os, avec le nom d'Eros et Cupidon
                        <span class="plaque">
                            <img src="images/plaque-eros-cupidon.webp" alt="Eros" width="1200" height="403" />
                            // Le reflet qui passe sur le chrome, de temps en temps
                            <span class="plaque-reflet" aria-hidden="true"></span>
                            // Les petites étoiles qui scintillent sur le chrome : lettres, pattes et contour, jamais sur Cupidon
                            { for ETINCELLES.iter().map(|&(gauche, haut, delai)| html! {
                                <span
                                    class="etincelle"
                                    aria-hidden="true"
                                    style={format!("left:{}%;top:{}%;animation-delay:{}s;", gauche, haut, delai)}
                                ></span>
                            }) }
                        </span>
                    </h1>
                    <p class="surtitre">{ "Une histoire vraie" }</p>
                    <p class="chapeau">
                        { "Il a connu les combats, la peur et une infection qui a failli l'emporter. Voici son histoire, racontée par celui qui l'a sorti du refuge." }
                    </p>
                    <a class="bouton" href="#chapitre-1">{ "Lire son histoire" }</a>
                </div>
                <figure class="couverture-photo">
                    // Le cadre chromé autour de la photo
<div class="cadre-chrome"><img src="images/couverture.webp" alt="Portrait d'Eros" width="1200" height="1500" /></div>
                    <FicheAccueil />
                </figure>
            </div>
        </section>
    }
}

// Combien de temps la souris doit rester sur la fiche avant qu'elle se décroche (en millisecondes)
const ATTENTE_AVANT_CHUTE: u32 = 1000;

// Au bout de combien de survols la fiche se décroche, même si la souris ne reste pas dessus
const SURVOLS_AVANT_CHUTE: u32 = 2;

// Juste après son retour, la fiche ne compte pas les survols pendant ce temps (en millisecondes) :
// un peu plus long que son retour en fondu dans style.css (0,6 s)
const REPIT_APRES_RETOUR: f64 = 700.0;

// Les trois états de la fiche d'accueil
#[derive(Clone, Copy, PartialEq)]
enum EtatFiche {
    // Épinglée sur le portrait, comme au départ
    Accrochee,
    // Décrochée : elle tombe tout droit et sort par le bas de l'écran
    Tombee,
    // Le visiteur est remonté tout en haut : elle est de nouveau épinglée
    Revenue,
}

// De combien de pixels la page est descendue (0 = tout en haut)
fn hauteur_defilee() -> f64 {
    web_sys::window()
        .and_then(|f| f.scroll_y().ok())
        .unwrap_or(0.0)
}

#[component]
fn FicheAccueil() -> Html {
    let etat = use_state(|| EtatFiche::Accrochee);
    // Le compte à rebours lancé quand la souris arrive sur la fiche
    let attente = use_mut_ref(|| None::<Timeout>);
    // Combien de fois la souris est passée sur la fiche depuis qu'elle est épinglée
    let survols = use_mut_ref(|| 0u32);
    // L'heure à laquelle la fiche est revenue à sa place (en millisecondes)
    let retour = use_mut_ref(|| 0.0_f64);

    // La souris arrive sur la fiche : au deuxième survol, la fiche se décroche tout de suite ;
    // au premier, elle ne se décroche que si la souris y reste un moment.
    let onmouseenter = {
        let etat = etat.clone();
        let attente = attente.clone();
        let survols = survols.clone();
        let retour = retour.clone();
        Callback::from(move |_: MouseEvent| {
            if *etat == EtatFiche::Tombee {
                return;
            }
            // La fiche vient de réapparaître sous la souris, sans que le visiteur ait bougé : ça ne compte pas
            if js_sys::Date::now() - *retour.borrow() < REPIT_APRES_RETOUR {
                return;
            }
            *survols.borrow_mut() += 1;
            if *survols.borrow() >= SURVOLS_AVANT_CHUTE {
                *survols.borrow_mut() = 0;
                attente.borrow_mut().take();
                etat.set(EtatFiche::Tombee);
                return;
            }
            let etat = etat.clone();
            let survols = survols.clone();
            *attente.borrow_mut() = Some(Timeout::new(ATTENTE_AVANT_CHUTE, move || {
                *survols.borrow_mut() = 0;
                etat.set(EtatFiche::Tombee);
            }));
        })
    };

    // La souris repart avant la fin du compte à rebours : la fiche reste en place
    let onmouseleave = {
        let attente = attente.clone();
        Callback::from(move |_: MouseEvent| {
            attente.borrow_mut().take();
        })
    };

    // Une fois la fiche tombée, on surveille la page : la fiche ne revient
    // que lorsque le visiteur est descendu puis remonté tout en haut.
    {
        let etat = etat.clone();
        let retour = retour.clone();
        use_effect_with(*etat, move |&etat_actuel| {
            let mut surveillance = None;
            if etat_actuel == EtatFiche::Tombee {
                if let Some(fenetre) = web_sys::window() {
                    let mut descendu = hauteur_defilee() > 0.0;
                    let ecoute = Closure::<dyn FnMut()>::new(move || {
                        if hauteur_defilee() > 0.0 {
                            descendu = true;
                        } else if descendu {
                            *retour.borrow_mut() = js_sys::Date::now();
                            etat.set(EtatFiche::Revenue);
                        }
                    });
                    let _ = fenetre
                        .add_event_listener_with_callback("scroll", ecoute.as_ref().unchecked_ref());
                    surveillance = Some((fenetre, ecoute));
                }
            }
            move || {
                if let Some((fenetre, ecoute)) = surveillance {
                    let _ = fenetre.remove_event_listener_with_callback(
                        "scroll",
                        ecoute.as_ref().unchecked_ref(),
                    );
                }
            }
        });
    }

    let classe_etat = match *etat {
        EtatFiche::Accrochee => None,
        EtatFiche::Tombee => Some("fiche-tombee"),
        EtatFiche::Revenue => Some("fiche-revenue"),
    };

    html! {
        <div class={classes!("fiche", classe_etat)} {onmouseenter} {onmouseleave}>
            // Le papier du ticket de caisse, découpé en dents de scie en haut et en bas
            <div class="fiche-papier">
                <p class="fiche-titre">{ "Fiche d'accueil" }</p>
                <dl>
                    { for FICHE.iter().map(|&(cle, valeur)| html! {
                        <div class="fiche-ligne">
                            <dt>{ cle }</dt>
                            <dd>{ valeur }</dd>
                        </div>
                    }) }
                </dl>
            </div>
        </div>
    }
}

#[component]
fn Sommaire() -> Html {
    html! {
        <nav class="sommaire" aria-label="Les étapes de l'histoire">
            <p class="sommaire-titre">{ "Les étapes" }</p>
            <ol>
                { for CHAPITRES.iter().map(|chapitre| html! {
                    <li>
                        <a href={format!("#chapitre-{}", chapitre.numero)}>
                            <span class="sommaire-num">{ chapitre.numero }</span>
                            <span class="sommaire-texte">
                                <span class="sommaire-etape">{ chapitre.etape }</span>
                                <span class="sommaire-chap">{ chapitre.titre }</span>
                            </span>
                        </a>
                    </li>
                }) }
            </ol>
        </nav>
    }
}

// Combien de fois la photo est agrandie quand on clique dessus
const GROSSISSEMENT: f64 = 2.6;

#[derive(Properties, PartialEq)]
struct PhotoZoomProps {
    image: &'static str,
    grande: &'static str,
    legende: &'static str,
    // Prévenu chaque fois que le visiteur agrandit la photo
    #[prop_or_default]
    au_zoom: Callback<()>,
}

// Une photo dans son cadre chromé, avec un zoom : un clic agrandit l'endroit cliqué,
// la souris déplace la partie visible, un second clic revient à la photo entière.
#[component]
fn PhotoZoom(props: &PhotoZoomProps) -> Html {
    let agrandie = use_state(|| false);
    // Le point de la photo qui reste sous la souris, en pourcentage (gauche, haut)
    let point = use_state(|| (50.0_f64, 50.0_f64));

    // La zone de la photo dans la page, pour savoir où se trouve la souris par rapport à elle
    let zone_photo = use_node_ref();

    let position = {
        let zone_photo = zone_photo.clone();
        move |evenement: &MouseEvent| -> Option<(f64, f64)> {
        let cible = zone_photo.cast::<web_sys::Element>()?;
        let zone = cible.get_bounding_client_rect();
        if zone.width() <= 0.0 || zone.height() <= 0.0 {
            return None;
        }
        let gauche = (evenement.client_x() as f64 - zone.left()) / zone.width() * 100.0;
        let haut = (evenement.client_y() as f64 - zone.top()) / zone.height() * 100.0;
        Some((gauche.clamp(0.0, 100.0), haut.clamp(0.0, 100.0)))
        }
    };

    let au_clic = {
        let agrandie = agrandie.clone();
        let point = point.clone();
        let position = position.clone();
        let au_zoom = props.au_zoom.clone();
        Callback::from(move |evenement: MouseEvent| {
            if !*agrandie {
                if let Some(nouveau) = position(&evenement) {
                    point.set(nouveau);
                }
                au_zoom.emit(());
            }
            agrandie.set(!*agrandie);
        })
    };

    let au_deplacement = {
        let agrandie = agrandie.clone();
        let point = point.clone();
        Callback::from(move |evenement: MouseEvent| {
            if *agrandie {
                if let Some(nouveau) = position(&evenement) {
                    point.set(nouveau);
                }
            }
        })
    };

    let a_la_sortie = {
        let agrandie = agrandie.clone();
        Callback::from(move |_: MouseEvent| agrandie.set(false))
    };

    let (gauche, haut) = *point;
    let (source, style) = if *agrandie {
        (
            props.grande,
            format!("transform-origin: {gauche:.2}% {haut:.2}%; transform: scale({GROSSISSEMENT});"),
        )
    } else {
        (props.image, format!("transform-origin: {gauche:.2}% {haut:.2}%;"))
    };

    html! {
        <div class="cadre-chrome">
            <div
                ref={zone_photo}
                class={classes!("photo-zoom", (*agrandie).then_some("photo-agrandie"))}
                onclick={au_clic}
                onmousemove={au_deplacement}
                onmouseleave={a_la_sortie}
            >
                <img src={source} alt={props.legende} width="1600" height="1000" loading="lazy" style={style} />
            </div>
        </div>
    }
}

// Le nombre d'éclats chromés quand le panneau « Cliquer sur l'écran » explose
const NOMBRE_ECLATS: u32 = 38;
// Après l'explosion, le panneau attend ce temps (en millisecondes) avant de pouvoir revenir,
// pour que l'explosion ait le temps de se finir
const DUREE_EXPLOSION: f64 = 1300.0;

#[derive(Properties, PartialEq)]
struct PhotoAvecFlecheProps {
    image: &'static str,
    grande: &'static str,
    legende: &'static str,
}

// La photo que l'on peut agrandir, avec à sa droite le panneau « Cliquer sur l'écran ».
// Dès que le visiteur clique sur la photo, le panneau explose en éclats chromés et disparaît.
// Il revient au prochain défilement de la page.
#[component]
fn PhotoAvecFleche(props: &PhotoAvecFlecheProps) -> Html {
    let eclatee = use_state(|| false);
    // Le moment de la dernière explosion
    let moment = use_mut_ref(|| 0.0_f64);

    let au_zoom = {
        let eclatee = eclatee.clone();
        let moment = moment.clone();
        Callback::from(move |_| {
            if !*eclatee {
                *moment.borrow_mut() = js_sys::Date::now();
                eclatee.set(true);
            }
        })
    };

    // Tant que le panneau a disparu, on surveille le défilement de la page pour le faire revenir
    {
        let eclatee = eclatee.clone();
        let moment = moment.clone();
        use_effect_with(*eclatee, move |&disparue| {
            let mut surveillance = None;
            if disparue {
                if let Some(fenetre) = web_sys::window() {
                    let ecoute = Closure::<dyn FnMut()>::new(move || {
                        if js_sys::Date::now() - *moment.borrow() > DUREE_EXPLOSION {
                            eclatee.set(false);
                        }
                    });
                    let _ = fenetre
                        .add_event_listener_with_callback("scroll", ecoute.as_ref().unchecked_ref());
                    surveillance = Some((fenetre, ecoute));
                }
            }
            move || {
                if let Some((fenetre, ecoute)) = surveillance {
                    let _ = fenetre.remove_event_listener_with_callback(
                        "scroll",
                        ecoute.as_ref().unchecked_ref(),
                    );
                }
            }
        });
    }

    // Les éclats : chacun part d'un endroit du panneau, dans sa propre direction.
    // Les nombres sont calculés à partir du numéro de l'éclat, pour être toujours les mêmes.
    let eclats = (0..NOMBRE_ECLATS).map(|numero| {
        let n = numero as f64;
        let depart_gauche = 6.0 + (n * 37.0) % 88.0;
        let depart_haut = 12.0 + (n * 53.0) % 76.0;
        let angle = (n * 360.0 / NOMBRE_ECLATS as f64 + (n * 17.0) % 23.0).to_radians();
        let distance = 50.0 + (n * 29.0) % 85.0;
        let taille = 8.0 + (n * 7.0) % 13.0;
        let tour = 180.0 + (n * 97.0) % 540.0;
        let retard = (n * 11.0) % 70.0;
        let style = format!(
            "--gauche: {depart_gauche:.0}%; --haut: {depart_haut:.0}%; --dx: {:.0}px; --dy: {:.0}px; --taille: {taille:.0}px; --tour: {tour:.0}deg; --retard: {retard:.0}ms;",
            angle.cos() * distance,
            angle.sin() * distance,
        );
        html! { <i class="fleche-eclat" style={style}></i> }
    });

    html! {
        <div class="photo-avec-fleche">
            <PhotoZoom image={props.image} grande={props.grande} legende={props.legende} au_zoom={au_zoom} />
            // Le panneau en forme d'os et de flèche, à droite de la photo :
            // il pointe vers elle et dit qu'elle s'agrandit d'un clic
            <span class={classes!("fleche-cliquer", (*eclatee).then_some("fleche-eclatee"))}>
                <img src="images/fleche-cliquer.webp" alt="Cliquer sur l'écran" width="600" height="209" loading="lazy" />
                { for eclats }
            </span>
        </div>
    }
}

#[derive(Properties, PartialEq)]
struct ChapitreProps {
    chapitre: &'static Chapitre,
}

// Une empreinte de patte de chien (quatre doigts et le coussinet), dessinée à la main
fn empreinte_de_patte(classe: &'static str) -> Html {
    html! {
        <svg class={classe} viewBox="0 0 100 100" aria-hidden="true" focusable="false">
            <path d="M50 50C62 50 77 63 77 76C77 86 69 91 60 89C55 88 53 85.5 50 85.5C47 85.5 45 88 40 89C31 91 23 86 23 76C23 63 38 50 50 50Z" />
            <ellipse cx="21" cy="45" rx="9" ry="12" transform="rotate(-24 21 45)" />
            <ellipse cx="38" cy="25" rx="9.5" ry="13" transform="rotate(-8 38 25)" />
            <ellipse cx="62" cy="25" rx="9.5" ry="13" transform="rotate(8 62 25)" />
            <ellipse cx="79" cy="45" rx="9" ry="12" transform="rotate(24 79 45)" />
        </svg>
    }
}

#[component]
fn ChapitreVue(props: &ChapitreProps) -> Html {
    let chapitre = props.chapitre;

    let encadre = match &chapitre.encadre {
        Some(encadre) => html! {
            <aside class="encadre">
                <p class="encadre-etiquette">{ encadre.etiquette }</p>
                <p>{ encadre.texte }</p>
            </aside>
        },
        None => html! {},
    };

    // La forme du cadre suit la taille de la photo
    let (largeur, hauteur) = chapitre.taille;
    let forme = format!("aspect-ratio: {largeur} / {hauteur};");
    let (largeur, hauteur) = (largeur.to_string(), hauteur.to_string());
    // Le texte lu à la place de la photo : la légende, ou le titre du chapitre s'il n'y a pas de légende
    let texte_de_la_photo = if chapitre.legende.is_empty() { chapitre.titre } else { chapitre.legende };

    html! {
        <article class="chapitre" id={format!("chapitre-{}", chapitre.numero)}>
            <p class="chapitre-repere">{ format!("Chapitre {} · {}", chapitre.numero, chapitre.etape) }</p>
            if chapitre.pattes_au_titre {
                // Le titre entre deux empreintes : la petite devant le titre, la grande en haut à droite
                <h2 class="titre-aux-pattes">
                    { empreinte_de_patte("patte-titre") }
                    { chapitre.titre }
                    { empreinte_de_patte("patte-grande") }
                </h2>
            } else {
                <h2>{ chapitre.titre }</h2>
            }
            // Un chapitre avec lecteur : le cadre chromé contient le lecteur vidéo et musique
            if chapitre.lecteur {
            <figure class="chapitre-photo">
                <crate::lecteur::LecteurMedia />
            </figure>
            }
            // Un chapitre avec carrousel : les photos défilent dans le cadre chromé
            else if !chapitre.carrousel.is_empty() {
            <figure class="chapitre-photo">
                <crate::carrousel::Carrousel photos={chapitre.carrousel} taille={chapitre.taille} pancarte={chapitre.pancarte} />
                if !chapitre.legende.is_empty() {
                    <figcaption>{ chapitre.legende }</figcaption>
                }
            </figure>
            }
            // Un chapitre sans photo (image vide) n'affiche ni cadre ni légende
            else if !chapitre.image.is_empty() {
            <figure class="chapitre-photo">
                // Le cadre chromé autour de la photo
                {
                    match chapitre.image_grande {
                        Some(grande) => html! {
                            <>
                                <PhotoAvecFleche image={chapitre.image} grande={grande} legende={chapitre.legende} />
                                <figcaption>{ chapitre.legende }</figcaption>
                            </>
                        },
                        None => html! {
                            <>
                                if chapitre.photo_a_venir {
                                    // La photo n'est pas encore là : le cadre reste, avec un fond flou
                                    // et les mots « Photo à venir » au milieu.
                                    <div class="cadre-chrome">
                                        <img src={chapitre.image} alt="Photo à venir" width={largeur.clone()} height={hauteur.clone()} style={forme.clone()} loading="lazy" />
                                        <span class="photo-a-venir">{ "Photo à venir" }</span>
                                    </div>
                                } else {
                                    <div class="cadre-chrome"><img src={chapitre.image} alt={texte_de_la_photo} width={largeur.clone()} height={hauteur.clone()} style={forme.clone()} loading="lazy" /></div>
                                }
                                // Pas de légende quand elle est vide
                                if !chapitre.legende.is_empty() {
                                    <figcaption>{ chapitre.legende }</figcaption>
                                }
                            </>
                        },
                    }
                }
            </figure>
            }
            { for chapitre.paragraphes.iter().map(|&paragraphe| html! { <p>{ paragraphe }</p> }) }
            { encadre }
        </article>
    }
}

#[component]
fn Comprendre() -> Html {
    html! {
        <section class="comprendre" id="comprendre">
            <div class="comprendre-int">
                <p class="surtitre">{ "Pour sensibiliser" }</p>
                <h2>{ "Comprendre la catégorie 2" }</h2>
                <p class="intro">
                    { "En France, la loi classe certains chiens en deux catégories. Eros appartient à la deuxième, celle des chiens de garde et de défense." }
                </p>
                <div class="comprendre-grille">
                    <div class="bloc">
                        <h3>{ "Quels chiens sont concernés ?" }</h3>
                        <p>{ CHIENS_CATEGORIE_2 }</p>
                        <h3>{ "Ce que la loi demande au maître" }</h3>
                        <dl class="obligations">
                            { for OBLIGATIONS.iter().map(|&(nom, detail)| html! {
                                <div class="obligation">
                                    <dt>{ nom }</dt>
                                    <dd>{ detail }</dd>
                                </div>
                            }) }
                        </dl>
                    </div>
                    <div class="bloc">
                        <h3>{ "L'évaluation comportementale" }</h3>
                        <p>{ "Un vétérinaire agréé observe le chien et le classe sur une échelle de 1 à 4. Eros a obtenu le niveau 1." }</p>
                        <ol class="echelle">
                            { for NIVEAUX.iter().map(|&(niveau, texte)| {
                                let est_eros = niveau == NIVEAU_EROS;
                                html! {
                                    <li class={classes!("niveau", est_eros.then_some("niveau-eros"))}>
                                        <span class="niveau-num">{ niveau }</span>
                                        <span class="niveau-texte">{ texte }</span>
                                        if est_eros {
                                            <span class="niveau-marque">{ "Eros" }</span>
                                        }
                                    </li>
                                }
                            }) }
                        </ol>
                    </div>
                </div>
                <div class="message">
                    <h3>{ "Ce que je voudrais que vous reteniez" }</h3>
                    <p>{ "La race ne dit pas tout d'un chien. Ce qu'il a vécu, son éducation et la façon dont on le traite comptent énormément. Eros a été maltraité, et il a quand même appris la confiance." }</p>
                    <p>{ "Si vous êtes témoin de maltraitance envers un animal, contactez la police, la gendarmerie ou une association de protection animale." }</p>
                </div>
                <p class="source">
                    { "Règles détaillées sur " }
                    <a href="https://www.service-public.gouv.fr/particuliers/vosdroits/F1839" target="_blank" rel="noopener">{ "service-public.gouv.fr" }</a>
                </p>
            </div>
        </section>
    }
}

#[component]
fn Nouvelles() -> Html {
    html! {
        <section class="nouvelles">
            <div class="nouvelles-int">
                <h2>{ "Les nouvelles d'Eros" }</h2>
                <p>{ "Bientôt ici : ses sorties, ses progrès et la suite de son histoire." }</p>
                <div class="galerie">
                    { for GALERIE.iter().map(|&(image, legende)| html! {
                        <figure class="galerie-photo">
                            // Le cadre chromé autour de la photo
<div class="cadre-chrome"><img src={image} alt={legende} width="900" height="1200" loading="lazy" /></div>
                            <figcaption>{ legende }</figcaption>
                        </figure>
                    }) }
                </div>
            </div>
        </section>
    }
}

#[component]
fn PiedDePage() -> Html {
    html! {
        <footer class="pied">
            <div class="pied-int">
                <p>{ "Le blog d'Eros, tenu par Bruno." }</p>
                <p class="pied-realise">
                    { "Site réalisé par Bruno · création de sites sur mesure à des prix attractifs · " }
                    <a href="https://rigal34.github.io/" target="_blank" rel="noopener">
                        { "Voir le profil du réalisateur" }
                        // Texte lu par les lecteurs d'écran (personnes aveugles ou malvoyantes), invisible à l'écran
                        <span class="lecteur-ecran">{ " : ouvre le portfolio de Bruno, créateur de sites web à Montpellier, dans un nouvel onglet" }</span>
                    </a>
                </p>
            </div>
        </footer>
    }
}
