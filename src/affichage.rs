// ============================================================
//  AFFICHAGE  -  [HORS COURS] : utilise la bibliothèque macroquad
// ============================================================
//  Ce fichier DESSINE le jeu. Il ne modifie jamais les règles : il lit la
//  structure `Jeu` (définie dans logique.rs) et la transforme en formes
//  colorées à l'écran. Tout ce qui est ici est hors cours, car tout repose
//  sur macroquad. Les explications sont données au fil du fichier.
//
//  ------------------------------------------------------------
//  1) Qu'est-ce que macroquad ?
//  ------------------------------------------------------------
//  macroquad est une "crate" (bibliothèque Rust) téléchargée par Cargo grâce
//  à la ligne `macroquad = "0.4"` du fichier Cargo.toml. Elle sert à faire des
//  jeux 2D simples : elle ouvre une fenêtre, lit le clavier et la souris, et
//  fournit des fonctions pour dessiner (rectangles, cercles, triangles,
//  texte...). En interne, elle s'appuie sur une autre crate, "miniquad", qui
//  parle directement à la carte graphique (OpenGL) et au système (Windows,
//  Linux, macOS...).
//
//  ------------------------------------------------------------
//  2) `use macroquad::prelude::*;`
//  ------------------------------------------------------------
//  `use` rend des noms utilisables sans écrire leur chemin complet.
//  `macroquad::prelude` est un "module" de macroquad qui regroupe tout ce
//  dont on a besoin d'habitude (draw_rectangle, Color, vec2, WHITE...).
//  L'étoile `*` importe TOUS les noms de ce module d'un coup.
//  De la même façon, `use crate::logique::*;` importe tout ce qui est marqué
//  `pub` dans notre fichier logique.rs (`crate` = notre propre programme).
//
//  ------------------------------------------------------------
//  3) Comment on dessine avec macroquad
//  ------------------------------------------------------------
//  - À CHAQUE image (environ 60 fois par seconde), on efface tout et on
//    redessine toute la scène depuis zéro. Rien ne reste d'une image à
//    l'autre : c'est pour ça que la fonction `dessiner` est appelée dans
//    la boucle de main.rs.
//  - Le repère : le point (0, 0) est en HAUT à gauche, x augmente vers la
//    droite et y augmente vers le BAS (pas vers le haut comme en maths).
//    Les coordonnées sont des f32 en pixels.
//  - L'ordre compte, comme un peintre : ce qui est dessiné en dernier
//    apparaît par-dessus. On dessine donc le sol, puis les meubles, puis le
//    joueur, puis l'interface.
//
//  Fonctions de dessin utilisées (toutes fournies par macroquad) :
//    clear_background(couleur)                  remplit tout l'écran
//    draw_rectangle(x, y, largeur, hauteur, c)  rectangle plein ; (x, y) = coin haut-gauche
//    draw_rectangle_lines(x, y, l, h, epaisseur, c)  seulement le contour
//    draw_circle(cx, cy, rayon, c)              disque plein ; (cx, cy) = centre
//    draw_circle_lines(cx, cy, rayon, epaisseur, c)  cercle (contour)
//    draw_line(x1, y1, x2, y2, epaisseur, c)    segment
//    draw_triangle(a, b, c, couleur)            triangle plein ; a, b, c sont des Vec2
//    draw_poly(cx, cy, cotes, rayon, rotation, c)  polygone régulier (ex : 4 côtés = losange)
//    draw_text(texte, x, y, taille, c)          texte ; ATTENTION : y est la
//                                               "ligne de base" (le bas des lettres),
//                                               pas le haut du texte
//    measure_text(texte, police, taille, echelle)  renvoie une structure
//                                               TextDimensions dont le champ `width`
//                                               donne la largeur du texte en pixels
//                                               (pratique pour centrer). `None` =
//                                               police par défaut de macroquad, qui
//                                               ne contient pas les lettres accentuées :
//                                               c'est pour ça que les textes du jeu
//                                               n'ont pas d'accents.
//
//  Types de macroquad utilisés :
//    Color  : une structure { r, g, b, a } de quatre f32 entre 0.0 et 1.0
//             (rouge, vert, bleu, opacité). Color::new(r, g, b, a) la crée à
//             partir de f32, Color::from_rgba(r, g, b, a) à partir d'entiers u8
//             entre 0 et 255. Des couleurs toutes faites existent : WHITE,
//             BLACK, GOLD, ORANGE, YELLOW, RED, DARKBROWN...
//    Vec2   : un point / vecteur 2D { x, y } en f32. `vec2(x, y)` le fabrique.
//    Rect   : un rectangle { x, y, w, h } (utilisé pour la caméra, voir main.rs).
//
//  Fonctions mathématiques : x.sin(), x.cos(), x.abs(), x.sqrt(), x.min(y),
//  x.max(y), x.floor(), x.ceil() sont des méthodes des f32 fournies par la
//  bibliothèque standard de Rust. On s'en sert pour les animations : par
//  exemple (horloge * 6.0).sin() oscille doucement entre -1 et 1, ce qui fait
//  "pulser" ou "flotter" un objet.
// ============================================================
use crate::logique::*;
use macroquad::prelude::*;

// ---------- Tailles de l'écran ----------
pub const TUILE: f32 = 60.0; // taille d'une case en pixels
pub const DECALAGE_Y: f32 = 70.0; // place réservée à l'en-tête (HUD)
pub const LARGEUR_PX: f32 = LARGEUR as f32 * TUILE;
pub const HAUTEUR_PX: f32 = HAUTEUR as f32 * TUILE;

// Taille de l'écran "virtuel" dans lequel le jeu est dessiné. En plein écran,
// une caméra agrandit ce repère pour remplir la fenêtre (voir zone_visible).
pub const LARGEUR_ECRAN: f32 = LARGEUR_PX;
pub const HAUTEUR_ECRAN: f32 = DECALAGE_Y + HAUTEUR_PX + 56.0;

// ============================================================
//  Particules (étincelles, sciure, vapeur, pièces d'or...)
// ============================================================
// Ce sont de purs effets visuels : ils n'influencent pas les règles, donc ils
// vivent ici et pas dans logique.rs. À chaque image, `Effets::mettre_a_jour`
// regarde l'état du jeu (une forge chauffe ? le joueur marche ? une arme
// vient d'être livrée ?) et crée de nouvelles particules en conséquence.
//
// [HORS COURS] macroquad::rand::gen_range(min, max) : renvoie un nombre au
// hasard entre min et max (le générateur de macroquad, initialisé dans
// main.rs avec `srand`). La logique du jeu, elle, utilise sa propre
// structure `Hasard` écrite avec les notions du cours.

#[derive(Clone, Copy)]
struct Particule {
    x: f32, // position en pixels
    y: f32,
    vx: f32, // vitesse en pixels par seconde
    vy: f32,
    gravite: f32, // accélération vers le bas (négative = monte, comme la vapeur)
    age: f32,
    duree: f32, // durée de vie en secondes
    taille: f32,
    couleur: Color,
}

pub struct Effets {
    particules: Vec<Particule>,
}

fn alea(min: f32, max: f32) -> f32 {
    macroquad::rand::gen_range(min, max)
}

impl Effets {
    pub fn new() -> Effets {
        Effets {
            particules: Vec::new(),
        }
    }

    #[allow(clippy::too_many_arguments)] // [HORS COURS] dit à l'outil "clippy" de ne pas se plaindre des 8 paramètres
    fn emettre(&mut self, x: f32, y: f32, vx: f32, vy: f32, gravite: f32, duree: f32, taille: f32, couleur: Color) {
        self.particules.push(Particule {
            x,
            y,
            vx,
            vy,
            gravite,
            age: 0.0,
            duree,
            taille,
            couleur,
        });
    }

    // Appelé une fois par image, APRÈS jeu.mettre_a_jour
    pub fn mettre_a_jour(&mut self, jeu: &Jeu, entrees: &Entrees, dt: f32) {
        // 1) On fait vieillir et bouger les particules existantes
        let mut restantes: Vec<Particule> = Vec::new();
        for i in 0..self.particules.len() {
            let mut p = self.particules[i];
            p.age += dt;
            p.vy += p.gravite * dt;
            p.x += p.vx * dt;
            p.y += p.vy * dt;
            if p.age < p.duree {
                restantes.push(p);
            }
        }
        self.particules = restantes;

        // 2) Pluie de pièces d'or sur chaque client qui vient d'être livré
        for k in 0..jeu.livraisons.len() {
            let (x, y) = jeu.livraisons[k];
            let px = x as f32 * TUILE + TUILE / 2.0;
            let py = DECALAGE_Y + y as f32 * TUILE + TUILE / 2.0;
            for _ in 0..26 {
                self.emettre(
                    px,
                    py,
                    alea(-110.0, 160.0),
                    alea(-190.0, -60.0),
                    420.0,
                    alea(0.7, 1.1),
                    4.0,
                    rgba(255, 210, 50, 255),
                );
            }
        }

        // Les autres effets n'existent que pendant la partie
        match jeu.etat {
            Partie::EnCours => {}
            _ => return,
        }

        // 3) Petits nuages de poussière sous les pieds du joueur
        if jeu.joueur.bouge && alea(0.0, 1.0) < 0.18 {
            let px = jeu.joueur.x * TUILE;
            let py = DECALAGE_Y + jeu.joueur.y * TUILE + 16.0;
            self.emettre(
                px + alea(-6.0, 6.0),
                py,
                alea(-14.0, 14.0),
                alea(-14.0, -4.0),
                0.0,
                0.45,
                3.5,
                rgba(235, 220, 190, 150),
            );
        }

        // 4) Étincelles de la forge en chauffe, vapeur du moule qui refroidit
        for i in 0..jeu.postes.len() {
            let px = jeu.postes[i].x as f32 * TUILE + TUILE / 2.0;
            let py = DECALAGE_Y + jeu.postes[i].y as f32 * TUILE;
            match jeu.postes[i].genre {
                Genre::Forge(EtatForge::EnCours(_)) => {
                    if alea(0.0, 1.0) < 0.5 {
                        self.emettre(
                            px + alea(-12.0, 12.0),
                            py + 16.0,
                            alea(-25.0, 25.0),
                            alea(-90.0, -40.0),
                            60.0,
                            alea(0.4, 0.8),
                            2.5,
                            rgba(255, 170, 40, 255),
                        );
                    }
                }
                Genre::Moule(EtatMoule::EnCours(_)) => {
                    if alea(0.0, 1.0) < 0.25 {
                        self.emettre(
                            px + alea(-12.0, 12.0),
                            py + 12.0,
                            alea(-8.0, 8.0),
                            alea(-45.0, -20.0),
                            -10.0,
                            alea(0.5, 0.9),
                            3.5,
                            rgba(225, 225, 235, 110),
                        );
                    }
                }
                _ => {}
            }
        }

        // 5) De la sciure vole pendant qu'on sculpte (E maintenu devant la scie)
        if entrees.e_maintenu {
            match jeu.cible() {
                Some(i) => match jeu.postes[i].genre {
                    Genre::Menuiserie(EtatScie::EnCours(_)) => {
                        if alea(0.0, 1.0) < 0.6 {
                            let px = jeu.postes[i].x as f32 * TUILE + TUILE / 2.0;
                            let py = DECALAGE_Y + jeu.postes[i].y as f32 * TUILE + 24.0;
                            self.emettre(
                                px + alea(-10.0, 10.0),
                                py,
                                alea(-40.0, 40.0),
                                alea(-60.0, -20.0),
                                160.0,
                                alea(0.3, 0.6),
                                2.5,
                                rgba(232, 200, 150, 255),
                            );
                        }
                    }
                    _ => {}
                },
                None => {}
            }
        }
    }

