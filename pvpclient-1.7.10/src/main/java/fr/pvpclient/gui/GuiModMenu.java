package fr.pvpclient.gui;

import fr.pvpclient.module.Module;
import fr.pvpclient.module.ModuleManager;
import fr.pvpclient.module.settings.BooleanSetting;
import fr.pvpclient.module.settings.ChoiceSetting;
import fr.pvpclient.module.settings.NumberSetting;
import fr.pvpclient.module.settings.Setting;
import fr.pvpclient.module.settings.TextSetting;
import fr.pvpclient.util.RenderUtil;
import net.minecraft.client.gui.GuiButton;
import net.minecraft.client.gui.GuiScreen;
import net.minecraft.client.gui.GuiTextField;
import org.lwjgl.input.Keyboard;
import org.lwjgl.input.Mouse;

import java.util.HashMap;
import java.util.List;
import java.util.Map;

/**
 * Menu des mods (Right Shift, ou Echap > Mod Options > PvP Client > Config).
 * Une fenetre au milieu de l'ecran : le jeu reste visible autour.
 * A gauche la liste des mods, a droite les reglages du mod choisi.
 */
public class GuiModMenu extends GuiScreen {
    private static final int PANEL_W = 380;
    private static final int PANEL_H = 240;
    private static final int HEADER = 22;
    private static final int LIST_W = 120;
    private static final int ROW = 18;
    private static final int FOOTER = 28;

    private static final int COLOR_PANEL = 0xE0121218;
    private static final int COLOR_HEADER = 0xFF1C1C26;
    private static final int COLOR_ACCENT = 0xFF3FA9F5;
    private static final int COLOR_ON = 0xFF3DDC84;
    private static final int COLOR_OFF = 0xFF5A5A66;

    private static Module lastSelected;

    private final GuiScreen parent;
    private Module selected;
    private int left;
    private int top;
    private int panelW;
    private int panelH;
    private int listScroll;
    private int settingsScroll;
    private final Map<TextSetting, GuiTextField> textFields = new HashMap<TextSetting, GuiTextField>();
    /** Position actuelle de chaque champ texte (x, y, largeur). */
    private final Map<TextSetting, int[]> fieldPos = new HashMap<TextSetting, int[]>();
    private NumberSetting draggingSlider;
    private int sliderX;
    private int sliderW;

    /** Forge appelle ce constructeur depuis Mod Options. */
    public GuiModMenu(GuiScreen parent) {
        this.parent = parent;
    }

    @Override
    public void initGui() {
        Keyboard.enableRepeatEvents(true);
        panelW = Math.min(PANEL_W, width - 20);
        panelH = Math.min(PANEL_H, height - 20);
        left = (width - panelW) / 2;
        top = (height - panelH) / 2;
        buttonList.clear();
        int by = top + panelH - FOOTER + 4;
        buttonList.add(new GuiButton(0, left + 8, by, 150, 20, "Deplacer les interfaces"));
        buttonList.add(new GuiButton(1, left + panelW - 88, by, 80, 20, "Termine"));
        if (selected == null) {
            selected = lastSelected != null ? lastSelected : ModuleManager.getModules().get(0);
        }
        rebuildTextFields();
    }

    private void select(Module module) {
        selected = module;
        lastSelected = module;
        settingsScroll = 0;
        rebuildTextFields();
    }

    private void rebuildTextFields() {
        textFields.clear();
        fieldPos.clear();
        if (selected == null) {
            return;
        }
        for (Setting s : selected.getSettings()) {
            if (s instanceof TextSetting) {
                TextSetting t = (TextSetting) s;
                textFields.put(t, newField(t.get(), 0, 0, settingsWidth() - 8, false));
                fieldPos.put(t, new int[]{0, 0, settingsWidth() - 8});
            }
        }
    }

    private GuiTextField newField(String text, int x, int y, int w, boolean focused) {
        GuiTextField field = new GuiTextField(fontRendererObj, x, y, w, 14);
        field.setMaxStringLength(64);
        field.setText(text);
        field.setFocused(focused);
        return field;
    }

