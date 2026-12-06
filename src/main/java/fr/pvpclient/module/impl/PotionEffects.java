package fr.pvpclient.module.impl;

import net.minecraftforge.fml.relauncher.ReflectionHelper;
import fr.pvpclient.module.HudModule;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.ChoiceSetting;
import fr.pvpclient.module.settings.NumberSetting;
import fr.pvpclient.util.RenderUtil;
import net.minecraft.client.renderer.GlStateManager;
import net.minecraft.client.gui.GuiScreen;
import net.minecraft.client.gui.inventory.GuiContainer;
import net.minecraft.client.renderer.InventoryEffectRenderer;
import net.minecraft.client.resources.I18n;
import net.minecraft.potion.Potion;
import net.minecraft.potion.PotionEffect;
import net.minecraft.util.ResourceLocation;

import java.util.ArrayList;
import java.util.Collection;
import java.util.List;

/** Affiche les effets de potion actifs sans ouvrir l'inventaire. */
public class PotionEffects extends HudModule {
    private static final ResourceLocation INVENTORY = new ResourceLocation("textures/gui/container/inventory.png");
    private static final int ROW = 22;

    private final BooleanSetting icons;
    private final BooleanSetting background;
    private final NumberSetting opacity;
    private final ChoiceSetting layout;
    private final BooleanSetting centerInventory;

    public PotionEffects() {
        super("Potion Effects", "Tes effets de potion et leur duree, directement a l'ecran.", true, 0.005F, 0.4F);
        icons = add(new BooleanSetting("icons", "Afficher les icones", true));
        background = add(new BooleanSetting("background", "Fond noir", false));
        opacity = add(new NumberSetting("opacity", "Opacite du fond (%)", 44, 0, 100, 1));
        layout = add(new ChoiceSetting("layout", "Disposition", 0, "Verticale", "Horizontale"));
        centerInventory = add(new BooleanSetting("centerInventory", "Inventaire toujours centre", true));
    }

    /**
     * Minecraft decale l'inventaire vers la droite quand on a des effets de potion
     * (pour les afficher a gauche). Comme ce mod les affiche deja, on remet l'inventaire au centre
     * et on cache la liste d'effets de l'inventaire.
     */
    public void fixInventory(GuiScreen screen) {
        if (!isEnabled() || !centerInventory.get() || !(screen instanceof InventoryEffectRenderer)) {
            return;
        }
        InventoryEffectRenderer gui = (InventoryEffectRenderer) screen;
        try {
            ReflectionHelper.setPrivateValue(InventoryEffectRenderer.class, gui, false,
                    "hasActivePotionEffects", "field_147045_u");
            Integer xSize = ReflectionHelper.getPrivateValue(GuiContainer.class, gui, "xSize", "field_146999_f");
            ReflectionHelper.setPrivateValue(GuiContainer.class, gui, (gui.width - xSize) / 2,
                    "guiLeft", "field_147003_i");
        } catch (Exception ignored) {
            // champ introuvable : on laisse l'inventaire comme Minecraft le place
        }
    }

    private List<PotionEffect> getEffects(boolean preview) {
        List<PotionEffect> list = new ArrayList<PotionEffect>();
        if (mc.thePlayer != null) {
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

    private boolean horizontal() {
        return layout.getIndex() == 1;
    }

    private int cellWidth(PotionEffect e) {
        int w = Math.max(mc.fontRendererObj.getStringWidth(name(e)), mc.fontRendererObj.getStringWidth(Potion.getDurationString(e)));
        return w + textX() + 2;
    }

    @Override
    public int getWidth() {
        List<PotionEffect> effects = getEffects(true);
        int w = 0;
        for (PotionEffect e : effects) {
            w = horizontal() ? w + cellWidth(e) + 4 : Math.max(w, cellWidth(e));
        }
        if (horizontal() && w > 0) {
            w -= 4;
        }
        return Math.max(40, w);
    }

    @Override
    public int getHeight() {
        return horizontal() ? ROW : Math.max(1, getEffects(true).size()) * ROW;
    }

    @Override
    public void render(boolean preview) {
        List<PotionEffect> effects = getEffects(preview);
        if (background.get()) {
            RenderUtil.rect(0, 0, getWidth(), horizontal() ? ROW : effects.size() * ROW, backgroundColor(opacity));
        }
        int x = 0;
        int y = 0;
        for (PotionEffect effect : effects) {
            Potion potion = Potion.potionTypes[effect.getPotionID()];
            if (potion == null) {
                continue;
            }
            if (icons.get() && potion.hasStatusIcon()) {
                GlStateManager.color(1, 1, 1, 1);
                GlStateManager.enableBlend();
                mc.getTextureManager().bindTexture(INVENTORY);
                int index = potion.getStatusIconIndex();
                RenderUtil.texturedRect(x + 2, y + 2, index % 8 * 18, 198 + index / 8 * 18, 18, 18);
            }
            int color = potion.isBadEffect() ? 0xFF5555 : 0xFFFFFF;
            mc.fontRendererObj.drawStringWithShadow(name(effect), x + textX(), y + 2, color);
            mc.fontRendererObj.drawStringWithShadow(Potion.getDurationString(effect), x + textX(), y + 12, 0xAAAAAA);
            if (horizontal()) {
                x += cellWidth(effect) + 4;
            } else {
                y += ROW;
            }
        }
    }
}
