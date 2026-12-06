package fr.pvpclient.module;

import com.google.gson.JsonObject;
import fr.pvpclient.module.settings.NumberSetting;
import net.minecraft.client.gui.ScaledResolution;
import net.minecraft.client.renderer.GlStateManager;

/**
 * Un mod qui affiche quelque chose a l'ecran et qu'on peut deplacer.
 * La position est gardee en proportion de l'ecran (0 = gauche/haut, 1 = droite/bas),
 * pour rester au bon endroit si on change la taille de la fenetre.
 */
public abstract class HudModule extends Module {
    private float xRatio;
    private float yRatio;
    protected final NumberSetting scale;

    protected HudModule(String name, String description, boolean enabledByDefault, float defaultX, float defaultY) {
        super(name, description, enabledByDefault);
        this.xRatio = defaultX;
        this.yRatio = defaultY;
        this.scale = add(new NumberSetting("scale", "Taille", 1.0, 0.5, 2.0, 0.05));
    }

    /** Couleur noire avec l'opacite choisie (0 a 100 %). */
    protected static int backgroundColor(NumberSetting opacity) {
        int alpha = (int) Math.round(opacity.get() / 100.0 * 255.0);
        alpha = Math.max(0, Math.min(255, alpha));
        return alpha << 24;
    }

    /** Largeur en pixels (avant la taille). */
    public abstract int getWidth();

    /** Hauteur en pixels (avant la taille). */
    public abstract int getHeight();

    /**
     * Dessine le mod en (0, 0). preview = true dans l'editeur : on affiche un exemple
     * meme s'il n'y a rien a montrer (pas d'effet de potion, etc.).
     */
    public abstract void render(boolean preview);

    /** false = rien a afficher maintenant (et pas d'apercu). */
    public boolean shouldRender() {
        return true;
    }

    public float getScale() {
        return scale.getFloat();
    }

    public int getScaledWidth() {
        return (int) Math.ceil(getWidth() * getScale());
    }

    public int getScaledHeight() {
        return (int) Math.ceil(getHeight() * getScale());
    }

    public int getX(ScaledResolution res) {
        int max = Math.max(0, res.getScaledWidth() - getScaledWidth());
        return Math.max(0, Math.min(max, Math.round(xRatio * res.getScaledWidth())));
    }

    public int getY(ScaledResolution res) {
        int max = Math.max(0, res.getScaledHeight() - getScaledHeight());
        return Math.max(0, Math.min(max, Math.round(yRatio * res.getScaledHeight())));
    }

    public void setPosition(int x, int y, ScaledResolution res) {
        xRatio = x / (float) res.getScaledWidth();
        yRatio = y / (float) res.getScaledHeight();
    }

    public void renderAt(ScaledResolution res, boolean preview) {
        GlStateManager.pushMatrix();
        GlStateManager.translate(getX(res), getY(res), 0);
        GlStateManager.scale(getScale(), getScale(), 1);
        GlStateManager.color(1, 1, 1, 1);
        render(preview);
        GlStateManager.popMatrix();
        GlStateManager.color(1, 1, 1, 1);
    }

    @Override
    public JsonObject save() {
        JsonObject obj = super.save();
        obj.addProperty("x", xRatio);
        obj.addProperty("y", yRatio);
        return obj;
    }

    @Override
    public void load(JsonObject obj) {
        super.load(obj);
        if (obj.has("x")) {
            xRatio = obj.get("x").getAsFloat();
        }
        if (obj.has("y")) {
            yRatio = obj.get("y").getAsFloat();
        }
    }
}
