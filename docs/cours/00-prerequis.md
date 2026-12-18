# Cours 0 — Prérequis pour démarrer Octarine

> Objectif : avoir en tête toutes les notions nécessaires avant d'écrire la première ligne.
> Référence : [chessprogramming.org](https://www.chessprogramming.org). Les liens donnés ici renvoient tous vers ce site.

---

## 1. Qu'est-ce qu'un moteur d'échecs ?

Un moteur se compose de quatre blocs, qu'on construit **dans cet ordre** :

| Bloc | Rôle | Jalon de validation |
|---|---|---|
| **Représentation** | Stocker la position : pièces, trait, roque, en passant, horloges | Parser un FEN et le réafficher à l'identique |
| **Génération de coups** | Lister tous les coups légaux d'une position | **Perft** : les comptes de nœuds correspondent aux valeurs de référence |
| **Recherche** | Explorer l'arbre des coups pour choisir le meilleur | Trouver un mat en 2 |
| **Évaluation** | Donner un score à une position | Le moteur joue « raisonnablement » |

Les deux premiers blocs forment ce qu'on appelle le *move generator*. C'est la partie la plus longue et celle où on fait le plus de bugs. Elle est **déterministe et testable** : perft dit si c'est juste ou non. Tant que perft n'est pas correct, on ne touche ni à la recherche ni à l'évaluation.

---

## 2. Les règles à connaître précisément

Un moteur doit gérer les cas limites qu'on oublie souvent en jouant :

- **Roque** : il faut à la fois que
  1. le roi et la tour concernée n'aient jamais bougé (on parle de *droits de roque*, et il y en a 4 indépendants : blanc petit, blanc grand, noir petit, noir grand) ;
  2. les cases entre le roi et la tour soient vides ;
  3. le roi ne soit **pas en échec**, et ne **traverse** ni n'**atterrisse** sur une case attaquée. La tour, elle, peut traverser une case attaquée (b1 au grand roque).
  - Un droit de roque se perd aussi quand la tour est **capturée** sur sa case d'origine.
- **En passant** : la prise n'est possible qu'au coup **immédiatement** suivant la double poussée adverse. Piège classique : retirer les deux pions de la rangée peut découvrir un échec horizontal sur le roi (voir position 3 de perft).
- **Promotion** : en dame, tour, fou ou cavalier. On a donc 4 coups distincts, et autant si la promotion se fait en capturant.
- **Légalité** : un coup est illégal s'il laisse **son propre** roi en échec. Ça couvre les pièces clouées, les coups de roi vers une case attaquée et les parades aux échecs.

---

## 3. Le format FEN

[Forsyth-Edwards Notation](https://www.chessprogramming.org/Forsyth-Edwards_Notation) : une position tient sur une ligne. Les tests perft sont tous écrits en FEN.

```
rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1
└──────────── 1. placement ─────────────────┘ │ └┬─┘ │  │ │
                                  2. trait ───┘  │   │  │ └ 6. numéro du coup
                          3. droits de roque ────┘   │  └── 5. demi-coups (règle des 50 coups)
                          4. case en passant (ou -) ─┘
```

- Le placement se lit **de la rangée 8 vers la rangée 1**, et de la colonne a vers h dans chaque rangée.
- Majuscule = blanc, minuscule = noir. `p n b r q k` désignent le pion, le cavalier, le fou, la tour, la dame et le roi.
- Un chiffre indique un nombre de cases vides consécutives, et `/` sépare les rangées.

> ⚠️ L'ordre de lecture (rangée 8 en premier) est **l'inverse** de la numérotation habituelle des cases (a1 = 0). C'est la première source de bugs du parsing FEN.

---

## 4. Les bitboards

### 4.1 L'idée
Un [bitboard](https://www.chessprogramming.org/Bitboards) est un `u64` : **1 bit par case**. On utilise un bitboard par type de pièce et par couleur, soit 12 au total, et on y ajoute souvent l'occupation par couleur.

Pourquoi ? Une seule instruction CPU traite 64 cases d'un coup. « Toutes les cases occupées » s'écrit `white | black`, et « les cases vides » s'écrit `!occupied`.

### 4.2 Numérotation des cases (*square mapping*)
C'est **la décision n° 1**, car tout le reste en dépend. La convention la plus répandue est **LERF** (*Little-Endian Rank-File*) :

```
rangée 8 │ 56 57 58 59 60 61 62 63
rangée 7 │ 48 49 50 51 52 53 54 55
   ...   │
rangée 2 │  8  9 10 11 12 13 14 15
rangée 1 │  0  1  2  3  4  5  6  7
         └────────────────────────
           a  b  c  d  e  f  g  h

index = rang * 8 + colonne      (a1 = 0, h1 = 7, a8 = 56, h8 = 63)
rang = index / 8  (ou >> 3)     colonne = index % 8  (ou & 7)
```

Voir [Square Mapping Considerations](https://www.chessprogramming.org/Square_Mapping_Considerations).

### 4.3 Les opérations de base

| Opération | Expression | En Rust |
|---|---|---|
| Bit de la case `sq` | `1 << sq` | `1u64 << sq` |
| Tester une case | `bb & (1 << sq) != 0` | |
| Poser / retirer | `bb \|= m` / `bb &= !m` | `!` est le NON bit à bit en Rust (pas `~`) |
| Compter les pièces | popcount | `bb.count_ones()` |
| Index du bit de poids faible | *bit scan forward* | `bb.trailing_zeros()` |
| Retirer le bit de poids faible | `bb & (bb - 1)` | |

L'idiome central de tout le moteur consiste à **itérer sur les pièces d'un bitboard** :

```text
tant que bb != 0 :
    sq = index du bit de poids faible de bb
    ... traiter la case sq ...
    retirer le bit de poids faible de bb
```

### 4.4 Les décalages sont des directions
Avec LERF, décaler un bitboard revient à déplacer **toutes** les pièces d'un coup :

| Direction | Décalage |
|---|---|
| Nord (↑) | `<< 8` |
| Sud (↓) | `>> 8` |
| Est (→) | `<< 1` |
| Ouest (←) | `>> 1` |
| Nord-est | `<< 9`, etc. |

**Le piège du débordement (*wrap-around*)** : `h1 << 1` donne a2, la pièce « sort » à droite et réapparaît à gauche de la rangée suivante. On corrige avec des **masques de colonnes** : après un décalage vers l'est, on efface la colonne A, qui ne peut contenir que des pièces venues de la colonne H.

```rust
const FILE_A: u64 = 0x0101_0101_0101_0101;
let east = (bb << 1) & !FILE_A;
```

Le nord et le sud n'ont pas ce problème, car les bits qui sortent par le haut ou par le bas disparaissent.

> 🧠 **À toi** : quelles colonnes faut-il masquer pour les 8 sauts du cavalier ? Indice : certains sauts se décalent de 2 colonnes.

---

## 5. La génération de coups

### 5.1 Trois familles de pièces

| Famille | Pièces | Technique |
|---|---|---|
| **Sauteurs** (*leapers*) | Cavalier, roi | **Table précalculée** `[u64; 64]` : pour chaque case, le bitboard des cases atteignables. Ensuite, `attaques[sq] & !mes_pieces`. |
| **Pions** | Pion | **Set-wise** : on décale *tous* les pions d'un coup (poussée simple, double, captures). Ils sont asymétriques selon la couleur. |
| **Glisseurs** (*sliders*) | Fou, tour, dame | On avance dans une direction jusqu'à rencontrer une pièce. On commence par des **boucles sur les rayons** (simple), et on passera plus tard aux [magic bitboards](https://www.chessprogramming.org/Magic_Bitboards) (rapide). La dame = fou + tour. |

Exemple de raisonnement set-wise pour la poussée simple des pions blancs : « les pions décalés d'une rangée vers le nord, à condition d'arriver sur une case vide ». Une seule expression traite les 8 pions à la fois.

### 5.2 Pseudo-légal vs légal
- **Pseudo-légal** : un coup qui respecte le déplacement de la pièce, sans vérifier l'échec à son propre roi.
- **Légal** : un coup pseudo-légal qui ne laisse pas son roi en échec.

Approche recommandée pour commencer :
1. générer les coups pseudo-légaux ;
2. pour chacun : **jouer** le coup, vérifier si son propre roi est attaqué, **annuler** le coup.

C'est simple et correct, même si ce n'est pas le plus rapide. On optimisera seulement quand perft sera juste.

### 5.3 « Ma case est-elle attaquée ? »
Astuce classique et élégante : **une case est attaquée par un cavalier adverse si un cavalier posé sur cette case attaquerait un cavalier adverse**. Les attaques sont symétriques, ce qui permet de réutiliser les mêmes tables. Seuls les pions demandent d'inverser la couleur.

Voir [Square Attacked By](https://www.chessprogramming.org/Square_Attacked_By).

---

## 6. Jouer et annuler un coup

### 6.1 Encoder un coup
Il faut au minimum : la case de départ, la case d'arrivée et le type de coup (normal, capture, double poussée, roque, en passant, promotion et en quelle pièce). Il y a deux grandes options :
- une **struct** lisible, avec plusieurs champs ;
- un **`u16` compact** : 6 bits pour le départ, 6 bits pour l'arrivée et 4 bits de *flags*. Voir [Encoding Moves](https://www.chessprogramming.org/Encoding_Moves).

### 6.2 Deux stratégies

| | **Copy-make** | **Make/unmake** |
|---|---|---|
| Principe | On copie la position, puis on joue le coup sur la copie | On modifie la position en place, puis on annule le coup |
| Simplicité | ✅ Très simple : annuler = jeter la copie | ❌ Il faut mémoriser ce qui ne se recalcule pas (pièce capturée, ancien roque, ancienne case en passant, horloge) |
| Coût | Une copie d'environ 150 octets par coup, ce qui reste raisonnable | Pas de copie |

En Rust, copy-make est très naturel : si la position est `Copy`, alors `let next = *self;` suffit. **Pour apprendre, copy-make est un excellent choix.**

---

## 7. Perft, l'outil de vérification

[Perft](https://www.chessprogramming.org/Perft) (*performance test*) compte les **feuilles** de l'arbre des coups légaux à une profondeur donnée :

```text
perft(position, profondeur):
    si profondeur == 0 : retourner 1
    total = 0
    pour chaque coup légal :
        total += perft(position après le coup, profondeur - 1)
    retourner total
```

Depuis la position initiale : 20, 400, 8 902, 197 281, 4 865 609…

**Le *divide* pour déboguer** : afficher le perft *par coup racine* (`e2e4: 600`, `d2d4: 560`…), puis comparer avec un moteur de référence (Stockfish : `go perft 3`). On descend ensuite dans le coup fautif, et on continue jusqu'à trouver le coup manquant ou en trop.

Les 6 positions de `tests/perft.rs` sont choisies pour couvrir tous les cas limites : roques, en passant, promotions et clouages.

---

## 8. Les notions Rust que tu vas rencontrer

| Notion | Où dans le projet | À retenir |
|---|---|---|
| **Opérations sur `u64`** | Partout | En debug, `1u64 << 64` **panique** (« shift overflow »). Toutes les opérations sur les bits ont leur méthode : `count_ones`, `trailing_zeros`, `wrapping_*`… |
| **`enum` + `as usize`** | `Color`, `Piece` utilisés comme index de tableau | `#[repr(u8)]` fixe la représentation en mémoire. `Piece::Knight as usize` donne l'index. |
| **`Clone` / `Copy`** | Position (copy-make), `Move`, `Color` | `Copy` **exige** `Clone`, d'où `#[derive(Clone, Copy)]`. Une copie est implicite pour un type `Copy`, et un *move* pour les autres types. |
| **Tableaux** | `[[u64; 6]; 2]` pour les bitboards, `[u64; 64]` pour les tables | Taille connue à la compilation, stockés sur la pile, donc pas d'allocation. |
| **Emprunts `&` / `&mut`** | `fn generate(&self, moves: &mut Vec<Move>)` | Une seule référence mutable **ou** plusieurs références partagées à un instant donné. |
| **`Result` et `?`** | Parsing FEN (un FEN peut être invalide) | On renvoie une erreur au lieu de paniquer. Une erreur dédiée sous forme d'`enum` est l'option idiomatique. |
| **Traits standards** | `FromStr` (FEN → position), `Display` (affichage du plateau) | Implémenter `FromStr` permet d'écrire `"...".parse::<Position>()`. |
| **`Iterator`** | Itérer sur les cases d'un bitboard | Un excellent exercice : un type `Bitboard(u64)` qui implémente `Iterator<Item = Square>`. |
| **Newtype** | `struct Bitboard(u64)`, `struct Square(u8)` | Le compilateur empêche alors de confondre une case et un bitboard. On peut surcharger `\|`, `&` et `!` avec les traits de `std::ops`. |
| **`const` / `const fn`** | Masques de colonnes, tables d'attaques | Les tables peuvent être calculées **à la compilation**. |
| **Modules** | `board.rs`, `fen.rs`, `movegen.rs`… | `mod`, `pub`, `pub(crate)`, `use crate::…` |
| **Tests** | `#[cfg(test)] mod tests` dans chaque module | Les tests unitaires d'un module ont accès à ses éléments privés. |

---

## 9. Feuille de route

| Étape | Contenu | Validation |
|---|---|---|
| 1 | Types de base : `Color`, `Piece`, `Square`, `Bitboard` (+ affichage pour déboguer) | Tests unitaires |
| 2 | `Position` + parsing FEN | FEN → position → affichage, sur les 6 positions de perft |
| 3 | Tables des sauteurs (cavalier, roi) | Tests : cavalier en a1 → 2 cases, en d4 → 8 cases |
| 4 | Coups de pions (poussées, captures, promotions, en passant) | Tests ciblés |
| 5 | Glisseurs par rayons | Tests ciblés |
| 6 | Détection d'attaque + roque | Tests ciblés |
| 7 | Make (copy-make) + filtre de légalité + `perft` | `cargo test` ✅, puis `cargo perft` ✅ |
| 8 | Optimisation **mesurée** : benchmark de perft (nœuds/s), puis magic bitboards, `Move` compact (`u16`), génération légale directe… une piste à la fois | `cargo perft` reste ✅, nœuds/s en hausse |
| 9 | *Plus tard* : recherche (negamax, alpha-bêta), évaluation, UCI | |

---

## 10. Auto-évaluation

Avant de coder, tu devrais pouvoir répondre à ces questions :

1. En LERF, quel est l'index de e4 ? Quelle case correspond à l'index 42 ?
2. Écris le bitboard de la rangée 1 en hexadécimal.
3. Pourquoi `(bb << 1)` est-il faux sans masque pour un décalage vers l'est ? Quelle colonne faut-il masquer ?
4. Que fait `bb & (bb - 1)` sur `0b10110000` ?
5. Dans `rnbqkbnr/pppppppp/8/8/4P3/8/PPPP1PPP/RNBQKBNR b KQkq e3 0 1`, à quel index LERF correspond le **premier** caractère lu ?
6. Pourquoi copy-make ne demande-t-il pas de stocker la pièce capturée ?
7. Citer les 3 conditions du roque liées aux attaques.
