package fr.pvpclient.module;

import net.minecraft.client.Minecraft;
import net.minecraft.client.entity.EntityPlayerSP;
import net.minecraftforge.client.event.FOVUpdateEvent;
import net.minecraftforge.client.event.MouseEvent;
import net.minecraftforge.event.entity.player.AttackEntityEvent;
import net.minecraftforge.fml.common.eventhandler.SubscribeEvent;

/** Transmet les evenements de Forge aux mods qui en ont besoin. */
public class ModuleEvents {

    @SubscribeEvent
    public void onMouse(MouseEvent event) {
        if (event.buttonstate && (event.button == 0 || event.button == 1)) {
            ModuleManager.CPS.onClick(event.button);
        }
    }

    @SubscribeEvent
    public void onAttack(AttackEntityEvent event) {
        if (event.entityPlayer == Minecraft.getMinecraft().thePlayer) {
            ModuleManager.REACH.onAttack(event.target);
        }
    }

    @SubscribeEvent
    public void onFov(FOVUpdateEvent event) {
        if (event.entity instanceof EntityPlayerSP) {
            event.newfov = ModuleManager.FOV.computeFov((EntityPlayerSP) event.entity, event.newfov);
        }
    }
}
