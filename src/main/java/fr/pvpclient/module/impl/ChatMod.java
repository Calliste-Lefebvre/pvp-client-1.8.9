package fr.pvpclient.module.impl;

import net.minecraftforge.fml.client.registry.ClientRegistry;
import net.minecraftforge.fml.relauncher.ReflectionHelper;
import fr.pvpclient.module.Module;
import fr.pvpclient.module.ModuleManager;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.NumberSetting;
import net.minecraft.client.gui.ChatLine;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.gui.GuiChat;
import net.minecraft.client.gui.GuiNewChat;
import net.minecraft.client.renderer.GlStateManager;
import net.minecraft.entity.player.EntityPlayer;
import net.minecraft.util.MathHelper;
import net.minecraft.client.settings.KeyBinding;
import net.minecraftforge.client.event.RenderGameOverlayEvent;
import org.lwjgl.input.Keyboard;

import java.util.List;

/**
 * Mod Chat : fond du chat transparent (ou opacite au choix)
 * et une touche (H par defaut) pour cacher / afficher le chat.
 */
public class ChatMod extends Module {
    private final KeyBinding toggleKey = new KeyBinding("Cacher / afficher le chat", Keyboard.KEY_H, "PvP Client");

    private final BooleanSetting hidden;
    private final BooleanSetting background;
    private final NumberSetting opacity;

    public ChatMod() {
        super("Chat", "Fond du chat transparent ou opacite au choix. Touche H : cacher / afficher le chat.", true);
        hidden = add(new BooleanSetting("hidden", "Chat cache", false));
        background = add(new BooleanSetting("background", "Fond du chat", false));
        opacity = add(new NumberSetting("opacity", "Opacite du fond (%)", 50, 0, 100, 1));
    }

    public void registerKeys() {
        ClientRegistry.registerKeyBinding(toggleKey);
    }

    @Override
    public void onTick() {
        while (toggleKey.isPressed()) {
            if (isEnabled()) {
                hidden.toggle();
                ModuleManager.save();
            }
        }
    }

    /** Remplace le dessin du chat de Minecraft. */
    public void onRenderChat(RenderGameOverlayEvent.Chat event) {
        if (!isEnabled()) {
            return;
        }
        boolean open = mc.currentScreen instanceof GuiChat;
        if (hidden.get() && !open) {
            event.setCanceled(true);
            return;
        }
        try {
            GuiNewChat chat = mc.ingameGUI.getChatGUI();
            @SuppressWarnings("unchecked")
            List<ChatLine> lines = (List<ChatLine>) ReflectionHelper.getPrivateValue(GuiNewChat.class, chat,
                    "drawnChatLines", "field_146253_i");
            Integer scroll = ReflectionHelper.getPrivateValue(GuiNewChat.class, chat, "scrollPos", "field_146250_j");
            event.setCanceled(true);
            GlStateManager.pushMatrix();
            GlStateManager.translate((float) (event.posX), (float) (event.posY), 0.0F);
            draw(lines, scroll, open, mc.ingameGUI.getUpdateCounter());
            GlStateManager.popMatrix();
        } catch (Exception e) {
            // si quelque chose manque, on laisse Minecraft dessiner son chat normal
            event.setCanceled(false);
        }
    }

    /** Meme dessin que GuiNewChat.drawChat, avec notre fond. */
    private void draw(List<ChatLine> lines, int scrollPos, boolean open, int updateCounter) {
        if (mc.gameSettings.chatVisibility == EntityPlayer.EnumChatVisibility.HIDDEN || lines.isEmpty()) {
            return;
        }
        float textOpacity = mc.gameSettings.chatOpacity * 0.9F + 0.1F;
        float scale = mc.gameSettings.chatScale;
        int width = MathHelper.ceiling_float_int(MathHelper.floor_float(mc.gameSettings.chatWidth * 280.0F + 40.0F) / scale);
        float h = open ? mc.gameSettings.chatHeightFocused : mc.gameSettings.chatHeightUnfocused;
        int maxLines = MathHelper.floor_float(h * 160.0F + 20.0F) / 9;
        int bgAlpha = (int) Math.round(opacity.get() / 100.0 * 255.0);

        GlStateManager.pushMatrix();
        GlStateManager.translate((float) (2.0F), (float) (20.0F), 0.0F);
        GlStateManager.scale(scale, scale, 1.0F);
        for (int i = 0; i + scrollPos < lines.size() && i < maxLines; ++i) {
            ChatLine line = lines.get(i + scrollPos);
            if (line == null) {
                continue;
            }
            int age = updateCounter - line.getUpdatedCounter();
            if (age >= 200 && !open) {
                continue;
            }
            double fade = 1.0D - age / 200.0D;
            fade = Math.max(0.0D, Math.min(1.0D, fade * 10.0D));
            fade *= fade;
            int alpha = open ? 255 : (int) (255.0D * fade);
            alpha = (int) (alpha * textOpacity);
            if (alpha <= 3) {
                continue;
            }
            int y = -i * 9;
            if (background.get()) {
                int a = bgAlpha * alpha / 255;
                if (a > 0) {
                    Gui.drawRect(0, y - 9, width + 4, y, a << 24);
                }
            }
            String text = line.getChatComponent().getFormattedText();
            GlStateManager.enableBlend();
            mc.fontRendererObj.drawStringWithShadow(text, 0, y - 8, 0xFFFFFF + (alpha << 24));
            GlStateManager.disableAlpha();
            GlStateManager.disableBlend();
        }
        GlStateManager.popMatrix();
        GlStateManager.enableAlpha();
        GlStateManager.color(1, 1, 1, 1);
    }
}
