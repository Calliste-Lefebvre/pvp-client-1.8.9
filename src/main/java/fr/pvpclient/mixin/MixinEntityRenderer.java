package fr.pvpclient.mixin;

import fr.pvpclient.module.ModuleManager;
import net.minecraft.client.renderer.EntityRenderer;
import net.minecraft.entity.Entity;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.Redirect;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Sneak doux 1.7 : la camera descend progressivement au lieu de d'un coup. */
@Mixin(EntityRenderer.class)
public abstract class MixinEntityRenderer {
    private float pvpclient$cameraPartialTicks;

    @Inject(method = "orientCamera", at = @At("HEAD"))
    private void pvpclient$storePartialTicks(float partialTicks, CallbackInfo ci) {
        this.pvpclient$cameraPartialTicks = partialTicks;
    }

    @Redirect(method = "orientCamera", at = @At(value = "INVOKE", target = "Lnet/minecraft/entity/Entity;getEyeHeight()F"))
    private float pvpclient$smoothEyeHeight(Entity entity) {
        float original = entity.getEyeHeight();
        return ModuleManager.OLD_ANIMATIONS.getCameraEyeHeight(entity, original, this.pvpclient$cameraPartialTicks);
    }
}
