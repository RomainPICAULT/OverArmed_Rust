// ============================================================
//  LOGIQUE DU JEU  -  uniquement des notions vues en cours
// ============================================================
//  Ce fichier contient TOUTES les règles du jeu : la carte, les postes de
//  travail, les recettes (épée, pistolet), le joueur, les niveaux, les
//  améliorations, la boutique de skins...
//
//  Il ne connaît PAS la bibliothèque macroquad : il ne dessine rien, ne lit
//  pas le clavier lui-même et ne touche pas aux fichiers.
//    - Le clavier lui arrive déjà "traduit" dans la structure `Entrees`
//      (remplie par main.rs).
//    - Le dessin est fait par affichage.rs, qui se contente de LIRE l'état
//      de la structure `Jeu`.
//
//  Notions du cours utilisées : constantes, tableaux, fonctions, if/else,
//  loop/while/for, match, structures, méthodes (impl), énumérations avec
//  données, références & et &mut, Option, Result, Vec, String, &str,
//  &'static str, format!, conversions avec `as`, visibilité `pub` (chap. 7).
//
//  Une seule chose n'est pas listée dans le cours et est utilisée ici :
//    #[derive(Clone, Copy)]  (voir l'explication juste en dessous)
//
//  On utilise aussi quelques méthodes de la bibliothèque standard de Rust
//  (pas de bibliothèque externe) sur les textes et les nombres :
//    texte.split_whitespace()  découpe un texte aux espaces
//    texte.chars()             parcourt les caractères (chapitre 6, Chars)
//    .collect()                range le résultat dans un Vec
//    texte.parse()             convertit "120" en nombre ; renvoie un Result
//    .unwrap_or(0)             valeur du Result, ou 0 en cas d'erreur (chapitre 5)
//    x.floor(), x.sqrt()       arrondi vers le bas, racine carrée (f32)
// ============================================================

// ------------------------------------------------------------
// [HORS COURS] #[derive(Clone, Copy)]
// ------------------------------------------------------------
// Par défaut, en Rust, une valeur est DÉPLACÉE quand on l'affecte à une autre
// variable (transfert de propriété, chapitre 4) : l'ancienne variable devient
// inutilisable. Les types primitifs (i32, f32, bool, char...) ne sont pas
// déplacés mais COPIÉS, car ils implémentent le trait `Copy`.
//
// `#[derive(Clone, Copy)]` placé au-dessus d'une enum ou d'une structure
// demande au compilateur d'écrire automatiquement l'implémentation des traits
// `Clone` et `Copy` (chapitre 8) pour ce type. Le type se comporte alors comme
// un nombre : `let a = b;` copie b au lieu de le déplacer.
// C'est possible uniquement si tous les champs sont eux-mêmes copiables
// (pas de String ni de Vec à l'intérieur).
//
// On s'en sert ici pour pouvoir écrire par exemple `let genre = poste.genre;`
// ou `match self.genre { ... }` sans "voler" la valeur au poste.
// ------------------------------------------------------------

// ---------- Constantes (chapitre 1) ----------
pub const LARGEUR: usize = 16; // largeur de la carte en cases
pub const HAUTEUR: usize = 9; // hauteur de la carte en cases

pub const RAYON: f32 = 0.3; // rayon du joueur (en cases)
pub const VITESSE: f32 = 4.0; // cases par seconde
pub const PORTEE: f32 = 1.0; // distance d'interaction devant le joueur

pub const PRIX_EPEE: u32 = 50;
pub const PRIX_PISTOLET: u32 = 80;
pub const DUREE_FORGE: f32 = 4.0; // secondes pour forger une lame (sans amélioration)
pub const DUREE_SCIE: f32 = 2.0; // secondes de travail pour sculpter un manche (sans amélioration)
pub const DUREE_MOULE: f32 = 3.0; // secondes de refroidissement du métal dans le moule

// Premier niveau (indice 1 = niveau 2) où les clients demandent des pistolets
pub const NIVEAU_PISTOLET: usize = 1;

// Boutique de skins
pub const NB_SKINS: usize = 12;
pub const COLONNES_SKINS: usize = 4;

// ---------- Niveaux et améliorations ----------
pub const NB_NIVEAUX: usize = 3;
pub const NB_AMELIORATIONS: usize = 6;

// Numéro de chaque amélioration. Ces numéros servent d'indice dans le
// tableau `bonus` de la structure Jeu : bonus[BOTTES] = combien de fois
// on a choisi les bottes.
pub const BOTTES: usize = 0; // vitesse du joueur
pub const FORGE_RAPIDE: usize = 1; // la forge chauffe plus vite
pub const SCIE_AFFUTEE: usize = 2; // le manche se sculpte plus vite
pub const SABLIER: usize = 3; // plus de temps à chaque niveau
pub const CLIENT_CONCILIANT: usize = 4; // une épée de moins à livrer
pub const POURBOIRE: usize = 5; // chaque épée livrée rend du temps

