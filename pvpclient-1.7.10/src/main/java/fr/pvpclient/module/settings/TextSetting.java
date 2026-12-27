package fr.pvpclient.module.settings;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

/** Texte modifiable. Le caractere & sert pour les couleurs (&a = vert, &c = rouge...). */
public class TextSetting extends Setting {
    private String value;

    public TextSetting(String key, String label, String value) {
        super(key, label);
        this.value = value;
    }

    public String get() {
        return value;
    }

    /** Le texte avec les codes couleur & convertis pour Minecraft. */
    public String formatted() {
        return value.replace('&', '§');
    }

    public void set(String value) {
        this.value = value == null ? "" : value;
    }

    @Override
    public JsonElement save() {
        return new JsonPrimitive(value);
    }

    @Override
    public void load(JsonElement element) {
        if (element != null && element.isJsonPrimitive()) {
            value = element.getAsString();
        }
    }
}
