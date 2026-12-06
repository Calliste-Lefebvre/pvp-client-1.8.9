package fr.pvpclient.util;

import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.Gui;
import net.minecraft.client.renderer.OpenGlHelper;
import net.minecraft.client.renderer.RenderHelper;
import net.minecraft.client.renderer.entity.RenderItem;
import net.minecraft.item.ItemStack;
import org.lwjgl.opengl.GL11;
import org.lwjgl.opengl.GL12;

/** Petites fonctions de dessin partagees (version 1.7.10, sans GlStateManager). */
public final class RenderUtil {
    private static final Gui GUI = new Gui();
    private static RenderItem itemRender;

    private RenderUtil() {
    }

    public static void rect(int x1, int y1, int x2, int y2, int color) {
        Gui.drawRect(x1, y1, x2, y2, color);
        GL11.glColor4f(1, 1, 1, 1);
    }

    public static void outline(int x1, int y1, int x2, int y2, int color) {
        rect(x1, y1, x2, y1 + 1, color);
        rect(x1, y2 - 1, x2, y2, color);
        rect(x1, y1, x1 + 1, y2, color);
        rect(x2 - 1, y1, x2, y2, color);
    }

    public static void texturedRect(int x, int y, int u, int v, int w, int h) {
        GUI.drawTexturedModalRect(x, y, u, v, w, h);
    }

    public static void item(ItemStack stack, int x, int y) {
        Minecraft mc = Minecraft.getMinecraft();
        if (itemRender == null) {
            itemRender = new RenderItem();
        }
        GL11.glPushMatrix();
        GL11.glEnable(GL12.GL_RESCALE_NORMAL);
        GL11.glEnable(GL11.GL_BLEND);
        OpenGlHelper.glBlendFunc(770, 771, 1, 0);
        RenderHelper.enableGUIStandardItemLighting();
        itemRender.renderItemAndEffectIntoGUI(mc.fontRenderer, mc.getTextureManager(), stack, x, y);
        RenderHelper.disableStandardItemLighting();
        GL11.glDisable(GL12.GL_RESCALE_NORMAL);
        GL11.glDisable(GL11.GL_LIGHTING);
        GL11.glDisable(GL11.GL_BLEND);
        GL11.glPopMatrix();
        GL11.glColor4f(1, 1, 1, 1);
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