// Les cartes (tableau de chaînes, chapitres 1 et 6), une par niveau
//  # mur   w fenêtre   k torche   R râtelier d'armes   O tonneau
//  . sol   r tapis     P départ du joueur
//  A caisse d'acier  B caisse de bois  F forge  M menuiserie
//  S assemblage      T table           C client  X poubelle
//  U moule (niveaux 2 et 3 : on y verse le métal fondu pour couler un pistolet)
pub const CARTES: [[&str; HAUTEUR]; NB_NIVEAUX] = [
    // Niveau 1 : l'atelier (la carte d'origine)
    [
        "#wAB#kF#kM#S#w##",
        "#..............#",
        "C..rrrrrrrr....R",
        "#..rrTTrrrr....R",
        "C..rrrrrrrr....X",
        "#..............#",
        "#.O.....P....O.#",
        "#..............#",
        "################",
    ],
    // Niveau 2 : le grand comptoir (deux blocs de tables au milieu)
    [
        "#wAB#kFUkM#S#w##",
        "#..............#",
        "C..rrrrrrrrr...R",
        "#..OTT....TTO..R",
        "C..rrrrrrrrr...X",
        "#..............#",
        "#.O.....P....O.#",
        "#..............#",
        "################",
    ],
    // Niveau 3 : les trois salles (deux murs séparent la forge du client)
    [
        "#wA#kFUk#w#S#B##",
        "#..............#",
        "C...#......#...M",
        "#...#.rTTr.#...#",
        "C...#......#...X",
        "#..............#",
        "#.O.....P....O.#",
        "#..............#",
        "################",
    ],
];

// ---------- Enumérations (chapitre 3) ----------

#[derive(Clone, Copy)]
pub enum Piece {
    Acier,
    Bois,
    Lame,
    Manche,
    Epee,
    MetalFondu, // un creuset de métal en fusion, pris à la forge (touche F)
    Pistolet,   // sort du moule après refroidissement
}

// Liste des objets que le client veut
#[derive(Clone, Copy)]
pub enum Commande {
    Epee,
    Pistolet,
}

#[derive(Clone, Copy)]
pub enum EtatMoule {
    Vide,
    EnCours(f32), // secondes écoulées depuis qu'on a versé le métal
    Pret,
}

#[derive(Clone, Copy)]
pub enum EtatForge {
    Vide,
    EnCours(f32), // secondes écoulées
    Prete,
}

#[derive(Clone, Copy)]
pub enum EtatScie {
    Vide,
    EnCours(f32), // avancement entre [0.0,1.0]
    Pret,
}

// Tous les postes de travail
#[derive(Clone, Copy)]
pub enum Genre {
    CaisseAcier,
    CaisseBois,
    Forge(EtatForge),
    Menuiserie(EtatScie),
    Assemblage { lame: bool, manche: bool, epee: bool },
    Table(Option<Piece>),
    Client(Commande),
    Moule(EtatMoule),
    Poubelle,
}

// Ce qu'une interaction peut déclencher dans la partie
pub enum Evenement {
    Rien,
    Livree(Commande), // détection objet livré
}

pub enum Partie {
    Menu,     // écran d'accueil
    Boutique, // achat et choix des skins
    EnCours,
    Amelioration, // niveau réussi : le joueur choisit une amélioration
    Gagnee,       // les 3 niveaux sont terminés
    Perdue,
}

#[derive(Clone, Copy)]
pub enum Rarete {
    Commun,
    Rare,
    Epique,
    Legendaire,
}

// ---------- Structures (chapitre 3) ----------

pub struct Poste {
    pub x: usize,
    pub y: usize,
    pub genre: Genre,
}

pub struct Joueur {
    pub x: f32, // position du centre, en cases
    pub y: f32,
    pub dir_x: f32, // direction regardée
    pub dir_y: f32,
    pub main: Option<Piece>,
    pub phase: f32, // pour l'animation de marche
    pub bouge: bool,
}

// Les touches utiles pour cette image, déjà lues par main.rs.
// La logique ne sait pas QUELLE touche physique a été utilisée
// (flèche, Z ou W...) : elle sait juste "le joueur veut aller en haut".
pub struct Entrees {
    // Touches MAINTENUES (déplacement du forgeron)
    pub gauche: bool,
    pub droite: bool,
    pub haut: bool,
    pub bas: bool,
    // Touches qui viennent d'être APPUYÉES (vrai pendant une seule image)
    pub appui_gauche: bool,
    pub appui_droite: bool,
    pub appui_haut: bool,
    pub appui_bas: bool,
    pub espace: bool,
    pub entree: bool,
    pub echap: bool,
    pub f: bool,
    pub r: bool,
    pub b: bool,
    // Touche E maintenue (sculpter le bois)
    pub e_maintenu: bool,
    // Touches 1, 2, 3 de l'écran de choix : Some(0), Some(1), Some(2)
    pub chiffre: Option<usize>,
    // Carte cliquée à la souris (écran de choix ou boutique)
    pub clic: Option<usize>,
}

// Générateur de nombres "au hasard", écrit uniquement avec les notions du
// cours (une structure, une méthode et des calculs sur des entiers).
// Principe (générateur congruentiel linéaire) : à chaque tirage, on remplace
// la graine par (graine * 1103515245 + 12345) modulo 2^31. La suite obtenue
// a l'air aléatoire. On part d'une graine différente à chaque lancement
// (main.rs utilise l'heure), sinon les tirages seraient toujours les mêmes.
#[derive(Clone, Copy)]
pub struct Hasard {
    graine: u64,
}

impl Hasard {
    pub fn new(graine: u64) -> Hasard {
        Hasard {
            graine: graine % 2147483648,
        }
    }

