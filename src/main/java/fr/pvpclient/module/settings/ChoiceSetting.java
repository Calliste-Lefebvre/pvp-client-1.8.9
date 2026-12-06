package fr.pvpclient.module.settings;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

/** Choix parmi une liste (on clique pour passer au suivant). */
public class ChoiceSetting extends Setting {
    private final String[] choices;
    private int index;

    public ChoiceSetting(String key, String label, int index, String... choices) {
        super(key, label);
        this.choices = choices;
        this.index = index;
    }

    public int getIndex() {
        return index;
    }

    public String get() {
        return choices[index];
    }

    public void next() {
        index = (index + 1) % choices.length;
    }

    @Override
    public JsonElement save() {
        return new JsonPrimitive(index);
    }

    @Override
    public void load(JsonElement element) {
        if (element != null && element.isJsonPrimitive()) {
            int i = element.getAsInt();
            if (i >= 0 && i < choices.length) {
                index = i;
            }
        }
    }
}
