package fr.pvpclient.mixin;

import fr.pvpclient.module.ModuleManager;
import fr.pvpclient.module.impl.LowFire;
import fr.pvpclient.module.impl.OldAnimations;
import net.minecraft.client.Minecraft;
import net.minecraft.client.entity.AbstractClientPlayer;
import net.minecraft.client.renderer.GlStateManager;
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
 * Rendu en premiere personne :
 * - animations 1.7 (blockhit, manger/boire, arc) ;
 * - feu plus bas (Low Fire).
 * <p>
 * Attention : pas de "switch" sur un enum dans un mixin (crash $SwitchMap), seulement des if.
 */
@Mixin(ItemRenderer.class)
public abstract class MixinItemRenderer {
    @Shadow
    @Final
    private Minecraft mc;

    private float pvpclient$partialTicks;
    private boolean pvpclient$firePushed;

    @Inject(method = "renderItemInFirstPerson", at = @At("HEAD"))
    private void pvpclient$storePartialTicks(float partialTicks, CallbackInfo ci) {
        this.pvpclient$partialTicks = partialTicks;
    }

    /**
     * En 1.8, quand un objet est utilise, le jeu appelle transformFirstPersonItem(equip, 0.0F) :
     * le coup de bras est ignore. En 1.7 il passait la vraie progression du coup.
     */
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
        OldAnimations anim = ModuleManager.OLD_ANIMATIONS;
        EnumAction action = stack.getItemUseAction();
        boolean enabled;
        if (action == EnumAction.BLOCK) {
            enabled = anim.on(anim.blockhit);
        } else if (action == EnumAction.EAT || action == EnumAction.DRINK) {
            enabled = anim.on(anim.eatDrink);
        } else if (action == EnumAction.BOW) {
            enabled = anim.on(anim.bow);
        } else {
            enabled = false;
        }
        return enabled ? player.getSwingProgress(this.pvpclient$partialTicks) : swingProgress;
    }

    @Inject(method = "renderFireInFirstPerson", at = @At("HEAD"), cancellable = true)
    private void pvpclient$lowFireStart(float partialTicks, CallbackInfo ci) {
        pvpclient$firePushed = false;
        LowFire lowFire = ModuleManager.LOW_FIRE;
        if (!lowFire.isEnabled()) {
            return;
        }
        if (lowFire.hide.get()) {
            ci.cancel();
            return;
        }
        GlStateManager.pushMatrix();
        GlStateManager.translate(0.0F, -lowFire.height.getFloat(), 0.0F);
        pvpclient$firePushed = true;
    }

    @Inject(method = "renderFireInFirstPerson", at = @At("RETURN"))
    private void pvpclient$lowFireEnd(float partialTicks, CallbackInfo ci) {
        if (pvpclient$firePushed) {
            GlStateManager.popMatrix();
            pvpclient$firePushed = false;
        }
    }
}
