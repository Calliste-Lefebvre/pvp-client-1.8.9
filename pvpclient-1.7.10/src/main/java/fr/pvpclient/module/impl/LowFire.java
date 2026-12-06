package fr.pvpclient.module.impl;

import fr.pvpclient.module.Module;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.NumberSetting;
import net.minecraft.client.renderer.OpenGlHelper;
import net.minecraft.client.renderer.Tessellator;
import net.minecraft.client.renderer.texture.TextureMap;
import net.minecraft.init.Blocks;
import net.minecraft.util.IIcon;
import org.lwjgl.opengl.GL11;

/**
 * Le feu a l'ecran quand on brule est plus bas (ou cache).
 * En 1.7.10 on annule le feu de Minecraft (RenderBlockOverlayEvent) et on le redessine plus bas.
 */
public class LowFire extends Module {
    public final NumberSetting height;
    public final BooleanSetting hide;

    public LowFire() {
        super("Low Fire", "Baisse le feu devant les yeux quand tu brules.", true);
        height = add(new NumberSetting("height", "Abaisser de", 0.3, 0.0, 0.6, 0.05));
        hide = add(new BooleanSetting("hide", "Cacher completement", false));
    }

    /** Meme dessin que Minecraft 1.7.10 (ItemRenderer.renderFireInFirstPerson), mais decale vers le bas. */
    public void renderFire() {
        if (hide.get()) {
            return;
        }
        Tessellator tessellator = Tessellator.instance;
        GL11.glColor4f(1.0F, 1.0F, 1.0F, 0.9F);
        GL11.glEnable(GL11.GL_BLEND);
        OpenGlHelper.glBlendFunc(770, 771, 1, 0);
        float size = 1.0F;
        float down = height.getFloat();
        for (int i = 0; i < 2; ++i) {
            GL11.glPushMatrix();
            IIcon icon = Blocks.fire.getIcon(0, 0);
            mc.getTextureManager().bindTexture(TextureMap.locationBlocksTexture);
            float u1 = icon.getMinU();
            float u2 = icon.getMaxU();
            float v1 = icon.getMinV();
            float v2 = icon.getMaxV();
            float x1 = (0.0F - size) / 2.0F;
            float x2 = x1 + size;
            float y1 = 0.0F - size / 2.0F;
            float y2 = y1 + size;
            float z = -0.5F;
            GL11.glTranslatef((float) (-(i * 2 - 1)) * 0.24F, -0.3F - down, 0.0F);
            GL11.glRotatef((float) (i * 2 - 1) * 10.0F, 0.0F, 1.0F, 0.0F);
            tessellator.startDrawingQuads();
            tessellator.addVertexWithUV(x1, y1, z, u2, v2);
            tessellator.addVertexWithUV(x2, y1, z, u1, v2);
            tessellator.addVertexWithUV(x2, y2, z, u1, v1);
            tessellator.addVertexWithUV(x1, y2, z, u2, v1);
            tessellator.draw();
            GL11.glPopMatrix();
        }
        GL11.glColor4f(1.0F, 1.0F, 1.0F, 1.0F);
        GL11.glDisable(GL11.GL_BLEND);
    }
}
