package fr.pvpclient.gui;

import fr.pvpclient.module.HudModule;
import fr.pvpclient.module.ModuleManager;
import fr.pvpclient.util.RenderUtil;
import net.minecraft.client.gui.GuiScreen;
import net.minecraft.client.gui.ScaledResolution;
import org.lwjgl.input.Keyboard;

import java.util.List;

/** Mode "deplacer les interfaces" : toutes les interfaces actives sont affichees et se deplacent a la souris. */
public class GuiHudEditor extends GuiScreen {
    private final GuiScreen parent;
    private HudModule dragging;
    private int offsetX;
    private int offsetY;

    public GuiHudEditor(GuiScreen parent) {
        this.parent = parent;
    }

    @Override
    public void drawScreen(int mouseX, int mouseY, float partialTicks) {
        ScaledResolution res = new ScaledResolution(mc, mc.displayWidth, mc.displayHeight);
        RenderUtil.rect(0, 0, width, height, 0x30000000);

        if (dragging != null) {
            dragging.setPosition(mouseX - offsetX, mouseY - offsetY, res);
        }

        for (HudModule module : ModuleManager.getHudModules()) {
            if (!module.isEnabled()) {
                continue;
            }
            int x = module.getX(res);
            int y = module.getY(res);
            int w = Math.max(10, module.getScaledWidth());
            int h = Math.max(8, module.getScaledHeight());
            boolean hover = mouseX >= x && mouseX < x + w && mouseY >= y && mouseY < y + h;
            RenderUtil.rect(x, y, x + w, y + h, hover || module == dragging ? 0x40FFFFFF : 0x20FFFFFF);
            RenderUtil.outline(x - 1, y - 1, x + w + 1, y + h + 1, module == dragging ? 0xFF55FF55 : 0xAAFFFFFF);
            module.renderAt(res, true);
            if (hover && dragging == null) {
                fontRendererObj.drawStringWithShadow(module.getName(), x, y - 10 < 0 ? y + h + 2 : y - 10, 0x55FF55);
            }
        }

        String hint = "Glisse les interfaces pour les deplacer  -  Echap pour revenir";
        int hw = fontRendererObj.getStringWidth(hint);
        RenderUtil.rect(width / 2 - hw / 2 - 4, height / 2 - 6, width / 2 + hw / 2 + 4, height / 2 + 8, 0x90000000);
        drawCenteredString(fontRendererObj, hint, width / 2, height / 2 - 2, 0xFFFFFF);
        super.drawScreen(mouseX, mouseY, partialTicks);
    }

    @Override
    protected void mouseClicked(int mouseX, int mouseY, int button) {
        if (button != 0) {
            return;
        }
        ScaledResolution res = new ScaledResolution(mc, mc.displayWidth, mc.displayHeight);
        List<HudModule> modules = ModuleManager.getHudModules();
        // la derniere dessinee est au-dessus : on la teste en premier
        for (int i = modules.size() - 1; i >= 0; i--) {
            HudModule module = modules.get(i);
            if (!module.isEnabled()) {
                continue;
            }
            int x = module.getX(res);
            int y = module.getY(res);
            int w = Math.max(10, module.getScaledWidth());
            int h = Math.max(8, module.getScaledHeight());
            if (mouseX >= x && mouseX < x + w && mouseY >= y && mouseY < y + h) {
                dragging = module;
                offsetX = mouseX - x;
                offsetY = mouseY - y;
                return;
            }
        }
    }

    @Override
    protected void mouseMovedOrUp(int mouseX, int mouseY, int state) {
        // en 1.7.10 : state = -1 quand la souris bouge, >= 0 quand on relache un bouton
        if (state >= 0) {
            dragging = null;
        }
    }

    @Override
    protected void keyTyped(char typedChar, int keyCode) {
        if (keyCode == Keyboard.KEY_ESCAPE) {
            mc.displayGuiScreen(parent);
        }
    }

    @Override
    public void onGuiClosed() {
        ModuleManager.save();
    }

    @Override
    public boolean doesGuiPauseGame() {
        return false;
    }
}
