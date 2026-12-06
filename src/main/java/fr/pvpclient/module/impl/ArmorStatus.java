package fr.pvpclient.module.impl;

import fr.pvpclient.module.HudModule;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.ChoiceSetting;
import fr.pvpclient.module.settings.NumberSetting;
import fr.pvpclient.util.RenderUtil;
import net.minecraft.init.Items;
import net.minecraft.item.ItemBow;
import net.minecraft.item.ItemStack;

import java.util.ArrayList;
import java.util.List;

/**
 * Durabilite de l'armure et de l'objet en main.
 * Avec un arc en main, affiche aussi le nombre total de fleches dans l'inventaire.
 */
public class ArmorStatus extends HudModule {
    private static final int ROW = 17;
    private static final int GAP = 4;

    private final ChoiceSetting mode;
    private final BooleanSetting showHeld;
    private final ChoiceSetting layout;
    private final BooleanSetting background;
    private final NumberSetting opacity;

    public ArmorStatus() {
        super("Armor Status", "Durabilite de ton armure et de l'objet en main, et tes fleches avec un arc.", true, 0.005F, 0.7F);
        mode = add(new ChoiceSetting("mode", "Affichage", 0, "Valeur", "Pourcentage", "Valeur / max"));
        showHeld = add(new BooleanSetting("showHeld", "Objet en main", true));
        layout = add(new ChoiceSetting("layout", "Disposition", 0, "Verticale", "Horizontale"));
        background = add(new BooleanSetting("background", "Fond noir", false));
        opacity = add(new NumberSetting("opacity", "Opacite du fond (%)", 44, 0, 100, 1));
    }

    /** Une ligne : un objet et son texte. */
    private static final class Line {
        final ItemStack stack;
        final String text;
        final int color;

        Line(ItemStack stack, String text, int color) {
            this.stack = stack;
            this.text = text;
            this.color = color;
        }
    }

    private List<Line> getLines(boolean preview) {
        List<Line> lines = new ArrayList<Line>();
        if (mc.thePlayer == null) {
            return lines;
        }
        ItemStack[] armor = mc.thePlayer.inventory.armorInventory;
        for (int i = 3; i >= 0; i--) {
            if (armor[i] != null) {
                lines.add(line(armor[i]));
            }
        }
        if (showHeld.get()) {
            ItemStack held = mc.thePlayer.getHeldItem();
            if (held != null) {
                lines.add(line(held));
                if (held.getItem() instanceof ItemBow) {
                    int arrows = countArrows();
                    lines.add(new Line(new ItemStack(Items.arrow), String.valueOf(arrows),
                            arrows > 0 ? 0xFFFFFF : 0xFF5555));
                }
            }
        }
        if (lines.isEmpty() && preview) {
            lines.add(new Line(new ItemStack(Items.diamond_helmet), "363", 0x55FF55));
            lines.add(new Line(new ItemStack(Items.diamond_chestplate), "528", 0x55FF55));
            lines.add(new Line(new ItemStack(Items.diamond_leggings), "495", 0x55FF55));
            lines.add(new Line(new ItemStack(Items.diamond_boots), "429", 0x55FF55));
            lines.add(new Line(new ItemStack(Items.bow), "384", 0x55FF55));
            lines.add(new Line(new ItemStack(Items.arrow), "64", 0xFFFFFF));
        }
        return lines;
    }

    private Line line(ItemStack stack) {
        if (!stack.isItemStackDamageable()) {
            return new Line(stack, stack.stackSize > 1 ? String.valueOf(stack.stackSize) : "", 0xFFFFFF);
        }
        int max = stack.getMaxDamage();
        int left = max - stack.getItemDamage();
        float percent = left / (float) max;
        String text;
        if (mode.getIndex() == 1) {
            text = Math.round(percent * 100) + "%";
        } else if (mode.getIndex() == 2) {
            text = left + "/" + max;
        } else {
            text = String.valueOf(left);
        }
        return new Line(stack, text, RenderUtil.durabilityColor(percent));
    }

    private int countArrows() {
        int total = 0;
        for (ItemStack s : mc.thePlayer.inventory.mainInventory) {
            if (s != null && s.getItem() == Items.arrow) {
                total += s.stackSize;
            }
        }
        return total;
    }

    @Override
    public boolean shouldRender() {
        return !getLines(false).isEmpty();
    }

    private boolean horizontal() {
        return layout.getIndex() == 1;
    }

    /** Largeur d'une case : l'icone (16 px) + 2 px + le texte. */
    private int cellWidth(Line l) {
        int w = mc.fontRendererObj.getStringWidth(l.text);
        return 18 + (w > 0 ? w : 0);
    }

    @Override
    public int getWidth() {
        List<Line> lines = getLines(true);
        int w = 0;
        for (Line l : lines) {
            w = horizontal() ? w + cellWidth(l) + GAP : Math.max(w, cellWidth(l) + 2);
        }
        if (horizontal() && w > 0) {
            w -= GAP;
        }
        return Math.max(18, w);
    }

    @Override
    public int getHeight() {
        return horizontal() ? ROW : Math.max(1, getLines(true).size()) * ROW;
    }

    @Override
    public void render(boolean preview) {
        List<Line> lines = getLines(preview);
        if (background.get() && !lines.isEmpty()) {
            RenderUtil.rect(-2, -1, getWidth() + 2, getHeight(), backgroundColor(opacity));
        }
        int x = 0;
        int y = 0;
        for (Line l : lines) {
            RenderUtil.item(l.stack, x, y);
            mc.fontRendererObj.drawStringWithShadow(l.text, x + 18, y + 4, l.color);
            if (horizontal()) {
                x += cellWidth(l) + GAP;
            } else {
                y += ROW;
            }
        }
    }
}
