package fr.pvpclient.mixin;

import fr.pvpclient.PvPConfig;
import net.minecraft.client.Minecraft;
import net.minecraft.client.entity.AbstractClientPlayer;
import net.minecraft.client.renderer.ItemRenderer;
import net.minecraft.item.EnumAction;
import net.minecraft.item.ItemStack;
import org.spongepowered.asm.mixin.Final;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.Shadow;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.ModifyArg;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/**
 * Animations 1.7 en premiere personne (blockhit, manger/boire, arc).
 * <p>
 * En 1.8, quand un objet est en cours d'utilisation, le jeu appelle
 * transformFirstPersonItem(equip, 0.0F) : le coup de bras est ignore.
 * En 1.7, il passait la vraie progression du coup. On remet ce comportement.
 */
@Mixin(ItemRenderer.class)
public abstract class MixinItemRenderer {
    @Shadow
    @Final
    private Minecraft mc;

    private float pvpclient$partialTicks;

    @Inject(method = "renderItemInFirstPerson", at = @At("HEAD"))
    private void pvpclient$storePartialTicks(float partialTicks, CallbackInfo ci) {
        this.pvpclient$partialTicks = partialTicks;
    }

    @ModifyArg(
            method = "renderItemInFirstPerson",
            at = @At(value = "INVOKE", target = "Lnet/minecraft/client/renderer/ItemRenderer;transformFirstPersonItem(FF)V"),
            index = 1
    )
    private float pvpclient$oldSwing(float swingProgress) {
        if (swingProgress != 0.0F) {
            return swingProgress;
        }
        AbstractClientPlayer player = this.mc.thePlayer;
        if (player == null || player.getItemInUseCount() <= 0) {
            return swingProgress;
        }
        ItemStack stack = player.getItemInUse();
        if (stack == null) {
            return swingProgress;
        }
        EnumAction action = stack.getItemUseAction();
        // Pas de "switch" sur un enum dans un mixin : Java cree une classe cachee
        // ($SwitchMap) qui n'existe pas dans ItemRenderer et le jeu crashe.
        boolean enabled;
        if (action == EnumAction.BLOCK) {
            enabled = PvPConfig.oldBlockhit;
        } else if (action == EnumAction.EAT || action == EnumAction.DRINK) {
            enabled = PvPConfig.oldEatDrink;
        } else if (action == EnumAction.BOW) {
            enabled = PvPConfig.oldBow;
        } else {
            enabled = false;
        }
        return enabled ? player.getSwingProgress(this.pvpclient$partialTicks) : swingProgress;
    }
}
