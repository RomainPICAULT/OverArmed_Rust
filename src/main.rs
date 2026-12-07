// ============================================================
//  ARMURERIE - un "Overcooked" chez le forgeron  (version 4)
//  3 niveaux : livrer des épées (et, dès le niveau 2, des pistolets
//  coulés dans un moule) au client avant la fin du temps.
//  Une boutique permet d'acheter des skins avec l'or gagné.
//  Entre deux niveaux, on choisit 1 amélioration parmi 3
//  (style roguelike). Les améliorations restent jusqu'à la fin.
//  Aucune image : tout est dessiné avec des formes simples.
// ============================================================
//
//  ORGANISATION DU CODE EN TROIS FICHIERS
//
//    src/logique.rs   -> DANS LE COURS : toutes les règles du jeu
//                        (postes, recettes, joueur, niveaux, améliorations,
//                        boutique). N'utilise aucune bibliothèque externe.
//
//    src/affichage.rs -> HORS COURS : le dessin avec macroquad
//                        (formes, couleurs, texte, particules, souris).
//
//    src/main.rs      -> HORS COURS (ce fichier) : le "point d'entrée".
//                        Il ouvre la fenêtre, lit le clavier, fait tourner
//                        la boucle de jeu et écrit le fichier de sauvegarde.
//
//  Le principe : main.rs lit le clavier et range les touches dans une
//  structure `Entrees` (définie dans logique.rs). La logique fait évoluer le
//  jeu à partir de ces entrées, puis affichage.rs dessine le résultat.
//
//      clavier ──> main.rs ──Entrees──> logique.rs ──Jeu──> affichage.rs ──> écran
//
// ============================================================

// ------------------------------------------------------------
// [HORS COURS] Les modules : `mod`
// ------------------------------------------------------------
// `mod logique;` dit au compilateur : "il existe un module nommé logique,
// son code est dans le fichier src/logique.rs". Chaque fichier devient ainsi
// une boîte séparée. Par défaut, ce qui est dans un module est PRIVÉ : seuls
// les éléments marqués `pub` (chapitre 7, visibilité) sont utilisables depuis
// les autres fichiers, en écrivant par exemple `logique::Jeu` ou
// `affichage::dessiner(...)`.
mod affichage;
mod logique;

use logique::{Entrees, Hasard, Jeu, Profil};
// [HORS COURS] Le "prélude" de macroquad : importe d'un coup les fonctions
// les plus courantes (is_key_pressed, KeyCode, Conf, Camera2D...).
use macroquad::prelude::*;

const FICHIER_SAUVEGARDE: &str = "armurerie_sauvegarde.txt";

// ============================================================
//  Sauvegarde du profil (or en banque + skins)
// ============================================================
// La conversion profil <-> texte est faite dans logique.rs (Profil::depuis_texte
// et Profil::vers_texte). Ici on ne fait que lire / écrire le fichier.
//
// std::fs::read_to_string(chemin) (vu au chapitre 6) lit tout un fichier dans
// une String. Elle renvoie un Result : Err si le fichier n'existe pas encore
// (premier lancement), auquel cas on part d'un profil neuf.
//
// [HORS COURS] std::fs::write(chemin, texte) fait l'inverse : elle crée (ou
// remplace) le fichier avec ce texte. Elle renvoie aussi un Result.
// `let _ = ...;` signifie "j'ignore volontairement le résultat" : si l'écriture
// échoue (disque plein, dossier protégé...), le jeu ne plante pas, on perd
// simplement la sauvegarde.

fn charger_profil() -> Profil {
    match std::fs::read_to_string(FICHIER_SAUVEGARDE) {
        Ok(texte) => Profil::depuis_texte(&texte),
        Err(_) => Profil::neuf(),
    }
}

fn sauvegarder_profil(profil: &Profil) {
    let _ = std::fs::write(FICHIER_SAUVEGARDE, profil.vers_texte());
}

