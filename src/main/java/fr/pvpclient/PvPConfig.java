package fr.pvpclient;

import net.minecraftforge.common.config.Configuration;

import java.io.File;

/**
 * Reglages du mod, enregistres dans .minecraft/config/pvpclient.cfg.
 * Tu peux modifier ce fichier avec le bloc-notes quand le jeu est ferme.
 */
public final class PvPConfig {
    private static Configuration config;

    // Toggle sprint
    public static boolean sprintToggled = false;
    public static boolean sprintHud = true;

    // Anciennes animations (1.7)
    public static boolean oldBlockhit = true;
    public static boolean oldEatDrink = true;
    public static boolean oldBow = true;
    public static boolean punchWhileUsing = true;
    public static boolean redArmor = true;

    private PvPConfig() {
    }

    public static void load(File file) {
        config = new Configuration(file);
        config.load();
        sprintToggled = config.getBoolean("toggled", "sprint", false, "Etat du toggle sprint (garde entre deux sessions)");
        sprintHud = config.getBoolean("hud", "sprint", true, "Afficher [Sprint] en haut a gauche");
        oldBlockhit = config.getBoolean("blockhit", "animations", true, "Blockhit 1.7 : l'epee bouge quand tu tapes en bloquant");
        oldEatDrink = config.getBoolean("eatDrink", "animations", true, "Animation 1.7 en mangeant/buvant");
        oldBow = config.getBoolean("bow", "animations", true, "Animation 1.7 de l'arc");
        punchWhileUsing = config.getBoolean("punchWhileUsing", "animations", true, "Le bras frappe quand tu cliques sur un bloc en utilisant un objet (visuel seulement)");
        redArmor = config.getBoolean("redArmor", "animations", true, "L'armure devient rouge quand un joueur prend un coup (comme en 1.7)");
        save();
    }

    public static void save() {
        if (config == null) {
            return;
        }
        config.get("sprint", "toggled", false).set(sprintToggled);
        if (config.hasChanged()) {
            config.save();
        }
    }
}
