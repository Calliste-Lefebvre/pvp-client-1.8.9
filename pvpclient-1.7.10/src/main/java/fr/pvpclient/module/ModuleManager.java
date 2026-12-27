package fr.pvpclient.module;

import com.google.gson.Gson;
import com.google.gson.GsonBuilder;
import com.google.gson.JsonElement;
import com.google.gson.JsonObject;
import com.google.gson.JsonParser;
import fr.pvpclient.gui.GuiHudEditor;
import fr.pvpclient.gui.GuiModMenu;
import fr.pvpclient.module.impl.ArmorStatus;
import fr.pvpclient.module.impl.ChatMod;
import fr.pvpclient.module.impl.BorderlessFullscreen;
import fr.pvpclient.module.impl.CpsDisplay;
import fr.pvpclient.module.impl.FovMod;
import fr.pvpclient.module.impl.Fullbright;
import fr.pvpclient.module.impl.LowFire;
import fr.pvpclient.module.impl.PotionEffects;
import fr.pvpclient.module.impl.ReachDisplay;
import fr.pvpclient.module.impl.Sidebar;
import fr.pvpclient.module.impl.ToggleSprint;
import net.minecraft.client.Minecraft;
import net.minecraft.client.gui.ScaledResolution;
import net.minecraft.client.settings.KeyBinding;
import net.minecraftforge.client.GuiIngameForge;
import net.minecraftforge.client.event.GuiScreenEvent;
import net.minecraftforge.client.event.RenderGameOverlayEvent;
import cpw.mods.fml.client.registry.ClientRegistry;
import cpw.mods.fml.common.eventhandler.SubscribeEvent;
import cpw.mods.fml.common.gameevent.TickEvent;
import org.lwjgl.input.Keyboard;

import java.io.File;
import java.io.FileInputStream;
import java.io.FileOutputStream;
import java.io.IOException;
import java.io.InputStreamReader;
import java.io.OutputStreamWriter;
import java.io.Reader;
import java.io.Writer;
import java.nio.charset.Charset;
import java.util.ArrayList;
import java.util.Collections;
import java.util.List;

/** Liste de tous les mods + sauvegarde dans config/pvpclient.json. */
public final class ModuleManager {
    private static final Charset UTF8 = Charset.forName("UTF-8");
    private static final Gson GSON = new GsonBuilder().setPrettyPrinting().create();

    public static final ToggleSprint TOGGLE_SPRINT = new ToggleSprint();
    public static final CpsDisplay CPS = new CpsDisplay();
    public static final ReachDisplay REACH = new ReachDisplay();
    public static final Fullbright FULLBRIGHT = new Fullbright();
    public static final LowFire LOW_FIRE = new LowFire();
    public static final FovMod FOV = new FovMod();
    public static final Sidebar SIDEBAR = new Sidebar();
    public static final PotionEffects POTION_EFFECTS = new PotionEffects();
    public static final ArmorStatus ARMOR_STATUS = new ArmorStatus();
    public static final BorderlessFullscreen BORDERLESS = new BorderlessFullscreen();

    public static final ChatMod CHAT = new ChatMod();

    private static final List<Module> MODULES = new ArrayList<Module>();
    private static final List<HudModule> HUD_MODULES = new ArrayList<HudModule>();

    private static final KeyBinding MENU_KEY = new KeyBinding("Menu des mods", Keyboard.KEY_RSHIFT, "PvP Client");

    private static File configFile;

    static {
        register(TOGGLE_SPRINT);
        register(CPS);
        register(REACH);
        register(ARMOR_STATUS);
        register(POTION_EFFECTS);
        register(SIDEBAR);
        register(FOV);
        register(FULLBRIGHT);
        register(LOW_FIRE);
        register(CHAT);
        register(BORDERLESS);
    }

    /** Instance utilisee seulement pour recevoir les evenements de Forge. */
    public ModuleManager() {
    }

    private static void register(Module module) {
        MODULES.add(module);
        if (module instanceof HudModule) {
            HUD_MODULES.add((HudModule) module);
        }
    }

