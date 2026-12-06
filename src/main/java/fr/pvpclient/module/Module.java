package fr.pvpclient.module;

import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import fr.pvpclient.module.settings.Setting;
import net.minecraft.client.Minecraft;

import java.util.ArrayList;
import java.util.List;

/** Un mod du client (Toggle Sprint, CPS...). */
public abstract class Module {
    protected static final Minecraft mc = Minecraft.getMinecraft();

    private final String name;
    private final String description;
    private boolean enabled;
    private final List<Setting> settings = new ArrayList<Setting>();

    protected Module(String name, String description, boolean enabledByDefault) {
        this.name = name;
        this.description = description;
        this.enabled = enabledByDefault;
    }

    protected <T extends Setting> T add(T setting) {
        settings.add(setting);
        return setting;
    }

    public String getName() {
        return name;
    }

    public String getDescription() {
        return description;
    }

    public boolean isEnabled() {
        return enabled;
    }

    public void setEnabled(boolean enabled) {
        if (this.enabled == enabled) {
            return;
        }
        this.enabled = enabled;
        if (enabled) {
            onEnable();
        } else {
            onDisable();
        }
    }

    public void toggle() {
        setEnabled(!enabled);
    }

    public List<Setting> getSettings() {
        return settings;
    }

    protected void onEnable() {
    }

    protected void onDisable() {
    }

    /** Appele a chaque tick du jeu (20 fois par seconde), meme si le mod est desactive. */
    public void onTick() {
    }

    /** Appele a la fin de chaque tick, meme si le mod est desactive. */
    public void onTickEnd() {
    }

    public JsonObject save() {
        JsonObject obj = new JsonObject();
        obj.addProperty("enabled", enabled);
        JsonObject s = new JsonObject();
        for (Setting setting : settings) {
            s.add(setting.getKey(), setting.save());
        }
        obj.add("settings", s);
        return obj;
    }

    public void load(JsonObject obj) {
        if (obj.has("enabled")) {
            enabled = obj.get("enabled").getAsBoolean();
        }
        if (obj.has("settings") && obj.get("settings").isJsonObject()) {
            JsonObject s = obj.getAsJsonObject("settings");
            for (Setting setting : settings) {
                JsonElement e = s.get(setting.getKey());
                if (e != null) {
                    try {
                        setting.load(e);
                    } catch (RuntimeException ignored) {
                        // valeur invalide dans le fichier : on garde la valeur par defaut
                    }
                }
            }
        }
    }
}
