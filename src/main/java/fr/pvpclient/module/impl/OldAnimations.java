package fr.pvpclient.module.impl;

import fr.pvpclient.module.Module;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.NumberSetting;
import net.minecraft.client.entity.EntityPlayerSP;
import net.minecraft.entity.Entity;
import net.minecraft.item.EnumAction;
import net.minecraft.item.ItemStack;
import net.minecraft.util.MovingObjectPosition;

/**
 * Anciennes animations 1.7.10. Les changements de rendu sont dans fr.pvpclient.mixin,
 * ici il y a les reglages et ce qui se passe a chaque tick.
 */
public class OldAnimations extends Module {
    /** Moitie de la duree d'un coup de bras (6 ticks sans Celerite). */
    private static final int HALF_SWING = 3;

    public final BooleanSetting blockhit;
    public final BooleanSetting eatDrink;
    public final BooleanSetting bow;
    public final BooleanSetting blockWhileMining;
    public final BooleanSetting punchWhileUsing;
    public final BooleanSetting smoothSneak;
    public final NumberSetting sneakSpeed;
    public final BooleanSetting redArmor;

    private float prevEye;
    private float eye;
    private boolean eyeInit;

    public OldAnimations() {
        super("Old Animations", "Animations PvP de la 1.7.10 (blockhit, sneak doux, armure rouge...).", true);
        blockhit = add(new BooleanSetting("blockhit", "Blockhit 1.7", true));
        eatDrink = add(new BooleanSetting("eatDrink", "Manger / boire 1.7", true));
        bow = add(new BooleanSetting("bow", "Arc 1.7", true));
        blockWhileMining = add(new BooleanSetting("blockWhileMining", "Parer en cassant un bloc", true));
        punchWhileUsing = add(new BooleanSetting("punchWhileUsing", "Bras qui frappe en parant", true));
        smoothSneak = add(new BooleanSetting("smoothSneak", "Sneak doux", true));
        sneakSpeed = add(new NumberSetting("sneakSpeed", "Vitesse du sneak", 0.4, 0.1, 1.0, 0.05));
        redArmor = add(new BooleanSetting("redArmor", "Armure rouge aux coups", true));
    }

    public boolean on(BooleanSetting setting) {
        return isEnabled() && setting.get();
    }

    @Override
    public void onTickEnd() {
        EntityPlayerSP player = mc.thePlayer;
        if (player == null) {
            eyeInit = false;
            return;
        }
        updateSneak(player);
        if (!isEnabled() || mc.currentScreen != null) {
            return;
        }
        MovingObjectPosition hit = mc.objectMouseOver;
        boolean onBlock = hit != null && hit.typeOfHit == MovingObjectPosition.MovingObjectType.BLOCK;
        boolean attackDown = mc.gameSettings.keyBindAttack.isKeyDown();

        // 1.8 interdit de parer pendant qu'on casse un bloc. En 1.7 c'etait possible.
        if (blockWhileMining.get() && attackDown && onBlock && !player.isUsingItem()
                && mc.gameSettings.keyBindUseItem.isKeyDown() && mc.playerController.getIsHittingBlock()) {
            ItemStack held = player.getHeldItem();
            if (held != null && held.getItemUseAction() == EnumAction.BLOCK) {
                if (mc.playerController.sendUseItem(player, mc.theWorld, held)) {
                    mc.entityRenderer.itemRenderer.resetEquippedProgress2();
                }
            }
        }

        // En 1.7 le bras continuait a frapper quand on tenait clic gauche en parant.
        // Purement visuel : aucun paquet n'est envoye au serveur.
        if (punchWhileUsing.get() && player.isUsingItem() && attackDown && onBlock) {
            if (!player.isSwingInProgress || player.swingProgressInt >= HALF_SWING || player.swingProgressInt < 0) {
                player.swingProgressInt = -1;
                player.isSwingInProgress = true;
            }
        }
    }

    private void updateSneak(EntityPlayerSP player) {
        float target = player.getEyeHeight();
        if (!eyeInit) {
            prevEye = eye = target;
            eyeInit = true;
            return;
        }
        prevEye = eye;
        eye += (target - eye) * sneakSpeed.getFloat();
        if (Math.abs(target - eye) < 0.001F) {
            eye = target;
        }
    }

    /** Hauteur des yeux pour la camera, adoucie quand on se baisse. */
    public float getCameraEyeHeight(Entity entity, float original, float partialTicks) {
        if (!on(smoothSneak) || entity != mc.thePlayer || !eyeInit) {
            return original;
        }
        // On n'adoucit que le petit decalage du sneak, pas les grands changements (lit, etc.)
        if (Math.abs(original - eye) > 0.5F) {
            return original;
        }
        return prevEye + (eye - prevEye) * partialTicks;
    }
}