    fn dessiner(&self) {
        for i in 0..self.particules.len() {
            let p = self.particules[i];
            let reste = 1.0 - p.age / p.duree; // 1.0 à la naissance, 0.0 à la fin
            draw_circle(p.x, p.y, p.taille * (0.4 + 0.6 * reste), avec_alpha(p.couleur, p.couleur.a * reste));
        }
    }
}

// ============================================================
//  Souris : quelle carte est sous le curseur ?
// ============================================================
// [HORS COURS] is_mouse_button_pressed / mouse_position : voir main.rs.
// Les rectangles des cartes sont calculés ici (rectangle_carte, rectangle_skin)
// car ce sont des positions à l'écran. main.rs appelle cette fonction lors
// d'un clic et transmet le résultat à la logique dans `Entrees::clic`.
pub fn carte_sous_souris(jeu: &Jeu) -> Option<usize> {
    let (sx, sy) = souris_jeu();
    let nombre = match jeu.etat {
        Partie::Amelioration => jeu.propositions.len(),
        Partie::Boutique => NB_SKINS,
        _ => 0,
    };
    for i in 0..nombre {
        let (x, y, l, h) = match jeu.etat {
            Partie::Boutique => rectangle_skin(i),
            _ => rectangle_carte(i),
        };
        if sx >= x && sx <= x + l && sy >= y && sy <= y + h {
            return Some(i);
        }
    }
    None
}

// ============================================================
//  Skins : couleurs du forgeron
// ============================================================

// Les 4 couleurs qui changent d'un skin à l'autre
#[derive(Clone, Copy)]
struct Palette {
    chemise: Color,
    casquette: Color,
    tablier: Color,
    bottes: Color,
}

fn couleur_rarete(r: Rarete) -> Color {
    match r {
        Rarete::Commun => rgb(190, 190, 196),
        Rarete::Rare => rgb(80, 160, 255),
        Rarete::Epique => rgb(190, 100, 255),
        Rarete::Legendaire => rgb(255, 180, 40),
    }
}

// Les couleurs de chaque skin. `t` (le temps) ne sert qu'au skin arc-en-ciel.
fn palette_skin(i: usize, t: f32) -> Palette {
    match i {
        // ----- Communs -----
        0 => Palette {
            chemise: rgb(205, 100, 50),
            casquette: rgb(150, 38, 38),
            tablier: rgb(110, 72, 42),
            bottes: rgb(60, 40, 28),
        },
        1 => Palette {
            chemise: rgb(120, 140, 170),
            casquette: rgb(96, 110, 130),
            tablier: rgb(150, 150, 156),
            bottes: rgb(70, 62, 56),
        },
        2 => Palette {
            chemise: rgb(110, 160, 90),
            casquette: rgb(214, 190, 130),
            tablier: rgb(140, 108, 64),
            bottes: rgb(80, 56, 34),
        },
        3 => Palette {
            chemise: rgb(110, 110, 116),
            casquette: rgb(60, 60, 66),
            tablier: rgb(44, 44, 50),
            bottes: rgb(30, 30, 34),
        },
        // ----- Rares -----
        4 => Palette {
            chemise: rgb(40, 100, 200),
            casquette: rgb(240, 240, 245),
            tablier: rgb(30, 60, 130),
            bottes: rgb(30, 40, 70),
        },
        5 => Palette {
            chemise: rgb(34, 139, 84),
            casquette: rgb(20, 90, 56),
            tablier: rgb(120, 84, 44),
            bottes: rgb(50, 36, 20),
        },
        6 => Palette {
            chemise: rgb(200, 30, 60),
            casquette: rgb(120, 10, 30),
            tablier: rgb(60, 20, 28),
            bottes: rgb(40, 12, 16),
        },
        // ----- Epiques -----
        7 => Palette {
            chemise: rgb(130, 60, 200),
            casquette: rgb(80, 30, 140),
            tablier: rgb(50, 20, 90),
            bottes: rgb(30, 14, 60),
        },
        8 => Palette {
            chemise: rgb(120, 210, 240),
            casquette: rgb(210, 240, 255),
            tablier: rgb(70, 150, 200),
            bottes: rgb(40, 90, 140),
        },
        9 => Palette {
            chemise: rgb(255, 100, 20),
            casquette: rgb(40, 16, 12),
            tablier: rgb(120, 20, 10),
            bottes: rgb(30, 10, 8),
        },
        // ----- Legendaires -----
        10 => Palette {
            chemise: rgb(250, 200, 50),
            casquette: rgb(180, 20, 40),
            tablier: rgb(250, 235, 160),
            bottes: rgb(160, 110, 20),
        },
        _ => Palette {
            chemise: arc_en_ciel(t, 0.0),
            casquette: arc_en_ciel(t, 2.1),
            tablier: arc_en_ciel(t, 4.2),
            bottes: assombrir(arc_en_ciel(t, 1.0), 0.45),
        },
    }
}

// ============================================================
//  Dessin d'une image complète
// ============================================================

// Point d'entrée du dessin, appelé par main.rs à chaque image
pub fn dessiner(jeu: &Jeu, effets: &Effets) {
    clear_background(rgb(26, 22, 22));

    dessiner_fond(jeu);

    for i in 0..jeu.postes.len() {
        dessiner_poste(&jeu.postes[i], jeu.horloge, jeu.duree_forge(), jeu.niveau >= NIVEAU_PISTOLET);
    }

    // Tonneaux (décor)
    for y in 0..HAUTEUR {
        for x in 0..LARGEUR {
            if jeu.grille[y][x] == 'O' {
                dessiner_baril(x as f32 * TUILE, DECALAGE_Y + y as f32 * TUILE);
            }
        }
    }

    dessiner_lumieres(jeu);

    // Surbrillance du poste visé (elle pulse doucement)
    match jeu.cible() {
        Some(i) => {
            let px = jeu.postes[i].x as f32 * TUILE;
            let py = DECALAGE_Y + jeu.postes[i].y as f32 * TUILE;
            let pulse = 0.65 + 0.35 * (jeu.horloge * 6.0).sin();
            draw_rectangle(px, py, TUILE, TUILE, Color::new(1.0, 0.92, 0.3, 0.10 * pulse));
            draw_rectangle_lines(px + 1.0, py + 1.0, TUILE - 2.0, TUILE - 2.0, 3.0, Color::new(1.0, 0.9, 0.25, pulse));
        }
        None => {}
    }

    effets.dessiner();

    let palette = palette_skin(jeu.profil.equipe, jeu.horloge);
    dessiner_forgeron(&jeu.joueur, jeu.joueur.x * TUILE, DECALAGE_Y + jeu.joueur.y * TUILE, jeu.horloge, palette);

    // Vignette : on assombrit légèrement les bords de l'écran
    for i in 0..9 {
        let o = i as f32 * 5.0;
        let alpha = (45 - i * 5) as u8;
        draw_rectangle_lines(o, DECALAGE_Y + o, LARGEUR_PX - 2.0 * o, HAUTEUR_PX - 2.0 * o, 6.0, rgba(0, 0, 0, alpha));
    }

    dessiner_interface(jeu);
}

fn tapis(jeu: &Jeu, x: i32, y: i32) -> bool {
    if x < 0 || y < 0 || x >= LARGEUR as i32 || y >= HAUTEUR as i32 {
        return false;
    }
    let c = jeu.grille[y as usize][x as usize];
    c == 'r' || c == 'T'
}

fn dessiner_tapis(jeu: &Jeu, x: usize, y: usize, px: f32, py: f32) {
    let xi = x as i32;
    let yi = y as i32;
    let or = rgb(214, 170, 70);
    let sombre = rgb(112, 26, 36);

    draw_rectangle(px, py, TUILE, TUILE, rgb(150, 38, 46));
    draw_rectangle_lines(px + 9.0, py + 9.0, TUILE - 18.0, TUILE - 18.0, 2.0, sombre);
    draw_poly(px + TUILE / 2.0, py + TUILE / 2.0, 4, 8.0, 0.0, or);

    // Liseré doré sur les bords du tapis
    if !tapis(jeu, xi, yi - 1) {
        draw_rectangle(px, py, TUILE, 5.0, or);
        draw_rectangle(px, py + 5.0, TUILE, 2.0, sombre);
    }
    if !tapis(jeu, xi, yi + 1) {
        draw_rectangle(px, py + TUILE - 5.0, TUILE, 5.0, or);
        draw_rectangle(px, py + TUILE - 7.0, TUILE, 2.0, sombre);
    }
    if !tapis(jeu, xi - 1, yi) {
        draw_rectangle(px, py, 5.0, TUILE, or);
        draw_rectangle(px + 5.0, py, 2.0, TUILE, sombre);
    }
    if !tapis(jeu, xi + 1, yi) {
        draw_rectangle(px + TUILE - 5.0, py, 5.0, TUILE, or);
        draw_rectangle(px + TUILE - 7.0, py, 2.0, TUILE, sombre);
    }
}

