package fr.pvpclient.features;

import fr.pvpclient.PvPConfig;
import net.minecraft.client.Minecraft;
import net.minecraft.client.settings.KeyBinding;
import net.minecraftforge.client.event.RenderGameOverlayEvent;
import net.minecraftforge.fml.client.registry.ClientRegistry;
import net.minecraftforge.fml.common.eventhandler.SubscribeEvent;
import net.minecraftforge.fml.common.gameevent.TickEvent;
import org.lwjgl.input.Keyboard;
import org.lwjgl.input.Mouse;

/**
 * Toggle sprint : on appuie une fois sur la touche (R par defaut) et le joueur
 * court tout seul des qu'il avance, sans tenir Ctrl.
 * La touche se change dans Options > Controles > categorie "PvP Client".
 */
public class ToggleSprint {
    private final KeyBinding toggleKey = new KeyBinding("Toggle Sprint", Keyboard.KEY_R, "PvP Client");

    public void registerKeys() {
        ClientRegistry.registerKeyBinding(toggleKey);
    }

    @SubscribeEvent
    public void onClientTick(TickEvent.ClientTickEvent event) {
        if (event.phase != TickEvent.Phase.START) {
            return;
        }
        Minecraft mc = Minecraft.getMinecraft();
        if (mc.thePlayer == null) {
            return;
        }

        int sprintCode = mc.gameSettings.keyBindSprint.getKeyCode();

        // Appui sur la touche toggle : on inverse l'etat et on l'enregistre
        while (toggleKey.isPressed()) {
            PvPConfig.sprintToggled = !PvPConfig.sprintToggled;
            PvPConfig.save();
            if (!PvPConfig.sprintToggled) {
                // On rend a la touche sprint son vrai etat (enfoncee ou non)
                KeyBinding.setKeyBindState(sprintCode, isPhysicallyDown(sprintCode));
            }
        }

        // Tant que c'est active, on fait comme si la touche sprint etait tenue.
        // Le jeu gere le reste : il ne sprinte que si on avance, pas en bloquant/mangeant, etc.
        if (PvPConfig.sprintToggled && mc.currentScreen == null) {
            KeyBinding.setKeyBindState(sprintCode, true);
        }
    }

    @SubscribeEvent
    public void onRenderOverlay(RenderGameOverlayEvent.Post event) {
        if (event.type != RenderGameOverlayEvent.ElementType.ALL || !PvPConfig.sprintHud) {
            return;
        }
        Minecraft mc = Minecraft.getMinecraft();
        if (mc.thePlayer == null || mc.gameSettings.showDebugInfo || mc.gameSettings.hideGUI) {
            return;
        }
        String text;
        if (PvPConfig.sprintToggled) {
            text = mc.thePlayer.isSprinting() ? "[Sprint (actif)]" : "[Sprint (toggle)]";
        } else if (mc.thePlayer.isSprinting()) {
            text = "[Sprint (touche)]";
        } else {
            return;
        }
        mc.fontRendererObj.drawStringWithShadow(text, 2, 2, 0xFFFFFF);
    }

    private static boolean isPhysicallyDown(int keyCode) {
        if (keyCode == 0) {
            return false;
        }
        // Les boutons de souris ont un code negatif (-100 = clic gauche)
        return keyCode < 0 ? Mouse.isButtonDown(keyCode + 100) : Keyboard.isKeyDown(keyCode);
    }
}
