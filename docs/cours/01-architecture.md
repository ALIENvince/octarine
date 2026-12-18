# Cours 1 — Architecture d'Octarine

> Objectif : savoir à tout moment **où se place** la brique qu'on écrit, et **à quoi elle sert** pour la suite.
> Ce fichier est la boussole du projet : il est mis à jour à chaque brique terminée.
> Dernière mise à jour : 2026-12-18.

---

## 1. Le but : `perft`

Tout le moteur, jusqu'à l'étape 7, existe pour faire passer `tests/perft.rs`. Ce test ne dépend que d'une fonction :

```rust
pub fn perft(fen: &str, depth: u32) -> u64
```

Le chemin d'une position à travers le moteur :

```text
perft(fen, profondeur)
│
├─ Position::from_fen               FEN → Position                    ✅ étape 2
│
└─ récursion, pour chaque coup :
     generate_moves(&position)      Position → liste de Move          ⬜ étapes 4-6
     position.make_move(coup)       Position + Move → Position        ⬜ étape 7
     roi encore attaqué ? → rejeter is_square_attacked                ⬜ étape 6
     perft(nouvelle position, profondeur − 1)
```

Voir cours 0, §5.2 (pseudo-légal / légal), §6.2 (copy-make) et §7 (perft).

---

## 2. Les couches

Chaque couche n'utilise que celles **au-dessus** d'elle. Une couche basse ne sait rien des couches hautes : `attacks.rs` ne connaît pas `Position`, et c'est voulu, pour pouvoir la tester avec de simples bitboards.

| Couche | Fichier | Question à laquelle il répond | Entrées → sorties |
|---|---|---|---|
| 1 | `types.rs` | « Comment représenter une case, un ensemble de cases ? » | `Square`, `BitBoard`, décalages, masques, `pop_lowest` |
| 2 | `position.rs` | « Qu'y a-t-il sur l'échiquier ? » | FEN ↔ `Position`, `piece_at`, plus tard `make_move` |
| 3 | `attacks.rs` | « Quelles cases cette pièce atteint-elle ? » | bitboards → bitboard, **sans** `Position` |
| 3 | `moves.rs` | « Comment décrire un coup ? » | `Move { from, to, kind }` |
| 4 | `movegen.rs` *(à créer)* | « Quels coups peut-on jouer ici ? » | `Position` → liste de `Move` |
| 5 | `lib.rs` | « Combien de positions à la profondeur n ? » | `perft` |

**Le passage de la couche 3 à la couche 4** est le moment où les bitboards deviennent des coups :

```text
attacks : east = { b5, d5 }               (un bitboard d'arrivées)
movegen : pop_lowest → b5 → départ a4 → Move a4→b5
                     → d5 → départ c4 → Move c4→d5
```

---

## 3. État des modules

| Fichier | Fait | Reste |
|---|---|---|
| `types.rs` | `Color`, `Piece`, `Square`, `BitBoard` (`&`, `\|`, `!`, `Display`), `north`/`south`, 4 diagonales, `RANK_2`, `RANK_7`, `FILE_A`, `FILE_H`, `pop_lowest` | autres masques si besoin |
| `position.rs` | `from_fen`, `to_fen`, `piece_at`, `Display` | occupation par couleur, `make_move` (étape 7) |
| `attacks.rs` | cavalier, roi (tables `LazyLock`), `single_pushes`, `double_pushes`, `pawn_captures` → `(west, east)` | glisseurs (étape 5), `is_square_attacked` (étape 6) |
| `moves.rs` | `Move`, `MoveKind` (`Normal`, `Double`, `EnPassant`, `Castle`, `Promotion(Piece)`) | — |
| `movegen.rs` | — | tout : pions, cavalier, roi, puis glisseurs et roque |
| `lib.rs` | contrat `perft` (stub `todo!()`) | étape 7 |