// Sol en parquet, murs en briques, tapis, ombres
fn dessiner_fond(jeu: &Jeu) {
    for y in 0..HAUTEUR {
        for x in 0..LARGEUR {
            let px = x as f32 * TUILE;
            let py = DECALAGE_Y + y as f32 * TUILE;
            let c = jeu.grille[y][x];

            if c == '#' || c == 'w' || c == 'k' || c == 'R' {
                dessiner_mur(c, x, y, px, py, jeu.horloge);
            } else {
                dessiner_parquet(x, y, px, py);
                if c == 'r' {
                    dessiner_tapis(jeu, x, y, px, py);
                }
            }
        }
    }

    // Ombres portées par les murs et les meubles sur le sol
    for y in 0..HAUTEUR {
        for x in 0..LARGEUR {
            if jeu.solide[y][x] {
                continue;
            }
            let px = x as f32 * TUILE;
            let py = DECALAGE_Y + y as f32 * TUILE;
            if y > 0 && jeu.solide[y - 1][x] {
                draw_rectangle(px, py, TUILE, 12.0, rgba(0, 0, 0, 70));
            }
            if x > 0 && jeu.solide[y][x - 1] {
                draw_rectangle(px, py, 8.0, TUILE, rgba(0, 0, 0, 40));
            }
        }
    }
}

// Lueurs des torches, de la forge et rayons de soleil des fenêtres.
// Astuce : on empile plusieurs disques presque transparents (alpha faible)
// de tailles croissantes, ce qui donne l'illusion d'un halo lumineux.
fn dessiner_lumieres(jeu: &Jeu) {
    let t = jeu.horloge;

    for y in 0..HAUTEUR {
        for x in 0..LARGEUR {
            let c = jeu.grille[y][x];
            let px = x as f32 * TUILE;
            let py = DECALAGE_Y + y as f32 * TUILE;

            if c == 'k' {
                let scintille = 1.0 + (t * 13.0 + x as f32).sin() * 0.06 + (t * 7.3).sin() * 0.04;
                for i in 0..5 {
                    let r = (28.0 + i as f32 * 20.0) * scintille;
                    draw_circle(px + TUILE / 2.0, py + 24.0, r, rgba(255, 160, 60, 13));
                }
            }

            if c == 'w' {
                let bas = py + TUILE;
                let a = vec2(px + 6.0, bas);
                let b = vec2(px + TUILE - 6.0, bas);
                let cc = vec2(px + TUILE + 40.0, bas + 130.0);
                let d = vec2(px + 52.0, bas + 130.0);
                draw_triangle(a, b, cc, rgba(255, 244, 210, 16));
                draw_triangle(a, cc, d, rgba(255, 244, 210, 16));
            }
        }
    }

    // Halo orange devant la forge quand elle travaille
    for i in 0..jeu.postes.len() {
        let px = jeu.postes[i].x as f32 * TUILE + TUILE / 2.0;
        let py = DECALAGE_Y + jeu.postes[i].y as f32 * TUILE + TUILE + 4.0;
        match jeu.postes[i].genre {
            Genre::Forge(EtatForge::EnCours(_)) => {
                let scintille = 1.0 + (t * 11.0).sin() * 0.08;
                for k in 0..4 {
                    draw_circle(px, py, (24.0 + k as f32 * 16.0) * scintille, rgba(255, 120, 30, 16));
                }
            }
            Genre::Forge(EtatForge::Prete) => {
                for k in 0..3 {
                    draw_circle(px, py, 20.0 + k as f32 * 14.0, rgba(255, 140, 60, 10));
                }
            }
            _ => {}
        }
    }
}

// Bandeaux du haut et du bas, messages, et écrans par-dessus le jeu
fn dessiner_interface(jeu: &Jeu) {
    let bois = rgb(52, 36, 28);
    let secondes = jeu.temps_restant.ceil() as i32;

    // ---- Bandeau du haut (planches de bois) ----
    draw_rectangle(0.0, 0.0, LARGEUR_PX, DECALAGE_Y, bois);
    for i in 0..16 {
        draw_rectangle(i as f32 * TUILE, 0.0, 2.0, DECALAGE_Y - 4.0, rgba(0, 0, 0, 40));
    }
    draw_rectangle(0.0, 0.0, LARGEUR_PX, 3.0, rgb(92, 64, 46));
    draw_rectangle(0.0, DECALAGE_Y - 4.0, LARGEUR_PX, 4.0, rgb(28, 18, 14));

    // Titre (dessiné deux fois, décalé en noir, pour faire une ombre)
    draw_text("ARMURERIE", 18.0, 35.0, 34.0, rgb(0, 0, 0));
    draw_text("ARMURERIE", 16.0, 33.0, 34.0, rgb(255, 214, 120));
    draw_text(
        &format!("Niveau {}/{} : {}", jeu.niveau + 1, NB_NIVEAUX, nom_niveau(jeu.niveau)),
        16.0,
        55.0,
        17.0,
        rgb(220, 205, 180),
    );

    // Fiche de commande (parchemin) : Lame + Manche = Epee
    draw_rectangle(300.0, 7.0, 300.0, 54.0, rgb(92, 64, 40));
    draw_rectangle(303.0, 10.0, 294.0, 48.0, rgb(238, 224, 186));
    draw_rectangle(303.0, 10.0, 294.0, 4.0, rgb(214, 196, 150));
    dessiner_piece(Piece::Lame, 345.0, 35.0, 40.0);
    draw_text("+", 372.0, 46.0, 34.0, rgb(70, 46, 30));
    dessiner_piece(Piece::Manche, 418.0, 35.0, 40.0);
    draw_text("=", 448.0, 46.0, 34.0, rgb(70, 46, 30));
    dessiner_piece(Piece::Epee, 500.0, 35.0, 46.0);
    draw_text(&format!("{}/{}", jeu.livrees, jeu.objectif), 546.0, 45.0, 28.0, rgb(70, 46, 30));

    // Chronomètre
    let minutes = secondes / 60;
    let reste = secondes % 60;
    draw_text(&format!("{}:{:02}", minutes, reste), 650.0, 31.0, 28.0, WHITE);
    let mut ratio = jeu.temps_restant / jeu.temps_total;
    if ratio > 1.0 {
        ratio = 1.0; // le Pourboire peut dépasser le temps de départ
    }
    let couleur_barre = if ratio > 0.5 {
        rgb(96, 190, 96)
    } else if ratio > 0.2 {
        rgb(240, 160, 50)
    } else {
        rgb(220, 60, 50)
    };
    draw_rectangle(650.0, 38.0, 176.0, 18.0, rgb(24, 16, 12));
    draw_rectangle(652.0, 40.0, 172.0 * ratio, 14.0, couleur_barre);
    draw_rectangle(652.0, 40.0, 172.0 * ratio, 4.0, rgba(255, 255, 255, 60));

    // Or gagné
    draw_circle(856.0, 34.0, 13.0, rgb(150, 110, 20));
    draw_circle(856.0, 34.0, 11.0, GOLD);
    draw_circle_lines(856.0, 34.0, 7.0, 1.5, rgb(190, 140, 30));
    draw_text(&format!("{}", jeu.argent), 877.0, 43.0, 30.0, rgb(255, 224, 130));

    // ---- Bandeau du bas : aide ----
    let bas = DECALAGE_Y + HAUTEUR_PX;
    draw_rectangle(0.0, bas, LARGEUR_PX, 56.0, bois);
    draw_rectangle(0.0, bas, LARGEUR_PX, 4.0, rgb(28, 18, 14));
    if jeu.niveau >= NIVEAU_PISTOLET {
        draw_text(
            "Fleches/ZQSD : bouger  |  ESPACE : prendre / poser  |  E (maintenu) : sculpter  |  F : metal fondu",
            16.0,
            bas + 26.0,
            17.0,
            WHITE,
        );
        draw_text(
            "EPEE = LAME + MANCHE  |  PISTOLET = METAL FONDU (F, a la forge) + MOULE",
            16.0,
            bas + 47.0,
            16.0,
            rgb(220, 205, 180),
        );
    } else {
        draw_text(
            "Fleches/ZQSD : bouger   |   ESPACE : prendre / poser   |   E (maintenu) : sculpter",
            16.0,
            bas + 26.0,
            19.0,
            WHITE,
        );
        draw_text(
            "Recette : EPEE = LAME (acier a la forge) + MANCHE (bois a la menuiserie)",
            16.0,
            bas + 47.0,
            17.0,
            rgb(220, 205, 180),
        );
    }

    // Améliorations actives, alignées à droite sur la 2e ligne du bandeau
    let resume = jeu.resume_bonus();
    if resume.len() > 0 {
        let dim = measure_text(&resume, None, 16, 1.0);
        draw_text(&resume, LARGEUR_PX - dim.width - 16.0, bas + 47.0, 16.0, rgb(255, 214, 120));
    }

    // Message temporaire (erreur ou succès)
    if jeu.message_timer > 0.0 {
        texte_cadre(&jeu.message, DECALAGE_Y + 8.0 * TUILE + 38.0, 26.0, YELLOW);
    }

    // Écrans affichés par-dessus le jeu
    match jeu.etat {
        Partie::EnCours => {}
        Partie::Amelioration => dessiner_choix(jeu),
        Partie::Menu => dessiner_menu(jeu),
        Partie::Boutique => dessiner_boutique(jeu),
        Partie::Gagnee => {
            draw_rectangle(0.0, 0.0, LARGEUR_PX, HAUTEUR_ECRAN, rgba(0, 0, 0, 170));
            texte_centre("TOUS LES NIVEAUX REUSSIS !", 270.0, 56.0, rgb(120, 230, 120));
            texte_centre(&format!("Or gagne : {}", jeu.argent), 330.0, 34.0, GOLD);
            texte_centre(&format!("Or en banque : {}", jeu.profil.or), 372.0, 26.0, rgb(255, 224, 130));
            texte_centre("R : rejouer     B : boutique", 424.0, 26.0, WHITE);
        }
        Partie::Perdue => {
            draw_rectangle(0.0, 0.0, LARGEUR_PX, HAUTEUR_ECRAN, rgba(0, 0, 0, 170));
            texte_centre("TEMPS ECOULE...", 270.0, 62.0, rgb(240, 80, 70));
            texte_centre(
                &format!("Niveau {} : epees livrees {}/{}", jeu.niveau + 1, jeu.livrees, jeu.objectif),
                330.0,
                34.0,
                WHITE,
            );
            texte_centre(
                &format!("Or en banque : {}  (+{})", jeu.profil.or, jeu.argent),
                372.0,
                26.0,
                rgb(255, 224, 130),
            );
            texte_centre("R : recommencer au niveau 1     B : boutique", 424.0, 26.0, WHITE);
        }
    }
}