    // Nombre entier au hasard entre 0 (inclus) et max (exclu)
    pub fn entier(&mut self, max: usize) -> usize {
        // graine < 2^31 et 1103515245 < 2^31 : le produit tient dans un u64
        self.graine = (self.graine * 1103515245 + 12345) % 2147483648;
        // Les chiffres de droite de ce générateur sont peu "aléatoires" :
        // on garde ceux de gauche en divisant par 65536.
        ((self.graine / 65536) as usize) % max
    }
}

// Or en banque et skins, conservés d'une partie à l'autre.
// La lecture / l'écriture du fichier se fait dans main.rs : ici on ne fait
// que convertir le profil en texte et inversement (chapitre 6).
#[derive(Clone, Copy)]
pub struct Profil {
    pub or: u32,                   // or en banque (ajouté à la fin de chaque partie)
    pub possede: [bool; NB_SKINS], // skins achetés
    pub equipe: usize,             // skin porté
}

pub struct Jeu {
    pub joueur: Joueur,
    pub grille: [[char; LARGEUR]; HAUTEUR],
    pub solide: [[bool; LARGEUR]; HAUTEUR],
    pub postes: Vec<Poste>,
    pub temps_restant: f32,
    pub temps_total: f32, // durée du niveau (pour la barre de temps)
    pub horloge: f32,     // temps écoulé, pour les animations
    pub niveau: usize,    // 0, 1 ou 2 (affiché 1, 2 ou 3)
    pub objectif: u32,    // armes à livrer dans ce niveau
    pub livrees: u32,
    pub argent: u32,     // or gagné pendant cette partie
    pub profil: Profil,  // or en banque et skins (conservés d'une partie à l'autre)
    pub quitter: bool,   // vrai quand le joueur quitte depuis le menu
    pub bonus: [u32; NB_AMELIORATIONS], // combien de fois chaque amélioration a été prise
    pub propositions: Vec<usize>, // les 3 améliorations proposées à l'écran de choix
    pub choix: usize,    // la carte actuellement sélectionnée
    pub etat: Partie,
    pub message: String,
    pub message_timer: f32,
    pub hasard: Hasard,
    // Postes (x, y) où une arme vient d'être livrée pendant cette image.
    // affichage.rs s'en sert pour faire pleuvoir des pièces d'or.
    pub livraisons: Vec<(usize, usize)>,
    // Vrai quand le profil a changé : main.rs l'écrit alors dans le fichier.
    pub sauvegarde_demandee: bool,
}

// ---------- Profil du joueur ----------

impl Profil {
    pub fn neuf() -> Profil {
        let mut possede = [false; NB_SKINS];
        possede[0] = true; // le skin de départ est offert
        Profil {
            or: 0,
            possede,
            equipe: 0,
        }
    }

    // Lit le texte de sauvegarde ("or skin_porte 101000000000")
    pub fn depuis_texte(texte: &str) -> Profil {
        let mut profil = Profil::neuf();
        let morceaux: Vec<&str> = texte.split_whitespace().collect();
        if morceaux.len() >= 3 {
            profil.or = morceaux[0].parse().unwrap_or(0);
            let equipe: usize = morceaux[1].parse().unwrap_or(0);
            let lettres: Vec<char> = morceaux[2].chars().collect();
            for i in 0..NB_SKINS {
                if i < lettres.len() && lettres[i] == '1' {
                    profil.possede[i] = true;
                }
            }
            if equipe < NB_SKINS && profil.possede[equipe] {
                profil.equipe = equipe;
            }
        }
        profil
    }

    // Fabrique le texte à écrire dans le fichier de sauvegarde
    pub fn vers_texte(&self) -> String {
        let mut lettres = String::new();
        for i in 0..NB_SKINS {
            if self.possede[i] {
                lettres.push('1');
            } else {
                lettres.push('0');
            }
        }
        format!("{} {} {}", self.or, self.equipe, lettres)
    }
}

// Textes sans accents : la police du jeu n'en a pas
pub fn nom_skin(i: usize) -> &'static str {
    match i {
        0 => "Forgeron",
        1 => "Apprenti",
        2 => "Paysan",
        3 => "Cendre",
        4 => "Marin",
        5 => "Ranger",
        6 => "Rubis",
        7 => "Mage",
        8 => "Glace",
        9 => "Magma",
        10 => "Roi dore",
        _ => "Arc-en-ciel",
    }
}

pub fn rarete_skin(i: usize) -> Rarete {
    match i {
        0..=3 => Rarete::Commun,
        4..=6 => Rarete::Rare,
        7..=9 => Rarete::Epique,
        _ => Rarete::Legendaire,
    }
}

pub fn prix_skin(i: usize) -> u32 {
    match i {
        0 => 0,
        1 => 100,
        2 => 100,
        3 => 150,
        4 => 400,
        5 => 400,
        6 => 450,
        7 => 900,
        8 => 900,
        9 => 1000,
        10 => 2000,
        _ => 2500,
    }
}

pub fn nom_rarete(r: Rarete) -> &'static str {
    match r {
        Rarete::Commun => "COMMUN",
        Rarete::Rare => "RARE",
        Rarete::Epique => "EPIQUE",
        Rarete::Legendaire => "LEGENDAIRE",
    }
}

// ---------- Logique des postes (chapitres 3, 5 et 7) ----------

fn prendre(main: &mut Option<Piece>, piece: Piece) -> Result<Evenement, &'static str> {
    match *main {
        Some(_) => Err("Vos mains sont pleines !"),
        None => {
            *main = Some(piece);
            Ok(Evenement::Rien)
        }
    }
}

