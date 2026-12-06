package fr.pvpclient.util;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.renderer.GlStateManager;
import net.minecraft.client.renderer.RenderHelper;
import net.minecraft.item.ItemStack;

/** Petites fonctions de dessin partagees. */
public final class RenderUtil {
    private static final Gui GUI = new Gui();

    private RenderUtil() {
    }

    public static void rect(int x1, int y1, int x2, int y2, int color) {
        Gui.drawRect(x1, y1, x2, y2, color);
    }

    public static void outline(int x1, int y1, int x2, int y2, int color) {
        Gui.drawRect(x1, y1, x2, y1 + 1, color);
        Gui.drawRect(x1, y2 - 1, x2, y2, color);
        Gui.drawRect(x1, y1, x1 + 1, y2, color);
        Gui.drawRect(x2 - 1, y1, x2, y2, color);
    }

    public static void texturedRect(int x, int y, int u, int v, int w, int h) {
        GUI.drawTexturedModalRect(x, y, u, v, w, h);
    }

    public static void item(ItemStack stack, int x, int y) {
        Minecraft mc = Minecraft.getMinecraft();
        GlStateManager.pushMatrix();
        GlStateManager.enableRescaleNormal();
        GlStateManager.enableBlend();
        GlStateManager.tryBlendFuncSeparate(770, 771, 1, 0);
        RenderHelper.enableGUIStandardItemLighting();
        mc.getRenderItem().renderItemAndEffectIntoGUI(stack, x, y);
        RenderHelper.disableStandardItemLighting();
        GlStateManager.disableRescaleNormal();
        GlStateManager.disableBlend();
        GlStateManager.popMatrix();
        GlStateManager.color(1, 1, 1, 1);
    }

    /** Vert -> jaune -> rouge selon le pourcentage restant. */
    public static int durabilityColor(float percent) {
        if (percent > 0.6F) {
            return 0x55FF55;
        }
        if (percent > 0.3F) {
            return 0xFFFF55;
        }
        if (percent > 0.15F) {
            return 0xFFAA00;
        }
        return 0xFF5555;
    }
}