// Écran affiché entre deux niveaux : 3 cartes à choisir
fn dessiner_choix(jeu: &Jeu) {
    draw_rectangle(0.0, 0.0, LARGEUR_PX, HAUTEUR_ECRAN, rgba(0, 0, 0, 200));
    texte_centre(&format!("NIVEAU {} TERMINE !", jeu.niveau + 1), 120.0, 56.0, rgb(120, 230, 120));
    texte_centre("Choisissez une amelioration", 170.0, 30.0, GOLD);

    for i in 0..jeu.propositions.len() {
        let id = jeu.propositions[i];
        let (x, y, l, h) = rectangle_carte(i);
        let cx = x + l / 2.0;
        let selectionnee = i == jeu.choix;
        // La carte sélectionnée pulse doucement et est un peu plus claire
        let pulse = 0.7 + 0.3 * (jeu.horloge * 6.0).sin();

        draw_rectangle(x, y, l, h, rgb(52, 36, 28));
        draw_rectangle(x + 4.0, y + 4.0, l - 8.0, h - 8.0, if selectionnee { rgb(92, 66, 46) } else { rgb(70, 50, 38) });
        if selectionnee {
            draw_rectangle_lines(x, y, l, h, 5.0, Color::new(1.0, 0.85, 0.3, pulse));
        } else {
            draw_rectangle_lines(x, y, l, h, 3.0, rgb(28, 18, 14));
        }

        // Numéro de la touche
        draw_text(&format!("{}", i + 1), x + 14.0, y + 34.0, 30.0, rgb(255, 214, 120));

        dessiner_icone(id, cx, y + 85.0);
        texte_centre_en(nom_amelioration(id), cx, y + 160.0, 26.0, WHITE);

        let lignes = description_amelioration(id);
        texte_centre_en(lignes[0], cx, y + 192.0, 19.0, rgb(220, 205, 180));
        texte_centre_en(lignes[1], cx, y + 214.0, 19.0, rgb(220, 205, 180));

        if jeu.bonus[id] > 0 {
            texte_centre_en(&format!("(deja pris : x{})", jeu.bonus[id]), cx, y + 240.0, 16.0, rgb(150, 230, 150));
        }
    }

    texte_centre(
        "Fleches + ENTREE, touches 1 / 2 / 3, ou clic de souris",
        DECALAGE_Y + HAUTEUR_PX - 20.0,
        22.0,
        rgb(220, 205, 180),
    );
}

// Un "mannequin" du forgeron, utilisé pour les aperçus du menu et de la boutique
fn mannequin(phase: f32, bouge: bool) -> Joueur {
    Joueur {
        x: 0.0,
        y: 0.0,
        dir_x: 0.0,
        dir_y: 1.0,
        main: None,
        phase,
        bouge,
    }
}

// Écran d'accueil, affiché par-dessus la scène du niveau 1
fn dessiner_menu(jeu: &Jeu) {
    draw_rectangle(0.0, 0.0, LARGEUR_ECRAN, HAUTEUR_ECRAN, rgba(0, 0, 0, 190));
    texte_centre("ARMURERIE", 170.0, 92.0, rgb(255, 214, 120));
    texte_centre("Forgez des armes avant la fin du temps !", 222.0, 28.0, rgb(220, 205, 180));

    texte_centre("ENTREE : jouer", 320.0, 38.0, WHITE);
    texte_centre("B : boutique de skins", 374.0, 30.0, WHITE);
    texte_centre("F11 : plein ecran / fenetre", 420.0, 24.0, rgb(220, 205, 180));
    texte_centre("ECHAP : quitter", 452.0, 24.0, rgb(220, 205, 180));

    texte_centre(&format!("Or en banque : {}", jeu.profil.or), 520.0, 30.0, GOLD);

    // Le forgeron, avec le skin choisi
    let modele = mannequin(jeu.horloge * 14.0, true);
    let palette = palette_skin(jeu.profil.equipe, jeu.horloge);
    dessiner_forgeron(&modele, LARGEUR_ECRAN / 2.0, 610.0, jeu.horloge, palette);
}

// Boutique : une grille de cartes, une par skin
fn dessiner_boutique(jeu: &Jeu) {
    draw_rectangle(0.0, 0.0, LARGEUR_ECRAN, HAUTEUR_ECRAN, rgb(34, 26, 22));

    // Bandeau du haut
    draw_rectangle(0.0, 0.0, LARGEUR_ECRAN, DECALAGE_Y, rgb(52, 36, 28));
    draw_rectangle(0.0, 0.0, LARGEUR_ECRAN, 3.0, rgb(92, 64, 46));
    draw_rectangle(0.0, DECALAGE_Y - 4.0, LARGEUR_ECRAN, 4.0, rgb(28, 18, 14));
    draw_text("BOUTIQUE", 18.0, 35.0, 34.0, rgb(0, 0, 0));
    draw_text("BOUTIQUE", 16.0, 33.0, 34.0, rgb(255, 214, 120));
    draw_text("Les skins changent uniquement les couleurs de votre forgeron", 16.0, 55.0, 17.0, rgb(220, 205, 180));

    // Or en banque
    draw_circle(760.0, 34.0, 13.0, rgb(150, 110, 20));
    draw_circle(760.0, 34.0, 11.0, GOLD);
    draw_circle_lines(760.0, 34.0, 7.0, 1.5, rgb(190, 140, 30));
    draw_text(&format!("{}", jeu.profil.or), 781.0, 43.0, 30.0, rgb(255, 224, 130));

    // Deux mannequins : un immobile, un qui marche (pour la carte sélectionnée)
    let repos = mannequin(0.0, false);
    let marche = mannequin(jeu.horloge * 14.0, true);

    for i in 0..NB_SKINS {
        let (x, y, l, h) = rectangle_skin(i);
        let cx = x + l / 2.0;
        let rarete = rarete_skin(i);
        let couleur = couleur_rarete(rarete);
        let selectionnee = i == jeu.choix;
        let pulse = 0.7 + 0.3 * (jeu.horloge * 6.0).sin();

        // Fond de la carte, liseré et bordure aux couleurs de la rareté
        draw_rectangle(x, y, l, h, rgb(24, 16, 12));
        draw_rectangle(x + 3.0, y + 3.0, l - 6.0, h - 6.0, if selectionnee { rgb(92, 66, 46) } else { rgb(62, 44, 34) });
        draw_rectangle(x + 3.0, y + 3.0, l - 6.0, 5.0, couleur);
        if selectionnee {
            draw_rectangle_lines(x, y, l, h, 5.0, Color::new(1.0, 0.85, 0.3, pulse));
        } else {
            draw_rectangle_lines(x, y, l, h, 3.0, avec_alpha(couleur, 0.8));
        }

        // Halo derrière le personnage : plus le skin est rare, plus il brille
        let force = match rarete {
            Rarete::Commun => 0.0,
            Rarete::Rare => 0.10,
            Rarete::Epique => 0.16,
            Rarete::Legendaire => 0.24,
        };
        if force > 0.0 {
            let respire = 1.0 + 0.2 * (jeu.horloge * 3.0 + i as f32).sin();
            draw_circle(cx, y + 68.0, 40.0 * respire, avec_alpha(couleur, force));
        }

        draw_text(nom_rarete(rarete), x + 10.0, y + 26.0, 16.0, couleur);

        let modele = if selectionnee { &marche } else { &repos };
        dessiner_forgeron(modele, cx, y + 75.0, jeu.horloge, palette_skin(i, jeu.horloge));

        texte_centre_en(nom_skin(i), cx, y + 116.0, 22.0, WHITE);

        if jeu.profil.equipe == i {
            texte_centre_en("EQUIPE", cx, y + 133.0, 17.0, rgb(120, 230, 120));
        } else if jeu.profil.possede[i] {
            texte_centre_en("POSSEDE", cx, y + 133.0, 17.0, rgb(200, 200, 210));
        } else {
            let couleur_prix = if jeu.profil.or >= prix_skin(i) { GOLD } else { rgb(230, 90, 80) };
            texte_centre_en(&format!("{} or", prix_skin(i)), cx, y + 133.0, 19.0, couleur_prix);
        }
    }

    if jeu.message_timer > 0.0 {
        texte_cadre(&jeu.message, 590.0, 26.0, YELLOW);
    }
    texte_centre(
        "Fleches : choisir   |   ENTREE ou clic : acheter / equiper   |   ECHAP : retour",
        646.0,
        20.0,
        rgb(220, 205, 180),
    );
}

// Position et taille de la carte du skin numéro i (utilisé pour dessiner ET pour le clic)
fn rectangle_skin(i: usize) -> (f32, f32, f32, f32) {
    let largeur = 210.0;
    let hauteur = 140.0;
    let espace_x = 16.0;
    let espace_y = 12.0;
    let total = COLONNES_SKINS as f32 * largeur + (COLONNES_SKINS as f32 - 1.0) * espace_x;
    let colonne = (i % COLONNES_SKINS) as f32;
    let ligne = (i / COLONNES_SKINS) as f32;
    let x = (LARGEUR_ECRAN - total) / 2.0 + colonne * (largeur + espace_x);
    let y = 88.0 + ligne * (hauteur + espace_y);
    (x, y, largeur, hauteur)
}