    /** En 1.7.10 on ne peut pas deplacer un GuiTextField : on le recree a la bonne place. */
    private GuiTextField placeField(TextSetting setting, GuiTextField field, int x, int y, int w) {
        int[] pos = fieldPos.get(setting);
        if (pos != null && pos[0] == x && pos[1] == y && pos[2] == w) {
            return field;
        }
        GuiTextField moved = newField(field.getText(), x, y, w, field.isFocused());
        textFields.put(setting, moved);
        fieldPos.put(setting, new int[]{x, y, w});
        return moved;
    }

    private int settingsLeft() {
        return left + LIST_W + 8;
    }

    private int settingsWidth() {
        return panelW - LIST_W - 16;
    }

    private int contentTop() {
        return top + HEADER + 4;
    }

    private int contentBottom() {
        return top + panelH - FOOTER;
    }

    private static int rowHeight(Setting s) {
        return s instanceof TextSetting ? ROW + 14 : ROW;
    }

    // ------------------------------------------------------------------ dessin

    @Override
    public void drawScreen(int mouseX, int mouseY, float partialTicks) {
        if (draggingSlider != null) {
            if (Mouse.isButtonDown(0)) {
                updateSlider(mouseX);
            } else {
                draggingSlider = null;
            }
        }

        // fenetre
        RenderUtil.rect(left, top, left + panelW, top + panelH, COLOR_PANEL);
        RenderUtil.rect(left, top, left + panelW, top + HEADER, COLOR_HEADER);
        RenderUtil.rect(left, top + HEADER - 1, left + panelW, top + HEADER, COLOR_ACCENT);
        fontRendererObj.drawStringWithShadow("PvP Client", left + 8, top + 7, 0xFFFFFF);
        String sub = "Right Shift pour ouvrir ce menu";
        fontRendererObj.drawString(sub, left + panelW - 8 - fontRendererObj.getStringWidth(sub), top + 7, 0x888899);
        RenderUtil.outline(left - 1, top - 1, left + panelW + 1, top + panelH + 1, 0xFF2A2A36);

        drawModuleList(mouseX, mouseY);
        drawSettings(mouseX, mouseY);

        super.drawScreen(mouseX, mouseY, partialTicks);
    }

    private void drawModuleList(int mouseX, int mouseY) {
        int x = left + 4;
        int y0 = contentTop();
        int bottom = contentBottom();
        RenderUtil.rect(x, y0 - 2, x + LIST_W, bottom - 2, 0x40000000);
        List<Module> modules = ModuleManager.getModules();
        int maxScroll = Math.max(0, modules.size() * ROW - (bottom - y0 - 4));
        listScroll = Math.max(0, Math.min(listScroll, maxScroll));
        for (int i = 0; i < modules.size(); i++) {
            Module m = modules.get(i);
            int y = y0 + i * ROW - listScroll;
            if (y < y0 - 2 || y + ROW > bottom) {
                continue;
            }
            boolean hover = inside(mouseX, mouseY, x, y, LIST_W, ROW);
            if (m == selected) {
                RenderUtil.rect(x, y, x + LIST_W, y + ROW, 0x603FA9F5);
                RenderUtil.rect(x, y, x + 2, y + ROW, COLOR_ACCENT);
            } else if (hover) {
                RenderUtil.rect(x, y, x + LIST_W, y + ROW, 0x30FFFFFF);
            }
            fontRendererObj.drawStringWithShadow(m.getName(), x + 6, y + 5, m.isEnabled() ? 0xFFFFFF : 0x9999A0);
            drawSwitch(x + LIST_W - 24, y + 4, m.isEnabled());
        }
    }

