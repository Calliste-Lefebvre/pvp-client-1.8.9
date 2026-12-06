package fr.pvpclient.module.impl;

import fr.pvpclient.module.Module;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.NumberSetting;

/** Le feu a l'ecran quand on brule est plus bas (ou cache). Le rendu est dans MixinItemRenderer. */
public class LowFire extends Module {
    public final NumberSetting height;
    public final BooleanSetting hide;

    public LowFire() {
        super("Low Fire", "Baisse le feu devant les yeux quand tu brules.", true);
        height = add(new NumberSetting("height", "Abaisser de", 0.3, 0.0, 0.6, 0.05));
        hide = add(new BooleanSetting("hide", "Cacher completement", false));
    }
}
