package fr.pvpclient.module.settings;

import com.google.gson.JsonElement;
import com.google.gson.JsonPrimitive;

/** Curseur entre min et max. */
public class NumberSetting extends Setting {
    private final double min;
    private final double max;
    private final double step;
    private double value;

    public NumberSetting(String key, String label, double value, double min, double max, double step) {
        super(key, label);
        this.min = min;
        this.max = max;
        this.step = step;
        set(value);
    }

    public double get() {
        return value;
    }

    public float getFloat() {
        return (float) value;
    }

    public int getInt() {
        return (int) Math.round(value);
    }

    public void set(double v) {
        if (step > 0) {
            v = Math.round(v / step) * step;
        }
        value = Math.max(min, Math.min(max, v));
    }

    public double getMin() {
        return min;
    }

    public double getMax() {
        return max;
    }

    public String display() {
        if (step >= 1) {
            return String.valueOf(getInt());
        }
        return String.format("%.2f", value);
    }

    @Override
    public JsonElement save() {
        return new JsonPrimitive(value);
    }

    @Override
    public void load(JsonElement element) {
        if (element != null && element.isJsonPrimitive()) {
            set(element.getAsDouble());
        }
    }
}
