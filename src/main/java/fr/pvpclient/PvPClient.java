package fr.pvpclient;

import fr.pvpclient.module.ModuleManager;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.common.event.FMLInitializationEvent;
import net.minecraftforge.fml.common.event.FMLPreInitializationEvent;

import java.io.File;

/**
 * Point d'entree du mod. Forge appelle ces methodes au demarrage du jeu.
 * guiFactory = bouton "Config" dans Echap > Mod Options > PvP Client.
 */
@Mod(modid = PvPClient.MODID, useMetadata = true, clientSideOnly = true,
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
        ModuleManager.init(configDir);
        MinecraftForge.EVENT_BUS.register(new ModuleManager());
        MinecraftForge.EVENT_BUS.register(new fr.pvpclient.module.ModuleEvents());
    }
}