// ============================================================
//  Lecture du clavier et de la souris
// ============================================================
// [HORS COURS] macroquad propose deux façons de lire une touche :
//   is_key_down(touche)    -> vrai TANT QUE la touche est enfoncée
//                             (utile pour marcher ou maintenir E).
//   is_key_pressed(touche) -> vrai seulement pendant L'IMAGE où la touche
//                             vient d'être enfoncée (utile pour une action
//                             unique : prendre un objet, valider un menu).
//                             Sinon, une pression d'un dixième de seconde
//                             déclencherait l'action 6 fois (à 60 images/s).
// `KeyCode` est une énumération de macroquad qui contient toutes les touches
// (KeyCode::Space, KeyCode::A, KeyCode::Left...). macroquad nomme les touches
// selon leur position sur un clavier QWERTY : sur un clavier AZERTY, la touche
// marquée "Z" est vue comme KeyCode::W et "Q" comme KeyCode::A. C'est pour
// cela qu'on accepte Z ET W, Q ET A : le jeu marche sur les deux claviers.
//
// is_mouse_button_pressed(MouseButton::Left) -> vrai à l'image du clic gauche.

fn lire_entrees(jeu: &Jeu) -> Entrees {
    let gauche = KeyCode::Left;
    let droite = KeyCode::Right;
    let haut = KeyCode::Up;
    let bas = KeyCode::Down;

    let chiffre = if is_key_pressed(KeyCode::Key1) {
        Some(0)
    } else if is_key_pressed(KeyCode::Key2) {
        Some(1)
    } else if is_key_pressed(KeyCode::Key3) {
        Some(2)
    } else {
        None
    };

    let clic = if is_mouse_button_pressed(MouseButton::Left) {
        affichage::carte_sous_souris(jeu)
    } else {
        None
    };

    Entrees {
        // Flèches + ZQSD (AZERTY) + WASD (QWERTY)
        gauche: is_key_down(gauche) || is_key_down(KeyCode::Q) || is_key_down(KeyCode::A),
        droite: is_key_down(droite) || is_key_down(KeyCode::D),
        haut: is_key_down(haut) || is_key_down(KeyCode::Z) || is_key_down(KeyCode::W),
        bas: is_key_down(bas) || is_key_down(KeyCode::S),
        appui_gauche: is_key_pressed(gauche) || is_key_pressed(KeyCode::Q) || is_key_pressed(KeyCode::A),
        appui_droite: is_key_pressed(droite) || is_key_pressed(KeyCode::D),
        appui_haut: is_key_pressed(haut) || is_key_pressed(KeyCode::Z) || is_key_pressed(KeyCode::W),
        appui_bas: is_key_pressed(bas) || is_key_pressed(KeyCode::S),
        espace: is_key_pressed(KeyCode::Space),
        entree: is_key_pressed(KeyCode::Enter),
        echap: is_key_pressed(KeyCode::Escape),
        f: is_key_pressed(KeyCode::F),
        r: is_key_pressed(KeyCode::R),
        b: is_key_pressed(KeyCode::B),
        e_maintenu: is_key_down(KeyCode::E),
        chiffre,
        clic,
    }
}

// ============================================================
//  Configuration de la fenêtre
// ============================================================
// [HORS COURS] `Conf` est une structure de macroquad qui décrit la fenêtre
// à ouvrir. Elle a beaucoup de champs ; on ne remplit que ceux qui nous
// intéressent. La dernière ligne `..Default::default()` signifie : "pour tous
// les autres champs, prends les valeurs par défaut". `Default` est un trait
// (chapitre 8) que macroquad implémente pour Conf ; `..autre_valeur` à la
// fin d'une structure copie les champs non précisés depuis `autre_valeur`.

fn configuration() -> Conf {
    Conf {
        window_title: String::from("Armurerie"),
        window_width: 960,
        window_height: 666,
        window_resizable: true,
        fullscreen: true, // le jeu démarre en plein écran (F11 pour basculer)
        ..Default::default()
    }
}