Tests : `tests/bitboard.rs`, `tests/pawns.rs`, `tests/attacks.rs`, `tests/fen.rs`, `tests/display.rs`, et `tests/perft.rs` (rouge tant que `perft` n'existe pas).

---

## 4. Feuille de route

Reprise de la feuille de route du cours 0, §9, avec l'avancement.

| Étape | Contenu | Chapitre | État |
|---|---|---|---|
| 1 | Types de base | cours 0, §4 | ✅ |
| 2 | `Position` + FEN (lecture et écriture) | cours 0, §3 | ✅ |
| 3 | Tables des sauteurs | cours 0, §5.1 | ✅ |
| 4 | Pions | [04-pions.md](04-pions.md) | 🔶 bitboards ✅, génération des `Move` ⬜ |
| 5 | Glisseurs par rayons | à écrire | ⬜ |
| 6 | Détection d'attaque + roque | cours 0, §5.3 | ⬜ |
| 7 | Copy-make + légalité + `perft` | cours 0, §6 et §7 | ⬜ |
| 8 | Optimisation mesurée (benchmark perft, magic bitboards, `Move` compact…) | à écrire | ⬜ |
| 9 | Recherche, évaluation, UCI | — | plus tard |

**Prochaine brique :** créer `movegen.rs` et y transformer les bitboards des pions, du cavalier et du roi en `Move`.

**Écart à la feuille de route :** `Move` (cours 0, §6.1) a été créé pendant l'étape 4 et non à l'étape 7, car les promotions des pions en ont besoin.

---

## 5. Décisions de conception prises

| Décision | Choix | Pourquoi |
|---|---|---|
| Numérotation des cases | LERF : a1 = 0, h1 = 7, a8 = 56 | la plus courante, rangée = index / 8 |
| Pièces dans `Position` | `[[BitBoard; 6]; 2]`, indexé par couleur puis pièce | une seule boucle pour tout parcourir |
| Tables des sauteurs | `static LazyLock` | calculées une fois, au premier usage |
| Décalages | méthodes nommées (`north_east`…), pas de `<<` nu | le masque anti-débordement est écrit à un seul endroit |
| Fonctions d'`attacks.rs` | reçoivent des bitboards (`empty`, `targets`), pas une `Position` | testables sans FEN |
| Captures de pions | deux bitboards `(west, east)` | deux pions peuvent prendre sur la même case |
| En passant | second appel à `pawn_captures` avec la seule case en passant | le coup doit rester distinct (pion retiré ailleurs) |
| Pas d'une case (`Square::north`, `east`…) | retourne un `Square` ; l'appelant garantit qu'on reste sur l'échiquier ; `debug_assert!` sur `rank()`/`file()` de la case de départ, avant le calcul | code chaud de `movegen` (on défait des coups valides) ; le filet attrape les bugs en debug, coût nul en release ; une version vérifiée (`Option`) viendra si un appelant en a besoin, comme `safe_destination` chez Stockfish |
| Point d'entrée de `movegen` | `pub fn generate_moves(pos: &Position) -> Vec<Move>` | idiomatique : une fonction qui produit une valeur la retourne. Coût connu : une allocation sur le tas par nœud de perft. Un `&mut Vec` ne l'évite que s'il est réutilisé (un buffer par profondeur) ; la vraie solution est `MoveList` sur la pile (façon Stockfish), retournée par valeur. À faire après un perft juste, chiffres à l'appui |
| Générateurs de coups (internes) | `fn xxx_moves(pos: &Position, moves: &mut Vec<Move>)` : une seule liste, créée par `generate_moves` et remplie par chaque générateur | pas d'allocation par générateur ; mutation visible dans la signature (`&mut`) |
| Coup | struct `Move` + enum `MoveKind` | lisible ; le `u16` compact viendra si les mesures le justifient |
| Jouer un coup | copy-make (prévu) | `Position` est `Copy`, annuler = jeter la copie |
| Légalité | pseudo-légal, puis filtre après le coup | simple et juste ; on optimisera quand perft sera bon |