    private void drawSettings(int mouseX, int mouseY) {
        if (selected == null) {
            return;
        }
        int x = settingsLeft();
        int w = settingsWidth();
        int y0 = contentTop();
        int bottom = contentBottom();

        int y = y0 - settingsScroll;
        // titre + description
        if (y >= y0 - 2) {
            fontRendererObj.drawStringWithShadow(selected.getName(), x, y, COLOR_ACCENT);
        }
        y += 12;
        for (Object o : fontRendererObj.listFormattedStringToWidth(selected.getDescription(), w)) {
            String line = (String) o;
            if (y >= y0 - 2 && y + 9 < bottom) {
                fontRendererObj.drawString(line, x, y, 0xAAAAB4);
            }
            y += 10;
        }
        y += 4;

        // activer / desactiver
        if (y >= y0 - 2 && y + ROW <= bottom) {
            fontRendererObj.drawStringWithShadow("Active", x, y + 5, 0xFFFFFF);
            drawSwitch(x + w - 24, y + 4, selected.isEnabled());
        }
        y += ROW;

        for (Setting s : selected.getSettings()) {
            int h = rowHeight(s);
            boolean visible = y >= y0 - 2 && y + h <= bottom;
            GuiTextField field = s instanceof TextSetting ? textFields.get(s) : null;
            if (field != null) {
                field.setVisible(visible);
            }
            if (visible) {
                drawSetting(s, field, x, y, w, mouseX, mouseY);
            }
            y += h;
        }

        int total = y + settingsScroll - y0;
        int maxScroll = Math.max(0, total - (bottom - y0));
        if (settingsScroll > maxScroll) {
            settingsScroll = maxScroll;
        }
    }

    private void drawSetting(Setting s, GuiTextField field, int x, int y, int w, int mouseX, int mouseY) {
        fontRendererObj.drawString(s.getLabel(), x, y + 5, 0xDDDDE4);
        if (s instanceof BooleanSetting) {
            drawSwitch(x + w - 24, y + 4, ((BooleanSetting) s).get());
        } else if (s instanceof NumberSetting) {
            NumberSetting n = (NumberSetting) s;
            int sw = 90;
            int sx = x + w - sw - 30;
            int sy = y + 7;
            double pct = (n.get() - n.getMin()) / (n.getMax() - n.getMin());
            RenderUtil.rect(sx, sy, sx + sw, sy + 3, 0xFF3A3A46);
            RenderUtil.rect(sx, sy, sx + (int) (sw * pct), sy + 3, COLOR_ACCENT);
            int knob = sx + (int) (sw * pct);
            RenderUtil.rect(knob - 2, sy - 3, knob + 2, sy + 6, 0xFFFFFFFF);
            String val = n.display();
            fontRendererObj.drawString(val, x + w - fontRendererObj.getStringWidth(val), y + 5, 0xFFFFFF);
        } else if (s instanceof ChoiceSetting) {
            String val = ((ChoiceSetting) s).get();
            int bw = fontRendererObj.getStringWidth(val) + 12;
            int bx = x + w - bw;
            boolean hover = inside(mouseX, mouseY, bx, y + 2, bw, 14);
            RenderUtil.rect(bx, y + 2, bx + bw, y + 16, hover ? 0xFF4A4A58 : 0xFF33333F);
            fontRendererObj.drawString(val, bx + 6, y + 5, 0xFFFFFF);
        } else if (field != null) {
            field = placeField((TextSetting) s, field, x + 1, y + 16, w - 4);
            field.drawTextBox();
        }
    }

    private void drawSwitch(int x, int y, boolean on) {
        RenderUtil.rect(x, y, x + 20, y + 10, on ? COLOR_ON : COLOR_OFF);
        int kx = on ? x + 11 : x + 1;
        RenderUtil.rect(kx, y + 1, kx + 8, y + 9, 0xFFFFFFFF);
    }

    private static boolean inside(int mx, int my, int x, int y, int w, int h) {
        return mx >= x && mx < x + w && my >= y && my < y + h;
    }

    // ------------------------------------------------------------------ souris / clavier

