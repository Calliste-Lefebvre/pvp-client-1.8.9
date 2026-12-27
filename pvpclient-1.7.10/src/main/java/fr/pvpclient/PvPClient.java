package fr.pvpclient;

import cpw.mods.fml.common.FMLCommonHandler;
import cpw.mods.fml.common.Mod;
import cpw.mods.fml.common.event.FMLInitializationEvent;
import cpw.mods.fml.common.event.FMLPreInitializationEvent;
import fr.pvpclient.module.ModuleEvents;
import fr.pvpclient.module.ModuleManager;
import net.minecraftforge.common.MinecraftForge;

import java.io.File;

/**
 * Point d'entree du mod (version 1.7.10). Forge appelle ces methodes au demarrage du jeu.
 * guiFactory = bouton "Config" dans Echap > Mod Options > PvP Client.
 */
@Mod(modid = PvPClient.MODID, useMetadata = true, acceptableRemoteVersions = "*",
        guiFactory = "fr.pvpclient.gui.PvPGuiFactory")
public class PvPClient {
    public static final String MODID = "pvpclient";

    private File configDir;

    @Mod.EventHandler
    public void preInit(FMLPreInitializationEvent event) {
        configDir = event.getModConfigurationDirectory();
    }

    @Mod.EventHandler
    public void init(FMLInitializationEvent event) {
        if (!event.getSide().isClient()) {
            return; // mod 100% client : rien a faire sur un serveur
        }
        ModuleManager.init(configDir);
        ModuleManager manager = new ModuleManager();
        ModuleEvents events = new ModuleEvents();
        // en 1.7.10, Forge et FML ont deux bus d'evenements separes
        MinecraftForge.EVENT_BUS.register(manager);
        MinecraftForge.EVENT_BUS.register(events);
        FMLCommonHandler.instance().bus().register(manager);
        FMLCommonHandler.instance().bus().register(events);
    }
}
