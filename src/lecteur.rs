// Le lecteur vidéo et musique du chapitre 1.
// Ce qu'il montre est choisi par Bruno dans Ma Valise (page « Blog d'Eros ») : une vidéo ou une musique
// rangée dans la valise, ou un lien (YouTube, Vimeo, Dailymotion, ou un lien vers un fichier).
// Le blog le demande à son serveur, à l'adresse lecteur/choix. Le visiteur peut seulement lire, mettre en pause ou arrêter.

use wasm_bindgen::prelude::*;
use wasm_bindgen::JsCast;
use wasm_bindgen_futures::JsFuture;
use web_sys::{HtmlIFrameElement, HtmlMediaElement, Url};
use yew::prelude::*;

#[derive(Clone, PartialEq)]
enum Media {
    // En attendant la réponse du serveur
    Chargement,
    // Rien de choisi : le cadre affiche « Vidéo à venir »
    Rien,
    // Lu directement par le navigateur : un fichier de la valise, ou un lien vers un fichier
    Direct { adresse: String, titre: String },
    // Une vidéo d'un site (YouTube, Vimeo, Dailymotion), montrée dans le lecteur de ce site
    Site { adresse: String, site: &'static str },
}

// Un identifiant de vidéo n'a que des lettres, des chiffres, des tirets et des soulignés
fn identifiant_correct(id: &str) -> bool {
    !id.is_empty()
        && id.len() <= 64
        && id.chars().all(|c| c.is_ascii_alphanumeric() || c == '-' || c == '_')
}

// Reconnaît un lien de YouTube, Vimeo ou Dailymotion, et donne l'adresse du lecteur de ce site
// (il démarre dès qu'il apparaît, c'est-à-dire quand le visiteur appuie sur Lire)
fn lecteur_du_site(lien: &Url) -> Option<(String, &'static str)> {
    let hote = lien.hostname().to_lowercase();
    let hote = hote.trim_start_matches("www.").trim_start_matches("m.");
    let morceaux: Vec<String> = lien
        .pathname()
        .split('/')
        .filter(|morceau| !morceau.is_empty())
        .map(String::from)
        .collect();
    let premier = morceaux.first().map(String::as_str);
    let (id, site) = match hote {
        "youtube.com" | "music.youtube.com" | "youtube-nocookie.com" => {
            let id = match premier {
                Some("watch") => lien.search_params().get("v")?,
                Some("shorts") | Some("embed") | Some("live") => morceaux.get(1)?.clone(),
                _ => return None,
            };
            (id, "YouTube")
        }
        "youtu.be" => (morceaux.first()?.clone(), "YouTube"),
        "vimeo.com" | "player.vimeo.com" => {
            let id = morceaux.iter().find(|m| m.chars().all(|c| c.is_ascii_digit()))?.clone();
            (id, "Vimeo")
        }
        "dailymotion.com" => {
            let position = morceaux.iter().position(|m| m == "video")?;
            let id = morceaux.get(position + 1)?.split('_').next()?.to_string();
            (id, "Dailymotion")
        }
        "dai.ly" => (morceaux.first()?.clone(), "Dailymotion"),
        _ => return None,
    };
    if !identifiant_correct(&id) {
        return None;
    }
    let adresse = match site {
        "YouTube" => format!("https://www.youtube-nocookie.com/embed/{id}?autoplay=1&enablejsapi=1&rel=0&playsinline=1"),
        "Vimeo" => format!("https://player.vimeo.com/video/{id}?autoplay=1"),
        _ => format!("https://www.dailymotion.com/embed/video/{id}?autoplay=1&api=postMessage"),
    };
    Some((adresse, site))
}

// Le titre d'un lien vers un fichier : le nom du fichier au bout du lien, sans son extension
fn titre_du_lien(lien: &Url) -> String {
    let dernier = lien.pathname().rsplit('/').next().unwrap_or_default().to_string();
    let dernier = js_sys::decode_uri_component(&dernier).map(String::from).unwrap_or(dernier);
    match dernier.rsplit_once('.') {
        Some((titre, _)) if !titre.is_empty() => titre.to_string(),
        _ => dernier,
    }
}

// Lit un champ texte de la réponse du serveur
fn champ(objet: &JsValue, nom: &str) -> String {
    js_sys::Reflect::get(objet, &JsValue::from_str(nom))
        .ok()
        .and_then(|v| v.as_string())
        .unwrap_or_default()
}

// Ce que le serveur dit de mettre dans le lecteur
fn media_choisi(reponse: &JsValue) -> Media {
    match champ(reponse, "sorte").as_str() {
        "fichier" => {
            let adresse = champ(reponse, "adresse");
            // Seulement une adresse du blog lui-même (lecteur/fichier…)
            if !adresse.starts_with("lecteur/") {
                return Media::Rien;
            }
            Media::Direct { adresse, titre: champ(reponse, "titre") }
        }
        "lien" => {
            let texte = champ(reponse, "adresse");
            match Url::new(&texte) {
                Ok(lien) if lien.protocol() == "https:" || lien.protocol() == "http:" => match lecteur_du_site(&lien) {
                    Some((adresse, site)) => Media::Site { adresse, site },
                    None => Media::Direct { adresse: lien.href(), titre: titre_du_lien(&lien) },
                },
                _ => Media::Rien,
            }
        }
        _ => Media::Rien,
    }
}

// Demande au serveur du blog ce que le lecteur doit montrer
async fn demander_le_choix() -> Media {
    let Some(fenetre) = web_sys::window() else { return Media::Rien };
    let Ok(reponse) = JsFuture::from(fenetre.fetch_with_str("lecteur/choix")).await else { return Media::Rien };
    let Ok(reponse) = reponse.dyn_into::<web_sys::Response>() else { return Media::Rien };
    if !reponse.ok() {
        return Media::Rien;
    }
    let Ok(promesse) = reponse.json() else { return Media::Rien };
    match JsFuture::from(promesse).await {
        Ok(donnees) => media_choisi(&donnees),
        Err(_) => Media::Rien,
    }
}

// Lance la lecture d'un fichier ; si le navigateur refuse, le gros bouton ▶ reste affiché
fn lancer(video: &NodeRef) {
    if let Some(video) = video.cast::<HtmlMediaElement>() {
        if let Ok(promesse) = video.play() {
            let refus = Closure::once(move |_: JsValue| {});
            let _ = promesse.catch(&refus);
            refus.forget();
        }
    }
}

// Envoie un ordre (lire, pause) au lecteur d'un site : YouTube, Vimeo et Dailymotion écoutent ces messages
fn ordre_au_site(cadre: &NodeRef, site: &str, lire: bool) {
    let Some(cadre) = cadre.cast::<HtmlIFrameElement>() else { return };
    let Some(fenetre) = cadre.content_window() else { return };
    let (message, origine) = match (site, lire) {
        ("YouTube", true) => (r#"{"event":"command","func":"playVideo","args":""}"#, "https://www.youtube-nocookie.com"),
        ("YouTube", false) => (r#"{"event":"command","func":"pauseVideo","args":""}"#, "https://www.youtube-nocookie.com"),
        ("Vimeo", true) => (r#"{"method":"play"}"#, "https://player.vimeo.com"),
        ("Vimeo", false) => (r#"{"method":"pause"}"#, "https://player.vimeo.com"),
        (_, true) => ("play", "https://www.dailymotion.com"),
        (_, false) => ("pause", "https://www.dailymotion.com"),
    };
    let _ = fenetre.post_message(&JsValue::from_str(message), origine);
}

#[component]
pub fn LecteurMedia() -> Html {
    let media = use_state(|| Media::Chargement);
    let en_lecture = use_state(|| false);
    // Le lecteur d'un site n'apparaît qu'au premier appui sur Lire ; « Arrêter » le retire
    let site_lance = use_state(|| false);
    // true quand le fichier n'a que du son (une musique) : l'écran affiche alors son titre
    let son_seul = use_state(|| false);
    let illisible = use_state(|| false);
    let video = use_node_ref();
    let cadre = use_node_ref();

    // À l'ouverture du blog : ce que Bruno a choisi dans la valise
    {
        let media = media.clone();
        use_effect_with((), move |_| {
            wasm_bindgen_futures::spawn_local(async move {
                media.set(demander_le_choix().await);
            });
        });
    }

    let lire = {
        let media = media.clone();
        let video = video.clone();
        let cadre = cadre.clone();
        let site_lance = site_lance.clone();
        Callback::from(move |_: MouseEvent| match &*media {
            Media::Direct { .. } => lancer(&video),
            Media::Site { site, .. } => {
                if *site_lance {
                    ordre_au_site(&cadre, site, true);
                } else {
                    site_lance.set(true);
                }
            }
            _ => {}
        })
    };

    let pause = {
        let media = media.clone();
        let video = video.clone();
        let cadre = cadre.clone();
        let site_lance = site_lance.clone();
        Callback::from(move |_: MouseEvent| match &*media {
            Media::Direct { .. } => {
                if let Some(video) = video.cast::<HtmlMediaElement>() {
                    let _ = video.pause();
                }
            }
            Media::Site { site, .. } if *site_lance => ordre_au_site(&cadre, site, false),
            _ => {}
        })
    };

    let arreter = {
        let media = media.clone();
        let video = video.clone();
        let site_lance = site_lance.clone();
        let en_lecture = en_lecture.clone();
        Callback::from(move |_: MouseEvent| match &*media {
            Media::Direct { .. } => {
                if let Some(video) = video.cast::<HtmlMediaElement>() {
                    let _ = video.pause();
                    video.set_current_time(0.0);
                }
                en_lecture.set(false);
            }
            Media::Site { .. } => site_lance.set(false),
            _ => {}
        })
    };

    // Un clic sur l'écran : la vidéo passe en plein écran, avec les commandes du navigateur (lecture, pause, volume…)
    // pour s'en servir là-bas ; en sortant du plein écran (Échap ou le bouton du navigateur), elles disparaissent.
    let plein_ecran = {
        let video = video.clone();
        Callback::from(move |_: MouseEvent| {
            let Some(element) = video.cast::<web_sys::HtmlVideoElement>() else { return };
            element.set_controls(true);
            let _ = element.set_attribute("controlslist", "nodownload");
            if element.request_fullscreen().is_err() {
                // L'iPhone n'a que son propre plein écran pour les vidéos
                if let Ok(f) = js_sys::Reflect::get(&element, &JsValue::from_str("webkitEnterFullscreen")) {
                    if let Some(f) = f.dyn_ref::<js_sys::Function>() {
                        let _ = f.call0(&element);
                    }
                }
            }
        })
    };
    // En sortant du plein écran, la vidéo reprend sa place dans le cadre, sans les commandes du navigateur
    {
        let video = video.clone();
        use_effect_with((), move |_| {
            let document = web_sys::window().and_then(|w| w.document());
            let sortie = Closure::<dyn FnMut()>::new(move || {
                let dehors = web_sys::window().and_then(|w| w.document()).map(|d| d.fullscreen_element().is_none()).unwrap_or(true);
                if dehors {
                    if let Some(element) = video.cast::<web_sys::HtmlVideoElement>() {
                        element.set_controls(false);
                    }
                }
            });
            if let Some(d) = &document {
                let _ = d.add_event_listener_with_callback("fullscreenchange", sortie.as_ref().unchecked_ref());
            }
            move || {
                if let Some(d) = &document {
                    let _ = d.remove_event_listener_with_callback("fullscreenchange", sortie.as_ref().unchecked_ref());
                }
            }
        });
    }

    let quand_ca_joue = {
        let en_lecture = en_lecture.clone();
        Callback::from(move |_: Event| en_lecture.set(true))
    };
    let quand_ca_s_arrete = {
        let en_lecture = en_lecture.clone();
        Callback::from(move |_: Event| en_lecture.set(false))
    };
    let quand_c_est_charge = {
        let son_seul = son_seul.clone();
        Callback::from(move |evenement: Event| {
            let video: web_sys::HtmlVideoElement = evenement.target_unchecked_into();
            son_seul.set(video.video_width() == 0);
        })
    };
    let quand_ca_echoue = {
        let illisible = illisible.clone();
        let en_lecture = en_lecture.clone();
        Callback::from(move |_: Event| {
            en_lecture.set(false);
            illisible.set(true);
        })
    };

    let ecran = match &*media {
        Media::Direct { .. } if *illisible => html! {},
        Media::Direct { adresse, .. } => html! {
            <video
                ref={video.clone()}
                class={classes!((*son_seul).then_some("media-son-seul"))}
                src={adresse.clone()}
                playsinline=true
                preload="metadata"
                onplay={quand_ca_joue}
                onpause={quand_ca_s_arrete.clone()}
                onended={quand_ca_s_arrete}
                onloadedmetadata={quand_c_est_charge}
                onerror={quand_ca_echoue}
                onclick={plein_ecran}
                title="Plein écran"
            />
        },
        Media::Site { adresse, site } if *site_lance => html! {
            <iframe
                ref={cadre.clone()}
                src={adresse.clone()}
                title={format!("Vidéo {site}")}
                allow="autoplay; encrypted-media; fullscreen; picture-in-picture"
                allowfullscreen=true
                referrerpolicy="strict-origin-when-cross-origin"
            />
        },
        _ => html! {},
    };

    // Le gros bouton ▶ au milieu de l'écran : avant la lecture, et en pause
    let montrer_gros_bouton = match &*media {
        Media::Direct { .. } => !*en_lecture && !*illisible,
        Media::Site { .. } => !*site_lance,
        _ => false,
    };
    let gros_bouton = if montrer_gros_bouton {
        html! {
            <button type="button" class="media-jouer" onclick={lire.clone()} aria-label="Lire">
                <svg viewBox="0 0 24 24" aria-hidden="true"><path d="M8 5.5v13l11-6.5z" /></svg>
            </button>
        }
    } else {
        html! {}
    };

    let mots_sur_l_ecran = match &*media {
        Media::Rien => html! { <p class="media-a-venir">{ "Vidéo à venir" }</p> },
        Media::Direct { .. } if *illisible => html! { <p class="media-a-venir">{ "Lecture impossible pour le moment" }</p> },
        Media::Direct { titre, .. } if *son_seul && !titre.is_empty() => html! { <p class="media-consigne media-son">{ format!("♪ {titre}") }</p> },
        _ => html! {},
    };

    // Les boutons ne servent à rien tant qu'il n'y a rien à lire
    let inactif = matches!(*media, Media::Rien | Media::Chargement) || (matches!(*media, Media::Direct { .. }) && *illisible);

    html! {
        <div class="media">
            // Le cadre chromé, le même que celui des photos, avec l'écran à l'intérieur
            <div class="cadre-chrome">
                <div class="media-ecran">
                    { ecran }
                    { mots_sur_l_ecran }
                    { gros_bouton }
                </div>
            </div>
            <div class="media-commandes">
                <button type="button" class="media-bouton" onclick={lire} disabled={inactif}>{ "\u{25b6}\u{fe0e} Lire" }</button>
                <button type="button" class="media-bouton media-bouton-second" onclick={pause} disabled={inactif}>{ "\u{275a}\u{275a} Pause" }</button>
                <button type="button" class="media-bouton media-bouton-second" onclick={arreter} disabled={inactif}>{ "\u{25a0}\u{fe0e} Arrêter" }</button>
            </div>
        </div>
    }
}
