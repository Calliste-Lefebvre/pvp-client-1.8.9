# PvP Client (Forge 1.8.9)

Mod Forge pour Minecraft 1.8.9 :

- **Toggle sprint** : appuie une fois sur `R` (modifiable dans Options > Contrôles > "PvP Client") et tu cours tout seul dès que tu avances. `[Sprint (toggle)]` s'affiche en haut à gauche.
- **Anciennes animations 1.7** :
  - blockhit : l'épée bouge quand tu frappes en bloquant ;
  - le coup de bras reste visible en mangeant, en buvant et avec l'arc ;
  - le bras frappe quand tu cliques sur un bloc en utilisant un objet (visuel seulement, rien n'est envoyé au serveur) ;
  - l'armure devient rouge quand un joueur prend un coup.
- **OptiFine** : compatible, mais il n'est pas inclus (sa licence l'interdit). Tu le télécharges toi-même.

Chaque option se désactive dans `.minecraft/config/pvpclient.cfg` (à éditer jeu fermé).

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
| `src/main/java/fr/pvpclient/PvPConfig.java` | options (fichier de config) |
| `src/main/java/fr/pvpclient/features/ToggleSprint.java` | toggle sprint + affichage |
| `src/main/java/fr/pvpclient/features/OldAnimations.java` | coup de bras pendant l'utilisation d'un objet |
| `src/main/java/fr/pvpclient/mixin/MixinItemRenderer.java` | blockhit, manger, arc (1.7) |
| `src/main/java/fr/pvpclient/mixin/MixinLayerArmorBase.java` | armure rouge |

Base du projet : [Forge1.8.9Template](https://github.com/nea89o/Forge1.8.9Template) (domaine public).