    @Override
    protected void mouseClicked(int mouseX, int mouseY, int button) {
        super.mouseClicked(mouseX, mouseY, button);
        for (GuiTextField field : textFields.values()) {
            if (field.getVisible()) {
                field.mouseClicked(mouseX, mouseY, button);
            } else {
                field.setFocused(false);
            }
        }
        if (button != 0) {
            return;
        }

        // liste des mods
        int lx = left + 4;
        int y0 = contentTop();
        int bottom = contentBottom();
        List<Module> modules = ModuleManager.getModules();
        for (int i = 0; i < modules.size(); i++) {
            int y = y0 + i * ROW - listScroll;
            if (y < y0 - 2 || y + ROW > bottom) {
                continue;
            }
            if (inside(mouseX, mouseY, lx, y, LIST_W, ROW)) {
                Module m = modules.get(i);
                if (mouseX >= lx + LIST_W - 28) {
                    m.toggle();
                    ModuleManager.save();
                }
                if (m != selected) {
                    select(m);
                }
                return;
            }
        }

        // reglages
        if (selected == null) {
            return;
        }
        int x = settingsLeft();
        int w = settingsWidth();
        int y = y0 - settingsScroll + 12;
        y += fontRendererObj.listFormattedStringToWidth(selected.getDescription(), w).size() * 10 + 4;
        if (y >= y0 - 2 && y + ROW <= bottom && inside(mouseX, mouseY, x, y, w, ROW)) {
            selected.toggle();
            ModuleManager.save();
            return;
        }
        y += ROW;
        for (Setting s : selected.getSettings()) {
            int h = rowHeight(s);
            if (y >= y0 - 2 && y + h <= bottom && inside(mouseX, mouseY, x, y, w, ROW)) {
                if (s instanceof BooleanSetting) {
                    ((BooleanSetting) s).toggle();
                    ModuleManager.save();
                } else if (s instanceof ChoiceSetting) {
                    ((ChoiceSetting) s).next();
                    ModuleManager.save();
                } else if (s instanceof NumberSetting) {
                    sliderW = 90;
                    sliderX = x + w - sliderW - 30;
                    if (mouseX >= sliderX - 4 && mouseX <= sliderX + sliderW + 4) {
                        draggingSlider = (NumberSetting) s;
                        updateSlider(mouseX);
                    }
                }
                return;
            }
            y += h;
        }
    }

    private void updateSlider(int mouseX) {
        double pct = (mouseX - sliderX) / (double) sliderW;
        pct = Math.max(0, Math.min(1, pct));
        draggingSlider.set(draggingSlider.getMin() + pct * (draggingSlider.getMax() - draggingSlider.getMin()));
    }

    @Override
    protected void mouseMovedOrUp(int mouseX, int mouseY, int state) {
        super.mouseMovedOrUp(mouseX, mouseY, state);
        if (state >= 0 && draggingSlider != null) {
            draggingSlider = null;
            ModuleManager.save();
        }
    }

    @Override
    public void handleMouseInput() {
        super.handleMouseInput();
        int wheel = Mouse.getEventDWheel();
        if (wheel == 0) {
            return;
        }
        int mouseX = Mouse.getEventX() * width / mc.displayWidth;
        int step = wheel > 0 ? -ROW : ROW;
        if (mouseX < left + LIST_W + 4) {
            listScroll = Math.max(0, listScroll + step);
        } else {
            settingsScroll = Math.max(0, settingsScroll + step);
        }
    }

    @Override
    protected void keyTyped(char typedChar, int keyCode) {
        for (Map.Entry<TextSetting, GuiTextField> e : textFields.entrySet()) {
            GuiTextField field = e.getValue();
            if (field.isFocused()) {
                if (keyCode == Keyboard.KEY_ESCAPE || keyCode == Keyboard.KEY_RETURN) {
                    field.setFocused(false);
                    return;
                }
                field.textboxKeyTyped(typedChar, keyCode);
                e.getKey().set(field.getText());
                return;
            }
        }
        if (keyCode == Keyboard.KEY_ESCAPE || keyCode == Keyboard.KEY_RSHIFT) {
            mc.displayGuiScreen(parent);
        }
    }

    @Override
    protected void actionPerformed(GuiButton button) {
        if (button.id == 0) {
            mc.displayGuiScreen(new GuiHudEditor(this));
        } else if (button.id == 1) {
            mc.displayGuiScreen(parent);
        }
    }

    @Override
    public void updateScreen() {
        for (GuiTextField field : textFields.values()) {
            field.updateCursorCounter();
        }
    }

    @Override
    public void onGuiClosed() {
        Keyboard.enableRepeatEvents(false);
        ModuleManager.save();
    }

    @Override
    public boolean doesGuiPauseGame() {
        return false;
    }
}
