package fr.pvpclient.module.impl;

import cpw.mods.fml.relauncher.ReflectionHelper;
import fr.pvpclient.module.Module;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.GuiControls;
import net.minecraft.client.gui.GuiOptions;
import net.minecraft.client.gui.GuiVideoSettings;
import net.minecraft.client.settings.KeyBinding;
import org.lwjgl.LWJGLException;
import org.lwjgl.input.Keyboard;
import org.lwjgl.opengl.Display;
import org.lwjgl.opengl.DisplayMode;

import java.lang.reflect.Method;

/**
 * Plein ecran sans bordure : F11 met le jeu dans une fenetre sans bordure de la taille de l'ecran
 * au lieu du "vrai" plein ecran. Resultat : Alt+Tab ne fait plus sortir du plein ecran
 * et ne reduit plus le jeu.
 */
public class BorderlessFullscreen extends Module {
    private static final String UNDECORATED = "org.lwjgl.opengl.Window.undecorated";
    /** Code de touche impossible : sert a "debrancher" F11 pendant que Minecraft lit le clavier. */
    private static final int NO_KEY = -999;

    private boolean borderless;
    private int savedWidth = 854;
    private int savedHeight = 480;
    private boolean checkedStartup;

    /** Vrai pendant un tick ou la touche plein ecran de Minecraft est debranchee. */
    private boolean keySwapped;
    private int realKey;

    private Method resizeMethod;

    public BorderlessFullscreen() {
        super("Borderless", "Plein ecran sans bordure : F11 met le jeu en plein ecran sans bordure : Alt+Tab ne fait plus sortir du plein ecran.", true);
    }

    @Override
    protected void onDisable() {
        if (borderless) {
            exitBorderless();
        }
    }

    @Override
    public void onTick() {
        restoreKey();
        if (!isEnabled() || !Display.isCreated()) {
            return;
        }
        if (!checkedStartup) {
            checkedStartup = true;
            detectLauncherBorderless();
        }
        // le jeu est passe en vrai plein ecran (options.txt, bouton des options video...) : on remplace
        if (mc.isFullScreen()) {
            mc.toggleFullscreen();
            enterBorderless();
        }
        // on debranche F11 pendant que Minecraft lit le clavier, on s'en occupe nous-memes (onKeyInput).
        // Pas dans les menus d'options : ils enregistrent les touches dans options.txt.
        KeyBinding key = mc.gameSettings.keyBindFullscreen;
        if (key.getKeyCode() != 0 && key.getKeyCode() != NO_KEY && !isOptionsScreen()) {
            realKey = key.getKeyCode();
            key.setKeyCode(NO_KEY);
            keySwapped = true;
        }
    }

    @Override
    public void onTickEnd() {
        restoreKey();
    }

    private void restoreKey() {
        if (keySwapped) {
            mc.gameSettings.keyBindFullscreen.setKeyCode(realKey);
            keySwapped = false;
        }
    }

    private boolean isOptionsScreen() {
        return mc.currentScreen instanceof GuiOptions || mc.currentScreen instanceof GuiVideoSettings
                || mc.currentScreen instanceof GuiControls;
    }

    /** Appele a chaque touche du clavier (apres Minecraft). */
    public void onKeyInput() {
        if (!isEnabled() || !keySwapped || !Keyboard.getEventKeyState()) {
            return;
        }
        if (Keyboard.getEventKey() == realKey) {
            if (borderless) {
                exitBorderless();
            } else {
                enterBorderless();
            }
        }
    }

    /** Le launcher a peut-etre deja lance le jeu en fenetre sans bordure de la taille de l'ecran. */
    private void detectLauncherBorderless() {
        DisplayMode desktop = Display.getDesktopDisplayMode();
        if ("true".equalsIgnoreCase(System.getProperty(UNDECORATED))
                && mc.displayWidth == desktop.getWidth() && mc.displayHeight == desktop.getHeight()) {
            borderless = true;
        }
    }

    private void enterBorderless() {
        try {
            if (!borderless) {
                savedWidth = Math.max(mc.displayWidth, 320);
                savedHeight = Math.max(mc.displayHeight, 240);
            }
            DisplayMode desktop = Display.getDesktopDisplayMode();
            System.setProperty(UNDECORATED, "true");
            Display.setFullscreen(false);
            Display.setResizable(false);
            // setDisplayMode recree la fenetre : elle reprend la propriete "undecorated"
            Display.setDisplayMode(new DisplayMode(desktop.getWidth(), desktop.getHeight()));
            Display.setLocation(0, 0);
            borderless = true;
            resize(desktop.getWidth(), desktop.getHeight());
        } catch (LWJGLException e) {
            System.err.println("[PvP Client] Plein ecran sans bordure impossible : " + e);
        }
    }

    private void exitBorderless() {
        try {
            System.setProperty(UNDECORATED, "false");
            Display.setDisplayMode(new DisplayMode(savedWidth, savedHeight));
            Display.setResizable(true);
            Display.setLocation(-1, -1); // -1 = centre de l'ecran
            borderless = false;
            resize(savedWidth, savedHeight);
        } catch (LWJGLException e) {
            System.err.println("[PvP Client] Impossible de quitter le plein ecran sans bordure : " + e);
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
