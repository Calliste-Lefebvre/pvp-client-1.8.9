package fr.pvpclient.module.impl;

import fr.pvpclient.module.ModuleManager;
import fr.pvpclient.module.TextHudModule;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.TextSetting;
import net.minecraft.client.settings.KeyBinding;
import net.minecraftforge.fml.client.registry.ClientRegistry;
import org.lwjgl.input.Keyboard;
import org.lwjgl.input.Mouse;

/**
 * Toggle sprint : on appuie une fois sur la touche (R par defaut) et le joueur
 * court tout seul des qu'il avance. La touche se change dans Options > Controles.
 */
public class ToggleSprint extends TextHudModule {
    private final KeyBinding toggleKey = new KeyBinding("Toggle Sprint", Keyboard.KEY_R, "PvP Client");

    private final BooleanSetting toggled;
    private final BooleanSetting showHud;
    private final TextSetting textToggled;
    private final TextSetting textVanilla;

    public ToggleSprint() {
        super("Toggle Sprint", "Appuie sur la touche (R par defaut) pour courir sans tenir Ctrl.", true, 0.005F, 0.01F);
        toggled = add(new BooleanSetting("toggled", "Sprint active", false));
        showHud = add(new BooleanSetting("hud", "Afficher le texte", true));
        textToggled = add(new TextSetting("textToggled", "Texte (toggle actif)", "[Sprint (Toggled)]"));
        textVanilla = add(new TextSetting("textVanilla", "Texte (Ctrl tenu)", "[Sprint (Vanilla)]"));
    }

    public void registerKeys() {
        ClientRegistry.registerKeyBinding(toggleKey);
    }

    @Override
    public void onTick() {
        if (mc.thePlayer == null) {
            return;
        }
        int sprintCode = mc.gameSettings.keyBindSprint.getKeyCode();
        while (toggleKey.isPressed()) {
            if (!isEnabled()) {
                continue;
            }
            toggled.toggle();
            ModuleManager.save();
            if (!toggled.get()) {
                KeyBinding.setKeyBindState(sprintCode, isPhysicallyDown(sprintCode));
            }
        }
        if (isEnabled() && toggled.get() && mc.currentScreen == null) {
            KeyBinding.setKeyBindState(sprintCode, true);
        }
    }

    @Override
    protected void onDisable() {
        if (toggled.get()) {
            int code = mc.gameSettings.keyBindSprint.getKeyCode();
            KeyBinding.setKeyBindState(code, isPhysicallyDown(code));
        }
    }

    @Override
    protected String getText(boolean preview) {
        if (preview) {
            return textToggled.formatted();
        }
        if (!showHud.get() || mc.thePlayer == null) {
            return null;
        }
        if (toggled.get()) {
            return textToggled.formatted();
        }
        if (mc.thePlayer.isSprinting()) {
            return textVanilla.formatted();
        }
        return null;
    }

    private static boolean isPhysicallyDown(int keyCode) {
        if (keyCode == 0) {
            return false;
        }
        return keyCode < 0 ? Mouse.isButtonDown(keyCode + 100) : Keyboard.isKeyDown(keyCode);
    }
}