// Si lame + manche sont présents, l'épée est assemblée
fn etat_assemblage(lame: bool, manche: bool) -> Genre {
    if lame && manche {
        Genre::Assemblage {
            lame: false,
            manche: false,
            epee: true,
        }
    } else {
        Genre::Assemblage {
            lame,
            manche,
            epee: false,
        }
    }
}

impl Poste {
    // Appui sur ESPACE devant ce poste.
    // Ok(..) : l'action a fonctionné / Err(..) : message d'erreur à afficher
    fn interagir(&mut self, main: &mut Option<Piece>) -> Result<Evenement, &'static str> {
        match self.genre {
            Genre::CaisseAcier => prendre(main, Piece::Acier),
            Genre::CaisseBois => prendre(main, Piece::Bois),

            Genre::Forge(etat) => match etat {
                EtatForge::Vide => match *main {
                    Some(Piece::Acier) => {
                        *main = None;
                        self.genre = Genre::Forge(EtatForge::EnCours(0.0));
                        Ok(Evenement::Rien)
                    }
                    Some(_) => Err("La forge n'accepte que l'acier"),
                    None => Err("Rien a mettre dans la forge"),
                },
                EtatForge::EnCours(_) => Err("La lame chauffe encore..."),
                EtatForge::Prete => match *main {
                    None => {
                        *main = Some(Piece::Lame);
                        self.genre = Genre::Forge(EtatForge::Vide);
                        Ok(Evenement::Rien)
                    }
                    Some(_) => Err("Vos mains sont pleines !"),
                },
            },

            Genre::Menuiserie(etat) => match etat {
                EtatScie::Vide => match *main {
                    Some(Piece::Bois) => {
                        *main = None;
                        self.genre = Genre::Menuiserie(EtatScie::EnCours(0.0));
                        Ok(Evenement::Rien)
                    }
                    Some(_) => Err("On ne sculpte que le bois"),
                    None => Err("Rien a sculpter"),
                },
                EtatScie::EnCours(_) => Err("Maintenez E pour sculpter !"),
                EtatScie::Pret => match *main {
                    None => {
                        *main = Some(Piece::Manche);
                        self.genre = Genre::Menuiserie(EtatScie::Vide);
                        Ok(Evenement::Rien)
                    }
                    Some(_) => Err("Vos mains sont pleines !"),
                },
            },

            Genre::Assemblage { lame, manche, epee } => match *main {
                Some(Piece::Lame) => {
                    if epee {
                        Err("Recuperez d'abord l'epee !")
                    } else if lame {
                        Err("Il y a deja une lame ici")
                    } else {
                        *main = None;
                        self.genre = etat_assemblage(true, manche);
                        Ok(Evenement::Rien)
                    }
                }
                Some(Piece::Manche) => {
                    if epee {
                        Err("Recuperez d'abord l'epee !")
                    } else if manche {
                        Err("Il y a deja un manche ici")
                    } else {
                        *main = None;
                        self.genre = etat_assemblage(lame, true);
                        Ok(Evenement::Rien)
                    }
                }
                Some(_) => Err("Cet objet ne sert pas ici"),
                None => {
                    if epee {
                        *main = Some(Piece::Epee);
                        self.genre = etat_assemblage(false, false);
                        Ok(Evenement::Rien)
                    } else {
                        Err("Rien a recuperer")
                    }
                }
            },

            Genre::Table(contenu) => match (contenu, *main) {
                (None, Some(piece)) => {
                    self.genre = Genre::Table(Some(piece));
                    *main = None;
                    Ok(Evenement::Rien)
                }
                (Some(piece), None) => {
                    self.genre = Genre::Table(None);
                    *main = Some(piece);
                    Ok(Evenement::Rien)
                }
                (Some(_), Some(_)) => Err("La table est deja occupee"),
                (None, None) => Err("Rien a poser ni a prendre"),
            },

            // Le client n'accepte que l'arme qu'il a demandée
            Genre::Client(commande) => match *main {
                Some(Piece::Epee) => match commande {
                    Commande::Epee => {
                        *main = None;
                        Ok(Evenement::Livree(Commande::Epee))
                    }
                    Commande::Pistolet => Err("Ce client veut un pistolet !"),
                },
                Some(Piece::Pistolet) => match commande {
                    Commande::Pistolet => {
                        *main = None;
                        Ok(Evenement::Livree(Commande::Pistolet))
                    }
                    Commande::Epee => Err("Ce client veut une epee !"),
                },
                Some(_) => Err(texte_demande(commande)),
                None => Err("Vous n'avez rien a livrer"),
            },

            // Le moule : on y verse le métal fondu, il refroidit, on récupère le pistolet
            Genre::Moule(etat) => match etat {
                EtatMoule::Vide => match *main {
                    Some(Piece::MetalFondu) => {
                        *main = None;
                        self.genre = Genre::Moule(EtatMoule::EnCours(0.0));
                        Ok(Evenement::Rien)
                    }
                    Some(_) => Err("Le moule attend du metal fondu"),
                    None => Err("Rien a verser dans le moule"),
                },
                EtatMoule::EnCours(_) => Err("Le metal refroidit encore..."),
                EtatMoule::Pret => match *main {
                    None => {
                        *main = Some(Piece::Pistolet);
                        self.genre = Genre::Moule(EtatMoule::Vide);
                        Ok(Evenement::Rien)
                    }
                    Some(_) => Err("Vos mains sont pleines !"),
                },
            },

            Genre::Poubelle => match *main {
                Some(_) => {
                    *main = None;
                    Ok(Evenement::Rien)
                }
                None => Err("Rien a jeter"),
            },
        }
    }

    // Appelé à chaque image : la forge chauffe toute seule.
    // `duree_forge` dépend des améliorations (voir Jeu::duree_forge).
    fn avancer(&mut self, dt: f32, duree_forge: f32) {
        match self.genre {
            Genre::Forge(EtatForge::EnCours(t)) => {
                let nouveau = t + dt;
                if nouveau >= duree_forge {
                    self.genre = Genre::Forge(EtatForge::Prete);
                } else {
                    self.genre = Genre::Forge(EtatForge::EnCours(nouveau));
                }
            }
            // Le métal versé dans le moule refroidit tout seul
            Genre::Moule(EtatMoule::EnCours(t)) => {
                let nouveau = t + dt;
                if nouveau >= DUREE_MOULE {
                    self.genre = Genre::Moule(EtatMoule::Pret);
                } else {
                    self.genre = Genre::Moule(EtatMoule::EnCours(nouveau));
                }
            }
            _ => {}
        }
    }

    // Touche F devant la forge prête : on récupère du métal fondu
    // (au lieu d'une lame, qu'on obtient avec ESPACE).
    fn prendre_metal_fondu(&mut self, main: &mut Option<Piece>) -> Result<(), &'static str> {
        match self.genre {
            Genre::Forge(EtatForge::Prete) => match *main {
                None => {
                    *main = Some(Piece::MetalFondu);
                    self.genre = Genre::Forge(EtatForge::Vide);
                    Ok(())
                }
                Some(_) => Err("Vos mains sont pleines !"),
            },
            Genre::Forge(EtatForge::EnCours(_)) => Err("Le metal chauffe encore..."),
            Genre::Forge(EtatForge::Vide) => Err("La forge est vide"),
            _ => Err("F : a la forge, pour recuperer du metal fondu"),
        }
    }

    // Appelé tant que le joueur maintient E devant ce poste.
    // `duree_scie` dépend des améliorations (voir Jeu::duree_scie).
    fn travailler(&mut self, dt: f32, duree_scie: f32) {
        match self.genre {
            Genre::Menuiserie(EtatScie::EnCours(avancement)) => {
                let nouveau = avancement + dt / duree_scie;
                if nouveau >= 1.0 {
                    self.genre = Genre::Menuiserie(EtatScie::Pret);
                } else {
                    self.genre = Genre::Menuiserie(EtatScie::EnCours(nouveau));
                }
            }
            _ => {}
        }
    }
}

