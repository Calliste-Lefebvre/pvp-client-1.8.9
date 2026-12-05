package fr.pvpclient.mixin;

import fr.pvpclient.PvPConfig;
import net.minecraft.client.renderer.entity.layers.LayerArmorBase;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfoReturnable;

/**
 * En 1.7, l'armure devenait rouge avec le joueur quand il prenait un coup.
 * En 1.8, seul le corps devient rouge. Repondre "true" ici recolore aussi l'armure.
 */
@Mixin(LayerArmorBase.class)
public abstract class MixinLayerArmorBase {
    @Inject(method = "shouldCombineTextures", at = @At("HEAD"), cancellable = true)
    private void pvpclient$redArmor(CallbackInfoReturnable<Boolean> cir) {
        if (PvPConfig.redArmor) {
            cir.setReturnValue(true);
        }
    }
}