    public static List<Module> getModules() {
        return Collections.unmodifiableList(MODULES);
    }

    public static List<HudModule> getHudModules() {
        return Collections.unmodifiableList(HUD_MODULES);
    }

    public static void init(File configDir) {
        configFile = new File(configDir, "pvpclient.json");
        load();
        ClientRegistry.registerKeyBinding(MENU_KEY);
        TOGGLE_SPRINT.registerKeys();
        CHAT.registerKeys();
        for (Module module : MODULES) {
            if (module.isEnabled()) {
                module.onEnable();
            }
        }
    }

    public static void load() {
        if (configFile == null || !configFile.exists()) {
            return;
        }
        Reader reader = null;
        try {
            reader = new InputStreamReader(new FileInputStream(configFile), UTF8);
            JsonElement root = new JsonParser().parse(reader);
            if (!root.isJsonObject()) {
                return;
            }
            JsonObject obj = root.getAsJsonObject();
            for (Module module : MODULES) {
                JsonElement e = obj.get(module.getName());
                if (e != null && e.isJsonObject()) {
                    module.load(e.getAsJsonObject());
                }
            }
        } catch (Exception e) {
            System.err.println("[PvP Client] Config illisible, valeurs par defaut utilisees : " + e);
        } finally {
            closeQuietly(reader);
        }
    }

    public static void save() {
        if (configFile == null) {
            return;
        }
        JsonObject obj = new JsonObject();
        for (Module module : MODULES) {
            obj.add(module.getName(), module.save());
        }
        Writer writer = null;
        try {
            writer = new OutputStreamWriter(new FileOutputStream(configFile), UTF8);
            GSON.toJson(obj, writer);
        } catch (IOException e) {
            System.err.println("[PvP Client] Impossible d'enregistrer la config : " + e);
        } finally {
            closeQuietly(writer);
        }
    }

    private static void closeQuietly(java.io.Closeable c) {
        if (c != null) {
            try {
                c.close();
            } catch (IOException ignored) {
            }
        }
    }

    // ---------------------------------------------------------------- evenements

    @SubscribeEvent
    public void onClientTick(TickEvent.ClientTickEvent event) {
        Minecraft mc = Minecraft.getMinecraft();
        if (event.phase == TickEvent.Phase.START) {
            // quand le mod Sidebar est actif, c'est lui qui dessine le scoreboard
            GuiIngameForge.renderObjective = !SIDEBAR.isEnabled();
            while (MENU_KEY.isPressed()) {
                if (mc.currentScreen == null) {
                    mc.displayGuiScreen(new GuiModMenu(null));
                }
            }
        }
        if (event.phase == TickEvent.Phase.END) {
            POTION_EFFECTS.fixInventory(mc.currentScreen);
        }
        for (Module module : MODULES) {
            if (event.phase == TickEvent.Phase.START) {
                module.onTick();
            } else {
                module.onTickEnd();
            }
        }
    }

    @SubscribeEvent
    public void onRenderTick(TickEvent.RenderTickEvent event) {
        if (event.phase == TickEvent.Phase.START) {
            POTION_EFFECTS.fixInventory(Minecraft.getMinecraft().currentScreen);
        }
    }

    @SubscribeEvent
    public void onInitGui(GuiScreenEvent.InitGuiEvent.Post event) {
        POTION_EFFECTS.fixInventory(event.gui);
    }

    @SubscribeEvent
    public void onRenderChat(RenderGameOverlayEvent.Chat event) {
        CHAT.onRenderChat(event);
    }

    @SubscribeEvent
    public void onRenderOverlay(RenderGameOverlayEvent.Post event) {
        if (event.type != RenderGameOverlayEvent.ElementType.ALL) {
            return;
        }
        Minecraft mc = Minecraft.getMinecraft();
        if (mc.thePlayer == null || mc.gameSettings.hideGUI || mc.currentScreen instanceof GuiHudEditor) {
            return;
        }
        ScaledResolution res = event.resolution;
        for (HudModule module : HUD_MODULES) {
            if (module.isEnabled() && module.shouldRender()) {
                module.renderAt(res, false);
            }
        }
    }
}