// ============================================================
//  Point d'entrée et boucle de jeu
// ============================================================
// [HORS COURS] `#[macroquad::main(configuration)]` est une "macro attribut".
// Elle réécrit notre fonction main à la compilation : le vrai `main` généré
// appelle `configuration()`, ouvre la fenêtre, prépare la carte graphique,
// puis lance NOTRE code ci-dessous.
//
// [HORS COURS] `async fn` et `.await` : une fonction `async` peut se mettre
// en pause et reprendre plus tard. macroquad s'en sert pour une seule chose :
// `next_frame().await` met notre boucle en pause le temps d'afficher l'image
// à l'écran et de lire les nouveaux événements (clavier, souris, fenêtre),
// puis reprend au tour de boucle suivant. Sans cela, on ne verrait jamais
// rien s'afficher. On peut donc lire `next_frame().await` comme
// "montre l'image et attends la suivante".
//
// La boucle de jeu, répétée ~60 fois par seconde :
//   1. lire les entrées (clavier / souris)
//   2. mettre à jour le jeu (logique.rs)
//   3. dessiner (affichage.rs)
//   4. next_frame().await

#[macroquad::main(configuration)]
async fn main() {
    // [HORS COURS] macroquad::miniquad::date::now() renvoie l'heure actuelle
    // en secondes (f64). On s'en sert comme "graine" :
    //   - srand(...) initialise le hasard de macroquad (particules) ;
    //   - Hasard::new(...) initialise notre propre générateur (logique.rs).
    // Sans graine différente, les tirages seraient identiques à chaque partie.
    let graine = macroquad::miniquad::date::now() as u64;
    macroquad::rand::srand(graine);

    let mut jeu = Jeu::new(charger_profil(), Hasard::new(graine));
    let mut effets = affichage::Effets::new();
    let mut plein_ecran = true;

    loop {
        // F11 : basculer entre plein écran et fenêtre.
        // [HORS COURS] set_fullscreen(bool) passe la fenêtre en plein écran
        // ou non ; request_new_screen_size(l, h) redonne une taille à la
        // fenêtre quand on sort du plein écran.
        if is_key_pressed(KeyCode::F11) {
            plein_ecran = !plein_ecran;
            set_fullscreen(plein_ecran);
            if !plein_ecran {
                request_new_screen_size(affichage::LARGEUR_ECRAN, affichage::HAUTEUR_ECRAN);
            }
        }

        // [HORS COURS] La caméra 2D.
        // Tout le jeu est dessiné dans un repère fixe de 960 x 666 pixels,
        // quelle que soit la taille réelle de la fenêtre. Une Camera2D dit à
        // macroquad comment transformer ce repère pour l'afficher :
        //   - Camera2D::from_display_rect(rect) crée une caméra qui montre
        //     exactement le rectangle `rect` de notre repère dans la fenêtre
        //     (zone_visible calcule ce rectangle, voir affichage.rs) ;
        //   - selon la version de macroquad, from_display_rect retourne l'axe
        //     vertical : on inverse donc `zoom.y` pour que y aille vers le bas,
        //     comme dans tout le reste du jeu ;
        //   - set_camera(&camera) l'active : tous les dessins suivants passent
        //     par elle (agrandis et centrés automatiquement).
        let mut camera = Camera2D::from_display_rect(affichage::zone_visible());
        camera.zoom.y = -camera.zoom.y;
        set_camera(&camera);

        // [HORS COURS] get_frame_time() : durée (en secondes) de l'image
        // précédente. On fait avancer le jeu de ce temps-là, pour qu'il aille
        // à la même vitesse sur un écran 60 Hz ou 144 Hz. `.min(0.05)` évite
        // un énorme saut si le jeu a été figé un instant (fenêtre déplacée...).
        let dt = get_frame_time().min(0.05);

        // 1. Entrées  2. Logique  3. Effets visuels  4. Dessin
        let entrees = lire_entrees(&jeu);
        jeu.mettre_a_jour(dt, &entrees);
        if jeu.sauvegarde_demandee {
            sauvegarder_profil(&jeu.profil);
            jeu.sauvegarde_demandee = false;
        }
        effets.mettre_a_jour(&jeu, &entrees, dt);
        affichage::dessiner(&jeu, &effets);

        if jeu.quitter {
            break;
        }
        next_frame().await;
    }
}