// Ce que va demander un client : au niveau 1 toujours une épée,
// à partir du niveau 2 une chance sur deux de vouloir un pistolet.
fn commande_aleatoire(niveau: usize, hasard: &mut Hasard) -> Commande {
    if niveau >= NIVEAU_PISTOLET && hasard.entier(100) < 50 {
        Commande::Pistolet
    } else {
        Commande::Epee
    }
}

fn texte_demande(commande: Commande) -> &'static str {
    match commande {
        Commande::Epee => "Le client veut une epee !",
        Commande::Pistolet => "Le client veut un pistolet !",
    }
}

// ---------- Réglages des niveaux ----------
// Pour équilibrer le jeu, il suffit de modifier les chiffres ci-dessous.

pub fn nom_niveau(niveau: usize) -> &'static str {
    match niveau {
        0 => "L'atelier",
        1 => "Le grand comptoir",
        _ => "Les trois salles",
    }
}

// Nombre d'armes à livrer (avant l'amélioration "Client conciliant")
fn objectif_niveau(niveau: usize) -> u32 {
    match niveau {
        0 => 3,
        1 => 5,
        _ => 6,
    }
}

// Temps disponible en secondes (avant l'amélioration "Sablier")
fn temps_niveau(niveau: usize) -> f32 {
    match niveau {
        0 => 120.0,
        1 => 130.0,
        _ => 130.0,
    }
}

// ---------- Textes des améliorations (sans accents : la police du jeu n'en a pas) ----------

pub fn nom_amelioration(id: usize) -> &'static str {
    match id {
        BOTTES => "Bottes legeres",
        FORGE_RAPIDE => "Forge rapide",
        SCIE_AFFUTEE => "Scie affutee",
        SABLIER => "Sablier",
        CLIENT_CONCILIANT => "Client conciliant",
        _ => "Pourboire",
    }
}

// Deux lignes de description pour la carte de choix
pub fn description_amelioration(id: usize) -> [&'static str; 2] {
    match id {
        BOTTES => ["Vitesse de deplacement", "+25 % (+1 case/seconde)"],
        FORGE_RAPIDE => ["La lame chauffe plus vite", "-1.2 s par lame"],
        SCIE_AFFUTEE => ["Le manche se sculpte", "0.7 s plus vite"],
        SABLIER => ["+20 secondes", "a chaque niveau"],
        CLIENT_CONCILIANT => ["-1 epee a livrer", "a chaque niveau"],
        _ => ["+4 secondes de temps", "pour chaque epee livree"],
    }
}

// ---------- Logique de la partie ----------

impl Jeu {
    // Au lancement : on part du profil chargé (or, skins) et on affiche le menu
    pub fn new(profil: Profil, hasard: Hasard) -> Jeu {
        let mut jeu = Jeu::construire(0, [0; NB_AMELIORATIONS], 0, profil, hasard);
        jeu.etat = Partie::Menu;
        jeu.message_timer = 0.0;
        jeu
    }