// Le forgeron. Utilisé en jeu et dans la boutique (aperçu des skins).
// cx = centre horizontal, sol_y = niveau des pieds, pal = couleurs du skin.
fn dessiner_forgeron(j: &Joueur, cx: f32, sol_y: f32, horloge: f32, pal: Palette) {
    // Animation : petit rebond quand on marche, respiration à l'arrêt
    let balancier = if j.bouge { j.phase.sin() } else { 0.0 };
    let rebond = if j.bouge {
        j.phase.sin().abs() * 2.0
    } else {
        (horloge * 2.5).sin() * 0.7
    };
    let hy = sol_y - rebond; // niveau du buste

    let chemise = pal.chemise;
    let contour_corps = assombrir(pal.chemise, 0.72);
    let cuir = pal.tablier;
    let cuir_sombre = assombrir(pal.tablier, 0.78);
    let peau = rgb(240, 200, 160);
    let casquette = pal.casquette;
    let visiere = assombrir(pal.casquette, 0.72);
    let regarde_haut = j.dir_y < 0.0;
    let regarde_bas = j.dir_y > 0.0;
    let porte = match j.main {
        Some(_) => true,
        None => false,
    };

    // Ombre au sol
    ellipse(cx, sol_y + 17.0, 15.0, 6.0, rgba(0, 0, 0, 80));

    // Pieds (bottes) qui alternent en marchant
    ellipse(cx - 7.0, sol_y + 14.0 + balancier * 3.0, 5.5, 3.5, pal.bottes);
    ellipse(cx + 7.0, sol_y + 14.0 - balancier * 3.0, 5.5, 3.5, pal.bottes);

    // Corps
    ellipse(cx, hy + 3.0, 14.0, 13.0, contour_corps); // contour
    ellipse(cx, hy + 3.0, 13.0, 12.0, chemise);

    // Tablier de forgeron en cuir
    if !regarde_haut {
        draw_rectangle(cx - 8.0, hy + 2.0, 16.0, 13.0, cuir);
        draw_rectangle(cx - 5.0, hy + 8.0, 10.0, 4.0, cuir_sombre);
        draw_line(cx - 6.0, hy + 2.0, cx - 3.0, hy - 6.0, 2.0, cuir_sombre);
        draw_line(cx + 6.0, hy + 2.0, cx + 3.0, hy - 6.0, 2.0, cuir_sombre);
    } else {
        draw_line(cx - 7.0, hy + 4.0, cx + 7.0, hy + 4.0, 2.0, cuir_sombre);
    }

    // Bras : levés quand on porte quelque chose, sinon ils se balancent
    if porte {
        draw_line(cx - 11.0, hy + 2.0, cx - 13.0, hy - 9.0, 5.0, chemise);
        draw_line(cx + 11.0, hy + 2.0, cx + 13.0, hy - 9.0, 5.0, chemise);
        draw_circle(cx - 13.0, hy - 10.0, 4.2, peau);
        draw_circle(cx + 13.0, hy - 10.0, 4.2, peau);
    } else {
        draw_line(cx - 12.0, hy - 1.0, cx - 14.0, hy + 8.0 - balancier * 2.0, 5.0, chemise);
        draw_line(cx + 12.0, hy - 1.0, cx + 14.0, hy + 8.0 + balancier * 2.0, 5.0, chemise);
        draw_circle(cx - 14.0, hy + 10.0 - balancier * 2.0, 4.0, peau);
        draw_circle(cx + 14.0, hy + 10.0 + balancier * 2.0, 4.0, peau);
    }

    // Tête
    draw_circle(cx, hy - 13.0, 11.5, rgb(190, 150, 115)); // contour
    draw_circle(cx, hy - 13.0, 10.5, peau);

    if regarde_haut {
        // De dos : on voit les cheveux
        draw_circle(cx, hy - 13.0, 10.5, rgb(84, 52, 30));
    } else if regarde_bas {
        // De face : yeux, joues, sourire
        draw_circle(cx - 4.5, hy - 12.0, 1.9, BLACK);
        draw_circle(cx + 4.5, hy - 12.0, 1.9, BLACK);
        draw_circle(cx - 7.0, hy - 8.0, 2.2, rgba(240, 120, 110, 120));
        draw_circle(cx + 7.0, hy - 8.0, 2.2, rgba(240, 120, 110, 120));
        draw_line(cx - 3.0, hy - 6.5, cx + 3.0, hy - 6.5, 1.5, rgb(130, 70, 60));
    } else {
        // De profil : un oeil et un nez
        draw_circle(cx + j.dir_x * 5.0, hy - 12.0, 1.9, BLACK);
        draw_circle(cx + j.dir_x * 11.0, hy - 9.5, 2.6, rgb(222, 170, 135));
        draw_circle(cx - j.dir_x * 7.0, hy - 14.0, 4.0, rgb(84, 52, 30)); // cheveux
    }

    // Casquette de forgeron
    ellipse(cx, hy - 20.0, 12.5, 7.0, casquette);
    if regarde_bas {
        draw_rectangle(cx - 10.0, hy - 18.0, 20.0, 3.0, visiere);
    } else if !regarde_haut {
        ellipse(cx + j.dir_x * 9.0, hy - 17.5, 6.0, 2.5, visiere);
    }

    // Objet porté, qui flotte légèrement au-dessus de la tête
    match j.main {
        Some(piece) => {
            let oy = hy - 40.0 + (horloge * 5.0).sin() * 1.5;
            draw_circle(cx, oy, 20.0, rgba(255, 255, 255, 60));
            draw_circle_lines(cx, oy, 20.0, 1.5, rgba(255, 255, 255, 120));
            dessiner_piece(piece, cx, oy, 34.0);
        }
        None => {}
    }
}

// Position et taille de la carte numéro i (utilisé pour dessiner ET pour le clic)
// Renvoie (x, y, largeur, hauteur) en pixels.
fn rectangle_carte(i: usize) -> (f32, f32, f32, f32) {
    let largeur = 250.0;
    let espace = 30.0;
    let total = 3.0 * largeur + 2.0 * espace;
    let x = (LARGEUR_PX - total) / 2.0 + i as f32 * (largeur + espace);
    (x, 215.0, largeur, 260.0)
}

// Petite image pour chaque amélioration, centrée en (cx, cy)
fn dessiner_icone(id: usize, cx: f32, cy: f32) {
    // Disque de fond commun
    draw_circle(cx, cy, 42.0, rgba(0, 0, 0, 90));
    draw_circle_lines(cx, cy, 42.0, 2.0, rgba(255, 255, 255, 80));

    match id {
        BOTTES => {
            // Une botte et des traits de vitesse
            draw_rectangle(cx - 6.0, cy - 24.0, 16.0, 30.0, rgb(120, 76, 40));
            draw_rectangle(cx - 6.0, cy + 2.0, 32.0, 14.0, rgb(96, 60, 32));
            draw_circle(cx + 26.0, cy + 9.0, 7.0, rgb(96, 60, 32));
            draw_rectangle(cx - 6.0, cy - 24.0, 16.0, 5.0, rgb(160, 110, 66));
            draw_line(cx - 36.0, cy - 8.0, cx - 14.0, cy - 8.0, 3.0, WHITE);
            draw_line(cx - 32.0, cy + 2.0, cx - 14.0, cy + 2.0, 3.0, WHITE);
            draw_line(cx - 36.0, cy + 12.0, cx - 14.0, cy + 12.0, 3.0, WHITE);
        }
        FORGE_RAPIDE => {
            // Flammes
            draw_triangle(vec2(cx - 22.0, cy + 24.0), vec2(cx + 22.0, cy + 24.0), vec2(cx, cy - 30.0), ORANGE);
            draw_triangle(vec2(cx - 12.0, cy + 24.0), vec2(cx + 12.0, cy + 24.0), vec2(cx, cy - 8.0), YELLOW);
            draw_triangle(vec2(cx + 10.0, cy + 24.0), vec2(cx + 30.0, cy + 24.0), vec2(cx + 22.0, cy - 6.0), rgb(240, 110, 30));
        }
        SCIE_AFFUTEE => {
            // Lame de scie à dents et poignée
            draw_rectangle(cx - 6.0, cy - 12.0, 36.0, 22.0, rgb(190, 196, 206));
            for k in 0..6 {
                let tx = cx - 6.0 + k as f32 * 6.0;
                draw_triangle(vec2(tx, cy + 10.0), vec2(tx + 6.0, cy + 10.0), vec2(tx + 3.0, cy + 19.0), rgb(190, 196, 206));
            }
            draw_rectangle(cx - 30.0, cy - 14.0, 24.0, 26.0, DARKBROWN);
        }
        SABLIER => {
            // Sablier : deux triangles entre deux barres
            draw_rectangle(cx - 22.0, cy - 28.0, 44.0, 6.0, rgb(150, 110, 60));
            draw_rectangle(cx - 22.0, cy + 22.0, 44.0, 6.0, rgb(150, 110, 60));
            draw_triangle(vec2(cx - 18.0, cy - 22.0), vec2(cx + 18.0, cy - 22.0), vec2(cx, cy), rgb(240, 220, 150));
            draw_triangle(vec2(cx - 18.0, cy + 22.0), vec2(cx + 18.0, cy + 22.0), vec2(cx, cy), rgb(222, 190, 100));
        }
        CLIENT_CONCILIANT => {
            // Bulle de dialogue avec "-1"
            draw_triangle(vec2(cx - 20.0, cy + 14.0), vec2(cx - 4.0, cy + 14.0), vec2(cx - 24.0, cy + 30.0), WHITE);
            draw_circle(cx, cy - 2.0, 28.0, WHITE);
            draw_text("-1", cx - 17.0, cy + 9.0, 34.0, rgb(40, 30, 26));
        }
        _ => {
            // Pile de pièces
            for k in 0..3 {
                let py = cy + 14.0 - k as f32 * 11.0;
                draw_circle(cx, py, 16.0, rgb(160, 120, 20));
                draw_circle(cx, py - 2.0, 15.0, GOLD);
            }
            draw_text("+4s", cx + 14.0, cy - 12.0, 20.0, WHITE);
        }
    }
}

// Texte centré horizontalement autour de cx (texte_centre, lui, centre sur l'écran)
fn texte_centre_en(texte: &str, cx: f32, y: f32, taille: f32, couleur: Color) {
    let dimension = measure_text(texte, None, taille as u16, 1.0);
    draw_text(texte, cx - dimension.width / 2.0, y, taille, couleur);
}

// ---------- Fonctions de dessin : couleurs ----------
// [HORS COURS] Color::from_rgba(r, g, b, a) prend des entiers u8 (0 à 255),
// comme dans un logiciel de dessin. En interne, macroquad les divise par 255
// pour obtenir des f32 entre 0.0 et 1.0 (champs c.r, c.g, c.b, c.a).
// Color::new(r, g, b, a) prend directement ces f32.
// Le "a" (alpha) est l'opacité : 255 (ou 1.0) = opaque, 0 = invisible.
// Une couleur à alpha faible dessinée par-dessus le décor le "teinte"
// seulement : c'est ainsi qu'on fait les ombres, halos et reflets.

