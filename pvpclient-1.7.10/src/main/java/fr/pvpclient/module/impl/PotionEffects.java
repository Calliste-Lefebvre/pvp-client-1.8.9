package fr.pvpclient.module.impl;

import fr.pvpclient.module.HudModule;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.util.RenderUtil;
import net.minecraft.client.resources.I18n;
import net.minecraft.potion.Potion;
import net.minecraft.potion.PotionEffect;
import net.minecraft.util.ResourceLocation;
import org.lwjgl.opengl.GL11;

import java.util.ArrayList;
import java.util.Collection;
import java.util.List;

/** Affiche les effets de potion actifs sans ouvrir l'inventaire. */
public class PotionEffects extends HudModule {
    private static final ResourceLocation INVENTORY = new ResourceLocation("textures/gui/container/inventory.png");
    private static final int ROW = 22;

    private final BooleanSetting icons;
    private final BooleanSetting background;

    public PotionEffects() {
        super("Potion Effects", "Tes effets de potion et leur duree, directement a l'ecran.", true, 0.005F, 0.4F);
        icons = add(new BooleanSetting("icons", "Afficher les icones", true));
        background = add(new BooleanSetting("background", "Fond noir", false));
    }

    private List<PotionEffect> getEffects(boolean preview) {
        List<PotionEffect> list = new ArrayList<PotionEffect>();
        if (mc.thePlayer != null) {
            @SuppressWarnings("unchecked")
            Collection<PotionEffect> active = mc.thePlayer.getActivePotionEffects();
            list.addAll(active);
        }
        if (list.isEmpty() && preview) {
            list.add(new PotionEffect(Potion.moveSpeed.id, 20 * 90, 1));
            list.add(new PotionEffect(Potion.fireResistance.id, 20 * 180, 0));
        }
        return list;
    }

    private static String name(PotionEffect effect) {
        Potion potion = Potion.potionTypes[effect.getPotionID()];
        String s = I18n.format(potion.getName());
        int amp = effect.getAmplifier();
        if (amp >= 1 && amp <= 9) {
            s += " " + I18n.format("enchantment.level." + (amp + 1));
        } else if (amp > 9) {
            s += " " + (amp + 1);
        }
        return s;
    }

    private int textX() {
        return icons.get() ? 22 : 2;
    }

    @Override
    public boolean shouldRender() {
        return !getEffects(false).isEmpty();
    }

    @Override
    public int getWidth() {
        int w = 40;
        for (PotionEffect e : getEffects(true)) {
            w = Math.max(w, mc.fontRenderer.getStringWidth(name(e)));
            w = Math.max(w, mc.fontRenderer.getStringWidth(Potion.getDurationString(e)));
        }
        return w + textX() + 2;
    }

    @Override
    public int getHeight() {
        return Math.max(1, getEffects(true).size()) * ROW;
    }

    @Override
    public void render(boolean preview) {
        List<PotionEffect> effects = getEffects(preview);
        if (background.get()) {
            RenderUtil.rect(0, 0, getWidth(), effects.size() * ROW, 0x70000000);
        }
        int y = 0;
        for (PotionEffect effect : effects) {
            Potion potion = Potion.potionTypes[effect.getPotionID()];
            if (potion == null) {
                continue;
            }
            if (icons.get() && potion.hasStatusIcon()) {
                GL11.glColor4f(1, 1, 1, 1);
                GL11.glEnable(GL11.GL_BLEND);
                mc.getTextureManager().bindTexture(INVENTORY);
                int index = potion.getStatusIconIndex();
                RenderUtil.texturedRect(2, y + 2, index % 8 * 18, 198 + index / 8 * 18, 18, 18);
            }
            int color = potion.isBadEffect() ? 0xFF5555 : 0xFFFFFF;
            mc.fontRenderer.drawStringWithShadow(name(effect), textX(), y + 2, color);
            mc.fontRenderer.drawStringWithShadow(Potion.getDurationString(effect), textX(), y + 12, 0xAAAAAA);
            y += ROW;
        }
    }
}