    // Construit un niveau. On garde d'un niveau à l'autre :
    // les améliorations (`bonus`), l'or gagné (`argent`), le profil et le hasard.
    fn construire(niveau: usize, bonus: [u32; NB_AMELIORATIONS], argent: u32, profil: Profil, hasard: Hasard) -> Jeu {
        let mut hasard = hasard;
        let mut grille = [[' '; LARGEUR]; HAUTEUR];
        let mut solide = [[false; LARGEUR]; HAUTEUR];
        let mut postes: Vec<Poste> = Vec::new();
        let mut depart_x: f32 = 1.5;
        let mut depart_y: f32 = 1.5;

        // On lit la carte caractère par caractère
        for y in 0..HAUTEUR {
            let ligne: Vec<char> = CARTES[niveau][y].chars().collect();
            for x in 0..LARGEUR {
                let c = if x < ligne.len() { ligne[x] } else { '#' };
                grille[y][x] = c;

                let genre = match c {
                    'A' => Some(Genre::CaisseAcier),
                    'B' => Some(Genre::CaisseBois),
                    'F' => Some(Genre::Forge(EtatForge::Vide)),
                    'M' => Some(Genre::Menuiserie(EtatScie::Vide)),
                    'S' => Some(Genre::Assemblage {
                        lame: false,
                        manche: false,
                        epee: false,
                    }),
                    'T' => Some(Genre::Table(None)),
                    'U' => Some(Genre::Moule(EtatMoule::Vide)),
                    'C' => Some(Genre::Client(commande_aleatoire(niveau, &mut hasard))),
                    'X' => Some(Genre::Poubelle),
                    _ => None,
                };

                match genre {
                    Some(g) => {
                        postes.push(Poste { x, y, genre: g });
                        solide[y][x] = true;
                    }
                    None => match c {
                        '#' | 'w' | 'k' | 'R' | 'O' => {
                            solide[y][x] = true;
                        }
                        'P' => {
                            depart_x = x as f32 + 0.5;
                            depart_y = y as f32 + 0.5;
                            grille[y][x] = '.';
                        }
                        _ => {}
                    },
                }
            }
        }

        // Temps du niveau (+20 s par Sablier) et objectif (-1 par Client conciliant, minimum 1)
        let temps = temps_niveau(niveau) + bonus[SABLIER] as f32 * 20.0;
        let base = objectif_niveau(niveau);
        let retrait = bonus[CLIENT_CONCILIANT];
        let objectif = if base > retrait { base - retrait } else { 1 };

        Jeu {
            joueur: Joueur {
                x: depart_x,
                y: depart_y,
                dir_x: 0.0,
                dir_y: -1.0,
                main: None,
                phase: 0.0,
                bouge: false,
            },
            grille,
            solide,
            postes,
            temps_restant: temps,
            temps_total: temps,
            horloge: 0.0,
            niveau,
            objectif,
            livrees: 0,
            argent,
            profil,
            quitter: false,
            bonus,
            propositions: Vec::new(),
            choix: 0,
            etat: Partie::EnCours,
            message: if niveau == NIVEAU_PISTOLET {
                format!("Niveau {} : {} - nouveau : le pistolet !", niveau + 1, nom_niveau(niveau))
            } else {
                format!("Niveau {} : {}", niveau + 1, nom_niveau(niveau))
            },
            message_timer: 2.5,
            hasard,
            livraisons: Vec::new(),
            sauvegarde_demandee: false,
        }
    }

    // Recommence une partie au niveau 1 (on garde le profil et le hasard)
    fn nouvelle_partie(&mut self) {
        *self = Jeu::construire(0, [0; NB_AMELIORATIONS], 0, self.profil, self.hasard);
    }

    // ---------- Améliorations (roguelike) ----------

    // Vitesse du joueur : +1 case/seconde par paire de Bottes
    fn vitesse(&self) -> f32 {
        VITESSE + self.bonus[BOTTES] as f32
    }

    // Durée de chauffe de la forge : -1.2 s par Forge rapide (minimum 1 s)
    pub fn duree_forge(&self) -> f32 {
        let d = DUREE_FORGE - self.bonus[FORGE_RAPIDE] as f32 * 1.2;
        if d < 1.0 {
            1.0
        } else {
            d
        }
    }

    // Durée de sculpture du manche : -0.7 s par Scie affutée (minimum 0.5 s)
    fn duree_scie(&self) -> f32 {
        let d = DUREE_SCIE - self.bonus[SCIE_AFFUTEE] as f32 * 0.7;
        if d < 0.5 {
            0.5
        } else {
            d
        }
    }

    // Texte listant les améliorations prises, ex. "Bottes legeres x1   Sablier x1"
    pub fn resume_bonus(&self) -> String {
        let mut texte = String::new();
        for id in 0..NB_AMELIORATIONS {
            if self.bonus[id] > 0 {
                texte.push_str(&format!("{} x{}   ", nom_amelioration(id), self.bonus[id]));
            }
        }
        texte
    }

    // Tire 3 améliorations différentes au hasard pour l'écran de choix
    fn preparer_choix(&mut self) {
        self.propositions = Vec::new();
        while self.propositions.len() < 3 {
            let id = self.hasard.entier(NB_AMELIORATIONS);
            let mut deja_la = false;
            for i in 0..self.propositions.len() {
                if self.propositions[i] == id {
                    deja_la = true;
                }
            }
            if !deja_la {
                self.propositions.push(id);
            }
        }
        self.choix = 0;
        self.message_timer = 0.0; // pas de message qui traîne sous l'écran de choix
    }

