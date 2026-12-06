package fr.pvpclient.module.impl;

import fr.pvpclient.module.Module;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.NumberSetting;
import net.minecraft.client.entity.EntityPlayerSP;
import net.minecraft.init.Items;
import net.minecraft.potion.Potion;
import net.minecraft.potion.PotionEffect;

/**
 * Choisir ce qui change le FOV (champ de vision).
 * Par defaut : le sprint agrandit le FOV, mais l'effet Vitesse ne le change plus.
 */
public class FovMod extends Module {
    private final BooleanSetting sprint;
    private final BooleanSetting speedPotion;
    private final BooleanSetting flying;
    private final BooleanSetting bowZoom;
    private final BooleanSetting forceFov;
    private final NumberSetting fovValue;

    public FovMod() {
        super("FOV", "Regle ce qui change ton champ de vision (sprint, potion de vitesse, arc).", true);
        sprint = add(new BooleanSetting("sprint", "FOV dynamique au sprint", true));
        speedPotion = add(new BooleanSetting("speedPotion", "FOV change avec Vitesse/Lenteur", false));
        flying = add(new BooleanSetting("flying", "FOV change en vol", true));
        bowZoom = add(new BooleanSetting("bowZoom", "Zoom en tirant a l'arc", true));
        forceFov = add(new BooleanSetting("forceFov", "Forcer un FOV precis", false));
        fovValue = add(new NumberSetting("fovValue", "Valeur du FOV", 90, 30, 140, 1));
    }

    @Override
    public void onTick() {
        if (isEnabled() && forceFov.get()) {
            mc.gameSettings.fovSetting = fovValue.getFloat();
        }
    }

    /** Remplace le calcul du FOV de Minecraft. */
    public float computeFov(EntityPlayerSP player, float vanilla) {
        if (!isEnabled()) {
            return vanilla;
        }
        float f = 1.0F;
        if (flying.get() && player.capabilities.isFlying) {
            f *= 1.1F;
        }
        float walk = 1.0F;
        if (speedPotion.get()) {
            PotionEffect speed = player.getActivePotionEffect(Potion.moveSpeed);
            if (speed != null) {
                walk *= 1.0F + 0.2F * (speed.getAmplifier() + 1);
            }
            PotionEffect slow = player.getActivePotionEffect(Potion.moveSlowdown);
            if (slow != null) {
                walk *= Math.max(0.0F, 1.0F - 0.15F * (slow.getAmplifier() + 1));
            }
        }
        float sprintMul = sprint.get() && player.isSprinting() ? 1.3F : 1.0F;
        f *= (walk * sprintMul + 1.0F) / 2.0F;
        if (bowZoom.get() && player.isUsingItem() && player.getItemInUse() != null
                && player.getItemInUse().getItem() == Items.bow) {
            float pull = player.getItemInUseDuration() / 20.0F;
            pull = pull > 1.0F ? 1.0F : pull * pull;
            f *= 1.0F - pull * 0.15F;
        }
        return f;
    }
}
