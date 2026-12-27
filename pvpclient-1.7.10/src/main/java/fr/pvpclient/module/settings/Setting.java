package fr.pvpclient.module.settings;

import com.google.gson.JsonElement;

/** Un reglage d'un mod (case a cocher, curseur, texte...). */
public abstract class Setting {
    private final String key;
    private final String label;

    protected Setting(String key, String label) {
        this.key = key;
        this.label = label;
    }

    public String getKey() {
        return key;
    }

    public String getLabel() {
        return label;
    }

    public abstract JsonElement save();

    public abstract void load(JsonElement element);
}