    // Écran de choix : flèches (ou Q/D) + ENTREE/ESPACE, touches 1/2/3, ou clic.
    // Dès qu'une carte est validée, on passe au niveau suivant.
    fn gerer_choix(&mut self, e: &Entrees) {
        let nombre = self.propositions.len();
        let mut valide: Option<usize> = None;

        if e.appui_droite && self.choix + 1 < nombre {
            self.choix += 1;
        }
        if e.appui_gauche && self.choix > 0 {
            self.choix -= 1;
        }
        if e.entree || e.espace {
            valide = Some(self.choix);
        }
        match e.chiffre {
            Some(i) => valide = Some(i),
            None => {}
        }
        match e.clic {
            Some(i) => valide = Some(i),
            None => {}
        }

        match valide {
            Some(i) => {
                if i < nombre {
                    self.valider_choix(i);
                }
            }
            None => {}
        }
    }

    // Enregistre l'amélioration choisie et charge le niveau suivant
    fn valider_choix(&mut self, i: usize) {
        let id = self.propositions[i];
        let mut bonus = self.bonus; // copie du tableau
        bonus[id] += 1;
        *self = Jeu::construire(self.niveau + 1, bonus, self.argent, self.profil, self.hasard);
    }

    // Ajoute l'or de la partie à l'or en banque (utilisable dans la boutique)
    fn encaisser(&mut self) {
        self.profil.or += self.argent;
        self.sauvegarde_demandee = true;
    }

    fn ouvrir_boutique(&mut self) {
        self.etat = Partie::Boutique;
        self.choix = self.profil.equipe; // le curseur démarre sur le skin porté
        self.message_timer = 0.0;
    }

    // Écran d'accueil : ENTREE = jouer, B = boutique, ECHAP = quitter
    fn gerer_menu(&mut self, e: &Entrees) {
        if e.entree || e.espace {
            self.nouvelle_partie();
        } else if e.b {
            self.ouvrir_boutique();
        } else if e.echap {
            self.quitter = true;
        }
    }

    // Boutique : flèches (ou ZQSD) pour se déplacer dans la grille,
    // ENTREE / ESPACE / clic pour acheter ou équiper, ECHAP pour revenir au menu.
    fn gerer_boutique(&mut self, e: &Entrees) {
        if e.echap {
            self.etat = Partie::Menu;
            self.message_timer = 0.0;
            return;
        }

        if e.appui_droite && (self.choix % COLONNES_SKINS) < COLONNES_SKINS - 1 && self.choix + 1 < NB_SKINS {
            self.choix += 1;
        }
        if e.appui_gauche && (self.choix % COLONNES_SKINS) > 0 {
            self.choix -= 1;
        }
        if e.appui_bas && self.choix + COLONNES_SKINS < NB_SKINS {
            self.choix += COLONNES_SKINS;
        }
        if e.appui_haut && self.choix >= COLONNES_SKINS {
            self.choix -= COLONNES_SKINS;
        }

        let mut valide = e.entree || e.espace;

        // Clic de souris sur une carte
        match e.clic {
            Some(i) => {
                if i < NB_SKINS {
                    self.choix = i;
                    valide = true;
                }
            }
            None => {}
        }

        if valide {
            let i = self.choix;
            self.acheter_ou_equiper(i);
        }
    }

    // Skin déjà acheté : on l'équipe. Sinon on l'achète si on a assez d'or.
    fn acheter_ou_equiper(&mut self, i: usize) {
        if self.profil.possede[i] {
            self.profil.equipe = i;
            self.sauvegarde_demandee = true;
            self.afficher_message("Skin equipe !");
        } else if self.profil.or >= prix_skin(i) {
            self.profil.or -= prix_skin(i);
            self.profil.possede[i] = true;
            self.profil.equipe = i;
            self.sauvegarde_demandee = true;
            self.afficher_message("Achat reussi ! Skin equipe");
        } else {
            self.afficher_message("Pas assez d'or !");
        }
    }

    fn afficher_message(&mut self, texte: &str) {
        self.message = String::from(texte);
        self.message_timer = 1.5;
    }

    // ---------- Déplacements et collisions ----------

    // Le point (x, y) (en cases) est-il dans un mur ou un poste ?
    fn est_solide(&self, x: f32, y: f32) -> bool {
        let tx = x.floor() as i32;
        let ty = y.floor() as i32;
        if tx < 0 || ty < 0 || tx >= LARGEUR as i32 || ty >= HAUTEUR as i32 {
            return true;
        }
        self.solide[ty as usize][tx as usize]
    }

    // Le joueur (un carré de côté 2*RAYON) touche-t-il un obstacle ?
    fn collision(&self, x: f32, y: f32) -> bool {
        self.est_solide(x - RAYON, y - RAYON)
            || self.est_solide(x + RAYON, y - RAYON)
            || self.est_solide(x - RAYON, y + RAYON)
            || self.est_solide(x + RAYON, y + RAYON)
    }

    fn trouver_poste(&self, tx: i32, ty: i32) -> Option<usize> {
        for i in 0..self.postes.len() {
            if self.postes[i].x as i32 == tx && self.postes[i].y as i32 == ty {
                return Some(i);
            }
        }
        None
    }

