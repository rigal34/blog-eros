// Le carrousel : des photos qui défilent l'une après l'autre dans le cadre chromé d'un chapitre.
// Elles passent seules toutes les quelques secondes. « Précédente » et « Suivante » les font passer à la main.
// Sous le cadre, les petites photos (les vignettes) montrent toutes les photos : celle qu'on regarde s'illumine,
// et un clic sur une vignette y va. Sur un téléphone, on peut aussi faire glisser les photos du doigt.
// Avec une pancarte, le carrousel est posé dans une scène au coucher du soleil : le lieu et le compteur
// sur la photo, Eros en ombre chinoise dans l'herbe en bas à gauche, et la pancarte (date, heure, nouvelles d'Eros)
// à droite de la scène (dedans, en bas à droite, quand l'écran est trop étroit).

use gloo_timers::callback::Timeout;
use yew::prelude::*;

use crate::histoire::Pancarte;

// Le temps que chaque photo reste à l'écran avant de laisser la place à la suivante (en millisecondes)
const DUREE_PAR_PHOTO: u32 = 5000;
// La distance, en pixels, que le doigt doit parcourir pour changer de photo
const GLISSEMENT_MINIMUM: i32 = 40;

#[derive(Properties, PartialEq)]
pub struct CarrouselProps {
    // Les photos : (fichier, texte lu à la place de la photo, heure de la photo)
    pub photos: &'static [(&'static str, &'static str, &'static str)],
    // La taille des photos en pixels (largeur, hauteur) : le cadre prend la même forme
    pub taille: (u32, u32),
    // La pancarte (date, lieu, nouvelles d'Eros) ; None = le carrousel seul, sans la scène
    #[prop_or_default]
    pub pancarte: Option<Pancarte>,
}

// Les petits dessins orange de la scène, tracés à la main (pas d'émojis)
fn dessin(nom: &str) -> Html {
    let trace = match nom {
        // le repère du lieu
        "lieu" => html! { <path d="M12 2.2a7 7 0 0 0-7 7c0 5.1 7 12.6 7 12.6s7-7.5 7-12.6a7 7 0 0 0-7-7zm0 9.6a2.6 2.6 0 1 1 0-5.2 2.6 2.6 0 0 1 0 5.2z" /> },
        // le calendrier
        "date" => html! { <path d="M7 2.5h2v2h6v-2h2v2h2.2c1 0 1.8.8 1.8 1.8v13.4c0 1-.8 1.8-1.8 1.8H4.8c-1 0-1.8-.8-1.8-1.8V6.3c0-1 .8-1.8 1.8-1.8H7v-2zM5 9.5v10h14v-10H5zm2 2h3v3H7v-3zm5 0h3v3h-3v-3z" /> },
        // l'horloge
        "heure" => html! { <path d="M12 2.5a9.5 9.5 0 1 0 0 19 9.5 9.5 0 0 0 0-19zm0 2a7.5 7.5 0 1 1 0 15 7.5 7.5 0 0 1 0-15zM11 7v5.6l4.2 2.5 1-1.7-3.2-1.9V7h-2z" /> },
        // la patte
        _ => html! { <path d="M12 12.2c2.6 0 5.6 3.3 5.6 5.8 0 1.8-1.4 2.6-3 2.6-1.1 0-1.7-.5-2.6-.5s-1.5.5-2.6.5c-1.6 0-3-.8-3-2.6 0-2.5 3-5.8 5.6-5.8zM6.1 7.6c1.2-.3 2.5.8 2.9 2.4.4 1.6-.2 3.1-1.4 3.4-1.2.3-2.5-.8-2.9-2.4-.4-1.6.2-3.1 1.4-3.4zm11.8 0c1.2.3 1.8 1.8 1.4 3.4-.4 1.6-1.7 2.7-2.9 2.4-1.2-.3-1.8-1.8-1.4-3.4.4-1.6 1.7-2.7 2.9-2.4zM9.6 2.9c1.3 0 2.2 1.5 2.2 3.3s-1 3.3-2.2 3.3-2.2-1.5-2.2-3.3 1-3.3 2.2-3.3zm4.8 0c1.3 0 2.2 1.5 2.2 3.3s-1 3.3-2.2 3.3-2.2-1.5-2.2-3.3 1-3.3 2.2-3.3z" /> },
    };
    html! {
        <svg class="scene-dessin" viewBox="0 0 24 24" width="18" height="18" aria-hidden="true" focusable="false">{ trace }</svg>
    }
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

    let pancarte = props.pancarte;
    // L'heure de la photo montrée (la pancarte la suit quand les photos défilent)
    let heure = photos.get(*rang).map(|p| p.2).unwrap_or("");

    html! {
        <div class={classes!("carrousel", pancarte.is_some().then_some("carrousel-scene"))} role="region" aria-roledescription="carrousel" aria-label="Photos de la balade">
            <div class="cadre-chrome">
                <div class="carrousel-fenetre" style={forme} ontouchstart={doigt_pose} ontouchend={doigt_leve}>
                    if let Some(p) = pancarte {
                        // Sur la photo : le lieu en haut à gauche, le compteur en haut à droite
                        <span class="carrousel-etiquette carrousel-lieu">{ dessin("lieu") }{ p.lieu }</span>
                        <span class="carrousel-etiquette carrousel-compteur" aria-live="polite">{ format!("{} / {}", *rang + 1, nombre) }</span>
                    }
                    // Les photos sont posées côte à côte ; la bande glisse pour montrer celle qui est choisie
                    <div class="carrousel-bande" style={decalage}>
                        { for photos.iter().enumerate().map(|(i, &(image, texte, _))| {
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
                        { for photos.iter().enumerate().map(|(i, &(image, _, _))| {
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
            if let Some(p) = pancarte {
                // Le bas de la scène : Eros en ombre chinoise dans l'herbe, et la pancarte à droite
                <div class="scene-bas">
                    <img class="scene-ombre" src="images/eros-ombre-chinoise.svg?v=3" alt="" aria-hidden="true" draggable="false" />
                </div>
                // La pancarte : à droite de la scène sur un grand écran, en bas à droite dedans sinon
                <dl class="scene-pancarte">
                    <div>{ dessin("date") }<dt>{ "Date :" }</dt><dd>{ p.date }</dd></div>
                    <div>{ dessin("heure") }<dt>{ "Heure :" }</dt><dd>{ heure }</dd></div>
                    <div>{ dessin("patte") }<dt>{ "Eros :" }</dt><dd>{ p.eros }</dd></div>
                </dl>
            }
        </div>
    }
}
