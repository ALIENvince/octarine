# Cours 4 — Les pions

> Objectif : générer tous les coups de pions d'une couleur **sans boucle sur les pions**.
> Place dans l'architecture : couche 3 (`attacks.rs`, bitboards) puis couche 4 (`movegen.rs`, coups). Voir [01-architecture.md](01-architecture.md).
> Prérequis : cours 0, §4.3 et §4.4 (opérations, décalages), §5.1 (set-wise).

---

## 1. Pourquoi le pion est à part

- Il **avance** tout droit sur une case vide, mais **capture** en diagonale sur une case ennemie.
- Son sens dépend de la **couleur** : les blancs montent, les noirs descendent.
- Il a trois règles spéciales : double poussée, promotion, en passant.

Pour le cavalier, on part d'**une case** et on lit une table. Pour les pions, on part du **bitboard de tous les pions** et on le décale : c'est le raisonnement *set-wise*.

> Décaler tous les pions ne « joue » rien. Le résultat est un **ensemble de cases d'arrivée possibles** ; chaque bit deviendra ensuite un coup séparé.

---

## 2. Les décalages (`types.rs`)

En LERF, un déplacement d'une case change l'index de :

```text
nord = +8    sud = −8    est = +1    ouest = −1

north_east = +9   north_west = +7
south_east = −7   south_west = −9
```

Le signe donne le sens (`<<` ou `>>`), la valeur donne le décalage.

**Le débordement.** Le `u64` ne connaît pas les bords : h4 (31) + 9 = 40 = a6. Un pion de la colonne h qui part vers l'est réapparaît en colonne a. On **efface la colonne de bord avant de décaler** :

```text
vers l'est   : masquer FILE_H
vers l'ouest : masquer FILE_A
```

Le nord et le sud n'ont pas ce problème : les bits qui sortent par le haut ou le bas disparaissent.

| Masque | Valeur | Lecture |
|---|---|---|
| `RANK_2` | `0xFF << 8` | une rangée = 8 bits = `FF` |
| `RANK_7` | `0xFF << 48` | |
| `FILE_A` | `0x0101_0101_0101_0101` | un bit par rangée, le plus bas de chaque octet |
| `FILE_H` | `0x8080_8080_8080_8080` | le plus haut de chaque octet |

> Piège : sur l'échiquier, a est à gauche ; en binaire, son bit est à **droite**. Et 1 chiffre hexadécimal = 4 bits : `0x80` = `1000 0000`, pas `0xF0`.

---

## 3. Les poussées (`attacks.rs`)

```text
simple = avancer(pions) & vides

candidats = pions & rangée de départ (2 pour les blancs, 7 pour les noirs)
étape1    = avancer(candidats) & vides
double    = avancer(étape1) & vides
```

- La double poussée passe par la case intermédiaire : un pion bloqué en e3 disparaît à l'étape 1 et ne peut pas continuer.
- Une pièce devant le pion le bloque, **même ennemie** : le pion ne capture pas en avançant.
- Le départ se retrouve sans ambiguïté : arrivée − 8 (ou − 16).

> Piège rencontré : passer `BitBoard::EMPTY` (aucune case) au lieu de `empty` (les cases vides). Les deux noms se ressemblent mais disent presque l'inverse.

---

## 4. Les captures

Une capture = décaler en diagonale, puis garder les cases **ennemies** (`targets`).

**Pourquoi deux bitboards ?** Avec des pions en c4 et e4 et un cavalier en d5, un bitboard unique contiendrait **un** bit pour **deux** coups (c4xd5 et e4xd5). On garde donc un bitboard **par direction** :

```text
pawn_captures(pions, cibles, couleur) → (west, east)
```

Dans une même direction, tous les pions se décalent du même nombre, donc deux pions ne tombent jamais sur la même case. On reste à 2 calculs, quel que soit le nombre de pions.

> « Ouest » veut toujours dire vers la colonne a, pour les deux couleurs. Les deux éléments du tuple ont le même type : le compilateur ne détecte pas une inversion, seuls la documentation (`///`) et les tests la fixent.

---

## 5. L'en passant

La case d'arrivée est **vide** (c'est la case sautée par le pion adverse, notée dans la FEN), et le pion pris est **à côté**.

Aucune nouvelle fonction : on rappelle `pawn_captures` avec, comme cibles, **la seule case en passant**. On ne la mélange pas aux vraies cibles, car ce coup devra être joué différemment (`MoveKind::EnPassant` : retirer le pion d'à côté).

---

## 6. Les promotions

Un pion qui arrive sur la dernière rangée ne fait pas un coup, mais **quatre** : dame, tour, fou, cavalier. Même départ, même arrivée : seul `MoveKind::Promotion(pièce)` change.

On sépare les promotions **sans `if`**, avec un masque sur les **départs** : un pion blanc en rangée 7 promeut forcément s'il avance ou capture.

```text
pions & RANK_7    → ceux qui promeuvent
pions & !RANK_7   → tous les autres
```

Un seul bitboard d'arrivées suffit : c'est au moment de créer les coups que chaque bit en produit quatre.

---

## 7. Des bitboards aux coups

Pour parcourir les bits allumés, sans tester les 64 cases :

```text
tant que le bitboard n'est pas vide :
    index = trailing_zeros(bb)     nombre de zéros à droite du premier 1 = son index
    bb = bb & (bb − 1)             éteint le 1 le plus bas, et lui seul
```

`x − 1` éteint le 1 le plus bas et allume tous les bits à sa droite :

```text
x           = 101000
x − 1       = 100111
x & (x − 1) = 100000
```

C'est `BitBoard::pop_lowest(&mut self) -> Option<Square>`, utilisé avec `while let Some(case) = bb.pop_lowest()`.

> Pièges rencontrés : lire l'index **après** avoir éteint le bit (on obtient la case suivante, puis 64) ; `0 - 1` qui panique en debug, d'où le test du vide avant.

Le type `Move` (cours 0, §6.1) : `from`, `to` et `kind`. La pièce n'est pas stockée : `piece_at(from)` la donne. Roque et en passant pourraient se deviner, mais le générateur les marque, puisqu'il le sait déjà ; seule la promotion **ne peut pas** se deviner.

---

## 8. Reste à faire

- [ ] `movegen.rs` : pour chaque bitboard d'arrivées, retrouver le départ et créer les `Move` avec le bon `MoveKind`.
- [ ] Les promotions : 4 coups par arrivée.
- [ ] Les mêmes étapes pour les noirs (sens et rangées inversés).

## 9. Quiz

1. Pourquoi `pions & RANK_3` ne fait-il pas avancer les pions de la rangée 2 ?
2. Un pion noir en a5 : que donne un décalage de −9 sans masque ? Quelle colonne faut-il masquer ?
3. Pourquoi l'en passant n'est-il pas ajouté aux autres cibles de `pawn_captures` ?
4. Que valent les états successifs de `x` pour `x = 0b1100` avec `x & (x − 1)` ?