    // Le poste situé devant le joueur
    pub fn cible(&self) -> Option<usize> {
        let tx = (self.joueur.x + self.joueur.dir_x * PORTEE).floor() as i32;
        let ty = (self.joueur.y + self.joueur.dir_y * PORTEE).floor() as i32;
        self.trouver_poste(tx, ty)
    }

    fn deplacer(&mut self, dt: f32, e: &Entrees) {
        let mut dx: f32 = 0.0;
        let mut dy: f32 = 0.0;

        if e.gauche {
            dx -= 1.0;
        }
        if e.droite {
            dx += 1.0;
        }
        if e.haut {
            dy -= 1.0;
        }
        if e.bas {
            dy += 1.0;
        }

        if dx == 0.0 && dy == 0.0 {
            self.joueur.bouge = false;
            return;
        }
        self.joueur.bouge = true;
        self.joueur.phase += dt * 14.0;

        // Direction regardée (la verticale est prioritaire en diagonale)
        if dy != 0.0 {
            self.joueur.dir_x = 0.0;
            self.joueur.dir_y = dy;
        } else {
            self.joueur.dir_x = dx;
            self.joueur.dir_y = 0.0;
        }

        // En diagonale on ne va pas plus vite
        let norme = (dx * dx + dy * dy).sqrt();
        dx = dx / norme;
        dy = dy / norme;

        // On teste chaque axe séparément pour pouvoir "glisser" le long des murs
        let vitesse = self.vitesse();
        let nx = self.joueur.x + dx * vitesse * dt;
        if !self.collision(nx, self.joueur.y) {
            self.joueur.x = nx;
        }
        let ny = self.joueur.y + dy * vitesse * dt;
        if !self.collision(self.joueur.x, ny) {
            self.joueur.y = ny;
        }
    }

    // ---------- Mise à jour, appelée une fois par image ----------
    // dt = temps écoulé depuis l'image précédente (en secondes)
    pub fn mettre_a_jour(&mut self, dt: f32, e: &Entrees) {
        self.horloge += dt;
        self.livraisons = Vec::new();

        // Écran de choix ou partie terminée : le jeu est en pause
        match self.etat {
            Partie::EnCours => {}
            Partie::Menu => {
                self.gerer_menu(e);
                return;
            }
            Partie::Boutique => {
                if self.message_timer > 0.0 {
                    self.message_timer -= dt;
                }
                self.gerer_boutique(e);
                return;
            }
            Partie::Amelioration => {
                self.gerer_choix(e);
                return;
            }
            // Gagné ou perdu : R rejoue directement, B ouvre la boutique
            _ => {
                if e.r {
                    self.nouvelle_partie();
                } else if e.b {
                    self.ouvrir_boutique();
                }
                return;
            }
        }

        self.temps_restant -= dt;
        if self.message_timer > 0.0 {
            self.message_timer -= dt;
        }

        self.deplacer(dt, e);

        let duree_forge = self.duree_forge();
        for i in 0..self.postes.len() {
            self.postes[i].avancer(dt, duree_forge);
        }

        let cible = self.cible();

        // ESPACE : prendre / poser / récupérer / livrer
        if e.espace {
            match cible {
                Some(i) => {
                    let resultat = self.postes[i].interagir(&mut self.joueur.main);
                    match resultat {
                        Ok(Evenement::Livree(commande)) => {
                            let prix = match commande {
                                Commande::Epee => PRIX_EPEE,
                                Commande::Pistolet => PRIX_PISTOLET,
                            };
                            self.livrees += 1;
                            self.argent += prix;
                            // Pourboire : +4 s par amélioration prise
                            self.temps_restant += self.bonus[POURBOIRE] as f32 * 4.0;
                            self.afficher_message(&format!("Livre ! +{} or", prix));
                            // Le client suivant peut vouloir autre chose
                            self.postes[i].genre = Genre::Client(commande_aleatoire(self.niveau, &mut self.hasard));
                            // On note où a eu lieu la livraison (pluie de pièces d'or)
                            self.livraisons.push((self.postes[i].x, self.postes[i].y));
                        }
                        Ok(Evenement::Rien) => {}
                        Err(message) => self.afficher_message(message),
                    }
                }
                None => {}
            }
        }

        // F : recueillir le métal fondu de la forge (niveau 2 et suivants)
        if e.f {
            if self.niveau < NIVEAU_PISTOLET {
                self.afficher_message("Pas de moule dans cet atelier");
            } else {
                match cible {
                    Some(i) => {
                        let resultat = self.postes[i].prendre_metal_fondu(&mut self.joueur.main);
                        match resultat {
                            Ok(()) => {}
                            Err(message) => self.afficher_message(message),
                        }
                    }
                    None => {}
                }
            }
        }

        // E maintenu : travailler (sculpter le bois)
        if e.e_maintenu {
            match cible {
                Some(i) => {
                    let duree_scie = self.duree_scie();
                    self.postes[i].travailler(dt, duree_scie);
                }
                None => {}
            }
        }

        // Fin de partie ?
        if self.livrees >= self.objectif {
            if self.niveau + 1 < NB_NIVEAUX {
                // Niveau suivant : d'abord on choisit une amélioration
                self.preparer_choix();
                self.etat = Partie::Amelioration;
            } else {
                self.etat = Partie::Gagnee;
                self.encaisser();
            }
        } else if self.temps_restant <= 0.0 {
            self.temps_restant = 0.0;
            self.etat = Partie::Perdue;
            self.encaisser();
        }
    }
}
