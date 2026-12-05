package fr.pvpclient.features;

import fr.pvpclient.PvPConfig;
import net.minecraft.client.Minecraft;
import net.minecraft.client.entity.EntityPlayerSP;
import net.minecraft.util.MovingObjectPosition;
import net.minecraftforge.fml.common.eventhandler.SubscribeEvent;
import net.minecraftforge.fml.common.gameevent.TickEvent;

/**
 * Partie "tick" des anciennes animations.
 * En 1.7, quand on tenait clic droit (bloquer, manger, arc) et clic gauche sur un bloc,
 * le bras continuait a frapper. En 1.8 il reste immobile.
 * On relance l'animation du bras, uniquement a l'ecran : aucun paquet n'est envoye au serveur.
 * Le reste des animations est dans fr.pvpclient.mixin.
 */
public class OldAnimations {
    /** Moitie de la duree d'un coup de bras (6 ticks sans Celerite). */
    private static final int HALF_SWING = 3;

    @SubscribeEvent
    public void onClientTick(TickEvent.ClientTickEvent event) {
        if (event.phase != TickEvent.Phase.END || !PvPConfig.punchWhileUsing) {
            return;
        }
        Minecraft mc = Minecraft.getMinecraft();
        EntityPlayerSP player = mc.thePlayer;
        if (player == null || mc.currentScreen != null || !player.isUsingItem()) {
            return;
        }
        if (!mc.gameSettings.keyBindAttack.isKeyDown()) {
            return;
        }
        MovingObjectPosition hit = mc.objectMouseOver;
        if (hit == null || hit.typeOfHit != MovingObjectPosition.MovingObjectType.BLOCK) {
            return;
        }
        if (!player.isSwingInProgress || player.swingProgressInt >= HALF_SWING || player.swingProgressInt < 0) {
            player.swingProgressInt = -1;
            player.isSwingInProgress = true;
        }
    }
}
