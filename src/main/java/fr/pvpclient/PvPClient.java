package fr.pvpclient;

import fr.pvpclient.features.OldAnimations;
import fr.pvpclient.features.ToggleSprint;
import net.minecraftforge.common.MinecraftForge;
import net.minecraftforge.fml.common.Mod;
import net.minecraftforge.fml.common.event.FMLInitializationEvent;
import net.minecraftforge.fml.common.event.FMLPreInitializationEvent;

/**
 * Point d'entree du mod. Forge appelle ces methodes au demarrage du jeu.
 */
@Mod(modid = PvPClient.MODID, useMetadata = true, clientSideOnly = true)
public class PvPClient {
    public static final String MODID = "pvpclient";

    @Mod.EventHandler
    public void preInit(FMLPreInitializationEvent event) {
        // Lit (ou cree) le fichier config/pvpclient.cfg
        PvPConfig.load(event.getSuggestedConfigurationFile());
    }

    @Mod.EventHandler
    public void init(FMLInitializationEvent event) {
        ToggleSprint toggleSprint = new ToggleSprint();
        toggleSprint.registerKeys();
        MinecraftForge.EVENT_BUS.register(toggleSprint);
        MinecraftForge.EVENT_BUS.register(new OldAnimations());
    }
}
