package fr.pvpclient.module.impl;

import fr.pvpclient.module.TextHudModule;
import fr.pvpclient.module.settings.NumberSetting;
import fr.pvpclient.module.settings.TextSetting;
import net.minecraft.entity.Entity;
import net.minecraft.util.MovingObjectPosition;
import net.minecraft.util.Vec3;

/** Affiche la distance (en blocs) du dernier coup donne. */
public class ReachDisplay extends TextHudModule {
    private final TextSetting prefix;
    private final TextSetting suffix;
    private final NumberSetting resetAfter;

    private double lastReach = -1;
    private long lastHit;

    public ReachDisplay() {
        super("Reach Display", "Distance a laquelle tu as tape ton dernier coup.", true, 0.005F, 0.11F);
        prefix = add(new TextSetting("prefix", "Texte avant", "Reach: "));
        suffix = add(new TextSetting("suffix", "Texte apres", " blocs"));
        resetAfter = add(new NumberSetting("resetAfter", "Effacer apres (s, 0 = jamais)", 3, 0, 10, 1));
    }

    public void onAttack(Entity target) {
        MovingObjectPosition hit = mc.objectMouseOver;
        if (mc.thePlayer == null || hit == null || hit.typeOfHit != MovingObjectPosition.MovingObjectType.ENTITY
                || hit.entityHit != target || hit.hitVec == null) {
            return;
        }
        // en 1.7.10, getPosition(1) donne la position des yeux (celle utilisee pour viser)
        Vec3 eyes = mc.thePlayer.getPosition(1.0F);
        lastReach = hit.hitVec.distanceTo(eyes);
        lastHit = System.currentTimeMillis();
    }

    @Override
    protected String getText(boolean preview) {
        boolean expired = resetAfter.getInt() > 0
                && System.currentTimeMillis() - lastHit > resetAfter.getInt() * 1000L;
        if (lastReach < 0 || expired) {
            return prefix.formatted() + (preview ? "3.00" + suffix.formatted() : "-");
        }
        return prefix.formatted() + String.format("%.2f", lastReach) + suffix.formatted();
    }
}
