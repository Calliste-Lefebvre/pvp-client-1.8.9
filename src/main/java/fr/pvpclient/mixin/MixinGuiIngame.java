package fr.pvpclient.mixin;

import fr.pvpclient.module.ModuleManager;
import net.minecraft.client.gui.GuiIngame;
import net.minecraft.client.gui.ScaledResolution;
import net.minecraft.scoreboard.ScoreObjective;
import org.spongepowered.asm.mixin.Mixin;
import org.spongepowered.asm.mixin.injection.At;
import org.spongepowered.asm.mixin.injection.Inject;
import org.spongepowered.asm.mixin.injection.callback.CallbackInfo;

/** Cache le scoreboard de Minecraft quand le mod Sidebar s'en occupe. */
@Mixin(GuiIngame.class)
public abstract class MixinGuiIngame {
    @Inject(method = "renderScoreboard", at = @At("HEAD"), cancellable = true)
    private void pvpclient$customSidebar(ScoreObjective objective, ScaledResolution res, CallbackInfo ci) {
        if (ModuleManager.SIDEBAR.isEnabled()) {
            ci.cancel();
        }
    }
}
