package fr.pvpclient.module.impl;

import cpw.mods.fml.common.Loader;
import cpw.mods.fml.relauncher.ReflectionHelper;
import fr.pvpclient.module.Module;
import net.minecraft.client.Minecraft;
import org.lwjgl.LWJGLException;
import org.lwjgl.opengl.Display;
import org.lwjgl.opengl.DisplayMode;

import java.lang.reflect.Method;

/**
 * Plein ecran sans bordure : quand le jeu passe en plein ecran (F11), on le met dans une fenetre
 * sans bordure de la taille de l'ecran au lieu du "vrai" plein ecran.
 * Resultat : Alt+Tab ne fait plus sortir du plein ecran et ne reduit plus le jeu.
 *
 * En 1.7.10, F11 est code en dur dans Minecraft. Pendant le mode sans bordure, on dit a Minecraft
 * qu'il est en plein ecran : le prochain F11 le fait donc revenir en fenetre normale.
 */
public class BorderlessFullscreen extends Module {
    private static final String UNDECORATED = "org.lwjgl.opengl.Window.undecorated";

    private boolean borderless;
    private int savedWidth = 854;
    private int savedHeight = 480;
    private boolean checkedStartup;

    private Method resizeMethod;
    /** null = pas encore verifie. */
    private Boolean otherModLoaded;

    public BorderlessFullscreen() {
        super("Borderless", "Plein ecran sans bordure : F11 met le jeu en plein ecran sans bordure, Alt+Tab ne fait plus sortir du plein ecran.", true);
    }

    @Override
    protected void onDisable() {
        if (borderless && !isOtherModLoaded()) {
            setVanillaFullscreen(false);
            exitBorderless();
        }
    }

    /**
     * Si le mod "Fullscreen Windowed" (modid fw) est installe, c'est lui qui gere le plein ecran :
     * on ne fait rien, sinon les deux mods se battent pour la fenetre et le jeu peut crasher.
     */
    public boolean isOtherModLoaded() {
        if (otherModLoaded == null) {
            otherModLoaded = Loader.isModLoaded("fw");
        }
        return otherModLoaded;
    }

    @Override
    public String getDescription() {
        if (isOtherModLoaded()) {
            return "Desactive automatiquement : le mod Fullscreen Windowed est installe et s'occupe deja du plein ecran.";
        }
        return super.getDescription();
    }

    @Override
    public void onTick() {
        if (!isEnabled() || !Display.isCreated() || isOtherModLoaded()) {
            return;
        }
        if (!checkedStartup) {
            checkedStartup = true;
            detectLauncherBorderless();
        }
        if (!borderless && mc.isFullScreen()) {
            // Minecraft vient de passer en vrai plein ecran (F11, options video, options.txt) :
            // on revient en fenetre puis on passe en sans bordure
            mc.toggleFullscreen();
            enterBorderless();
        } else if (borderless && !mc.isFullScreen()) {
            // F11 pendant le mode sans bordure : Minecraft est revenu en fenetre
            exitBorderless();
        }
    }

    /** Le launcher a peut-etre deja lance le jeu en fenetre sans bordure de la taille de l'ecran. */
    private void detectLauncherBorderless() {
        DisplayMode desktop = Display.getDesktopDisplayMode();
        if ("true".equalsIgnoreCase(System.getProperty(UNDECORATED))
                && mc.displayWidth == desktop.getWidth() && mc.displayHeight == desktop.getHeight()) {
            if (setVanillaFullscreen(true)) {
                borderless = true;
            }
        }
    }

    private void enterBorderless() {
        try {
            savedWidth = Math.max(mc.displayWidth, 320);
            savedHeight = Math.max(mc.displayHeight, 240);
            DisplayMode desktop = Display.getDesktopDisplayMode();
            System.setProperty(UNDECORATED, "true");
            Display.setFullscreen(false);
            Display.setResizable(false);
            // setDisplayMode recree la fenetre : elle reprend la propriete "undecorated"
            Display.setDisplayMode(new DisplayMode(desktop.getWidth(), desktop.getHeight()));
            Display.setLocation(0, 0);
            resize(desktop.getWidth(), desktop.getHeight());
            // si on ne peut pas prevenir Minecraft, on ne garde pas le mode (sinon F11 ne marcherait plus)
            if (setVanillaFullscreen(true)) {
                borderless = true;
            } else {
                exitBorderless();
            }
        } catch (LWJGLException e) {
            System.err.println("[PvP Client] Plein ecran sans bordure impossible : " + e);
        }
    }

    private void exitBorderless() {
        borderless = false;
        try {
            System.setProperty(UNDECORATED, "false");
            Display.setFullscreen(false);
            Display.setDisplayMode(new DisplayMode(savedWidth, savedHeight));
            Display.setResizable(true);
            Display.setLocation(-1, -1); // -1 = centre de l'ecran
            resize(savedWidth, savedHeight);
        } catch (LWJGLException e) {
            System.err.println("[PvP Client] Impossible de quitter le plein ecran sans bordure : " + e);
        }
    }

    /** Change le champ prive Minecraft.fullscreen. */
    private boolean setVanillaFullscreen(boolean value) {
        try {
            ReflectionHelper.setPrivateValue(Minecraft.class, mc, value, "fullscreen", "field_71431_Q");
            return true;
        } catch (Exception e) {
            System.err.println("[PvP Client] Champ fullscreen introuvable : " + e);
            return false;
        }
    }

    /** Minecraft.resize est prive : on l'appelle par reflexion pour adapter l'image a la nouvelle taille. */
    private void resize(int width, int height) {
        try {
            if (resizeMethod == null) {
                resizeMethod = ReflectionHelper.findMethod(Minecraft.class, mc,
                        new String[]{"resize", "func_71370_a"}, int.class, int.class);
            }
            resizeMethod.invoke(mc, width, height);
        } catch (Exception e) {
            mc.displayWidth = width;
            mc.displayHeight = height;
        }
    }
}
