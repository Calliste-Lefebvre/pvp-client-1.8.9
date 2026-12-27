package fr.pvpclient.module.impl;

import fr.pvpclient.module.Module;
import fr.pvpclient.module.settings.NumberSetting;

/** Tout est eclaire, meme dans les grottes la nuit. */
public class Fullbright extends Module {
    private static final float BRIGHT = 100.0F;
    private final NumberSetting previousGamma;

    public Fullbright() {
        super("Fullbright", "Luminosite au maximum : tu vois tout, meme dans le noir.", false);
        previousGamma = add(new NumberSetting("previousGamma", "Luminosite normale", 0.5, 0.0, 1.0, 0.01));
    }

    @Override
    protected void onEnable() {
        if (mc.gameSettings.gammaSetting <= 1.0F) {
            previousGamma.set(mc.gameSettings.gammaSetting);
        }
        mc.gameSettings.gammaSetting = BRIGHT;
    }

    @Override
    protected void onDisable() {
        mc.gameSettings.gammaSetting = previousGamma.getFloat();
    }

    @Override
    public void onTick() {
        if (isEnabled() && mc.gameSettings.gammaSetting != BRIGHT) {
            if (mc.gameSettings.gammaSetting <= 1.0F) {
                previousGamma.set(mc.gameSettings.gammaSetting);
            }
            mc.gameSettings.gammaSetting = BRIGHT;
        }
    }
}
