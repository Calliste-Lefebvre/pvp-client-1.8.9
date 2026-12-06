# PvP Client (Forge 1.8.9)

Mod Forge pour Minecraft 1.8.9, compatible OptiFine (à installer séparément, sa licence interdit de l'inclure).

> Une version **Forge 1.7.10** existe aussi dans le dossier [`pvpclient-1.7.10/`](pvpclient-1.7.10/README.md) (mêmes mods sauf Old Animations, plus le plein écran sans bordure).

## Le menu des mods

Appuie sur **Shift droit** en jeu (ou Échap > Mod Options > PvP Client > Config). Une fenêtre s'ouvre au milieu de l'écran, le jeu reste visible autour :

- à gauche, la liste des mods avec un interrupteur pour chacun ;
- à droite, les réglages du mod choisi (cases, curseurs, textes) ;
- le bouton **Déplacer les interfaces** affiche toutes les interfaces en même temps : tu les glisses à la souris, Échap pour revenir.

Les réglages sont enregistrés dans `.minecraft/config/pvpclient.json`. Dans les textes, `&` donne des couleurs (`&a` vert, `&c` rouge, `&e` jaune...).

## Les mods

| Mod | Ce qu'il fait |
| --- | --- |
| Old Animations | blockhit 1.7, manger/boire/arc 1.7, parer en cassant un bloc, bras qui frappe en parant, sneak doux, armure rouge aux coups |
| Toggle Sprint | touche R (réglable dans Contrôles) pour courir sans tenir Ctrl, texte et position modifiables |
| CPS | clics par seconde (gauche et droit) |
| Reach Display | distance de ton dernier coup |
| Armor Status | durabilité de l'armure et de l'objet en main, flèches restantes avec un arc |
| Potion Effects | effets de potion et leur durée, sans ouvrir l'inventaire |
| Sidebar | déplacer ou cacher le scoreboard, cacher les chiffres rouges |
| FOV | garder le FOV dynamique au sprint sans qu'il change avec Vitesse, zoom de l'arc, FOV forcé |
| Fullbright | luminosité au maximum |
| Low Fire | feu plus bas (ou caché) quand tu brûles |

## Jouer avec le mod (sans rien compiler)

1. Installe **Forge 1.8.9** (version 11.15.1.2318) depuis https://files.minecraftforge.net, option "Install client".
2. Récupère le fichier `pvpclient-1.0.0.jar` : sur GitHub, onglet **Actions** > dernier build vert > **mod-jar** (en bas de la page).
3. Télécharge **OptiFine 1.8.9 HD U M5** depuis https://optifine.net/downloads.
4. Mets les deux `.jar` dans `%appdata%\.minecraft\mods` (crée le dossier `mods` s'il n'existe pas).
5. Lance le launcher Minecraft avec le profil **forge 1.8.9**.

## Modifier le code (IntelliJ)

1. Installe deux Java (https://adoptium.net/temurin/releases) : **Java 17** et **Java 8** (JDK, Windows x64, .msi).
2. Installe **IntelliJ IDEA Community**.
3. Clone ce dépôt (dans IntelliJ : *File > New > Project from Version Control*, colle l'URL GitHub).
4. Réglages importants :
   - *File > Project Structure > Project > SDK* : choisis **Java 8** ;
   - *File > Settings > Build, Execution, Deployment > Build Tools > Gradle > Gradle JVM* : choisis **Java 17**.
5. Clique sur l'icône de synchro Gradle (l'éléphant, à droite). Le premier chargement télécharge Minecraft et Forge : compte 5 à 15 minutes.
6. Pour tester : lance la configuration **Minecraft Client** en haut à droite (bouton ▶). OptiFine ne marche pas dans ce mode test, c'est normal ; teste-le dans le vrai jeu.
7. Pour créer le `.jar` : onglet Gradle > *Tasks > build > build*. Le fichier est dans `build/libs/`.

## Où est quoi

| Fichier | Rôle |
| --- | --- |
| `src/main/java/fr/pvpclient/PvPClient.java` | démarrage du mod |
| `.../module/ModuleManager.java` | liste des mods, sauvegarde, touche Shift droit |
| `.../module/impl/` | un fichier par mod |
| `.../module/settings/` | types de réglages (case, curseur, texte, choix) |
| `.../gui/GuiModMenu.java` | le menu des mods |
| `.../gui/GuiHudEditor.java` | l'écran pour déplacer les interfaces |
| `.../mixin/` | modifications du code de Minecraft (animations, feu, scoreboard, sneak) |

Base du projet : [Forge1.8.9Template](https://github.com/nea89o/Forge1.8.9Template) (domaine public).