fn rgb(r: u8, g: u8, b: u8) -> Color {
    Color::from_rgba(r, g, b, 255)
}

fn rgba(r: u8, g: u8, b: u8, a: u8) -> Color {
    Color::from_rgba(r, g, b, a)
}

fn avec_alpha(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

fn eclaircir(c: Color, f: f32) -> Color {
    Color::new((c.r + f).min(1.0), (c.g + f).min(1.0), (c.b + f).min(1.0), c.a)
}

// Multiplie les composantes par f (< 1.0 : plus sombre)
fn assombrir(c: Color, f: f32) -> Color {
    Color::new(c.r * f, c.g * f, c.b * f, c.a)
}

// Couleur intermédiaire entre a (k = 0.0) et b (k = 1.0)
fn melanger(a: Color, b: Color, k: f32) -> Color {
    let k = k.max(0.0).min(1.0);
    Color::new(a.r + (b.r - a.r) * k, a.g + (b.g - a.g) * k, a.b + (b.b - a.b) * k, a.a)
}

// Couleur qui change doucement avec le temps (skin arc-en-ciel)
fn arc_en_ciel(t: f32, decalage: f32) -> Color {
    let r = 0.55 + 0.45 * (t * 2.0 + decalage).sin();
    let g = 0.55 + 0.45 * (t * 2.0 + decalage + 2.094).sin();
    let b = 0.55 + 0.45 * (t * 2.0 + decalage + 4.188).sin();
    Color::new(r, g, b, 1.0)
}

// ---------- Plein écran ----------
// Le jeu est dessiné dans un repère fixe (LARGEUR_ECRAN x HAUTEUR_ECRAN pixels).
// On agrandit ce repère au maximum sans le déformer ; le reste de l'écran
// reste de la couleur du fond (bandes noires "letterbox").
//
// [HORS COURS] screen_width() / screen_height() (macroquad) donnent la taille
// RÉELLE de la fenêtre en pixels, qui change en plein écran ou si on la
// redimensionne. On calcule le facteur d'agrandissement possible en largeur
// et en hauteur, et on garde le plus petit des deux pour que tout rentre.
//
// Rect::new(x, y, largeur, hauteur) (macroquad) fabrique une structure
// rectangle. Ici elle décrit quelle partie de notre repère 960 x 666 doit
// être montrée dans la fenêtre ; main.rs la donne à la caméra.

fn echelle() -> f32 {
    let ex = screen_width() / LARGEUR_ECRAN;
    let ey = screen_height() / HAUTEUR_ECRAN;
    ex.min(ey)
}

// La partie du repère du jeu visible à l'écran (centrée)
pub fn zone_visible() -> Rect {
    let e = echelle();
    let l = screen_width() / e;
    let h = screen_height() / e;
    Rect::new((LARGEUR_ECRAN - l) / 2.0, (HAUTEUR_ECRAN - h) / 2.0, l, h)
}

// Position de la souris dans le repère du jeu (à utiliser à la place de mouse_position).
// [HORS COURS] mouse_position() (macroquad) renvoie un n-uplet (x, y) en pixels
// de la FENÊTRE. Comme la caméra agrandit et décale le jeu, il faut faire le
// calcul inverse (diviser par l'échelle, ajouter le décalage) pour savoir sur
// quel point du jeu la souris se trouve.
fn souris_jeu() -> (f32, f32) {
    let (mx, my) = mouse_position();
    let zone = zone_visible();
    let e = echelle();
    (zone.x + mx / e, zone.y + my / e)
}

// Ellipse pleine, dessinée avec des triangles
fn ellipse(cx: f32, cy: f32, rx: f32, ry: f32, couleur: Color) {
    let n = 20;
    for i in 0..n {
        let a1 = i as f32 / n as f32 * 6.2831855;
        let a2 = (i + 1) as f32 / n as f32 * 6.2831855;
        draw_triangle(
            vec2(cx, cy),
            vec2(cx + rx * a1.cos(), cy + ry * a1.sin()),
            vec2(cx + rx * a2.cos(), cy + ry * a2.sin()),
            couleur,
        );
    }
}

fn texte_centre(texte: &str, y: f32, taille: f32, couleur: Color) {
    let dimension = measure_text(texte, None, taille as u16, 1.0);
    let x = (LARGEUR_PX - dimension.width) / 2.0;
    draw_text(texte, x + 3.0, y + 3.0, taille, BLACK); // ombre
    draw_text(texte, x, y, taille, couleur);
}

// Texte centré sur un petit panneau sombre
fn texte_cadre(texte: &str, y: f32, taille: f32, couleur: Color) {
    let dimension = measure_text(texte, None, taille as u16, 1.0);
    let x = (LARGEUR_PX - dimension.width) / 2.0;
    draw_rectangle(x - 14.0, y - taille, dimension.width + 28.0, taille + 14.0, rgba(0, 0, 0, 170));
    draw_rectangle_lines(x - 14.0, y - taille, dimension.width + 28.0, taille + 14.0, 2.0, rgba(255, 255, 255, 60));
    draw_text(texte, x, y, taille, couleur);
}

fn barre(x: f32, y: f32, largeur: f32, ratio: f32, couleur: Color) {
    draw_rectangle(x - 1.0, y - 1.0, largeur + 2.0, 10.0, rgb(20, 14, 12));
    draw_rectangle(x, y, largeur, 8.0, rgb(70, 62, 60));
    draw_rectangle(x, y, largeur * ratio, 8.0, couleur);
    draw_rectangle(x, y, largeur * ratio, 2.0, rgba(255, 255, 255, 80));
}

fn dessiner_parquet(x: usize, y: usize, px: f32, py: f32) {
    let variation = (x * 7 + y * 13) % 3;
    let base = match variation {
        0 => rgb(150, 110, 70),
        1 => rgb(142, 103, 65),
        _ => rgb(158, 117, 76),
    };
    let joint = rgb(108, 74, 44);
    draw_rectangle(px, py, TUILE, TUILE, base);

    // 3 rangées de planches avec des joints décalés
    for r in 0..3 {
        let y0 = py + r as f32 * 20.0;
        draw_rectangle(px, y0, TUILE, 1.5, joint);
        let decalage = ((x * 13 + y * 7 + r * 23) % 40) as f32 + 8.0;
        draw_rectangle(px + decalage, y0, 1.5, 20.0, joint);
        draw_circle(px + decalage + 4.0, y0 + 5.0, 0.9, joint);
        draw_circle(px + decalage - 4.0, y0 + 15.0, 0.9, joint);
    }
}

fn dessiner_mur(c: char, x: usize, y: usize, px: f32, py: f32, temps: f32) {
    let cx = px + TUILE / 2.0;
    let variation = (x * 5 + y * 11) % 3;
    let base = match variation {
        0 => rgb(98, 86, 80),
        1 => rgb(90, 79, 74),
        _ => rgb(104, 92, 85),
    };
    let mortier = rgb(58, 50, 48);

    // Briques
    draw_rectangle(px, py, TUILE, TUILE, base);
    for r in 0..4 {
        let y0 = py + r as f32 * 15.0;
        draw_rectangle(px, y0, TUILE, 1.5, mortier);
        let decalage = if r % 2 == 0 { 0.0 } else { 15.0 };
        for k in 0..3 {
            let xx = px + decalage + k as f32 * 30.0;
            if xx < px + TUILE - 2.0 {
                draw_rectangle(xx, y0, 1.5, 15.0, mortier);
            }
        }
    }
    draw_rectangle(px, py, TUILE, 3.0, rgba(255, 255, 255, 18));

    if c == 'w' {
        // Fenêtre : cadre en bois, vitres, croisillons, reflet
        draw_rectangle(px + 8.0, py + 7.0, TUILE - 16.0, TUILE - 14.0, rgb(86, 56, 32));
        draw_rectangle(px + 11.0, py + 10.0, TUILE - 22.0, TUILE - 20.0, rgb(146, 206, 236));
        draw_rectangle(px + 11.0, py + 10.0, TUILE - 22.0, 12.0, rgb(176, 224, 246));
        draw_rectangle(cx - 1.5, py + 10.0, 3.0, TUILE - 20.0, rgb(86, 56, 32));
        draw_rectangle(px + 11.0, py + TUILE / 2.0 - 1.5, TUILE - 22.0, 3.0, rgb(86, 56, 32));
        draw_line(px + 15.0, py + 24.0, px + 24.0, py + 15.0, 2.0, rgba(255, 255, 255, 150));
        draw_rectangle(px + 5.0, py + TUILE - 9.0, TUILE - 10.0, 4.0, rgb(120, 82, 50));
    }

    if c == 'k' {
        // Support de torche et flamme animée
        let f = 1.0 + (temps * 12.0 + x as f32).sin() * 0.12;
        draw_rectangle(cx - 3.0, py + 28.0, 6.0, 20.0, rgb(70, 46, 30));
        draw_rectangle(cx - 7.0, py + 26.0, 14.0, 4.0, rgb(44, 44, 50));
        draw_triangle(
            vec2(cx - 7.0 * f, py + 26.0),
            vec2(cx + 7.0 * f, py + 26.0),
            vec2(cx, py + 5.0 - 3.0 * f),
            rgb(240, 110, 30),
        );
        draw_circle(cx, py + 21.0, 6.0 * f, ORANGE);
        draw_circle(cx, py + 20.0, 3.5, YELLOW);
    }

    if c == 'R' {
        // Râtelier d'armes : planche et trois épées suspendues
        draw_rectangle(px + 4.0, py + 4.0, TUILE - 8.0, TUILE - 8.0, rgb(60, 40, 26));
        draw_rectangle(px + 6.0, py + 6.0, TUILE - 12.0, TUILE - 12.0, rgb(104, 72, 44));
        draw_rectangle(px + 6.0, py + 6.0, TUILE - 12.0, 3.0, rgb(130, 92, 58));
        for i in 0..3 {
            epee_verticale(px + 14.0 + i as f32 * 16.0, py + 9.0);
        }
    }
}

// Épée dessinée à la verticale (pour le râtelier)
fn epee_verticale(x: f32, y: f32) {
    let acier = rgb(206, 214, 226);
    draw_triangle(vec2(x - 2.5, y + 5.0), vec2(x + 2.5, y + 5.0), vec2(x, y), acier);
    draw_rectangle(x - 2.5, y + 5.0, 5.0, 22.0, acier);
    draw_rectangle(x - 0.5, y + 5.0, 1.0, 22.0, rgb(140, 150, 166));
    draw_rectangle(x - 7.0, y + 27.0, 14.0, 3.0, GOLD);
    draw_rectangle(x - 1.5, y + 30.0, 3.0, 9.0, DARKBROWN);
    draw_circle(x, y + 40.0, 2.5, GOLD);
}

fn dessiner_baril(px: f32, py: f32) {
    let cx = px + TUILE / 2.0;
    let cy = py + TUILE / 2.0;
    ellipse(cx + 2.0, cy + 22.0, 24.0, 7.0, rgba(0, 0, 0, 80));
    draw_circle(cx, cy, 24.0, rgb(78, 50, 28));
    draw_circle(cx, cy - 2.0, 21.0, rgb(146, 102, 58));

    // Planches du dessus
    for i in 0..5 {
        let dx = -16.0 + i as f32 * 8.0;
        let h = (21.0_f32 * 21.0 - dx * dx).sqrt() - 1.0;
        draw_line(cx + dx, cy - 2.0 - h, cx + dx, cy - 2.0 + h, 1.2, rgb(104, 70, 38));
    }
    draw_circle_lines(cx, cy - 2.0, 21.0, 2.5, rgb(60, 60, 68));
    draw_circle_lines(cx, cy - 2.0, 13.0, 1.5, rgb(60, 60, 68));
    draw_circle(cx - 8.0, cy - 10.0, 3.0, rgba(255, 255, 255, 40));
}

// Dessine une pièce centrée en (cx, cy) ; t = taille générale
fn dessiner_piece(piece: Piece, cx: f32, cy: f32, t: f32) {
    let contour = rgba(20, 16, 14, 200);
    match piece {
        Piece::Acier => {
            draw_rectangle(cx - t * 0.42, cy - t * 0.22, t * 0.84, t * 0.44, contour);
            draw_rectangle(cx - t * 0.4, cy - t * 0.2, t * 0.8, t * 0.4, rgb(140, 150, 166));
            draw_rectangle(cx - t * 0.4, cy - t * 0.2, t * 0.8, t * 0.12, rgb(206, 216, 230));
            draw_rectangle(cx - t * 0.4, cy + t * 0.12, t * 0.8, t * 0.08, rgb(96, 104, 120));
        }
        Piece::Bois => {
            draw_rectangle(cx - t * 0.42, cy - t * 0.17, t * 0.84, t * 0.34, contour);
            draw_rectangle(cx - t * 0.4, cy - t * 0.15, t * 0.8, t * 0.3, rgb(168, 118, 66));
            draw_rectangle(cx - t * 0.4, cy - t * 0.15, t * 0.8, t * 0.07, rgb(196, 146, 92));
            draw_rectangle(cx - t * 0.4, cy + t * 0.02, t * 0.8, t * 0.03, rgb(120, 80, 42));
            draw_circle(cx + t * 0.4, cy, t * 0.15, rgb(214, 170, 112));
            draw_circle_lines(cx + t * 0.4, cy, t * 0.08, 1.0, rgb(150, 104, 58));
        }
        Piece::Lame => {
            let acier = rgb(206, 214, 226);
            draw_rectangle(cx - t * 0.44, cy - t * 0.1, t * 0.66, t * 0.2, contour);
            draw_rectangle(cx - t * 0.4, cy - t * 0.08, t * 0.6, t * 0.16, acier);
            draw_rectangle(cx - t * 0.4, cy - t * 0.08, t * 0.6, t * 0.05, WHITE);
            draw_rectangle(cx - t * 0.4, cy - t * 0.01, t * 0.6, t * 0.02, rgb(140, 150, 166));
            draw_triangle(
                vec2(cx + t * 0.2, cy - t * 0.08),
                vec2(cx + t * 0.2, cy + t * 0.08),
                vec2(cx + t * 0.46, cy),
                acier,
            );
            draw_rectangle(cx - t * 0.46, cy - t * 0.04, t * 0.06, t * 0.08, rgb(100, 104, 114));
        }
        Piece::Manche => {
            draw_rectangle(cx - t * 0.37, cy - t * 0.09, t * 0.74, t * 0.18, contour);
            draw_rectangle(cx - t * 0.35, cy - t * 0.07, t * 0.7, t * 0.14, rgb(110, 70, 38));
            for i in 0..4 {
                draw_rectangle(cx - t * 0.25 + i as f32 * t * 0.15, cy - t * 0.07, t * 0.04, t * 0.14, rgb(70, 42, 22));
            }
            draw_circle(cx - t * 0.37, cy, t * 0.1, GOLD);
        }
        Piece::MetalFondu => {
            // Creuset sombre rempli de métal en fusion
            draw_rectangle(cx - t * 0.36, cy - t * 0.05, t * 0.72, t * 0.36, contour);
            draw_rectangle(cx - t * 0.34, cy - t * 0.03, t * 0.68, t * 0.32, rgb(74, 74, 82));
            draw_rectangle(cx - t * 0.34, cy + t * 0.22, t * 0.68, t * 0.07, rgb(46, 46, 52));
            draw_rectangle(cx - t * 0.34, cy - t * 0.16, t * 0.68, t * 0.16, rgb(255, 140, 30));
            draw_rectangle(cx - t * 0.34, cy - t * 0.16, t * 0.68, t * 0.06, rgb(255, 232, 120));
            draw_circle(cx - t * 0.12, cy - t * 0.22, t * 0.07, rgb(255, 200, 60));
            draw_circle(cx + t * 0.14, cy - t * 0.24, t * 0.05, rgb(255, 170, 40));
            draw_rectangle(cx + t * 0.34, cy + t * 0.02, t * 0.14, t * 0.06, rgb(60, 60, 68));
        }
        Piece::Pistolet => {
            let metal = rgb(122, 130, 146);
            let clair = rgb(200, 208, 220);
            // Culasse et canon
            draw_rectangle(cx - t * 0.38, cy - t * 0.22, t * 0.84, t * 0.2, contour);
            draw_rectangle(cx - t * 0.36, cy - t * 0.2, t * 0.8, t * 0.16, metal);
            draw_rectangle(cx - t * 0.36, cy - t * 0.2, t * 0.8, t * 0.05, clair);
            draw_rectangle(cx + t * 0.4, cy - t * 0.17, t * 0.06, t * 0.1, rgb(40, 40, 46)); // bouche du canon
            // Crosse en bois
            draw_rectangle(cx - t * 0.38, cy - t * 0.06, t * 0.24, t * 0.4, contour);
            draw_rectangle(cx - t * 0.36, cy - t * 0.04, t * 0.2, t * 0.36, rgb(120, 76, 42));
            draw_rectangle(cx - t * 0.36, cy + t * 0.1, t * 0.2, t * 0.03, rgb(74, 44, 24));
            // Pontet et détente
            draw_rectangle_lines(cx - t * 0.12, cy - t * 0.04, t * 0.2, t * 0.14, (t * 0.04).max(1.0), metal);
            draw_rectangle(cx - t * 0.04, cy - t * 0.04, t * 0.03, t * 0.08, rgb(40, 40, 46));
            // Chien
            draw_triangle(
                vec2(cx - t * 0.36, cy - t * 0.2),
                vec2(cx - t * 0.26, cy - t * 0.2),
                vec2(cx - t * 0.38, cy - t * 0.3),
                clair,
            );
        }
        Piece::Epee => {
            let acier = rgb(206, 214, 226);
            draw_rectangle(cx - t * 0.47, cy - t * 0.07, t * 0.22, t * 0.14, contour);
            draw_rectangle(cx - t * 0.45, cy - t * 0.05, t * 0.2, t * 0.1, rgb(110, 70, 38));
            draw_circle(cx - t * 0.47, cy, t * 0.07, GOLD);
            draw_rectangle(cx - t * 0.27, cy - t * 0.2, t * 0.08, t * 0.4, GOLD);
            draw_circle(cx - t * 0.23, cy, t * 0.04, RED);
            draw_rectangle(cx - t * 0.2, cy - t * 0.07, t * 0.5, t * 0.14, acier);
            draw_rectangle(cx - t * 0.2, cy - t * 0.07, t * 0.5, t * 0.04, WHITE);
            draw_triangle(
                vec2(cx + t * 0.3, cy - t * 0.07),
                vec2(cx + t * 0.3, cy + t * 0.07),
                vec2(cx + t * 0.5, cy),
                acier,
            );
        }
    }
}

// `moule_dispo` : vrai aux niveaux où l'on peut récupérer du métal fondu (touche F)
fn dessiner_poste(poste: &Poste, temps: f32, duree_forge: f32, moule_dispo: bool) {
    let px = poste.x as f32 * TUILE;
    let py = DECALAGE_Y + poste.y as f32 * TUILE;
    let sx = px + TUILE / 2.0; // centre du plateau
    let sy = py + 22.0;

    let (haut, face, nom) = match poste.genre {
        Genre::CaisseAcier => (rgb(104, 114, 128), rgb(70, 78, 92), "ACIER"),
        Genre::CaisseBois => (rgb(140, 100, 60), rgb(100, 68, 38), "BOIS"),
        Genre::Forge(_) => (rgb(86, 84, 92), rgb(52, 44, 48), "FORGE"),
        Genre::Menuiserie(_) => (rgb(186, 150, 100), rgb(122, 90, 54), "SCIE"),
        Genre::Assemblage { .. } => (rgb(96, 92, 112), rgb(62, 58, 80), "ASSEMBL."),
        Genre::Table(_) => (rgb(172, 134, 88), rgb(118, 84, 48), "TABLE"),
        Genre::Client(_) => (rgb(202, 166, 116), rgb(124, 72, 52), "CLIENT"),
        Genre::Moule(_) => (rgb(92, 86, 90), rgb(56, 50, 54), "MOULE"),
        Genre::Poubelle => (rgb(100, 106, 110), rgb(64, 68, 72), "POUBELLE"),
    };

    // Meuble vu en 3/4 : plateau + face avant
    draw_rectangle(px + 1.0, py + 1.0, TUILE - 2.0, TUILE - 2.0, rgb(28, 22, 20));
    draw_rectangle(px + 2.0, py + 2.0, TUILE - 4.0, TUILE - 20.0, haut);
    draw_rectangle(px + 2.0, py + 2.0, TUILE - 4.0, 2.0, eclaircir(haut, 0.12));
    draw_rectangle(px + 2.0, py + TUILE - 18.0, TUILE - 4.0, 16.0, face);
    draw_rectangle(px + 2.0, py + TUILE - 18.0, TUILE - 4.0, 2.0, rgba(0, 0, 0, 60));
    draw_text(nom, px + 7.0, py + TUILE - 5.0, 13.0, BLACK);
    draw_text(nom, px + 6.0, py + TUILE - 6.0, 13.0, WHITE);

    // Contenu et décoration
    match poste.genre {
        Genre::CaisseAcier => {
            dessiner_piece(Piece::Acier, sx - 11.0, sy + 7.0, 26.0);
            dessiner_piece(Piece::Acier, sx + 11.0, sy + 7.0, 26.0);
            dessiner_piece(Piece::Acier, sx, sy - 5.0, 26.0);
        }
        Genre::CaisseBois => {
            dessiner_piece(Piece::Bois, sx - 3.0, sy + 7.0, 26.0);
            dessiner_piece(Piece::Bois, sx + 3.0, sy - 3.0, 26.0);
            dessiner_piece(Piece::Bois, sx - 4.0, sy - 11.0, 26.0);
        }
        Genre::Forge(etat) => {
            // Bouche du four
            draw_rectangle(px + 9.0, py + 7.0, TUILE - 18.0, 22.0, rgb(20, 14, 14));
            draw_rectangle_lines(px + 9.0, py + 7.0, TUILE - 18.0, 22.0, 2.0, rgb(120, 110, 110));
            match etat {
                EtatForge::Vide => {
                    for i in 0..4 {
                        draw_circle(px + 17.0 + i as f32 * 8.5, py + 25.0, 2.5, rgb(140, 40, 20));
                    }
                }
                EtatForge::EnCours(ecoule) => {
                    for i in 0..5 {
                        let x = px + 15.0 + i as f32 * 7.5;
                        let h = 8.0 + ((temps * 9.0 + i as f32 * 1.7).sin() * 0.5 + 0.5) * 10.0;
                        draw_triangle(
                            vec2(x - 4.5, py + 28.0),
                            vec2(x + 4.5, py + 28.0),
                            vec2(x, py + 28.0 - h),
                            ORANGE,
                        );
                        draw_triangle(
                            vec2(x - 2.5, py + 28.0),
                            vec2(x + 2.5, py + 28.0),
                            vec2(x, py + 28.0 - h * 0.55),
                            YELLOW,
                        );
                    }
                    barre(px + 8.0, py + 33.0, TUILE - 16.0, ecoule / duree_forge, ORANGE);
                }
                EtatForge::Prete => {
                    for i in 0..4 {
                        draw_circle(px + 17.0 + i as f32 * 8.5, py + 25.0, 2.5, rgb(140, 40, 20));
                    }
                    draw_circle(sx, py + 18.0, 19.0, rgba(120, 255, 140, 70));
                    dessiner_piece(Piece::Lame, sx, py + 18.0, 38.0);
                    draw_circle(px + TUILE - 10.0, py + 9.0, 5.0, rgb(90, 220, 110));
                    // Rappel : F permet de prendre du métal fondu pour le moule
                    if moule_dispo {
                        draw_circle(px + 10.0, py + 9.0, 6.0, ORANGE);
                        draw_text("F", px + 7.0, py + 13.0, 12.0, BLACK);
                    }
                }
            }
        }
        Genre::Menuiserie(etat) => {
            // Étau et scie décoratifs
            draw_rectangle(px + 5.0, py + 6.0, 7.0, 14.0, rgb(90, 90, 96));
            draw_rectangle(px + 4.0, py + 18.0, 9.0, 4.0, rgb(60, 60, 66));
            draw_rectangle(px + TUILE - 13.0, py + 6.0, 6.0, 9.0, DARKBROWN);
            draw_rectangle(px + TUILE - 14.0, py + 15.0, 8.0, 22.0, rgb(190, 196, 206));
            for i in 0..5 {
                let ty = py + 17.0 + i as f32 * 4.0;
                draw_triangle(
                    vec2(px + TUILE - 14.0, ty),
                    vec2(px + TUILE - 14.0, ty + 4.0),
                    vec2(px + TUILE - 18.0, ty + 2.0),
                    rgb(190, 196, 206),
                );
            }
            match etat {
                EtatScie::Vide => {}
                EtatScie::EnCours(avancement) => {
                    dessiner_piece(Piece::Bois, sx, sy - 2.0, 34.0);
                    barre(px + 8.0, py + 33.0, TUILE - 16.0, avancement, rgb(110, 210, 100));
                }
                EtatScie::Pret => {
                    draw_circle(sx, sy - 2.0, 17.0, rgba(120, 255, 140, 70));
                    dessiner_piece(Piece::Manche, sx, sy - 2.0, 34.0);
                    draw_circle(px + TUILE - 10.0, py + 9.0, 5.0, rgb(90, 220, 110));
                }
            }
        }
        Genre::Assemblage { lame, manche, epee } => {
            // Marteau décoratif
            draw_rectangle(px + TUILE - 14.0, py + 12.0, 4.0, 24.0, DARKBROWN);
            draw_rectangle(px + TUILE - 20.0, py + 8.0, 16.0, 8.0, rgb(130, 134, 144));
            if lame {
                dessiner_piece(Piece::Lame, sx - 6.0, py + 14.0, 30.0);
            }
            if manche {
                dessiner_piece(Piece::Manche, sx - 6.0, py + 30.0, 30.0);
            }
            if epee {
                draw_circle(sx - 4.0, py + 22.0, 20.0, rgba(120, 255, 140, 70));
                dessiner_piece(Piece::Epee, sx - 4.0, py + 22.0, 40.0);
            }
        }
        Genre::Table(contenu) => {
            for i in 0..3 {
                draw_rectangle(px + 6.0, py + 10.0 + i as f32 * 10.0, TUILE - 12.0, 1.5, rgba(90, 60, 30, 120));
            }
            match contenu {
                Some(piece) => dessiner_piece(piece, sx, sy, 34.0),
                None => {}
            }
        }
        Genre::Client(commande) => {
            let demande = match commande {
                Commande::Epee => Piece::Epee,
                Commande::Pistolet => Piece::Pistolet,
            };
            // Auvent rayé
            let largeur = (TUILE - 4.0) / 6.0;
            for i in 0..6 {
                let couleur = if i % 2 == 0 { rgb(196, 52, 52) } else { rgb(244, 234, 210) };
                draw_rectangle(px + 2.0 + i as f32 * largeur, py + 2.0, largeur, 13.0, couleur);
                draw_circle(px + 2.0 + (i as f32 + 0.5) * largeur, py + 15.0, largeur / 2.0, couleur);
            }
            // Pièces d'or sur le comptoir
            draw_circle(sx - 9.0, py + 31.0, 6.0, rgb(160, 120, 20));
            draw_circle(sx - 9.0, py + 30.0, 5.0, GOLD);
            draw_circle(sx + 4.0, py + 33.0, 6.0, rgb(160, 120, 20));
            draw_circle(sx + 4.0, py + 32.0, 5.0, GOLD);
            draw_circle(sx - 3.0, py + 26.0, 6.0, rgb(160, 120, 20));
            draw_circle(sx - 3.0, py + 25.0, 5.0, GOLD);

            // Bulle de dialogue : le client attend une épée
            let flotte = (temps * 3.0).sin() * 2.0;
            let bx = px + TUILE + 4.0;
            let by = py + 12.0 + flotte;
            draw_triangle(vec2(bx - 10.0, by + 4.0), vec2(bx - 2.0, by - 2.0), vec2(bx - 2.0, by + 10.0), WHITE);
            draw_circle(bx + 14.0, by + 2.0, 17.0, rgb(40, 30, 26));
            draw_circle(bx + 14.0, by + 2.0, 15.5, WHITE);
            dessiner_piece(demande, bx + 14.0, by + 2.0, 24.0);
        }
        Genre::Moule(etat) => {
            // Bloc de fonte creusé en forme de pistolet
            draw_rectangle(px + 7.0, py + 6.0, TUILE - 14.0, 26.0, rgb(40, 40, 46));
            draw_rectangle_lines(px + 7.0, py + 6.0, TUILE - 14.0, 26.0, 2.0, rgb(130, 130, 142));
            // Le métal chaud est orange, puis il refroidit vers le gris acier
            let couleur = match etat {
                EtatMoule::Vide => rgb(16, 14, 18),
                EtatMoule::EnCours(ecoule) => melanger(rgb(255, 140, 30), rgb(140, 150, 166), ecoule / DUREE_MOULE),
                EtatMoule::Pret => rgb(170, 180, 196),
            };
            // Empreinte : le canon et la crosse
            draw_rectangle(px + 13.0, py + 11.0, 34.0, 8.0, couleur);
            draw_rectangle(px + 13.0, py + 17.0, 11.0, 12.0, couleur);
            match etat {
                EtatMoule::Vide => {}
                EtatMoule::EnCours(ecoule) => {
                    barre(px + 8.0, py + 33.0, TUILE - 16.0, ecoule / DUREE_MOULE, rgb(120, 190, 255));
                }
                EtatMoule::Pret => {
                    draw_circle(sx, py + 19.0, 19.0, rgba(120, 255, 140, 70));
                    dessiner_piece(Piece::Pistolet, sx, py + 19.0, 38.0);
                    draw_circle(px + TUILE - 10.0, py + 9.0, 5.0, rgb(90, 220, 110));
                }
            }
        }
        Genre::Poubelle => {
            draw_circle(sx, sy, 17.0, rgb(70, 74, 78));
            draw_circle(sx, sy, 13.0, rgb(22, 24, 26));
            draw_circle_lines(sx, sy, 17.0, 2.5, rgb(150, 156, 160));
            draw_circle(sx - 4.0, sy - 2.0, 3.0, rgb(120, 100, 70));
            draw_circle(sx + 4.0, sy + 3.0, 2.5, rgb(90, 90, 98));
        }
    }
}
