package fr.pvpclient.module;

import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.NumberSetting;
import fr.pvpclient.util.RenderUtil;

/** Un mod HUD qui affiche une simple ligne de texte (CPS, reach, sprint...). */
public abstract class TextHudModule extends HudModule {
    private static final int PAD = 3;
    protected final BooleanSetting background;
    protected final NumberSetting opacity;

    protected TextHudModule(String name, String description, boolean enabledByDefault, float x, float y) {
        super(name, description, enabledByDefault, x, y);
        background = add(new BooleanSetting("background", "Fond noir", true));
        opacity = add(new NumberSetting("opacity", "Opacite du fond (%)", 44, 0, 100, 1));
    }

    /** Le texte a afficher, ou null pour rien afficher. */
    protected abstract String getText(boolean preview);

    private String current(boolean preview) {
        String t = getText(preview);
        return t == null ? "" : t;
    }

    @Override
    public int getWidth() {
        String live = getText(false);
        int w = mc.fontRendererObj.getStringWidth(live != null ? live : current(true));
        return background.get() ? w + PAD * 2 : w;
    }

    @Override
    public int getHeight() {
        return background.get() ? mc.fontRendererObj.FONT_HEIGHT + PAD * 2 - 1 : mc.fontRendererObj.FONT_HEIGHT;
    }

    @Override
    public boolean shouldRender() {
        return getText(false) != null;
    }

    @Override
    public void render(boolean preview) {
        String text = current(preview);
        if (text.isEmpty()) {
            return;
        }
        int w = mc.fontRendererObj.getStringWidth(text);
        if (background.get()) {
            RenderUtil.rect(0, 0, w + PAD * 2, getHeight(), backgroundColor(opacity));
            mc.fontRendererObj.drawStringWithShadow(text, PAD, PAD, 0xFFFFFF);
        } else {
            mc.fontRendererObj.drawStringWithShadow(text, 0, 0, 0xFFFFFF);
        }
    }
}
