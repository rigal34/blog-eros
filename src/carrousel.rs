// Le carrousel : des photos qui défilent l'une après l'autre dans le cadre chromé d'un chapitre.
// Elles passent seules toutes les quelques secondes. « Précédente » et « Suivante » les font passer à la main.
// Sous le cadre, les petites photos (les vignettes) montrent toutes les photos : celle qu'on regarde s'illumine,
// et un clic sur une vignette y va. Sur un téléphone, on peut aussi faire glisser les photos du doigt.

use gloo_timers::callback::Timeout;
use yew::prelude::*;

// Le temps que chaque photo reste à l'écran avant de laisser la place à la suivante (en millisecondes)
const DUREE_PAR_PHOTO: u32 = 5000;
// La distance, en pixels, que le doigt doit parcourir pour changer de photo
const GLISSEMENT_MINIMUM: i32 = 40;

#[derive(Properties, PartialEq)]
pub struct CarrouselProps {
    // Les photos : (fichier, texte lu à la place de la photo)
    pub photos: &'static [(&'static str, &'static str)],
    // La taille des photos en pixels (largeur, hauteur) : le cadre prend la même forme
    pub taille: (u32, u32),
}

// true si le visiteur a demandé moins d'animations à son appareil : les photos ne passent plus seules
fn moins_d_animations() -> bool {
    web_sys::window()
        .and_then(|f| f.match_media("(prefers-reduced-motion: reduce)").ok().flatten())
        .map(|m| m.matches())
        .unwrap_or(false)
}

#[component]
pub fn Carrousel(props: &CarrouselProps) -> Html {
    let photos = props.photos;
    let nombre = photos.len();
    // La photo montrée (0 = la première)
    let rang = use_state(|| 0_usize);
    // true dès que la première photo est arrivée : on fait alors venir les suivantes
    let premiere_arrivee = use_state(|| false);
    // Où le doigt s'est posé sur la photo
    let depart_du_doigt = use_mut_ref(|| None::<i32>);

    // Les photos passent seules : à chaque changement de photo, le minuteur repart de zéro
    // (après un clic sur « Suivante », la photo reste donc entière à l'écran)
    {
        let rang = rang.clone();
        let immobile = nombre < 2 || moins_d_animations();
        use_effect_with((*rang, immobile), move |&(actuel, immobile)| {
            let minuteur = (!immobile).then(|| Timeout::new(DUREE_PAR_PHOTO, move || rang.set((actuel + 1) % nombre)));
            // Quand la photo change, l'ancien minuteur est jeté
            move || drop(minuteur)
        });
    }

    let aller_a = {
        let rang = rang.clone();
        move |nouveau: usize| rang.set(nouveau % nombre.max(1))
    };
    let precedente = {
        let aller_a = aller_a.clone();
        let actuel = *rang;
        Callback::from(move |_: MouseEvent| aller_a(actuel + nombre - 1))
    };
    let suivante = {
        let aller_a = aller_a.clone();
        let actuel = *rang;
        Callback::from(move |_: MouseEvent| aller_a(actuel + 1))
    };

    // Le glissement du doigt : vers la gauche, la photo suivante ; vers la droite, la précédente
    let doigt_pose = {
        let depart = depart_du_doigt.clone();
        Callback::from(move |e: TouchEvent| {
            *depart.borrow_mut() = e.touches().get(0).map(|t| t.client_x());
        })
    };
    let doigt_leve = {
        let depart = depart_du_doigt.clone();
        let aller_a = aller_a.clone();
        let actuel = *rang;
        Callback::from(move |e: TouchEvent| {
            let Some(x_depart) = depart.borrow_mut().take() else { return };
            let Some(doigt) = e.changed_touches().get(0) else { return };
            let distance = doigt.client_x() - x_depart;
            if distance <= -GLISSEMENT_MINIMUM {
                aller_a(actuel + 1);
            } else if distance >= GLISSEMENT_MINIMUM {
                aller_a(actuel + nombre - 1);
            }
        })
    };

    let premiere_chargee = {
        let premiere_arrivee = premiere_arrivee.clone();
        Callback::from(move |_: Event| premiere_arrivee.set(true))
    };

    let (largeur, hauteur) = props.taille;
    let forme = format!("aspect-ratio: {largeur} / {hauteur};");
    let decalage = format!("transform: translateX(-{}%);", *rang * 100);

    html! {
        <div class="carrousel" role="region" aria-roledescription="carrousel" aria-label="Photos de la balade">
            <div class="cadre-chrome">
                <div class="carrousel-fenetre" style={forme} ontouchstart={doigt_pose} ontouchend={doigt_leve}>
                    // Les photos sont posées côte à côte ; la bande glisse pour montrer celle qui est choisie
                    <div class="carrousel-bande" style={decalage}>
                        { for photos.iter().enumerate().map(|(i, &(image, texte))| {
                            // La première se charge quand le visiteur approche du chapitre, les suivantes juste après elle
                            let chargement = if i > 0 && *premiere_arrivee { "eager" } else { "lazy" };
                            let cachee = (i != *rang).to_string();
                            html! {
                                <img
                                    src={image}
                                    alt={texte}
                                    width={largeur.to_string()}
                                    height={hauteur.to_string()}
                                    loading={chargement}
                                    draggable="false"
                                    aria-hidden={cachee}
                                    onload={(i == 0).then(|| premiere_chargee.clone())}
                                />
                            }
                        }) }
                    </div>
                </div>
            </div>
            if nombre > 1 {
                <div class="carrousel-commandes">
                    <button type="button" class="media-bouton media-bouton-second" onclick={precedente}>{ "Précédente" }</button>
                    // Les vignettes : une petite photo par photo du carrousel, celle qu'on regarde est illuminée
                    <div class="carrousel-vignettes">
                        { for photos.iter().enumerate().map(|(i, &(image, _))| {
                            let aller_a = aller_a.clone();
                            let choisie = i == *rang;
                            html! {
                                <button
                                    type="button"
                                    class={classes!("carrousel-vignette", choisie.then_some("carrousel-vignette-choisie"))}
                                    aria-label={format!("Photo {} sur {}", i + 1, nombre)}
                                    aria-current={choisie.then_some("true")}
                                    onclick={Callback::from(move |_: MouseEvent| aller_a(i))}
                                >
                                    <img src={image} alt="" width={largeur.to_string()} height={hauteur.to_string()} loading="lazy" draggable="false" />
                                </button>
                            }
                        }) }
                    </div>
                    <button type="button" class="media-bouton media-bouton-second" onclick={suivante}>{ "Suivante" }</button>
                </div>
            }
        </div>
    }
}
